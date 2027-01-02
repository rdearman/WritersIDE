//! Shell-owned diagnostics: bounded metadata only, with off-thread JSONL I/O.
use super::*;
use std::cell::RefCell;
use std::hash::{Hash, Hasher};
const HISTORY_LIMIT: usize = 3;

thread_local! {
    static DEBUG: RefCell<Option<Diagnostics>> = const { RefCell::new(None) };
}

pub(super) fn timestamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos())
}

struct Diagnostics {
    log: diagnostic_log::SessionLog,
    keys: VecDeque<String>,
    command: Option<String>,
    route: &'static str,
    handler: &'static str,
    result: &'static str,
    command_correlation: Option<u64>,
    error: Option<String>,
    previous_pane: Option<u64>,
    focused_pane: Option<u64>,
    explicit_save: Option<u128>,
    autosave: Option<u128>,
    save_result: &'static str,
    autosave_result: &'static str,
    dispatch_us: u128,
    render_us: u128,
    persistence_us: u128,
    log_event: bool,
    last_render_log: Instant,
    #[cfg(unix)]
    raw_input: Option<std::os::unix::net::UnixDatagram>,
    raw_bytes: VecDeque<String>,
    recent_events: VecDeque<serde_json::Value>,
    snapshot: serde_json::Value,
    sidebar_snapshot: serde_json::Value,
    sidebar_dispatch: serde_json::Value,
    resources: serde_json::Value,
    last_resource_sample: Instant,
    coalesced_events: usize,
    queue_ready: bool,
    project_instance: Option<uuid::Uuid>,
}

pub(super) fn enable() -> io::Result<PathBuf> {
    let mut log = diagnostic_log::SessionLog::open(diagnostic_log::LogConfig::from_environment()?)?;
    log.install_panic_hook();
    let path = log.path.clone();
    #[cfg(unix)]
    let raw_input = env::var("WIDE_DEBUG_RAW_FD")
        .ok()
        .map(|value| -> io::Result<std::os::unix::net::UnixDatagram> {
            use std::os::fd::FromRawFd;
            let fd = value
                .parse::<i32>()
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
            if fd < 3 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid raw diagnostic descriptor",
                ));
            }
            // The launcher transfers ownership of this dedicated inherited socket.
            let socket = unsafe { std::os::unix::net::UnixDatagram::from_raw_fd(fd) };
            socket.set_nonblocking(true)?;
            Ok(socket)
        })
        .transpose()?;
    log.record(serde_json::json!({
        "event": "debug_started",
        "scope": "metadata-only; printable text and document content excluded",
        "build": {
            "commit": env!("WIDE_BUILD_COMMIT"),
            "version": env!("CARGO_PKG_VERSION"),
            "os": env::consts::OS, "arch": env::consts::ARCH,
        },
        "terminal": {
            "term": env::var("TERM").ok(),
            "colorterm": env::var("COLORTERM").ok(),
            "ssh": env::var_os("SSH_CONNECTION").is_some(),
            "tmux": env::var_os("TMUX").is_some(),
        },
        "keyboard_protocol": "DISAMBIGUATE_ESCAPE_CODES requested; wire encoding determined per event",
    }));
    DEBUG.with_borrow_mut(|debug| {
        *debug = Some(Diagnostics {
            log,
            keys: VecDeque::new(),
            command: None,
            route: "idle",
            handler: "idle",
            result: "idle",
            command_correlation: None,
            error: None,
            previous_pane: None,
            focused_pane: None,
            explicit_save: None,
            autosave: None,
            save_result: "not observed",
            autosave_result: "not observed",
            dispatch_us: 0,
            render_us: 0,
            persistence_us: 0,
            log_event: false,
            last_render_log: Instant::now(),
            #[cfg(unix)]
            raw_input,
            raw_bytes: VecDeque::new(),
            recent_events: VecDeque::new(),
            snapshot: serde_json::Value::Null,
            sidebar_snapshot: serde_json::Value::Null,
            sidebar_dispatch: serde_json::Value::Null,
            resources: serde_json::Value::Null,
            last_resource_sample: Instant::now() - Duration::from_secs(2),
            coalesced_events: 0,
            queue_ready: false,
            project_instance: None,
        });
    });
    Ok(path)
}

pub(super) fn enabled() -> bool {
    DEBUG.with_borrow(|debug| debug.is_some())
}

pub(super) fn shutdown() {
    DEBUG.with_borrow_mut(|debug| {
        debug.take();
    });
}

pub(super) fn lifecycle(event: &'static str, result: &'static str) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            if event == "shutdown" && result == "error" {
                debug.log.fatal();
            }
            debug
                .log
                .record(serde_json::json!({ "event": event, "result": result }));
        }
    });
}

