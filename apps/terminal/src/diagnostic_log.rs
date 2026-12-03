//! Rotating, crash-resilient diagnostic session storage. No application payloads.
use super::*;
use fs2::FileExt;
use std::io::{BufWriter, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::thread::JoinHandle;
use tracing_subscriber::{Layer, layer::SubscriberExt};

#[derive(Clone, Debug)]
pub(super) struct LogConfig {
    pub directory: PathBuf,
    pub segment_bytes: u64,
    pub budget_bytes: u64,
    pub retention: Duration,
    pub flush_interval: Duration,
}

impl LogConfig {
    pub(super) fn from_environment() -> io::Result<Self> {
        fn number(name: &str, default: u64) -> io::Result<u64> {
            match env::var(name) {
                Ok(value) => value
                    .parse::<u64>()
                    .ok()
                    .filter(|value| *value > 0)
                    .ok_or_else(|| {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!("{name} must be a positive integer"),
                        )
                    }),
                Err(env::VarError::NotPresent) => Ok(default),
                Err(error) => Err(io::Error::new(io::ErrorKind::InvalidInput, error)),
            }
        }
        let directory = env::var_os("WIDE_DEBUG_LOG_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                env::var_os("XDG_STATE_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| {
                        env::var_os("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_else(env::temp_dir)
                            .join(".local/state")
                    })
                    .join("writers-ide/diagnostics")
            });
        Ok(Self {
            directory,
            segment_bytes: number("WIDE_DEBUG_SEGMENT_BYTES", 50 * 1024 * 1024)?,
            budget_bytes: number("WIDE_DEBUG_BUDGET_BYTES", 1024 * 1024 * 1024)?,
            retention: Duration::from_secs(
                number("WIDE_DEBUG_RETENTION_DAYS", 30)?.saturating_mul(86400),
            ),
            flush_interval: Duration::from_millis(number("WIDE_DEBUG_FLUSH_MS", 200)?),
        })
    }
}

enum Message {
    Event(serde_json::Value),
    Flush(SyncSender<()>),
}

type PanicCallback = dyn Fn(&std::panic::PanicHookInfo<'_>) + Send + Sync + 'static;

struct Shared {
    sequence: AtomicU64,
    dropped: AtomicUsize,
    started: Instant,
    session: String,
    emergency: Mutex<fs::File>,
    emission: Mutex<()>,
    sender: std::sync::Weak<SyncSender<Message>>,
    sidebar: Mutex<VecDeque<serde_json::Value>>,
    abnormal: AtomicBool,
}

impl Shared {
    fn emit(&self, value: serde_json::Value) -> serde_json::Value {
        self.publish(value, false)
    }

    fn publish(&self, value: serde_json::Value, blocking: bool) -> serde_json::Value {
        let _guard = self
            .emission
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let value = self.envelope(value);
        if value["event"] == "shutdown" {
            self.abnormal
                .store(value["result"] != "ok", Ordering::Relaxed);
        }
        self.sidebar_event(value.clone());
        if let Some(sender) = self.sender.upgrade() {
            let failed = if blocking {
                sender.send(Message::Event(value.clone())).is_err()
            } else {
                sender.try_send(Message::Event(value.clone())).is_err()
            };
            if failed {
                self.dropped.fetch_add(1, Ordering::Relaxed);
            }
        }
        value
    }
    fn envelope(&self, mut value: serde_json::Value) -> serde_json::Value {
        value["sequence"] = serde_json::json!(self.sequence.fetch_add(1, Ordering::Relaxed) + 1);
        value["timestamp_unix_ns"] = serde_json::json!(super::diagnostics::timestamp());
        value["monotonic_us"] = serde_json::json!(self.started.elapsed().as_micros());
        value["session_id"] = serde_json::json!(self.session);
        value["dropped_events_total"] = serde_json::json!(self.dropped.load(Ordering::Relaxed));
        if value.get("source").is_none() {
            value["source"] = serde_json::json!("application");
        }
        value
    }

    fn sidebar_event(&self, value: serde_json::Value) {
        if let Ok(mut history) = self.sidebar.try_lock() {
            if history.len() == 128 {
                history.pop_front();
            }
            history.push_back(value);
        }
    }

    fn emergency(&self, value: serde_json::Value) {
        if let Ok(mut file) = self.emergency.try_lock() {
            let result = (|| -> io::Result<()> {
                serde_json::to_writer(&mut *file, &value)?;
                file.write_all(b"\n")?;
                file.flush()?;
                file.sync_data()
            })();
            if let Err(error) = result {
                eprintln!("Emergency diagnostic write failed: {error}");
            }
        } else {
            eprintln!("Emergency diagnostic writer unavailable");
        }
    }
}

pub(super) struct SessionLog {
    sender: Option<Arc<SyncSender<Message>>>,
    status: Receiver<Result<PathBuf, String>>,
    worker: Option<JoinHandle<()>>,
    shared: Arc<Shared>,
    pub(super) path: PathBuf,
    pub(super) dispatch: tracing::Dispatch,
    previous_hook: Option<Arc<PanicCallback>>,
}

struct EventLayer {
    shared: Arc<Shared>,
}

#[derive(Default)]
struct MetadataVisitor {
    fields: serde_json::Map<String, serde_json::Value>,
}

impl tracing::field::Visit for MetadataVisitor {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if matches!(field.name(), "event" | "operation" | "outcome") {
            self.fields
                .insert(field.name().into(), serde_json::json!(value));
        }
    }

    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        // No message, arguments, SQL, user strings or arbitrary library fields.
        if matches!(field.name(), "event" | "operation" | "outcome") {
            self.fields
                .insert(field.name().into(), serde_json::json!(format!("{value:?}")));
        }
    }
    fn record_u64(&mut self, field: &tracing::field::Field, value: u64) {
        if matches!(
            field.name(),
            "correlation_id" | "transaction_id" | "duration_us"
        ) {
            self.fields
                .insert(field.name().into(), serde_json::json!(value));
        }
    }
    fn record_i64(&mut self, field: &tracing::field::Field, value: i64) {
        if field.name() == "sqlite_extended_code" {
            self.fields
                .insert(field.name().into(), serde_json::json!(value));
        }
    }
}

