use super::*;

pub(super) struct RawModeGuard {
    enabled: bool,
}

impl RawModeGuard {
    pub(super) fn enable() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self { enabled: true })
    }

    pub(super) fn suspend(&mut self) -> io::Result<()> {
        if self.enabled {
            disable_raw_mode()?;
            self.enabled = false;
        }
        Ok(())
    }

    pub(super) fn resume(&mut self) -> io::Result<()> {
        if !self.enabled {
            enable_raw_mode()?;
            self.enabled = true;
        }
        Ok(())
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        if self.enabled {
            let _ = disable_raw_mode();
        }
    }
}

pub(super) fn setup() -> Result<Terminal<CrosstermBackend<io::Stdout>>, io::Error> {
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(
        out,
        EnterAlternateScreen,
        crossterm::event::EnableBracketedPaste,
        crossterm::event::PushKeyboardEnhancementFlags(
            crossterm::event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
        )
    )?;
    Terminal::new(CrosstermBackend::new(out))
}

pub(super) fn restore(t: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(
        t.backend_mut(),
        LeaveAlternateScreen,
        crossterm::event::DisableMouseCapture,
        crossterm::event::DisableBracketedPaste,
        crossterm::event::PopKeyboardEnhancementFlags
    )?;
    t.show_cursor()
}

/// Invalidate Ratatui's diff buffers and clear the fullscreen view without
/// asking the terminal emulator for its physical cursor position. Some SSH
/// clients and busy terminals omit or delay CPR replies; screen transitions
/// and resizes must remain independent of that optional terminal query.
fn clear_terminal_for_redraw(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), io::Error> {
    let size = terminal.size()?;
    terminal.resize(Rect::new(0, 0, size.width, size.height))
}