pub(super) fn observe<T, E>(
    operation: &'static str,
    action: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    let dispatch = DEBUG.with_borrow_mut(|debug| {
        debug.as_mut().map(|debug| {
            let entry = debug.log.record(serde_json::json!({
                "event": "operation_entry", "operation": operation,
            }));
            (
                debug.log.dispatch.clone(),
                entry["sequence"].as_u64().unwrap_or(0),
            )
        })
    });
    let Some((dispatch, correlation_id)) = dispatch else {
        return action();
    };
    let started = Instant::now();
    let result = tracing::dispatcher::with_default(&dispatch, || {
        let span = tracing::info_span!(target: "wide::diagnostics", "operation", operation, correlation_id);
        let _entered = span.enter();
        action()
    });
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.log.record(serde_json::json!({
                "event": "operation_completed", "operation": operation,
                "correlation_id": correlation_id,
                "result": if result.is_ok() { "ok" } else { "error" },
                "duration_us": started.elapsed().as_micros(),
            }));
        }
    });
    result
}

pub(super) fn areas(area: Rect) -> (Rect, Rect) {
    if !enabled() {
        return (area, Rect::default());
    }
    let width = (area.width / 3).clamp(1, 52);
    (
        Rect::new(
            area.x,
            area.y,
            area.width.saturating_sub(width),
            area.height,
        ),
        Rect::new(
            area.right().saturating_sub(width),
            area.y,
            width,
            area.height,
        ),
    )
}

pub(super) fn workspace_area(area: Rect) -> Rect {
    areas(area).0
}

// Buffer source keys can include external paths. Never expose these paths or titles.
fn identity(value: &str) -> String {
    if let Some((kind, id)) = value.split_once(':')
        && matches!(
            kind,
            "scene" | "content-unit" | "scratch-buffer" | "assembly-draft"
        )
        && (id
            .chars()
            .all(|character| character.is_ascii_hexdigit() || character == '-')
            || (kind == "scratch-buffer"
                && (id == "singleton"
                    || id.strip_prefix("singleton:").is_some_and(|suffix| {
                        !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
                    }))))
    {
        return value.to_owned();
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hasher);
    format!("opaque:{:016x}", hasher.finish())
}