impl<S> Layer<S> for EventLayer
where
    S: tracing::Subscriber + for<'lookup> tracing_subscriber::registry::LookupSpan<'lookup>,
{
    fn enabled(
        &self,
        metadata: &tracing::Metadata<'_>,
        _: tracing_subscriber::layer::Context<'_, S>,
    ) -> bool {
        matches!(
            metadata.target(),
            "wide::diagnostics" | "wide::diagnostics::storage"
        )
    }

    fn on_new_span(
        &self,
        attributes: &tracing::span::Attributes<'_>,
        id: &tracing::Id,
        context: tracing_subscriber::layer::Context<'_, S>,
    ) {
        if let Some(span) = context.span(id) {
            let mut visitor = MetadataVisitor::default();
            attributes.record(&mut visitor);
            span.extensions_mut().insert(visitor.fields);
        }
    }

    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        context: tracing_subscriber::layer::Context<'_, S>,
    ) {
        if !matches!(
            event.metadata().target(),
            "wide::diagnostics" | "wide::diagnostics::storage"
        ) {
            return;
        }
        let mut visitor = MetadataVisitor::default();
        event.record(&mut visitor);
        if let Some(scope) = context.event_scope(event) {
            for span in scope.from_root() {
                if let Some(fields) = span
                    .extensions()
                    .get::<serde_json::Map<String, serde_json::Value>>()
                    && let Some(id) = fields.get("correlation_id")
                {
                    visitor.fields.insert("correlation_id".into(), id.clone());
                }
            }
        }
        self.shared.emit(serde_json::Value::Object(visitor.fields));
    }
}