pub(super) fn run(
    t: &mut Terminal<CrosstermBackend<io::Stdout>>,
    s: &mut AppState,
    raw_mode: &mut RawModeGuard,
) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(unix)]
    let (shutdown_signal, _hangup_registration, _terminate_registration) = {
        let shutdown_signal = Arc::new(AtomicBool::new(false));
        let hangup = signal_hook::flag::register(
            signal_hook::consts::signal::SIGHUP,
            Arc::clone(&shutdown_signal),
        )?;
        let terminate = signal_hook::flag::register(
            signal_hook::consts::signal::SIGTERM,
            Arc::clone(&shutdown_signal),
        )?;
        (shutdown_signal, hangup, terminate)
    };
    s.repair_focused_pane_identity();
    let mut autosave_deadline: Option<Instant> = None;
    let mut autosave_max_deadline: Option<Instant> = None;
    let mut session_save_deadline: Option<Instant> = None;
    let mut session_save_max_deadline: Option<Instant> = None;
    let mut diagnostic_iteration = diagnostics::enabled().then(Instant::now);
    let mut pending_terminal_event = None;
    let mut needs_redraw = true;
    let render_trace_path = env::var_os("WIDE_RENDER_TRACE").map(PathBuf::from);
    let mut pending_key_render: Option<(Instant, Duration, String)> = None;
    let mut key_render_samples = Vec::new();
    let mut persistence_samples = Vec::new();
    let mut auto_snapshot_check = Instant::now();
    let mut automatic_backup_project = s.app.project_root().to_path_buf();
    let mut automatic_backup_due = Instant::now()
        + Duration::from_secs(u64::from(s.editor_preferences.backup_interval_minutes) * 60);
    let mut automatic_backup_interval_minutes = s.editor_preferences.backup_interval_minutes;
    let mut automatic_backups_enabled = s.editor_preferences.automatic_backups;
    let mut automatic_backup_job: Option<Receiver<backup_policy::BackupWorkerCompletion>> = None;
    let mut automatic_backup_started: Option<Instant> = None;
    let mut backup_transition_timeout_shown = false;
    let mut automatic_backup_retry_at: Option<Instant> = None;
    let mut signal_shutdown_error: Option<String> = None;
    let mut last_author_activity = Instant::now();
    let mut pending_backup_transition: Option<backup_policy::PendingBackupTransition> = None;
    let mut backup_transition_ready = false;
    let mut backup_job_transition: Option<backup_policy::PendingBackupTransition> = None;
    let mut backup_transition_bypass = false;
    let mut mouse_capture_enabled = false;
    let mut pending_plugin_worker: Option<PendingPluginWorker> = None;
    let mut pending_plugin_ai_worker: Option<PendingPluginAiWorker> = None;
    loop {
        let initial_message = s.message.clone();
        if s.poll_pending_project_close_check() {
            needs_redraw = true;
        }
        if s.poll_pending_close_start_screen() {
            needs_redraw = true;
        }
        if s.poll_pending_system_print() {
            needs_redraw = true;
        }
        if let Some(preview) = s.plugin_proposal_state.take_pending_ai_request() {
            if pending_plugin_ai_worker.is_some() {
                s.message =
                    "A local AI request is already running; the additional request was not sent"
                        .into();
            } else {
                match launch_plugin_ai_worker(preview) {
                    Ok(worker) => {
                        pending_plugin_ai_worker = Some(worker);
                        needs_redraw = true;
                    }
                    Err(error) => {
                        s.message = format!("Local AI request could not start: {error}");
                        needs_redraw = true;
                    }
                }
            }
        }
        let completed_plugin_ai = pending_plugin_ai_worker
            .as_ref()
            .and_then(|worker| match worker.receiver.try_recv() {
                Ok(completion) => Some(Ok(completion)),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                Err(mpsc::TryRecvError::Empty) => None,
            });
        if let Some(completed_plugin_ai) = completed_plugin_ai {
            let response_dismissed = pending_plugin_ai_worker
                .as_ref()
                .is_some_and(|worker| worker.dismissed.load(AtomicOrdering::Relaxed));
            if let Some(mut worker) = pending_plugin_ai_worker.take()
                && let Some(join) = worker.join.take()
            {
                let _ = join.join();
            }
            if !response_dismissed {
                match completed_plugin_ai {
                    Ok(completion) => match completion.result {
                        Ok(text) if text.len() <= 64 * 1024 => {
                            s.help_panel = Some(plugin_ai_result_panel(&completion.preview, &text));
                            s.message =
                                "AI result is read-only · Esc closes it · manuscript unchanged"
                                    .into();
                        }
                        Ok(_) => {
                            s.message = "Local AI result exceeded the 64 KiB display limit · manuscript unchanged".into();
                        }
                        Err(error) => {
                            s.message =
                                format!("Local AI provider failed · manuscript unchanged: {error}");
                        }
                    },
                    Err(()) => {
                        s.message =
                            "Local AI request ended unexpectedly · WIDE remains available".into();
                    }
                }
            }
            needs_redraw = true;
        }
        let completed_plugin =
            pending_plugin_worker
                .as_ref()
                .and_then(|worker| match worker.receiver.try_recv() {
                    Ok(completion) => Some(Ok(completion)),
                    Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                    Err(mpsc::TryRecvError::Empty) => None,
                });
        if let Some(completed_plugin) = completed_plugin {
            pending_plugin_worker = None;
            match completed_plugin {
                Ok(completion) => match completion.result {
                    Ok(execution) => {
                        match finish_external_plugin(s, completion.prepared, execution) {
                            Ok(execution) => s.message = plugin_execution_status(&execution),
                            Err(error) => {
                                s.message = format!("Plugin proposal was rejected safely: {error}")
                            }
                        }
                    }
                    Err(error) => s.message = format!("Plugin command failed safely: {error}"),
                },
                Err(()) => {
                    s.message = "Plugin worker ended unexpectedly; WIDE remains available".into()
                }
            }
            needs_redraw = true;
        }
        if let Some(previous) = diagnostic_iteration.as_mut() {
            diagnostics::loop_delay(previous.elapsed());
            *previous = Instant::now();
        }
        #[cfg(unix)]
        if shutdown_signal.load(AtomicOrdering::Relaxed) && automatic_backup_job.is_none() {
            let started = Instant::now();
            let failures = s.checkpoint_for_signal_shutdown();
            let failure_message = (!failures.is_empty()).then(|| failures.join("; "));
            persistence_samples.push(serde_json::json!({
                "operation": "signal_shutdown_checkpoint",
                "duration_us": started.elapsed().as_micros(),
                "failures": failures,
            }));
            signal_shutdown_error = failure_message.map(|failures| format!(
                "WIDE received SIGHUP/SIGTERM and attempted a recovery checkpoint, but: {failures}"
            ));
            diagnostics::lifecycle(
                "signal_shutdown_checkpoint",
                if signal_shutdown_error.is_some() {
                    "error"
                } else {
                    "ok"
                },
            );
            break;
        }
        // Keep the terminal mouse protocol active in every workspace so pane
        // focus and supported view interactions receive their events. Views
        // that have no mouse action simply ignore them.
        let needs_mouse_capture = true;
        if needs_mouse_capture != mouse_capture_enabled {
            if needs_mouse_capture {
                execute!(t.backend_mut(), crossterm::event::EnableMouseCapture)?;
            } else {
                execute!(t.backend_mut(), crossterm::event::DisableMouseCapture)?;
            }
            mouse_capture_enabled = needs_mouse_capture;
        }
        s.poll_background_grammar()?;
        if auto_snapshot_check.elapsed() >= Duration::from_secs(10) {
            auto_snapshot_check = Instant::now();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            match s.app.git_auto_snapshot_if_due(now) {
                Ok(Some(commit)) => {
                    s.message = format!("Automatic project snapshot created: {commit}")
                }
                Ok(None) => {}
                Err(error) => s.message = format!("Automatic project snapshot failed: {error}"),
            }
        }
        let current_project = s.app.project_root().to_path_buf();
        if current_project != automatic_backup_project {
            automatic_backup_project = current_project;
            automatic_backup_due = Instant::now()
                + Duration::from_secs(u64::from(s.editor_preferences.backup_interval_minutes) * 60);
            automatic_backup_retry_at = None;
        }
        if automatic_backup_interval_minutes != s.editor_preferences.backup_interval_minutes
            || automatic_backups_enabled != s.editor_preferences.automatic_backups
        {
            automatic_backup_interval_minutes = s.editor_preferences.backup_interval_minutes;
            automatic_backups_enabled = s.editor_preferences.automatic_backups;
            automatic_backup_due = Instant::now()
                + Duration::from_secs(u64::from(automatic_backup_interval_minutes) * 60);
            automatic_backup_retry_at = None;
        }
        if s.mode == Some('z') {
            pending_backup_transition = Some(if s.project_transition.has_pending_project_open() {
                backup_policy::PendingBackupTransition::OpenProject
            } else {
                backup_policy::PendingBackupTransition::CloseProject
            });
        }
        let completed_backup = automatic_backup_job
            .as_ref()
            .and_then(|job| match job.try_recv() {
                Ok(result) => Some(Ok(result)),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                Err(mpsc::TryRecvError::Empty) => None,
            });
        if let Some(completed_backup) = completed_backup {
            automatic_backup_job = None;
            automatic_backup_started = None;
            backup_transition_timeout_shown = false;
            let completed_transition = backup_job_transition.take();
            let backup_policy::BackupWorkerCompletion {
                state_file,
                mut previous_state,
                result,
            } = match completed_backup {
                Ok(completed) => completed,
                Err(()) => {
                    s.message = "Automatic project backup worker ended unexpectedly; existing backups were preserved".into();
                    if let Some(transition) = completed_transition
                        && pending_backup_transition == Some(transition)
                    {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_failure_prompt(transition).into();
                    } else if completed_transition.is_none() {
                        automatic_backup_retry_at = Some(Instant::now() + Duration::from_secs(60));
                    }
                    needs_redraw = true;
                    diagnostics::refresh(s);
                    continue;
                }
            };
            match result {
                Ok(backup_policy::BackupTaskResult::Unchanged { fingerprint }) => {
                    previous_state.last_fingerprint = Some(fingerprint);
                    if let Ok(value) = serde_json::to_value(previous_state)
                        && let Err(error) = write_json_atomically(&state_file, &value)
                    {
                        s.message = format!(
                            "Automatic backup check completed, but its state could not be recorded: {error}"
                        );
                    }
                    if completed_transition.is_some()
                        && completed_transition == pending_backup_transition
                    {
                        backup_transition_ready = true;
                    }
                }
                Ok(backup_policy::BackupTaskResult::Created {
                    fingerprint,
                    archive,
                    cleanup_notice,
                }) => {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    let state = backup_policy::AutomaticBackupState {
                        last_fingerprint: Some(fingerprint),
                        last_archive: Some(archive.clone()),
                        last_success_unix: Some(now),
                    };
                    let state_write = serde_json::to_value(state)
                        .map_err(|error| io::Error::other(error.to_string()))
                        .and_then(|value| {
                            write_json_atomically(&state_file, &value)
                                .map_err(|error| io::Error::other(error.to_string()))
                        });
                    s.message = match (cleanup_notice, state_write) {
                        (Some(cleanup), Err(error)) => format!(
                            "Verified automatic backup created at {}. {cleanup}; backup state could not be recorded: {error}",
                            archive.display()
                        ),
                        (Some(cleanup), Ok(())) => format!(
                            "Verified automatic backup created at {}. {cleanup}",
                            archive.display()
                        ),
                        (None, Err(error)) => format!(
                            "Verified automatic backup created at {}; its success state could not be recorded: {error}",
                            archive.display()
                        ),
                        (None, Ok(())) => {
                            format!("Verified automatic backup created at {}", archive.display())
                        }
                    };
                    if completed_transition.is_some()
                        && completed_transition == pending_backup_transition
                    {
                        backup_transition_ready = true;
                    }
                }
                Err(error) => {
                    s.message = format!(
                        "Automatic project backup failed; previous backups were preserved: {error}"
                    );
                    if let Some(transition) = completed_transition
                        && pending_backup_transition == Some(transition)
                    {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_failure_prompt(transition).into();
                    } else if completed_transition.is_none() {
                        automatic_backup_retry_at = Some(Instant::now() + Duration::from_secs(60));
                    }
                }
            }
            needs_redraw = true;
        }
        if automatic_backup_job.is_some()
            && !backup_transition_timeout_shown
            && let Some(transition) = pending_backup_transition
            && automatic_backup_started
                .is_some_and(|started| started.elapsed() >= backup_policy::transition_wait_limit())
        {
            s.mode = Some('b');
            s.prompt = backup_policy::transition_stalled_prompt(transition).into();
            s.message = "No verified backup is available yet. The background operation remains active; cancel the transition or explicitly continue without its backup.".into();
            backup_transition_timeout_shown = true;
            needs_redraw = true;
        }
        if backup_transition_ready {
            backup_transition_ready = false;
            if let Some(transition) = pending_backup_transition.take() {
                match transition {
                    backup_policy::PendingBackupTransition::CloseProject
                    | backup_policy::PendingBackupTransition::OpenProject => {
                        s.complete_project_close_transition()?
                    }
                    backup_policy::PendingBackupTransition::QuitApplication {
                        discard_temporary,
                    } => {
                        s.prepare_to_quit(discard_temporary)?;
                        break;
                    }
                }
            }
        }
        let backup_interval =
            Duration::from_secs(u64::from(s.editor_preferences.backup_interval_minutes) * 60);
        let transition_backup_due = pending_backup_transition.is_some()
            && automatic_backup_job.is_none()
            && !matches!(s.mode, Some('b'));
        let periodic_backup_due = s.editor_preferences.automatic_backups
            && automatic_backup_job.is_none()
            && !s.project_session.is_temporary()
            && s.writing_challenge.is_idle()
            && last_author_activity.elapsed() >= Duration::from_secs(3)
            && (automatic_backup_retry_at.is_some_and(|deadline| Instant::now() >= deadline)
                || (automatic_backup_retry_at.is_none() && Instant::now() >= automatic_backup_due));
        if transition_backup_due || periodic_backup_due {
            let transition = transition_backup_due
                .then_some(pending_backup_transition)
                .flatten();
            if transition.is_some() {
                trace_backup_transition("required-backup-preparation-start", s, None);
            }
            backup_job_transition = transition;
            automatic_backup_due = Instant::now() + backup_interval;
            automatic_backup_retry_at = None;
            let preparation_started = Instant::now();
            let preparation = (|| -> Result<(), Box<dyn std::error::Error>> {
                if transition.is_none() {
                    // A periodic backup includes the current authoring buffers,
                    // so persist those before taking its snapshot. Required
                    // close/open/quit backups only run after the corresponding
                    // transition has resolved dirty buffers. Do not perform a
                    // second synchronous session checkpoint or explicit-save
                    // snapshot here: both can fsync the project while the UI
                    // thread is handling the very backup failure/cancel/exit
                    // decision that must remain available on slow or stalled
                    // storage. Model changes are transactionally persisted;
                    // the verified backup worker takes a consistent SQLite
                    // snapshot, and successful transitions checkpoint the
                    // workspace through their normal close/switch/quit path.
                    s.save_all_dirty_buffers()?;
                    let assembly_buffers = s
                        .editor
                        .dirty_buffer_ids()
                        .into_iter()
                        .filter(|id| id.starts_with("assembly-draft:"))
                        .collect::<Vec<_>>();
                    for id in assembly_buffers {
                        s.save_assembly_buffer(&id)?;
                    }
                    s.save_session()?;
                    s.app.save_project_state()?;
                }
                Ok(())
            })();
            if transition.is_some() {
                trace_backup_transition(
                    "required-backup-preparation-finished",
                    s,
                    Some(preparation_started.elapsed()),
                );
            }
            if let Err(error) = preparation {
                s.message = format!(
                    "Automatic backup could not prepare a consistent project snapshot: {error}"
                );
                if let Some(transition) = transition {
                    s.mode = Some('b');
                    s.prompt = backup_policy::transition_failure_prompt(transition).into();
                    backup_job_transition = None;
                } else {
                    automatic_backup_retry_at = Some(Instant::now() + Duration::from_secs(60));
                }
            } else {
                let project_root = s.app.project_root().to_path_buf();
                let project_id = s.app.get_project()?.id.to_string();
                let destination_dir = if s.editor_preferences.backup_destination.trim().is_empty() {
                    backup_policy::default_destination(&project_id)?
                } else {
                    PathBuf::from(s.editor_preferences.backup_destination.trim())
                };
                if let Err(error) =
                    validate_backup_destination(&project_root, &destination_dir.to_string_lossy())
                {
                    s.message = format!("Automatic backup destination is not safe: {error}");
                    if let Some(transition) = transition {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_failure_prompt(transition).into();
                        backup_job_transition = None;
                    }
                } else {
                    let state_file = backup_policy::state_path(&destination_dir, &project_id);
                    let prior = backup_policy::load_state(&destination_dir, &project_id)
                        .unwrap_or_default();
                    let prior_fingerprint = s
                        .editor_preferences
                        .backup_changed_only
                        .then(|| prior.last_fingerprint.clone())
                        .flatten();
                    let retention = s.editor_preferences.backup_retention;
                    let (sender, receiver) = mpsc::channel();
                    thread::spawn(move || {
                        #[cfg(debug_assertions)]
                        if let Ok(delay) = env::var("WIDE_TEST_BACKUP_WORKER_DELAY_MS")
                            && let Ok(delay) = delay.parse::<u64>()
                        {
                            thread::sleep(Duration::from_millis(delay));
                        }
                        let result = backup_policy::run_backup_task(
                            &project_root,
                            &destination_dir,
                            &project_id,
                            retention,
                            prior_fingerprint.as_deref(),
                        );
                        let _ = sender.send(backup_policy::BackupWorkerCompletion {
                            state_file,
                            previous_state: prior,
                            result,
                        });
                    });
                    automatic_backup_job = Some(receiver);
                    automatic_backup_started = Some(Instant::now());
                    backup_transition_timeout_shown = false;
                    s.message = if transition.is_some() {
                        "Verifying a whole-project backup before transition…".into()
                    } else {
                        "Creating a verified whole-project backup in the background…".into()
                    };
                    if let Some(transition) = transition {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_progress_prompt(transition).into();
                    }
                }
            }
        }
        diagnostics::refresh(s);
        let diagnostic_render = diagnostics::enabled().then(Instant::now);
        let render_started = render_trace_path.as_ref().map(|_| Instant::now());
        if needs_redraw {
            t.draw(|f| draw(f, s))?;
        }
        if needs_redraw && let Some(started) = diagnostic_render {
            diagnostics::rendered(started.elapsed());
        }
        if let (Some((input_started, handler_time, event)), Some(render_started)) =
            (pending_key_render.take(), render_started)
        {
            key_render_samples.push(serde_json::json!({
                "event": event,
                "input_to_render_us": input_started.elapsed().as_micros(),
                "handler_us": handler_time.as_micros(),
                "draw_us": render_started.elapsed().as_micros(),
            }));
        }
        let (terminal_event, coalesced, queue_ready) =
            match event_queue::next(&mut pending_terminal_event) {
                Ok(event) => event,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            };
        diagnostics::queue_pressure(coalesced, queue_ready);
        needs_redraw = terminal_event.is_some() || coalesced == 0;
        if terminal_event
            .as_ref()
            .is_some_and(|event| matches!(event, Event::Key(_) | Event::Mouse(_) | Event::Paste(_)))
        {
            last_author_activity = Instant::now();
        }
        if let Some(terminal_event) = terminal_event {
            match terminal_event {
                Event::Key(k) => {
                    diagnostics::key(s, k);
                    trace_test_menu_input("received", s, k);
                    let previous_mode = s.mode;
                    let discard_temporary = matches!(s.mode, Some('q' | 'c'))
                        && matches!(k.code, KeyCode::Char('d' | 'D'))
                        && is_staged_project(s.app.project_root());
                    let previous_render_context = render_context_key(s);
                    let input_started = render_trace_path.as_ref().map(|_| Instant::now());
                    trace_backup_choice_key(
                        "received",
                        s,
                        k,
                        pending_backup_transition,
                        backup_transition_bypass,
                    );
                    let should_quit = if k.code == KeyCode::Esc
                        && pending_plugin_ai_worker.is_some()
                    {
                        if let Some(worker) = pending_plugin_ai_worker.as_ref() {
                            worker.dismissed.store(true, AtomicOrdering::Relaxed);
                        }
                        if let Some(worker) = pending_plugin_worker.as_ref() {
                            worker.cancellation.cancel();
                        }
                        s.help_panel = None;
                        s.message =
                            "Dismissed local AI response · any in-flight provider request may finish in the background".into();
                        false
                    } else if k.code == KeyCode::Esc
                        && let Some(worker) = pending_plugin_worker.as_ref()
                    {
                        worker.cancellation.cancel();
                        s.message = "Cancelling plugin command · WIDE remains available".into();
                        false
                    } else {
                        handle_interactive_key(s, k)
                    };
                    if let Some(request) = s.plugin_invocation_state.take_pending() {
                        if request.terminal_access {
                            let outcome = invoke_external_plugin(t, s, raw_mode, request);
                            mouse_capture_enabled = false;
                            s.message = match outcome {
                                Ok(execution) => plugin_execution_status(&execution),
                                Err(error) => {
                                    format!("Plugin command failed safely: {error}")
                                }
                            };
                        } else if pending_plugin_worker.is_some() {
                            s.message =
                                "A plugin command is already running · wait or press Esc to cancel"
                                    .into();
                        } else {
                            match prepare_external_plugin_invocation(s, request) {
                                Ok(prepared) => {
                                    if let Some(host) = s.plugin_host.as_ref().cloned() {
                                        pending_plugin_worker =
                                            Some(launch_external_plugin_worker(host, prepared));
                                        s.message = "Plugin command running · continue authoring · Esc cancels".into();
                                    } else {
                                        s.message = s
                                            .plugin_command_ui
                                            .host_error()
                                            .map(str::to_owned)
                                            .unwrap_or_else(|| {
                                                "Plugin host became unavailable".into()
                                            });
                                    }
                                }
                                Err(error) => {
                                    s.message = format!("Plugin command could not start: {error}");
                                }
                            }
                        }
                        needs_redraw = true;
                    }
                    trace_test_menu_input("handled", s, k);
                    if previous_mode == Some('b') {
                        match k.code {
                            KeyCode::Esc => {
                                pending_backup_transition = None;
                                backup_transition_timeout_shown = false;
                                if s.project_transition.take_pending_project_open().is_some() {
                                    s.message =
                                        "Project switch cancelled; the current project remains open"
                                            .into();
                                }
                            }
                            KeyCode::Char('r' | 'R') => {
                                automatic_backup_retry_at = Some(Instant::now());
                            }
                            KeyCode::Char('x' | 'X')
                                if should_quit
                                    || matches!(
                                        pending_backup_transition,
                                        Some(
                                            backup_policy::PendingBackupTransition::CloseProject
                                                | backup_policy::PendingBackupTransition::OpenProject
                                        )
                                    ) =>
                            {
                                backup_transition_bypass = true
                            }
                            _ => {}
                        }
                    }
                    trace_backup_choice_key(
                        "handled",
                        s,
                        k,
                        pending_backup_transition,
                        backup_transition_bypass,
                    );
                    if let Some(input_started) = input_started {
                        pending_key_render =
                            Some((input_started, input_started.elapsed(), format!("{k:?}")));
                    }
                    if let Some(text) = s.clipboard_state.take_pending_terminal_text() {
                        if let Some(sequence) = terminal_clipboard_sequence(&text) {
                            execute!(t.backend_mut(), crossterm::style::Print(sequence))?;
                        } else {
                            s.message = format!(
                                "Copied to Writer's IDE clipboard; terminal clipboard skipped because its encoded passage exceeds {} KiB",
                                MAX_OSC52_PAYLOAD_BYTES / 1024
                            );
                        }
                    }
                    if render_context_key(s) != previous_render_context {
                        // Clear the physical terminal as well as Ratatui's diff buffers when
                        // changing screens. This prevents stale pane contents on terminals
                        // that miss or defer partial cell updates.
                        clear_terminal_for_redraw(t)?;
                    }
                    if s.writing_challenge.is_active() {
                        let checkpoint_started = render_trace_path.as_ref().map(|_| Instant::now());
                        s.persist_challenge_draft()?;
                        if let Some(started) = checkpoint_started {
                            persistence_samples.push(serde_json::json!({
                                "operation": "challenge_draft_checkpoint",
                                "duration_us": started.elapsed().as_micros(),
                            }));
                        }
                    }
                    let now = Instant::now();
                    if s.editor.has_dirty_manuscript_buffers() {
                        let maximum =
                            *autosave_max_deadline.get_or_insert(now + Duration::from_secs(2));
                        autosave_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                    } else {
                        autosave_deadline = None;
                        autosave_max_deadline = None;
                    }
                    // Cursor and viewport state are non-critical session data.
                    // Checkpoint them at a bounded rate rather than syncing a
                    // project-wide snapshot on every keystroke.
                    let maximum =
                        *session_save_max_deadline.get_or_insert(now + Duration::from_secs(2));
                    session_save_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                    if backup_transition_bypass {
                        backup_transition_bypass = false;
                        match pending_backup_transition.take() {
                            Some(
                                backup_policy::PendingBackupTransition::CloseProject
                                | backup_policy::PendingBackupTransition::OpenProject,
                            ) => {
                                let transition_started = Instant::now();
                                trace_backup_transition("close-transition-start", s, None);
                                if let Err(error) = s.complete_project_close_transition() {
                                    s.message = format!(
                                        "Project remains open; close/open transition failed after the explicit backup override: {error}"
                                    );
                                    needs_redraw = true;
                                }
                                trace_backup_transition(
                                    "close-transition-finished",
                                    s,
                                    Some(transition_started.elapsed()),
                                );
                                continue;
                            }
                            Some(backup_policy::PendingBackupTransition::QuitApplication {
                                discard_temporary,
                            }) => {
                                let session_exit_started =
                                    render_trace_path.as_ref().map(|_| Instant::now());
                                if let Err(error) = s.prepare_to_quit(discard_temporary) {
                                    s.message = format!(
                                        "Could not quit; the project and buffers remain open. Changes may already have been saved or discarded: {error}"
                                    );
                                    s.project_transition.set_quit_requested(false);
                                    needs_redraw = true;
                                    continue;
                                }
                                if let Some(started) = session_exit_started {
                                    persistence_samples.push(serde_json::json!({
                                        "operation": "exit_session",
                                        "duration_us": started.elapsed().as_micros(),
                                    }));
                                }
                                break;
                            }
                            None => {}
                        }
                    }
                    if should_quit {
                        if pending_backup_transition.is_none()
                            && s.editor_preferences.backup_on_exit
                            && !s.project_transition.discarding_project_changes()
                            && !discard_temporary
                        {
                            if s.writing_challenge.is_active() {
                                s.finish_active_challenge("quit")?;
                            }
                            pending_backup_transition =
                                Some(backup_policy::PendingBackupTransition::QuitApplication {
                                    discard_temporary,
                                });
                            s.project_transition.set_quit_requested(false);
                            s.message = "Verifying a whole-project backup before exit…".into();
                            needs_redraw = true;
                            continue;
                        }
                        let session_exit_started =
                            render_trace_path.as_ref().map(|_| Instant::now());
                        if let Err(error) = s.prepare_to_quit(discard_temporary) {
                            s.message = format!(
                                "Could not quit; the project and buffers remain open. Changes may already have been saved or discarded: {error}"
                            );
                            s.project_transition.set_quit_requested(false);
                            needs_redraw = true;
                            continue;
                        }
                        if let Some(started) = session_exit_started {
                            persistence_samples.push(serde_json::json!({
                                "operation": "exit_session",
                                "duration_us": started.elapsed().as_micros(),
                            }));
                        }
                        break;
                    }
                }
                Event::Paste(text) if s.file_browser.is_some() => {
                    // File-browser and New Project fields own their text in
                    // FileBrowserState rather than the command prompt. Route
                    // terminal bracketed-paste events to the visibly focused
                    // field so desktop paste works there as it does in other
                    // author-facing text inputs.
                    let pasted = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
                    let mut field_name = None;
                    if let Some(browser) = s.file_browser.as_mut() {
                        if let Some(dialog) = browser.new_folder_dialog.as_mut() {
                            if dialog.focus == 0 {
                                single_line_replace_selection(
                                    &mut dialog.name,
                                    &mut dialog.cursor,
                                    &mut dialog.selection_anchor,
                                    &pasted,
                                );
                                field_name = Some("folder name");
                            }
                        } else if browser.path_editing {
                            single_line_replace_selection(
                                &mut browser.path_input,
                                &mut browser.path_cursor,
                                &mut browser.path_selection_anchor,
                                &pasted,
                            );
                            field_name = Some("path");
                        } else if browser.focus == 2 {
                            single_line_replace_selection(
                                &mut browser.name,
                                &mut browser.name_cursor,
                                &mut browser.name_selection_anchor,
                                &pasted,
                            );
                            if browser.purpose == FileBrowserPurpose::NewProject
                                && !browser.folder_name_overridden
                            {
                                browser.folder_name = safe_filename(&browser.name);
                            }
                            browser.overwrite_confirmed = false;
                            field_name =
                                Some(if browser.purpose == FileBrowserPurpose::NewProject {
                                    "project title"
                                } else {
                                    "file name"
                                });
                        } else if browser.purpose == FileBrowserPurpose::NewProject
                            && browser.focus == 3
                        {
                            browser.folder_name.push_str(&pasted);
                            browser.folder_name_overridden = true;
                            field_name = Some("project folder name");
                        }
                    }
                    s.message = field_name.map_or_else(
                        || "Paste ignored; focus an editable text field first".into(),
                        |field| format!("Pasted text into {field}"),
                    );
                }
                Event::Paste(text) if s.mode == Some('Y') => {
                    // Bracketed desktop paste is a terminal event, not a run
                    // of key presses. Keep paragraph breaks in multiline
                    // synopsis and long-text metadata edits.
                    let pasted = text.replace("\r\n", "\n").replace('\r', "\n");
                    s.prompt_history.begin_if_needed(&s.prompt);
                    let before = s.prompt.clone();
                    single_line_replace_selection(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        &pasted,
                    );
                    s.prompt_history.record(before, &s.prompt);
                    let field_kind = multiline_editor_context_label(s);
                    s.message = format!("Pasted {field_kind} · Enter new paragraph · Ctrl+S saves");
                }
                Event::Paste(text) if s.workspace == Workspace::Editor => {
                    if s.focused_scene_id().is_none()
                        && s.focused_content_unit_id().is_none()
                        && s.focused_assembly_draft_id().is_none()
                        && s.writing_challenge.is_idle()
                        && !s.focused_pane_is_scratch_buffer()
                    {
                        s.message = "No document is selected; paste was ignored. Create or open a manuscript document first".into();
                    } else {
                        s.push_undo();
                        s.paste_text(&text);
                        s.ensure_editor_cursor_visible();
                    }
                    if s.writing_challenge.is_active() {
                        s.persist_challenge_draft()?;
                    }
                    let now = Instant::now();
                    if s.editor.has_dirty_manuscript_buffers() {
                        let maximum =
                            *autosave_max_deadline.get_or_insert(now + Duration::from_secs(2));
                        autosave_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                    }
                    let maximum =
                        *session_save_max_deadline.get_or_insert(now + Duration::from_secs(2));
                    session_save_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                }
                Event::Paste(text) if s.mode.is_some() => {
                    // Conventional terminal paste in other author text fields
                    // is treated as text, with line breaks collapsed because
                    // those fields are single-line values.
                    let pasted = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
                    single_line_replace_selection(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        &pasted,
                    );
                    s.message = "Pasted text into the current field".into();
                }
                Event::Paste(_) => {
                    // Paste into non-editable views is intentionally ignored.
                }
                Event::Resize(_, _) => {
                    s.pause_challenge_inactivity();
                    clear_terminal_for_redraw(t)?;
                }
                Event::Mouse(mouse) => {
                    let workspace = diagnostics::workspace_area(Rect::new(
                        0,
                        0,
                        t.size()?.width,
                        t.size()?.height,
                    ));
                    if diagnostics::enabled()
                        && !workspace
                            .contains(ratatui::layout::Position::new(mouse.column, mouse.row))
                    {
                        continue;
                    }
                    diagnostics::handler("mouse", "handle_author_mouse");
                    let checkpoint_view = !matches!(mouse.kind, MouseEventKind::Moved);
                    if let Err(error) = handle_author_mouse(s, mouse)
                        .and_then(|()| handle_planning_board_mouse(s, mouse))
                    {
                        s.message = error.to_string();
                    }
                    if checkpoint_view {
                        let now = Instant::now();
                        let maximum =
                            *session_save_max_deadline.get_or_insert(now + Duration::from_secs(2));
                        session_save_deadline =
                            Some((now + Duration::from_millis(500)).min(maximum));
                    }
                }
                _ => {}
            }
        }
        s.tick_challenge()?;
        if s.project_transition.close_start_screen_pending() {
            // The close decision has already chosen which recovery state is
            // retained. A periodic checkpoint of the old AppState while the
            // start screen is prepared could recreate a draft explicitly
            // discarded moments earlier.
            autosave_deadline = None;
            autosave_max_deadline = None;
            session_save_deadline = None;
            session_save_max_deadline = None;
        }
        // A backup worker verifies the copied files against the live project.
        // Keep scheduled writes out of that window so autosave cannot mutate
        // a manuscript or session file after the worker has copied it.
        if !s.project_transition.close_start_screen_pending()
            && automatic_backup_job.is_none()
            && autosave_deadline.is_some_and(|deadline| Instant::now() >= deadline)
        {
            autosave_deadline = None;
            let previous_persistence_failure = s.project_session.persistence_failed();
            let previous_message = std::mem::take(&mut s.message);
            let save_started = render_trace_path.as_ref().map(|_| Instant::now());
            let diagnostic_save = diagnostics::enabled().then(Instant::now);
            let save_result = diagnostics::observe("autosave", || s.save_all_dirty_buffers());
            if let Some(started) = diagnostic_save {
                diagnostics::persistence(
                    "autosave",
                    started,
                    &save_result,
                    s.editor.has_dirty_manuscript_buffers(),
                );
            }
            if let Some(started) = save_started {
                persistence_samples.push(serde_json::json!({
                    "operation": "autosave",
                    "duration_us": started.elapsed().as_micros(),
                }));
            }
            if let Err(error) = save_result {
                autosave_max_deadline = Some(Instant::now() + Duration::from_secs(2));
                s.message = autosave_failure_message(error.as_ref());
            } else if s.editor.has_dirty_manuscript_buffers() {
                autosave_max_deadline = Some(Instant::now() + Duration::from_secs(2));
                s.message = format!(
                    "Autosave could not save every document. Some changes may already be written; unresolved edits remain open. Press Ctrl+Q for quit choices or Ctrl+S to retry. {}",
                    s.message
                );
            } else {
                autosave_max_deadline = None;
                s.message = if previous_message.is_empty()
                    || previous_message == initial_message
                    || previous_persistence_failure
                {
                    "Autosaved".into()
                } else {
                    previous_message
                };
                let session_started = render_trace_path.as_ref().map(|_| Instant::now());
                let diagnostic_save = diagnostics::enabled().then(Instant::now);
                let session_result = s.save_session();
                if let Some(started) = diagnostic_save {
                    diagnostics::persistence("autosave-session", started, &session_result, false);
                }
                if let Some(started) = session_started {
                    persistence_samples.push(serde_json::json!({
                        "operation": "autosave_session",
                        "duration_us": started.elapsed().as_micros(),
                    }));
                }
                if let Err(error) = session_result {
                    s.message =
                        format!("Saved manuscript; session state could not be saved: {error}");
                }
            }
        }
        if !s.project_transition.close_start_screen_pending()
            && automatic_backup_job.is_none()
            && session_save_deadline.is_some_and(|deadline| Instant::now() >= deadline)
        {
            session_save_deadline = None;
            session_save_max_deadline = None;
            let session_started = render_trace_path.as_ref().map(|_| Instant::now());
            let diagnostic_save = diagnostics::enabled().then(Instant::now);
            let session_result = s.save_session();
            if let Some(started) = diagnostic_save {
                diagnostics::persistence("session-checkpoint", started, &session_result, false);
            }
            if let Some(started) = session_started {
                persistence_samples.push(serde_json::json!({
                    "operation": "session_checkpoint",
                    "duration_us": started.elapsed().as_micros(),
                }));
            }
            if let Err(error) = session_result {
                s.message = format!("Session state could not be saved: {error}");
            }
        }
    }
    diagnostics::lifecycle("shutdown_initiated", "ok");
    // An explicit Exit Anyway decision after a required backup failure is a
    // deliberate choice to leave the project as-is and terminate without
    // further project I/O. In particular, do not start the optional Git exit
    // snapshot here: it writes into the same project and could block shutdown
    // on the filesystem condition that prevented the requested backup.
    if !s.project_transition.discarding_project_changes() {
        let snapshot_exit_started = render_trace_path.as_ref().map(|_| Instant::now());
        diagnostics::observe("shutdown-git-snapshot", || {
            s.app.git_auto_snapshot_on_exit()
        })?;
        if let Some(started) = snapshot_exit_started {
            persistence_samples.push(serde_json::json!({
                "operation": "exit_snapshot",
                "duration_us": started.elapsed().as_micros(),
            }));
        }
    }
    if let Some(path) = render_trace_path {
        fs::write(
            path,
            serde_json::to_vec_pretty(&serde_json::json!({
                "samples": key_render_samples,
                "persistence": persistence_samples,
            }))?,
        )?;
    }
    diagnostics::lifecycle("shutdown_authoring_completed", "ok");
    if let Some(error) = signal_shutdown_error {
        return Err(io::Error::other(error).into());
    }
    Ok(())
}