fn snapshot(state: &AppState) -> serde_json::Value {
    let id = state.focused_registered_buffer_identity();
    let buffer = id.and_then(|id| state.editor.get_buffer(id));
    let panes = state
        .pane_states
        .panes()
        .iter()
        .map(|pane| {
            serde_json::json!({
                "pane_id": pane.id(),
                "number": state.pane_layout.as_ref().and_then(|layout| layout.number(pane.id())),
                "buffer": identity(&pane.source_key),
                "workspace": format!("{:?}", pane.workspace),
                "outline_selection": pane.selected,
                "continuous_edit": pane.continuous_edit.is_some(),
                "proofreading_highlight": pane.proofreading_highlight.map(|highlight| {
                    serde_json::json!({
                        "start_byte": highlight.start_byte,
                        "end_byte": highlight.end_byte,
                        "buffer_revision": highlight.buffer_revision,
                    })
                }),
                "spellcheck_source_pane": pane
                    .spelling
                    .as_ref()
                    .and_then(|review| review.highlighted_pane_id),
            })
        })
        .collect::<Vec<_>>();
    let attached = id
        .map(|id| {
            state
                .pane_states
                .panes()
                .iter()
                .filter(|pane| pane.source_key == id)
                .map(|pane| pane.id())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    serde_json::json!({
        "focus": pane_navigation_focus_identity(state),
        "workspace": format!("{:?}", state.workspace),
        "legacy_outline_selection": state.selected,
        "buffer_id": id.map(identity),
        "document": {
            "scene": state.focused_scene_id().map(|id| id.to_string()),
            "content_unit": state.focused_content_unit_id().map(|id| id.to_string()),
            "assembly": state.focused_assembly_draft_id().map(|id| id.to_string()),
        },
        "revision": buffer.map(|buffer| buffer.revision),
        "dirty": buffer.map(|buffer| buffer.dirty),
        "dirty_buffers": state.editor.dirty_buffer_ids().iter().map(|id| identity(id)).collect::<Vec<_>>(),
        "project_dirty": state.project_has_unsaved_changes(),
        "project_save_failed": state.project_session.persistence_failed(),
        "attached_views": attached,
        "cursor": [state.cursor.0, state.cursor.1],
        "selection": state.editor_selection,
        "scroll": state.scroll,
        "undo": buffer.map(|buffer| buffer.undo_stack.len()),
        "redo": buffer.map(|buffer| buffer.redo_stack.len()),
        "prefix_active": state.pane_navigation.prefix_active(),
        "binding_context": active_keybinding_context(state),
        "modal": pane_navigation_modal_state(state),
        "panes": panes,
    })
}

pub(super) fn refresh(state: &AppState) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            let instance = state.app.cache_revision().0;
            if debug.project_instance != Some(instance) {
                debug.log.record(serde_json::json!({"event": "project_resources_replaced", "previous": debug.project_instance, "current": instance}));
                debug.project_instance = Some(instance);
                debug.error = None;
                debug.explicit_save = None;
                debug.autosave = None;
                debug.save_result = "not observed";
                debug.autosave_result = "not observed";
                debug.dispatch_us = 0;
                debug.persistence_us = 0;
                debug.command = None;
                debug.sidebar_dispatch = serde_json::Value::Null;
            }
            if debug.last_resource_sample.elapsed() >= Duration::from_secs(1) {
                debug.last_resource_sample = Instant::now();
                let (buffers, bytes, cache_bytes) = state.editor.resource_statistics();
                let (cached_buffers, source_hits, source_misses) = state.editor.cache_statistics();
                let (outline_bytes, hits, misses) = outline_cache::statistics();
                let status = fs::read_to_string("/proc/self/status").ok();
                let memory = |key| status.as_deref().and_then(|status| status.lines().find(|line| line.starts_with(key))).and_then(|line| line.split_whitespace().nth(1)).and_then(|value| value.parse::<u64>().ok()).map(|kib| kib * 1024);
                let resources = serde_json::json!({
                    "rss_bytes": memory("VmRSS:"), "peak_rss_bytes": memory("VmHWM:"),
                    "loaded_buffers": buffers, "buffer_bytes": bytes,
                    "cached_source_bytes": cache_bytes, "outline_cache_bytes": outline_bytes,
                    "cached_buffers": cached_buffers, "source_cache_hits": source_hits, "source_cache_misses": source_misses,
                    "outline_cache_hits": hits, "outline_cache_misses": misses,
                    "coalesced_events": debug.coalesced_events, "event_queue_ready": debug.queue_ready,
                });
                debug.log.record(serde_json::json!({"event": "resources", "sample": resources}));
                debug.resources = resources;
            }
            #[cfg(unix)]
            if let Some(socket) = debug.raw_input.as_mut() {
                let mut data = [0u8; 256];
                for _ in 0..8 {
                    match socket.recv(&mut data) {
                        Ok(count) if count >= 9 && data[0] == b'K' => {
                            let captured =
                                u64::from_be_bytes(data[1..9].try_into().expect("checked length"));
                            let bytes = &data[9..count];
                            if !allowed_raw_navigation(bytes) {
                                debug.error =
                                    Some("Rejected non-navigation diagnostic raw input".into());
                                continue;
                            }
                            let hex = bytes
                                .iter()
                                .map(|byte| format!("{byte:02x}"))
                                .collect::<String>();
                            debug.log.record(serde_json::json!({
                                "event": "raw_input_bytes", "source": "terminal",
                                "bytes_hex": hex, "captured_unix_ns": captured,
                            }));
                        }
                        Ok(9) if data[0] == b'D' => {
                            let count =
                                u64::from_be_bytes(data[1..9].try_into().expect("checked length"));
                            debug.log.record(serde_json::json!({
                                "event": "raw_input_dropped", "source": "terminal", "total": count,
                            }));
                            debug.error =
                                Some(format!("Raw input diagnostic packets dropped: {count}"));
                        }
                        Ok(_) => debug.error = Some("Invalid diagnostic raw packet".into()),
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                        Err(error) => {
                            debug.error = Some(format!("Raw diagnostic transport failed: {error}"));
                            break;
                        }
                    }
                }
            }
            let next = snapshot(state);
            let focused = state.pane_states.focused_id();
            if next != debug.snapshot {
                let reason = if state.pane_states.panes().len() > 4 {
                    Some("workspace-pane-limit-exceeded")
                } else if !state
                    .pane_states
                    .panes()
                    .iter()
                    .any(|pane| pane.id() == focused)
                {
                    Some("focused-pane-not-registered")
                } else if next["buffer_id"].is_string() && next["revision"].is_null() {
                    Some("focused-buffer-not-registered")
                } else {
                    None
                };
                if let Some(reason) = reason {
                    debug.error = Some(reason.into());
                    debug.log.record(
                        serde_json::json!({"event": "invariant_violation", "reason": reason}),
                    );
                }
                debug.log.record(serde_json::json!({
                    "event": "state_transition", "before": debug.snapshot, "after": next,
                }));
                debug.snapshot = next;
            }
            for event in debug.log.recent_events() {
                match event["event"].as_str() {
                    Some("state_transition") => {
                        debug.sidebar_snapshot = event["after"].clone();
                        let focused = event["after"]["focus"]["pane_id"].as_u64();
                        if debug.focused_pane != focused {
                            debug.previous_pane = debug.focused_pane;
                            debug.focused_pane = focused;
                        }
                    }
                    Some("key_received") => {
                        if let Some(label) = event["display"].as_str() {
                            if debug.keys.len() == HISTORY_LIMIT {
                                debug.keys.pop_front();
                            }
                            debug.keys.push_back(label.into());
                        }
                    }
                    Some("raw_input_bytes") => {
                        if let Some(hex) = event["bytes_hex"].as_str() {
                            if debug.raw_bytes.len() == HISTORY_LIMIT {
                                debug.raw_bytes.pop_front();
                            }
                            debug.raw_bytes.push_back(hex.into());
                        }
                    }
                    Some("command_dispatched" | "handler_entry" | "dispatch_completed") => {
                        for field in ["command", "route", "handler", "result"] {
                            if !event[field].is_null() {
                                debug.sidebar_dispatch[field] = event[field].clone();
                            }
                        }
                    }
                    _ => {}
                }
                if !matches!(event["event"].as_str(), Some("resources" | "render_sample")) {
                    if debug.recent_events.len() == 8 {
                        debug.recent_events.pop_front();
                    }
                    debug.recent_events.push_back(event);
                }
            }
            if let Some(error) = debug.log.poll() {
                debug.error = Some(error);
            }
        }
    });
}