fn private_file(path: &Path, create_new: bool) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).read(true).append(true);
    if create_new {
        options.create_new(true);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

impl SessionLog {
    pub(super) fn open(config: LogConfig) -> io::Result<Self> {
        fs::create_dir_all(&config.directory)?;
        let canonical = config.directory.canonicalize()?;
        if canonical.ancestors().any(|directory| {
            directory.join("project.toml").is_file() && directory.join("story.db").is_file()
        }) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "diagnostic logs must remain outside project directories",
            ));
        }
        // Retention must not mistake a newly-created, not-yet-locked marker
        // for an abandoned session.
        let startup_lock = retention_lock(&config.directory)?;
        startup_lock.lock_exclusive()?;
        let session = format!(
            "debug-{}-{}",
            super::diagnostics::timestamp(),
            uuid::Uuid::new_v4()
        );
        let path = config.directory.join(format!("{session}.0000.jsonl"));
        let marker = config.directory.join(format!("{session}.active"));
        let lock = private_file(&marker, true)?;
        lock.try_lock_exclusive()?;
        let file = private_file(&path, true)?;
        let emergency = private_file(
            &config.directory.join(format!("{session}.emergency.jsonl")),
            true,
        )?;
        drop(startup_lock);
        let (sender, receiver) = mpsc::sync_channel::<Message>(256);
        let sender = Arc::new(sender);
        let shared = Arc::new(Shared {
            sequence: AtomicU64::new(0),
            dropped: AtomicUsize::new(0),
            started: Instant::now(),
            session: session.clone(),
            emergency: Mutex::new(emergency),
            emission: Mutex::new(()),
            sender: Arc::downgrade(&sender),
            sidebar: Mutex::new(VecDeque::new()),
            abnormal: AtomicBool::new(true),
        });
        let dispatch = tracing::Dispatch::new(tracing_subscriber::registry().with(EventLayer {
            shared: Arc::clone(&shared),
        }));
        let (status_sender, status) = mpsc::sync_channel(32);
        let shared_worker = Arc::clone(&shared);
        let shared_worker_directory = config.directory.clone();
        let worker = std::thread::Builder::new()
            .name("wide-diagnostic-writer".into())
            .spawn(move || {
                let files = SessionFiles { file, lock };
                let result = write_session(
                    config,
                    session,
                    files,
                    receiver,
                    &status_sender,
                    &shared_worker,
                );
                if let Err(error) = result {
                    let marker = shared_worker.session.clone();
                    let abnormal = shared_worker_directory.join(format!("{marker}.abnormal"));
                    if !abnormal.exists()
                        && let Err(marker_error) =
                            private_file(&abnormal, true).and_then(|file| file.sync_all())
                    {
                        eprintln!("Diagnostic abnormal marker failed: {marker_error}");
                    }
                    shared_worker.emergency(shared_worker.envelope(serde_json::json!({
                        "event": "logger_failed", "reason": format!("{:?}", error.kind()),
                    })));
                    let _ =
                        status_sender.try_send(Err(format!("Diagnostic writer failed: {error}")));
                }
            })?;
        Ok(Self {
            sender: Some(sender),
            status,
            worker: Some(worker),
            shared,
            path,
            dispatch,
            previous_hook: None,
        })
    }

    pub(super) fn record(&mut self, value: serde_json::Value) -> serde_json::Value {
        self.shared.emit(value)
    }

    pub(super) fn fatal(&self) {
        self.shared.abnormal.store(true, Ordering::Relaxed);
        let event = self.shared.envelope(serde_json::json!({
            "event": "fatal_error", "reason": "application failed; payload withheld for privacy",
        }));
        self.shared.sidebar_event(event.clone());
        self.shared.emergency(event);
    }
    pub(super) fn recent_events(&self) -> Vec<serde_json::Value> {
        self.shared
            .sidebar
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .drain(..)
            .collect()
    }

    pub(super) fn dropped(&self) -> usize {
        self.shared.dropped.load(Ordering::Relaxed)
    }

    pub(super) fn poll(&mut self) -> Option<String> {
        let mut error = None;
        while let Ok(status) = self.status.try_recv() {
            match status {
                Ok(path) => self.path = path,
                Err(message) => error = Some(message),
            }
        }
        error
    }

    pub(super) fn install_panic_hook(&mut self) {
        let previous: Arc<PanicCallback> = Arc::from(std::panic::take_hook());
        self.previous_hook = Some(Arc::clone(&previous));
        let shared = Arc::clone(&self.shared);
        let sender = self.sender.as_ref().map(Arc::downgrade);
        std::panic::set_hook(Box::new(move |info| {
            shared.abnormal.store(true, Ordering::Relaxed);
            let value = shared.envelope(serde_json::json!({
                "event": "panic",
                "location": info.location().map(|location| format!("{}:{}", location.file(), location.line())),
                "reason": "panic payload withheld for privacy",
                "backtrace": std::backtrace::Backtrace::force_capture().to_string().chars().take(65536).collect::<String>(),
            }));
            shared.sidebar_event(value.clone());
            shared.emergency(value);
            if std::thread::current().name() != Some("wide-diagnostic-writer")
                && let Some(sender) = sender.as_ref().and_then(|sender| sender.upgrade())
            {
                let (ack, response) = mpsc::sync_channel(1);
                if sender.try_send(Message::Flush(ack)).is_ok() {
                    let _ = response.recv_timeout(Duration::from_millis(500));
                }
            }
            previous(info);
        }));
    }
}