fn allowed_raw_navigation(bytes: &[u8]) -> bool {
    matches!(
        bytes,
        b"\x1c"
            | b"\t"
            | b"\x1b"
            | b"\x1b[Z"
            | b"\x1b[92;5u"
            | b"\x1b[92;5:1u"
            | b"\x1b[9u"
            | b"\x1b[9;1u"
            | b"\x1b[9;2u"
    )
}

pub(super) fn key(state: &AppState, key: KeyEvent) {
    refresh(state);
    DEBUG.with_borrow_mut(|debug| {
        let Some(debug) = debug else { return };
        debug.route = "workspace";
        debug.handler = "handle";
        debug.result = "pending";
        debug.error = None;
        debug.command_correlation = None;
        debug.log_event = false;
        // Text, including modal text and Alt/AltGr composition, is never logged.
        if matches!(key.code, KeyCode::Char(_)) && !is_window_prefix_key(key)
            && !(state.pane_navigation.prefix_active() && is_window_prefix_followup(key))
            && !(key.modifiers == KeyModifiers::CONTROL && matches!(key.code, KeyCode::Char(character) if character.is_ascii()))
        {
            return;
        }
        let normalized = normalize_standard_terminal_key(state, key);
        debug.log_event = true;
        let probe = pane_navigation_dispatch_probe(state, normalized);
        debug.route = match probe["route"].as_str() {
            Some("global-window-prefix-handler") => "global-window-prefix-handler",
            Some("global-command-binding") => "global-command-binding",
            Some("contextual-command-binding") => "contextual-command-binding",
            Some("contextual-sequence-prefix") => "contextual-sequence-prefix",
            Some("registered-global-command") => "registered-global-command",
            _ => "modal-or-workspace-handler",
        };
        let label = format!(
            "{} [{}] -> {}",
            pane_navigation_debug_key_label(key),
            format!("{:?}", key.modifiers).trim_start_matches("KeyModifiers"),
            pane_navigation_debug_key_label(normalized),
        );
        debug.log.record(serde_json::json!({
            "event": "key_received",
            "display": label,
            "decoded": pane_navigation_key_event(key),
            "normalized": pane_navigation_key_event(normalized),
            "dispatch_probe": probe,
            "raw_bytes": null,
            "raw_note": "See terminal relay records when available; Crossterm does not expose wire bytes",
            "prefix_before": state.pane_navigation.prefix_active(),
        }));
    });
}

pub(super) fn handler(route: &'static str, handler: &'static str) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.route = route;
            debug.handler = handler;
            if debug.log_event {
                debug.log.record(serde_json::json!({
                    "event": "handler_entry", "route": route, "handler": handler,
                    "correlation_id": debug.command_correlation,
                }));
            }
        }
    });
}

pub(super) fn command(id: &str, route: &'static str, handler: &'static str) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.command = Some(id.to_owned());
            debug.log_event = true;
            if route != "registered-key-command" {
                debug.route = route;
            }
            debug.handler = handler;
            debug.result = "pending";
            let event = debug.log.record(serde_json::json!({
                "event": "command_dispatched", "command": id, "route": debug.route, "handler": handler,
            }));
            debug.command_correlation = event["sequence"].as_u64();
        }
    });
}

pub(super) fn rejected(reason: &'static str) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.result = "rejected";
            // Only repository-provided command availability reasons are passed here.
            debug.error = Some(reason.chars().take(160).collect());
        }
    });
}

pub(super) fn completed(failed: bool, duration: Duration) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.dispatch_us = duration.as_micros();
            if failed {
                debug.result = "error";
                debug.error = Some(format!(
                    "{} failed (details withheld for privacy)",
                    debug.handler
                ));
            } else if debug.result == "pending" {
                debug.result = "ok";
            }
            if debug.log_event || failed {
                debug.log.record(serde_json::json!({
                    "event": "dispatch_completed", "command": debug.command_correlation.and(debug.command.as_deref()),
                    "route": debug.route, "handler": debug.handler, "result": debug.result,
                    "duration_us": debug.dispatch_us, "error": debug.error,
                    "correlation_id": debug.command_correlation,
                }));
            }
        }
    });
}

pub(super) fn persistence(
    operation: &'static str,
    started: Instant,
    result: &Result<(), Box<dyn std::error::Error>>,
    remaining_dirty: bool,
) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            let failure = result
                .as_ref()
                .err()
                .map(|error| persistence_failure(error.as_ref()));
            debug.persistence_us = started.elapsed().as_micros();
            let status = if result.is_err() {
                "error"
            } else if remaining_dirty {
                "incomplete"
            } else {
                "ok"
            };
            if operation == "explicit-save" {
                debug.save_result = status;
                if status == "ok" {
                    debug.explicit_save = Some(timestamp());
                }
            } else if operation == "autosave" {
                debug.autosave_result = status;
                if status == "ok" {
                    debug.autosave = Some(timestamp());
                }
            }
            if result.is_err() {
                debug.error = Some(format!(
                    "{operation}: {}",
                    failure
                        .as_ref()
                        .map_or("incomplete", |failure| failure.category)
                ));
            } else if status == "ok" {
                debug.error = None;
            }
            debug.log.record(serde_json::json!({
                "event": "persistence", "operation": operation,
                "result": status, "duration_us": debug.persistence_us,
                "remaining_dirty_buffers": remaining_dirty,
                "failure": failure,
            }));
        }
    });
}

pub(super) fn rendered(duration: Duration) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.render_us = duration.as_micros();
            if debug.last_render_log.elapsed() >= Duration::from_secs(1) {
                debug.last_render_log = Instant::now();
                debug.log.record(serde_json::json!({
                    "event": "render_sample", "duration_us": debug.render_us,
                }));
            }
        }
    });
}

pub(super) fn queue_pressure(coalesced: usize, ready: bool) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.coalesced_events = debug.coalesced_events.saturating_add(coalesced);
            debug.queue_ready = ready;
        }
    });
}

#[derive(Serialize)]
struct PersistenceFailure {
    category: &'static str,
    io_kind: Option<String>,
    os_error_code: Option<i32>,
    sqlite_extended_code: Option<i32>,
}

fn persistence_failure(error: &(dyn std::error::Error + 'static)) -> PersistenceFailure {
    let app = error.downcast_ref::<story_app::AppError>();
    let storage = match app {
        Some(story_app::AppError::Storage(error)) => Some(error),
        _ => error.downcast_ref::<story_storage::StorageError>(),
    };
    let io = match (app, storage) {
        (Some(story_app::AppError::Io(error)), _)
        | (_, Some(story_storage::StorageError::Io(error))) => Some(error),
        _ => error.downcast_ref::<io::Error>(),
    };
    let category = match storage {
        Some(story_storage::StorageError::Conflict(_)) => "external-version-conflict",
        Some(story_storage::StorageError::RecoveryConflict(_)) => "recovery-conflict",
        Some(story_storage::StorageError::Sql(_)) => "database",
        Some(story_storage::StorageError::NotFound(_)) => "document-not-found",
        _ if io.is_some() => "filesystem",
        _ => "invalid-buffer-or-operation",
    };
    PersistenceFailure {
        category,
        io_kind: io.map(|error| format!("{:?}", error.kind())),
        os_error_code: io.and_then(io::Error::raw_os_error),
        sqlite_extended_code: match storage {
            Some(story_storage::StorageError::Sql(error)) => {
                error.sqlite_error().map(|error| error.extended_code)
            }
            _ => None,
        },
    }
}

pub(super) fn buffer_persistence(id: &str, result: &Result<(), Box<dyn std::error::Error>>) {
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            let failure = result
                .as_ref()
                .err()
                .map(|error| persistence_failure(error.as_ref()));
            debug.log.record(serde_json::json!({
                "event": "buffer_persistence_completed", "buffer_id": identity(id),
                "document_id": identity(id), "result": if result.is_ok() { "ok" } else { "error" },
                "failure_category": failure.as_ref().map(|failure| failure.category),
                "failure": failure,
            }));
        }
    });
}

pub(super) fn observe_buffer_persistence(
    id: &str,
    operation: &'static str,
    action: impl FnOnce() -> Result<(), Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let result = observe(operation, || {
        DEBUG.with_borrow_mut(|debug| {
            if let Some(debug) = debug {
                debug.log.record(serde_json::json!({
                    "event": "buffer_persistence_started",
                    "buffer_id": identity(id), "document_id": identity(id),
                }));
            }
        });
        action()
    });
    buffer_persistence(id, &result);
    result
}

pub(super) fn loop_delay(elapsed: Duration) {
    if elapsed < Duration::from_millis(500) {
        return;
    }
    DEBUG.with_borrow_mut(|debug| {
        if let Some(debug) = debug {
            debug.log.record(serde_json::json!({
                "event": "event_loop_delay", "duration_us": elapsed.as_micros(),
                "expected_poll_ms": 200,
            }));
        }
    });
}