impl Drop for SessionLog {
    fn drop(&mut self) {
        if !std::thread::panicking()
            && let Some(previous) = self.previous_hook.take()
        {
            std::panic::set_hook(Box::new(move |info| previous(info)));
        }
        self.shared.publish(serde_json::json!({
            "event": "session_summary", "dropped_events_total": self.shared.dropped.load(Ordering::Relaxed),
            "result": if self.shared.abnormal.load(Ordering::Relaxed) { "abnormal" } else { "ok" },
        }), true);
        self.sender.take();
        if let Some(worker) = self.worker.take()
            && worker.join().is_err()
        {
            eprintln!("Diagnostic writer thread panicked");
        }
        if let Some(error) = self.poll() {
            eprintln!("{error}");
        }
    }
}

fn write_line(writer: &mut BufWriter<fs::File>, value: &serde_json::Value) -> io::Result<u64> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    writer.write_all(&bytes)?;
    Ok(bytes.len() as u64)
}

struct SessionFiles {
    file: fs::File,
    lock: fs::File,
}

fn write_session(
    config: LogConfig,
    session: String,
    files: SessionFiles,
    receiver: Receiver<Message>,
    status: &SyncSender<Result<PathBuf, String>>,
    shared: &Shared,
) -> io::Result<()> {
    let SessionFiles { file, lock } = files;
    let mut budget_pressure = false;
    retention_status(&config, status, shared, &mut budget_pressure);
    let mut writer = BufWriter::new(file);
    let mut bytes = 0;
    let mut segment = 0;
    let mut last_flush = Instant::now();
    let mut clean_shutdown = false;
    loop {
        match receiver.recv_timeout(config.flush_interval) {
            Ok(Message::Event(value)) => {
                clean_shutdown |= value["event"] == "shutdown" && value["result"] == "ok";
                if value["event"] == "session_summary" {
                    clean_shutdown &= value["result"] == "ok";
                }
                bytes += write_line(&mut writer, &value)?;
                if bytes >= config.segment_bytes {
                    writer.flush()?;
                    writer.get_ref().sync_data()?;
                    segment += 1;
                    let path = config
                        .directory
                        .join(format!("{session}.{segment:04}.jsonl"));
                    writer = BufWriter::new(private_file(&path, true)?);
                    bytes = 0;
                    let _ = status.try_send(Ok(path.clone()));
                    retention_status(&config, status, shared, &mut budget_pressure);
                }
            }
            Ok(Message::Flush(ack)) => {
                writer.flush()?;
                writer.get_ref().sync_data()?;
                let _ = ack.try_send(());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if last_flush.elapsed() >= config.flush_interval {
            writer.flush()?;
            writer.get_ref().sync_data()?;
            last_flush = Instant::now();
        }
    }
    writer.flush()?;
    writer.get_ref().sync_data()?;
    drop(writer);
    let outcome = if clean_shutdown {
        "complete"
    } else {
        "abnormal"
    };
    let mut completion =
        private_file(&config.directory.join(format!("{session}.{outcome}")), true)?;
    completion.write_all(b"closed\n")?;
    completion.sync_all()?;
    // The marker lock remains held until all segments have been compressed.
    compress_session(&config.directory, &session)?;
    fs::remove_file(config.directory.join(format!("{session}.active")))?;
    drop(lock);
    maintain_logs(&config).map(|_| ())
}

fn retention_status(
    config: &LogConfig,
    status: &SyncSender<Result<PathBuf, String>>,
    shared: &Shared,
    pressure: &mut bool,
) {
    match maintain_logs(config) {
        Ok(overage) => {
            if (overage > 0) != *pressure {
                shared.emit(serde_json::json!({
                    "event": "log_budget_pressure", "active_session_overage_bytes": overage,
                    "reason": "active sessions are protected from deletion",
                }));
            }
            *pressure = overage > 0;
        }
        Err(error) => {
            let _ = status.try_send(Err(format!("Diagnostic retention failed: {error}")));
        }
    }
}

fn session_name(name: &str) -> Option<&str> {
    let stem = name.split('.').next()?;
    let suffix = stem.strip_prefix("debug-")?;
    let (stamp, id) = suffix.split_once('-')?;
    stamp.parse::<u128>().ok()?;
    uuid::Uuid::parse_str(id).ok()?;
    Some(stem)
}

fn log_suffix(suffix: &str) -> bool {
    let Some(segment) = suffix.strip_prefix('.').and_then(|suffix| {
        suffix
            .strip_suffix(".jsonl.gz")
            .or_else(|| suffix.strip_suffix(".jsonl"))
    }) else {
        return false;
    };
    segment == "emergency"
        || (segment.len() >= 4 && segment.bytes().all(|byte| byte.is_ascii_digit()))
}

fn compress_session(directory: &Path, session: &str) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if session_name(&name) != Some(session)
            || !name.ends_with(".jsonl")
            || !log_suffix(&name[session.len()..])
        {
            continue;
        }
        let path = entry.path();
        if entry.metadata()?.len() == 0 {
            fs::remove_file(path)?;
            continue;
        }
        let compressed = directory.join(format!("{name}.gz"));
        if compressed.exists() {
            continue;
        }
        let temporary = directory.join(format!("{name}.compressing"));
        if temporary.exists() {
            // A prior interrupted compression is retried while this session is locked.
            fs::remove_file(&temporary)?;
        }
        let output = private_file(&temporary, true)?;
        let mut encoder = flate2::write::GzEncoder::new(output, flate2::Compression::fast());
        io::copy(&mut fs::File::open(&path)?, &mut encoder)?;
        encoder.finish()?.sync_all()?;
        fs::rename(&temporary, &compressed)?;
        fs::remove_file(path)?;
    }
    Ok(())
}