pub(super) fn draw(frame: &mut ratatui::Frame<'_>) {
    let area = areas(frame.area()).1;
    DEBUG.with_borrow(|debug| {
        let Some(debug) = debug else { return };
        let s = &debug.sidebar_snapshot;
        let dispatch = &debug.sidebar_dispatch;
        let mut lines = vec![
            "DEBUG ACTIVE".to_owned(),
            format!("Log: {}", debug.log.path.display()),
            "Keys (last 3; printable input omitted):".into(),
        ];
        lines.extend(debug.keys.iter().cloned());
        lines.push(if debug.raw_bytes.is_empty() {
            "Raw: unavailable (no relay input yet)".into()
        } else {
            format!(
                "Raw (last bytes): {}",
                debug
                    .raw_bytes
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        });
        lines.extend([
            format!("Prefix: {} / {}", s["prefix_active"], s["binding_context"]),
            format!("Command: {}", dispatch["command"]),
            format!("Route: {}", dispatch["route"]),
            format!("Handler: {} / {}", dispatch["handler"], dispatch["result"]),
            format!(
                "Focus: {:?} -> {:?}",
                debug.previous_pane, debug.focused_pane
            ),
            format!("Workspace: {}", s["workspace"]),
            format!("Buffer: {}", s["buffer_id"]),
            format!("Document: {}", s["document"]),
            format!("Revision: {} / buffer dirty: {}", s["revision"], s["dirty"]),
            format!(
                "Project dirty: {} / save failed: {}",
                s["project_dirty"], s["project_save_failed"]
            ),
            format!("Dirty buffers: {}", s["dirty_buffers"]),
            format!("Views: {}", s["attached_views"]),
            format!("Cursor: {} / selection: {}", s["cursor"], s["selection"]),
            format!(
                "Scroll: {} / undo: {} redo: {}",
                s["scroll"], s["undo"], s["redo"]
            ),
            format!("Modal: {}", s["modal"]),
            format!("Save: {} / {:?}", debug.save_result, debug.explicit_save),
            format!("Autosave: {} / {:?}", debug.autosave_result, debug.autosave),
            format!("Dispatch: {} us", debug.dispatch_us),
            format!("Render: {} us", debug.render_us),
            format!("Persistence: {} us", debug.persistence_us),
            format!("Log dropped: {}", debug.log.dropped()),
            format!(
                "Memory: RSS {} / peak {}",
                debug.resources["rss_bytes"], debug.resources["peak_rss_bytes"]
            ),
            format!(
                "Buffers: {} / bytes {}",
                debug.resources["loaded_buffers"], debug.resources["buffer_bytes"]
            ),
            format!(
                "Cached sources: {} B / {} buffers",
                debug.resources["cached_source_bytes"], debug.resources["cached_buffers"]
            ),
            format!(
                "Source hits/misses: {}/{}",
                debug.resources["source_cache_hits"], debug.resources["source_cache_misses"]
            ),
            format!(
                "Outline cache: {} B / hits {} miss {}",
                debug.resources["outline_cache_bytes"],
                debug.resources["outline_cache_hits"],
                debug.resources["outline_cache_misses"]
            ),
            format!(
                "Queue ready: {} / coalesced {}",
                debug.queue_ready, debug.coalesced_events
            ),
            format!(
                "Error/rejection: {}",
                debug.error.as_deref().unwrap_or("none")
            ),
            "Pane buffers:".into(),
        ]);
        if let Some(panes) = s["panes"].as_array() {
            lines.extend(panes.iter().map(|pane| {
                format!(
                    "#{} id {}: {}",
                    pane["number"], pane["pane_id"], pane["buffer"]
                )
            }));
        }
        lines.push("Recent shared events:".into());
        lines.extend(
            debug
                .recent_events
                .iter()
                .rev()
                .take(3)
                .map(|event| format!("#{} {}", event["sequence"], event["event"])),
        );
        frame.render_widget(
            Paragraph::new(lines.join("\n"))
                .wrap(Wrap { trim: false })
                .block(
                    Block::default()
                        .title(" Diagnostics ")
                        .borders(Borders::ALL),
                ),
            area,
        );
    });
}

pub(super) fn log_path() -> Option<PathBuf> {
    DEBUG.with_borrow(|debug| debug.as_ref().map(|debug| debug.log.path.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_prefix_recognises_supported_terminal_encodings() {
        assert!(is_window_prefix_key(KeyEvent::new(
            KeyCode::Char('\\'),
            KeyModifiers::CONTROL,
        )));
        assert!(is_window_prefix_key(KeyEvent::new(
            KeyCode::Char('4'),
            KeyModifiers::CONTROL,
        )));
        assert!(is_window_prefix_key(KeyEvent::new(
            KeyCode::Char('\u{1c}'),
            KeyModifiers::empty(),
        )));
        assert!(!is_window_prefix_key(KeyEvent::new(
            KeyCode::Char('x'),
            KeyModifiers::CONTROL,
        )));
    }

    #[test]
    fn window_prefix_followup_accepts_only_documented_navigation_keys() {
        for key in [
            KeyEvent::new(KeyCode::Tab, KeyModifiers::empty()),
            KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT),
            KeyEvent::new(KeyCode::Char('2'), KeyModifiers::empty()),
            KeyEvent::new(KeyCode::Char('m'), KeyModifiers::empty()),
            KeyEvent::new(KeyCode::Esc, KeyModifiers::empty()),
        ] {
            assert!(
                is_window_prefix_followup(key),
                "unexpectedly rejected {key:?}"
            );
        }
        assert!(!is_window_prefix_followup(KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::empty(),
        )));
        assert!(!is_window_prefix_followup(KeyEvent::new(
            KeyCode::Char('2'),
            KeyModifiers::CONTROL,
        )));
    }

    #[test]
    fn pane_navigation_key_labels_keep_terminal_prefixes_readable() {
        assert_eq!(
            pane_navigation_debug_key_label(KeyEvent::new(
                KeyCode::Char('\\'),
                KeyModifiers::CONTROL,
            )),
            r"Ctrl+\"
        );
        assert_eq!(
            pane_navigation_debug_key_label(KeyEvent::new(
                KeyCode::Char('\u{1c}'),
                KeyModifiers::empty(),
            )),
            "FS"
        );
        assert_eq!(
            pane_navigation_debug_key_label(KeyEvent::new(
                KeyCode::Char('4'),
                KeyModifiers::CONTROL,
            )),
            "Ctrl+4"
        );
    }

    #[test]
    fn diagnostic_identity_exposes_stable_scratch_name_but_masks_external_paths() {
        assert_eq!(
            identity("scratch-buffer:singleton"),
            "scratch-buffer:singleton"
        );
        assert_eq!(
            identity("scratch-buffer:singleton:2"),
            "scratch-buffer:singleton:2"
        );
        assert!(identity("external:/private/author/manuscript.txt").starts_with("opaque:"));
    }

    #[test]
    fn persistence_failure_preserves_categories_and_system_codes_not_private_payloads() {
        let conflict = story_app::AppError::Storage(story_storage::StorageError::Conflict(
            "PRIVATE-MANUSCRIPT-CONTENT /private/document/path".into(),
        ));
        let metadata = persistence_failure(&conflict);
        assert_eq!(metadata.category, "external-version-conflict");
        let json = serde_json::to_string(&metadata).unwrap();
        assert!(!json.contains("PRIVATE") && !json.contains("/private/"));
        let io = io::Error::from_raw_os_error(28);
        let metadata = persistence_failure(&io);
        assert_eq!(metadata.category, "filesystem");
        assert_eq!(metadata.os_error_code, Some(28));
        assert!(metadata.io_kind.is_some());
    }

    #[test]
    fn diagnostic_snapshot_preserves_pane_owned_proofreading_state_without_text() {
        let root = tempfile::tempdir().unwrap();
        let app = story_app::WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
        let mut state = AppState::new(app, default_bindings());
        let pane_id = state.pane_states.focused_id();
        let pane = state.pane_states.get_mut(pane_id).unwrap();
        pane.source_key = "scene:00000000-0000-0000-0000-000000000001".into();
        pane.proofreading_highlight = Some(ProofreadingHighlight {
            start_byte: 12,
            end_byte: 17,
            buffer_revision: 9,
        });
        pane.spelling = Some(SpellCheckReview {
            document_title: "Private manuscript title".into(),
            origin_pane_id: pane_id,
            highlighted_pane_id: Some(pane_id),
            origin_workspace: Workspace::Editor,
            scene_id: None,
            content_unit_id: None,
            language: "en-GB".into(),
            spellchecker_executable: "aspell".into(),
            source_text: "PRIVATE-MANUSCRIPT-CONTENT".into(),
            occurrences: Vec::new(),
            selected: 0,
            selected_action: 0,
            jumped_to_source: true,
            suggestions: Vec::new(),
            selected_suggestion: 0,
            choosing_suggestion: false,
            choosing_scope: false,
            documents: Vec::new(),
            selected_document: 0,
        });

        let rendered = snapshot(&state);
        let serialized = rendered.to_string();
        assert!(serialized.contains("proofreading_highlight"));
        assert!(serialized.contains("spellcheck_source_pane"));
        assert!(serialized.contains("continuous_edit"));
        assert!(!serialized.contains("PRIVATE-MANUSCRIPT-CONTENT"));
        assert!(!serialized.contains("Private manuscript title"));
    }
}

fn is_window_prefix_key(key: KeyEvent) -> bool {
    (matches!(key.code, KeyCode::Char('4' | '\\')) && key.modifiers == KeyModifiers::CONTROL)
        || (key.code == KeyCode::Char('\u{1c}') && key.modifiers.is_empty())
}

fn is_window_prefix_followup(key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Tab | KeyCode::BackTab | KeyCode::Esc => {
            key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT
        }
        KeyCode::Char(
            '1'..='4' | 'h' | 'H' | 'v' | 'V' | 'x' | 'X' | 'm' | 'M' | 'p' | 'P' | '?',
        ) => key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT,
        _ => false,
    }
}

fn pane_navigation_key_event(key: KeyEvent) -> serde_json::Value {
    serde_json::json!({
        "code": format!("{:?}", key.code),
        "modifiers": format!("{:?}", key.modifiers),
        "kind": format!("{:?}", key.kind),
        "state": format!("{:?}", key.state),
    })
}

fn pane_navigation_focus_identity(state: &AppState) -> serde_json::Value {
    let pane_id = state
        .pane_layout
        .as_ref()
        .map(|_| state.pane_states.focused_id());
    let pane = pane_id
        .and_then(|id| state.pane_states.get(id))
        .or_else(|| state.pane_states.get(state.pane_states.focused_id()));
    serde_json::json!({
        "pane_id": pane.map(|pane| pane.id()),
    })
}

pub(super) fn pane_navigation_debug_key_label(key: KeyEvent) -> String {
    if key.code == KeyCode::Char('\\') && key.modifiers == KeyModifiers::CONTROL {
        return r"Ctrl+\".into();
    }
    if key.code == KeyCode::Char('\u{1c}') && key.modifiers.is_empty() {
        return "FS".into();
    }
    if key.code == KeyCode::Char('4') && key.modifiers == KeyModifiers::CONTROL {
        return "Ctrl+4".into();
    }
    format_key_event(key)
}