fn retention_lock(directory: &Path) -> io::Result<fs::File> {
    let retention_lock_path = directory.join(".retention.lock");
    let mut options = fs::OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(retention_lock_path)
}

fn maintain_logs(config: &LogConfig) -> io::Result<u64> {
    let retention_lock = retention_lock(&config.directory)?;
    if let Err(error) = retention_lock.try_lock_exclusive() {
        if error.kind() == io::ErrorKind::WouldBlock {
            return Ok(0);
        }
        return Err(error);
    }
    let mut sessions: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for entry in fs::read_dir(&config.directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some(session) = session_name(&name) {
            let suffix = &name[session.len()..];
            if suffix == ".active"
                || suffix == ".complete"
                || suffix == ".abnormal"
                || log_suffix(suffix)
            {
                sessions
                    .entry(session.into())
                    .or_default()
                    .push(entry.path());
            }
        }
    }
    let mut candidates = Vec::new();
    let mut total = 0u64;
    for (session, paths) in sessions {
        let marker = config.directory.join(format!("{session}.active"));
        let held_lock = if marker.exists() {
            let file = private_file(&marker, false)?;
            match file.try_lock_exclusive() {
                Ok(()) => Some(file),
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    total += paths
                        .iter()
                        .map(|path| fs::metadata(path).map(|m| m.len()))
                        .collect::<io::Result<Vec<_>>>()?
                        .into_iter()
                        .sum::<u64>();
                    continue;
                }
                Err(error) => return Err(error),
            }
        } else {
            None
        };
        let abnormal = config
            .directory
            .join(format!("{session}.abnormal"))
            .exists()
            || !config
                .directory
                .join(format!("{session}.complete"))
                .exists();
        let stamp = session
            .strip_prefix("debug-")
            .and_then(|rest| rest.split('-').next())
            .and_then(|value| value.parse::<u128>().ok())
            .unwrap_or(0);
        let age_ns = super::diagnostics::timestamp().saturating_sub(stamp);
        let expired = age_ns > config.retention.as_nanos();
        let bytes = paths
            .iter()
            .map(|path| fs::metadata(path).map(|m| m.len()))
            .collect::<io::Result<Vec<_>>>()?
            .into_iter()
            .sum::<u64>();
        total += bytes;
        candidates.push((abnormal, stamp, expired, bytes, paths, held_lock, session));
    }
    // Expired sessions first; within the storage budget evict normal sessions
    // before abnormal sessions, oldest first. Active locks are never candidates.
    candidates.sort_by_key(|(abnormal, stamp, expired, ..)| (!*expired, *abnormal, *stamp));
    for (_, _, expired, bytes, paths, _lock, session) in candidates {
        if expired || total > config.budget_bytes {
            for path in paths {
                fs::remove_file(path)?;
            }
            total = total.saturating_sub(bytes);
        } else if config.directory.join(format!("{session}.active")).exists() {
            // An unlocked stale marker is a crashed session, not an active one.
            let abnormal = config.directory.join(format!("{session}.abnormal"));
            if !abnormal.exists() {
                let mut marker = private_file(&abnormal, true)?;
                marker.write_all(b"interrupted\n")?;
                marker.sync_all()?;
            }
            compress_session(&config.directory, &session)?;
            fs::remove_file(config.directory.join(format!("{session}.active")))?;
        }
    }
    Ok(total.saturating_sub(config.budget_bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(directory: &Path) -> LogConfig {
        LogConfig {
            directory: directory.to_owned(),
            segment_bytes: 600,
            budget_bytes: 1024 * 1024,
            retention: Duration::from_secs(30 * 86400),
            flush_interval: Duration::from_millis(10),
        }
    }

    fn events(directory: &Path) -> Vec<serde_json::Value> {
        use std::io::Read;
        let mut result = Vec::new();
        let mut paths = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.to_string_lossy().ends_with(".jsonl.gz"))
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            let mut text = String::new();
            flate2::read::GzDecoder::new(fs::File::open(path).unwrap())
                .read_to_string(&mut text)
                .unwrap();
            result.extend(
                text.lines()
                    .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap()),
            );
        }
        result
    }

    #[test]
    fn session_stream_is_unique_ordered_rotated_and_private() {
        let directory = tempfile::tempdir().unwrap();
        let mut log = SessionLog::open(config(directory.path())).unwrap();
        let first = log.path.clone();
        let mut other = SessionLog::open(config(directory.path())).unwrap();
        assert_ne!(first, other.path);
        other.record(serde_json::json!({"event": "shutdown", "result": "ok"}));
        drop(other);
        let session = log.shared.session.clone();
        let dispatch = log.dispatch.clone();
        std::thread::scope(|scope| {
            for _ in 0..3 {
                let dispatch = dispatch.clone();
                scope.spawn(move || {
                    tracing::dispatcher::with_default(&dispatch, || {
                        for _ in 0..10 {
                            tracing::info!(target: "wide::diagnostics::storage",
                            event = "database_commit_completed", outcome = "ok",
                            sql = "PRIVATE-SQL-TEXT", message = "PRIVATE-MESSAGE");
                        }
                        tracing::info!(target: "other-library", message = "PRIVATE-LIBRARY");
                    })
                });
            }
        });
        log.record(serde_json::json!({"event": "shutdown", "result": "ok"}));
        let sidebar = log.recent_events();
        drop(log);
        let records = events(directory.path())
            .into_iter()
            .filter(|event| event["session_id"] == session)
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 32);
        assert!(
            records
                .windows(2)
                .all(|pair| pair[0]["sequence"].as_u64() < pair[1]["sequence"].as_u64())
        );
        assert_eq!(sidebar, records[..31]);
        assert!(!serde_json::to_string(&records).unwrap().contains("PRIVATE"));
        assert!(
            directory
                .path()
                .join(format!("{session}.complete"))
                .exists()
        );
        assert!(!directory.path().join(format!("{session}.active")).exists());
        assert!(
            directory
                .path()
                .join(format!("{session}.0001.jsonl.gz"))
                .exists()
        );
    }

    fn fixture(directory: &Path, age_seconds: u128, outcome: &str) -> PathBuf {
        let session = format!(
            "debug-{}-{}",
            super::super::diagnostics::timestamp() - age_seconds * 1_000_000_000,
            uuid::Uuid::new_v4()
        );
        let path = directory.join(format!("{session}.0000.jsonl"));
        fs::write(&path, [b' '; 100]).unwrap();
        fs::write(directory.join(format!("{session}.{outcome}")), b"closed").unwrap();
        path
    }

    #[test]
    fn retention_expires_old_logs_prefers_abnormal_and_never_deletes_active_or_unknown_files() {
        let directory = tempfile::tempdir().unwrap();
        let mut settings = config(directory.path());
        let active = SessionLog::open(settings.clone()).unwrap();
        let (ack, response) = mpsc::sync_channel(1);
        active
            .sender
            .as_ref()
            .unwrap()
            .send(Message::Flush(ack))
            .unwrap();
        response.recv_timeout(Duration::from_secs(2)).unwrap();
        let expired = fixture(directory.path(), 31 * 86400, "complete");
        let normal = fixture(directory.path(), 60, "complete");
        let abnormal = fixture(directory.path(), 120, "abnormal");
        let unrelated = directory.path().join("private-unrelated.jsonl");
        fs::write(&unrelated, b"untouched").unwrap();
        settings.budget_bytes = 110;
        maintain_logs(&settings).unwrap();
        assert!(!expired.exists());
        assert!(!normal.exists());
        assert!(abnormal.exists());
        assert!(active.path.exists());
        assert!(unrelated.exists());
        drop(active);
    }

    #[test]
    fn stale_crashed_session_is_compressed_without_deleting_an_active_session() {
        let directory = tempfile::tempdir().unwrap();
        let path = fixture(directory.path(), 10, "active");
        maintain_logs(&config(directory.path())).unwrap();
        assert!(!path.exists());
        assert!(PathBuf::from(format!("{}.gz", path.display())).exists());
    }

    #[test]
    fn project_log_directories_are_rejected() {
        let project = tempfile::tempdir().unwrap();
        fs::write(project.path().join("project.toml"), b"").unwrap();
        fs::write(project.path().join("story.db"), b"").unwrap();
        assert!(SessionLog::open(config(&project.path().join("diagnostics"))).is_err());
    }

    #[test]
    fn bounded_queue_counts_losses_without_losing_recent_sidebar_state() {
        let directory = tempfile::tempdir().unwrap();
        let (sender, _receiver) = mpsc::sync_channel(1);
        let sender = Arc::new(sender);
        let shared = Shared {
            sequence: AtomicU64::new(0),
            dropped: AtomicUsize::new(0),
            started: Instant::now(),
            session: "queue-test".into(),
            emergency: Mutex::new(private_file(&directory.path().join("emergency"), true).unwrap()),
            emission: Mutex::new(()),
            sender: Arc::downgrade(&sender),
            sidebar: Mutex::new(VecDeque::new()),
            abnormal: AtomicBool::new(true),
        };
        for _ in 0..512 {
            shared.emit(serde_json::json!({"event": "state_transition"}));
        }
        assert_eq!(shared.dropped.load(Ordering::Relaxed), 511);
        let sidebar = shared.sidebar.lock().unwrap();
        assert_eq!(sidebar.len(), 128);
        assert_eq!(sidebar.back().unwrap()["sequence"], 512);
        assert_eq!(sidebar.back().unwrap()["dropped_events_total"], 510);
    }

    #[test]
    fn panic_child() {
        let Some(directory) = env::var_os("WIDE_TEST_PANIC_LOG_DIR") else {
            return;
        };
        let mut log = SessionLog::open(config(Path::new(&directory))).unwrap();
        log.install_panic_hook();
        log.record(serde_json::json!({"event": "operation_entry", "operation": "panic-test"}));
        panic!("PRIVATE-PANIC-PAYLOAD");
    }

    #[test]
    fn panic_flushes_entry_and_private_emergency_metadata() {
        let directory = tempfile::tempdir().unwrap();
        let result = std::process::Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "diagnostic_log::tests::panic_child",
                "--nocapture",
            ])
            .env("WIDE_TEST_PANIC_LOG_DIR", directory.path())
            .output()
            .unwrap();
        assert!(!result.status.success());
        let records = events(directory.path());
        assert!(
            records
                .iter()
                .any(|event| event["event"] == "operation_entry")
        );
        let panic = records
            .iter()
            .find(|event| event["event"] == "panic")
            .unwrap();
        assert!(
            panic["backtrace"]
                .as_str()
                .is_some_and(|value| !value.is_empty())
        );
        assert!(
            !serde_json::to_string(&records)
                .unwrap()
                .contains("PRIVATE-PANIC-PAYLOAD")
        );
        assert!(fs::read_dir(directory.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .path()
                .extension()
                .is_some_and(|suffix| suffix == "abnormal")
        }));
    }
}