fn pane_navigation_modal_state(state: &AppState) -> Vec<&'static str> {
    let mut active = Vec::new();
    if state.menu_state.is_open() {
        active.push("menu");
    }
    if state.file_browser.is_some() {
        active.push("file-browser");
    }
    if state.mode.is_some() {
        active.push("mode");
    }
    if state.help_panel.is_some() {
        active.push("help-panel");
    }
    if state.find_replace_state.is_open() {
        active.push("find-panel");
    }
    if state.keybinding_interaction.manager_is_open() {
        active.push("keybinding-manager");
    }
    if state.editor_preferences_dialog.is_some() {
        active.push("editor-preferences");
    }
    if state.pane_navigation.has_layout_picker() {
        active.push("window-layout-picker");
    }
    if state.scene_open_picker_state.is_open() {
        active.push("scene_open_picker");
    }
    if state.command_palette_state.is_open() {
        active.push("command_palette");
    }
    macro_rules! modal {
        ($($field:ident),* $(,)?) => {
            $(if state.$field.is_some() { active.push(stringify!($field)); })*
        };
    }
    if state.project_action_dialogs.has_series_form() {
        active.push("series_form");
    }
    modal!(manuscript_status_settings,);
    if state.selection_picker_state.is_scene_status_open() {
        active.push("scene_status_picker");
    }
    if state.recent_project_picker_state.is_open() {
        active.push("recent_project_picker");
    }
    if state.outline_dialog_state.is_open() {
        active.push("outline-structural-dialog");
    }
    if state.unicode_dialog_state.scope_picker().is_some() {
        active.push("unicode_scope_picker");
    }
    if state.unicode_dialog_state.paste_review().is_some() {
        active.push("unicode_paste_review");
    }
    if state.unicode_dialog_state.policy_dialog().is_some() {
        active.push("unicode_policy_dialog");
    }
    if state.macro_preview_state.is_open() {
        active.push("macro_preview");
    }
    if state.special_character_picker_state.is_open() {
        active.push("special_character_picker");
    }
    if state.snippet_state.preview().is_some() {
        active.push("snippet_preview");
    }
    if state.snippet_state.has_chooser() {
        active.push("snippet_chooser");
    }
    if state.find_replace_state.has_multi_preview() {
        active.push("multi-replace-preview");
    }
    active
}

fn pane_navigation_dispatch_probe(state: &AppState, key: KeyEvent) -> serde_json::Value {
    if state.pane_navigation.prefix_active() {
        return serde_json::json!({
            "route": "global-window-prefix-handler",
            "command_id": null,
        });
    }
    if let Some((_, command_id)) = state
        .command_bindings
        .iter()
        .find(|(event, _)| same_keycode(event.code, key.code) && event.modifiers == key.modifiers)
    {
        return serde_json::json!({
            "route": "global-command-binding",
            "command_id": command_id,
        });
    }
    let context = active_keybinding_context(state);
    if let Some(binding) = state.context_command_bindings.iter().find(|binding| {
        binding.context == context
            && binding.sequence.first().is_some_and(|event| {
                same_keycode(event.code, key.code) && event.modifiers == key.modifiers
            })
    }) {
        return serde_json::json!({
            "route": if binding.sequence.len() == 1 {
                "contextual-command-binding"
            } else {
                "contextual-sequence-prefix"
            },
            "command_id": binding.command_id,
        });
    }
    if let Some(command) = registered_global_command_for_key(state, key) {
        return serde_json::json!({
            "route": "registered-global-command",
            "command_id": command.id,
        });
    }
    serde_json::json!({
        "route": "modal-or-workspace-handler",
        "command_id": null,
    })
}
