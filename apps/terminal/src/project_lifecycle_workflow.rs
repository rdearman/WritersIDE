//! Project close, quit, and dirty-buffer decision workflows.

use crate::{
    AppState, FileBrowserPurpose, HelpPanel, PendingCloseStartScreen, PendingProjectCloseCheck,
    QUIT_INSPECTION_FAILED_PROMPT, QUIT_SCRATCH_RESOLUTION_PROMPT, ScratchDiscardPolicy,
    forget_recent_project, is_staged_project, onboarding, trace_backup_transition, welcome_panel,
};
use crossterm::event::{KeyCode, KeyEvent};
use std::{
    env, fs,
    path::Path,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};
use story_app::WriterApp;

impl AppState {
    pub(super) fn request_quit(&mut self) {
        self.project_transition.set_discard_project_changes(false);
        self.help_panel = None;
        self.command_palette = None;
        self.recent_project_picker = None;
        self.find_panel = None;
        self.menu = None;
        self.series_form = None;
        self.keybinding_manager = None;
        self.macro_preview = None;
        self.multi_replace_preview = None;
        self.snippet_preview = None;
        self.pending_command_sequence = None;
        if self.active_challenge.is_some() {
            self.project_transition.set_quit_requested(false);
            self.mode = Some('c');
            self.prompt = "Save and quit (s) · Discard and quit (d) · Esc continues".into();
            self.message = "Choose whether to keep the isolated challenge draft".into();
        } else if match self.project_replacement_requires_confirmation() {
            Ok(dirty) => dirty || self.temporary_project,
            Err(error) => {
                self.project_transition.set_quit_requested(false);
                self.mode = Some('q');
                self.prompt = QUIT_INSPECTION_FAILED_PROMPT.into();
                self.message = format!(
                    "Could not check project changes; Keep Work leaves files untouched, or Esc returns to editing: {error}"
                );
                return;
            }
        } {
            self.project_transition.set_quit_requested(false);
            self.mode = Some('q');
            let dirty_scratch_buffers = self.editor.dirty_scratch_buffer_count();
            self.prompt = if self.temporary_project {
                "Save Project and Quit (s) · Keep Work (k) · Quit Without Saving (d) · Cancel (Esc)"
                    .into()
            } else {
                "Save and Quit (s) · Keep Work (k) · Quit Without Saving (d) · Cancel (Esc)".into()
            };
            self.message = if dirty_scratch_buffers > 0 {
                let scratch = format!(
                    "{dirty_scratch_buffers} unsaved scratch buffer{} {} text outside the manuscript.",
                    if dirty_scratch_buffers == 1 { "" } else { "s" },
                    if dirty_scratch_buffers == 1 {
                        "contains"
                    } else {
                        "contain"
                    }
                );
                if self.temporary_project {
                    format!(
                        "{scratch} Save Project does not insert scratch text into the manuscript. Keep Work retains its recovery copy; the temporary project has no permanent location."
                    )
                } else {
                    format!(
                        "{scratch} Save Project writes manuscript documents; scratch remains a separate session recovery buffer. Keep Work retains recoverable working state."
                    )
                }
            } else if self.temporary_project {
                "This temporary project has no permanent location. Keep Work retains it and recovery copies without an explicit Save."
                    .into()
            } else {
                "Quit Without Saving leaves project files unchanged. Keep Work retains recovery copies without an explicit Save.".into()
            };
        } else {
            self.project_transition.set_quit_requested(true);
        }
    }

    pub(super) fn enter_quit_scratch_resolution(&mut self, discard_project: bool) {
        self.mode = Some(if discard_project { 'j' } else { 'w' });
        self.prompt = QUIT_SCRATCH_RESOLUTION_PROMPT.into();
        let count = self.editor.dirty_scratch_buffer_count();
        self.message = format!(
            "{count} modified Scratch buffer{} remain outside the manuscript. Save each buffer to a file, discard its unsaved text explicitly, or cancel quitting.",
            if count == 1 { "" } else { "s" }
        );
    }

    pub(super) fn finish_quit_after_scratch_resolution(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        match self.mode {
            // The project draft was explicitly discarded before Scratch was
            // resolved. Restore its baseline if safe; on conflict, the helper
            // preserves disk versions and filters project recovery while still
            // allowing this explicit exit to complete.
            Some('j') => self.discard_project_for_exit(ScratchDiscardPolicy::Preserve),
            Some('w') => self.save_session()?,
            _ => return Err("quit scratch resolution lost its pending action".into()),
        }
        self.mode = None;
        self.prompt.clear();
        self.project_transition.set_quit_requested(true);
        Ok(true)
    }

    pub(super) fn finish_close_after_scratch_resolution(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(purpose) = self.project_transition.take_pending_project_browser() {
            if let Err(error) = self.discard_project_changes() {
                self.mode = None;
                self.prompt.clear();
                self.message = format!(
                    "Project remains open; changes could not be discarded safely, so the requested transition was cancelled: {error}"
                );
                return Ok(());
            }
            self.mode = None;
            self.prompt.clear();
            self.start_file_browser(purpose)?;
            self.message = "Project changes discarded · choose the requested destination or press Esc to remain in this project".into();
            return Ok(());
        }
        // Resolve independent Scratch before closing: a temporary project may
        // be removed immediately, taking its only session recovery with it.
        self.project_transition.set_discard_project_changes(true);
        if let Err(error) = self.discard_project_changes_with_scratch(ScratchDiscardPolicy::Discard)
        {
            let recovery = self.save_session_without_project_buffer_recovery();
            self.message = match recovery {
                Ok(()) => format!(
                    "Project changes could not be restored safely; external files were preserved. Closing after the Scratch decision: {error}"
                ),
                Err(session_error) => format!(
                    "Project changes could not be restored safely; external files were preserved. Session recovery was unavailable: {session_error}. Closing after the Scratch decision: {error}"
                ),
            };
        }
        self.mode = None;
        self.prompt.clear();
        if let Err(error) = self.request_project_close_after_confirmation() {
            self.message = format!("Project remains open; close did not complete: {error}");
        }
        Ok(())
    }

    /// Honour an explicit project discard by restoring the last saved
    /// baseline when storage can do so without overwriting an external edit.
    /// If conflict detection refuses restoration, preserve the current disk
    /// versions, clear this project's transient recovery where possible, and
    /// allow the explicit exit to continue instead of trapping the author.
    pub(super) fn discard_project_for_exit(&mut self, scratch_policy: ScratchDiscardPolicy) {
        self.project_transition.set_discard_project_changes(true);
        match self.discard_project_changes_with_scratch(scratch_policy) {
            Ok(()) => {}
            Err(error) => {
                let recovery = self.save_session_without_project_buffer_recovery();
                self.message = match recovery {
                    Ok(()) => format!(
                        "The saved project baseline could not be restored safely; no further project writes were made, and discarded manuscript recovery was cleared. Exit continues with existing disk versions preserved: {error}"
                    ),
                    Err(session_error) => format!(
                        "The saved project baseline could not be restored safely; no further project writes were made. Existing session recovery was preserved because its update failed. Exit continues with existing disk versions preserved: {error}; session update failed: {session_error}"
                    ),
                };
            }
        }
    }

    pub(super) fn clear_dirty_scratch_buffers(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let dirty = self.editor.dirty_buffer_ids();
        for id in dirty.iter().filter(|id| id.starts_with("scratch-buffer:")) {
            let buffer = self
                .editor
                .get_buffer(id)
                .ok_or("a modified Scratch buffer is no longer loaded")?;
            if buffer.named_path.is_some() {
                return Err("A named external text buffer has unsaved edits; save it or cancel before discarding".into());
            }
        }
        for id in dirty.iter().filter(|id| id.starts_with("scratch-buffer:")) {
            self.editor.clear_scratch_buffer(id);
            for pane in self
                .pane_states
                .panes_mut()
                .iter_mut()
                .filter(|pane| pane.source_key == *id)
            {
                pane.cursor = (0, 0);
                pane.scroll = 0;
                pane.editor_selection = None;
                pane.selection_anchor = None;
                pane.text_selection_anchor = None;
                pane.selection_key = None;
            }
        }
        Ok(())
    }

    pub(super) fn request_project_replacement_browser(
        &mut self,
        purpose: FileBrowserPurpose,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            return Err("finish the active writing challenge before changing projects".into());
        }
        if self.project_replacement_requires_confirmation()? {
            self.project_transition
                .set_pending_project_browser(Some(purpose));
            self.show_project_close_confirmation();
            self.prompt = "Save Current Project and Continue (s) · Discard Project Changes and Continue (d) · Cancel (Esc)".into();
            return Ok(());
        }
        self.start_file_browser(purpose)
    }

    pub(super) fn request_close_project(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            self.message =
                "Finish or save the active writing challenge before closing this project".into();
            return Ok(());
        }
        if self.pending_project_close_check.is_some() {
            self.message =
                "Project state inspection is still running; the project remains open".into();
            return Ok(());
        }
        // Unsaved editor buffers and temporary-project state are already known
        // in memory. Ask immediately in those cases; the filesystem and
        // SQLite integrity check runs separately so slow storage cannot freeze
        // keyboard input or strand the author in the close command.
        if self.editor.has_dirty_buffers()
            || (self.temporary_project && self.scratch_guard.is_none())
        {
            self.show_project_close_confirmation();
            return Ok(());
        }
        self.start_project_close_check()
    }

    pub(super) fn start_project_close_check(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let root = self.app.project_root().to_path_buf();
        let (sender, receiver) = mpsc::channel();
        let started = Instant::now();
        thread::Builder::new()
            .name("wide-project-close-inspection".into())
            .spawn(move || {
                #[cfg(debug_assertions)]
                if let Ok(delay) = env::var("WIDE_TEST_CLOSE_PREFLIGHT_DELAY_MS")
                    && let Ok(delay) = delay.parse::<u64>()
                {
                    thread::sleep(Duration::from_millis(delay));
                }
                let result = WriterApp::inspect_project_unsaved_changes_read_only(root)
                    .map_err(|error| error.to_string());
                let _ = sender.send(result);
            })?;
        self.pending_project_close_check = Some(PendingProjectCloseCheck {
            receiver,
            cancelled: false,
            started,
        });
        self.mode = Some('p');
        self.prompt = "Checking project state · Esc cancels · Ctrl+Q exits".into();
        self.message =
            "Checking saved files and project state without blocking the authoring workspace"
                .into();
        Ok(())
    }

    pub(super) fn poll_pending_project_close_check(&mut self) -> bool {
        let completion = self
            .pending_project_close_check
            .as_ref()
            .map(|pending| (pending.cancelled, pending.receiver.try_recv()));
        match completion {
            Some((cancelled, Ok(result))) => {
                let pending = self.pending_project_close_check.take();
                if cancelled {
                    return false;
                }
                if let Some(pending) = pending {
                    trace_backup_transition(
                        "project-close-preflight-finished",
                        self,
                        Some(pending.started.elapsed()),
                    );
                }
                self.mode = None;
                self.prompt.clear();
                match result {
                    Ok(true) => self.show_project_close_confirmation(),
                    Ok(false) => {
                        if let Err(error) = self.request_project_close_after_confirmation() {
                            self.message = format!("Project remains open: {error}");
                        }
                    }
                    Err(error) => {
                        self.mode = Some('e');
                        self.prompt = "X Close without save · Esc cancels · Ctrl+Q exits".into();
                        self.message = format!(
                            "Project state could not be checked safely; no project data were changed: {error}"
                        );
                    }
                }
                true
            }
            Some((true, Err(mpsc::TryRecvError::Empty))) => false,
            Some((true, Err(mpsc::TryRecvError::Disconnected))) => {
                self.pending_project_close_check = None;
                false
            }
            Some((false, Err(mpsc::TryRecvError::Disconnected))) => {
                self.pending_project_close_check = None;
                self.mode = Some('e');
                self.prompt = "X Close without save · Esc cancels · Ctrl+Q exits".into();
                self.message =
                    "Project state inspection ended unexpectedly; the project remains open".into();
                true
            }
            Some((false, Err(mpsc::TryRecvError::Empty))) | None => false,
        }
    }

    pub(super) fn cancel_project_close_check(&mut self) {
        if let Some(pending) = self.pending_project_close_check.as_mut() {
            pending.cancelled = true;
        }
        self.mode = None;
        self.prompt.clear();
        self.message = "Project close cancelled; the current project remains open".into();
    }

    pub(super) fn exit_during_project_close_check(&mut self) {
        if let Some(pending) = self.pending_project_close_check.as_mut() {
            pending.cancelled = true;
        }
        // This is an explicit user-selected exit path. Do not checkpoint or
        // run more project I/O after the user has asked to leave a storage
        // operation that may itself be blocked by the operating system.
        self.project_transition.set_discard_project_changes(true);
        self.project_transition.set_quit_requested(true);
        self.message =
            "Exiting without saving by explicit choice; existing project files are preserved"
                .into();
    }
    pub(super) fn request_project_close_after_confirmation(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor_preferences.backup_on_close
            && !self.temporary_project
            && !self.project_transition.discarding_project_changes()
        {
            self.mode = Some('z');
            self.prompt = "Verifying project backup before close · Esc cancels close".into();
            self.message =
                "A verified whole-project backup will be completed before this project closes"
                    .into();
            Ok(())
        } else {
            self.complete_project_close_transition()
        }
    }
    pub(super) fn complete_project_close_transition(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(target) = self.project_transition.take_pending_project_open() {
            let discarded_stage = is_staged_project(self.app.project_root())
                .then(|| self.app.project_root().to_owned());
            match self.switch_to_project(
                target.clone(),
                format!("Opened project: {}", target.display()),
            ) {
                Ok(()) => {
                    if let Some(path) = discarded_stage.as_deref() {
                        self.cleanup_closed_temporary_project(path);
                    }
                    Ok(())
                }
                Err(error) => {
                    self.message = format!(
                        "The current project remains open; the selected project could not be opened: {error}"
                    );
                    Ok(())
                }
            }
        } else {
            self.close_project_to_start_screen()
        }
    }

    pub(super) fn show_project_close_confirmation(&mut self) {
        self.menu = None;
        self.command_palette = None;
        self.help_panel = None;
        self.mode = Some('X');
        self.prompt = if self.temporary_project {
            "Save Project and Close (s) · Discard and Close (d) · Cancel (Esc)".into()
        } else {
            "Save and Close (s) · Close Without Saving (d) · Cancel (Esc)".into()
        };
        self.message = if self.temporary_project {
            "This temporary project will be removed when closed unless you save a permanent copy."
                .into()
        } else {
            "Close Without Saving leaves project files unchanged.".into()
        };
    }

    pub(super) fn close_project_to_start_screen(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_project_buffers()
            && !self.project_transition.discarding_project_changes()
        {
            return Err(
                "save or discard project document buffers before closing the project".into(),
            );
        }
        if self.active_challenge.is_some() {
            return Err(
                "finish or save the active writing challenge before closing the project".into(),
            );
        }
        trace_backup_transition("close-session-save-start", self, None);
        let close_session_started = Instant::now();
        if !self.project_transition.discarding_project_changes() {
            self.save_session()?;
        }
        trace_backup_transition(
            "close-session-save-finished",
            self,
            Some(close_session_started.elapsed()),
        );
        trace_backup_transition("close-start-project-create-start", self, None);
        let start_project_started = Instant::now();
        let discarded_stage =
            is_staged_project(self.app.project_root()).then(|| self.app.project_root().to_owned());
        let (sender, receiver) = mpsc::channel();
        let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        thread::Builder::new()
            .name("wide-start-screen-project".into())
            .spawn(move || {
                #[cfg(debug_assertions)]
                if let Ok(delay) = env::var("WIDE_TEST_CLOSE_START_SCREEN_DELAY_MS")
                    && let Ok(delay) = delay.parse::<u64>()
                {
                    thread::sleep(Duration::from_millis(delay));
                }
                if worker_cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                let result = (|| {
                    let scratch = tempfile::Builder::new()
                        .prefix("writers-ide-startup-")
                        .tempdir()
                        .map_err(|error| error.to_string())?;
                    let path = scratch.path().join("Temporary Start Project");
                    let app = WriterApp::create_project(&path, "Temporary Start Project")
                        .map_err(|error| error.to_string())?;
                    Ok((app, scratch))
                })();
                if worker_cancelled.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                let _ = sender.send(result);
            })?;
        self.pending_close_start_screen = Some(PendingCloseStartScreen {
            receiver,
            discarded_stage,
            started: start_project_started,
            cancelled,
        });
        self.help_panel = Some(HelpPanel {
            title: "Closing Project".into(),
            lines: vec![
                "Preparing a clean start screen…".into(),
                "Esc cancels closing and keeps the current project open.".into(),
                "Ctrl+Q exits WIDE while this preparation continues.".into(),
            ],
            scroll: 0,
        });
        self.message =
            "Project close requested · preparing the start screen in the background".into();
        Ok(())
    }

    pub(super) fn poll_pending_close_start_screen(&mut self) -> bool {
        let completion = self
            .pending_close_start_screen
            .as_ref()
            .map(|pending| pending.receiver.try_recv());
        match completion {
            Some(Ok(Ok((app, scratch)))) => {
                let pending = self
                    .pending_close_start_screen
                    .take()
                    .expect("the completed close task remains registered");
                trace_backup_transition(
                    "close-start-project-create-finished",
                    self,
                    Some(pending.started.elapsed()),
                );
                let tutorial_preferences_path = self.tutorial_preferences_path.clone();
                let last_file_browser_directory = self.last_file_browser_directory.clone();
                let tutorial_active = onboarding::load(&tutorial_preferences_path)
                    .ok()
                    .is_some_and(|preferences| preferences.active_tutorial.is_some());
                let mut next = Self::new(app, self.function_bindings.clone());
                next.temporary_project = true;
                next.scratch_guard = Some(scratch);
                next.recent_projects_path = self.recent_projects_path.clone();
                next.last_file_browser_directory = last_file_browser_directory;
                next.tutorial_preferences_path = tutorial_preferences_path;
                next.command_bindings = self.command_bindings.clone();
                next.context_command_bindings = self.context_command_bindings.clone();
                next.help_panel = Some(welcome_panel(tutorial_active));
                next.message = "Project closed · choose New Project, Open Project, Recent Projects, Import, or a tutorial".into();
                *self = next;
                if let Some(path) = pending.discarded_stage.as_deref() {
                    self.cleanup_closed_temporary_project(path);
                }
                true
            }
            Some(Ok(Err(error))) => {
                if let Some(pending) = self.pending_close_start_screen.as_ref() {
                    trace_backup_transition(
                        "close-start-project-create-failed",
                        self,
                        Some(pending.started.elapsed()),
                    );
                }
                self.pending_close_start_screen = None;
                self.help_panel = None;
                self.project_transition.set_discard_project_changes(false);
                self.message =
                    format!("Project remains open; WIDE could not prepare a start screen: {error}");
                true
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                if let Some(pending) = self.pending_close_start_screen.as_ref() {
                    trace_backup_transition(
                        "close-start-project-create-disconnected",
                        self,
                        Some(pending.started.elapsed()),
                    );
                }
                self.pending_close_start_screen = None;
                self.help_panel = None;
                self.project_transition.set_discard_project_changes(false);
                self.message =
                    "Project remains open; start-screen preparation ended unexpectedly".into();
                true
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => false,
        }
    }

    pub(super) fn cancel_pending_project_close(&mut self) {
        if let Some(pending) = self.pending_close_start_screen.as_ref() {
            pending
                .cancelled
                .store(true, std::sync::atomic::Ordering::Relaxed);
            trace_backup_transition(
                "close-start-project-create-cancelled",
                self,
                Some(pending.started.elapsed()),
            );
        }
        self.pending_close_start_screen = None;
        self.help_panel = None;
        self.project_transition.set_discard_project_changes(false);
        self.message = "Project close cancelled · the current project remains open".into();
    }

    pub(super) fn exit_while_project_close_pending(&mut self) {
        if let Some(pending) = self.pending_close_start_screen.as_ref() {
            pending
                .cancelled
                .store(true, std::sync::atomic::Ordering::Relaxed);
            trace_backup_transition(
                "close-start-project-create-abandoned-for-exit",
                self,
                Some(pending.started.elapsed()),
            );
        }
        self.pending_close_start_screen = None;
        self.help_panel = None;
        self.project_transition.set_discard_project_changes(true);
        self.project_transition.set_quit_requested(true);
        self.message = "Exiting WIDE; start-screen preparation was cancelled".into();
    }

    pub(super) fn cleanup_closed_temporary_project(&mut self, path: &Path) {
        if path == self.app.project_root() || !is_staged_project(path) {
            self.message
                .push_str(" · Temporary data cleanup stopped because its project identity changed");
        } else if let Err(error) = fs::remove_dir_all(path) {
            self.message.push_str(&format!(
                " · Temporary data could not be removed and remains recoverable at {}: {error}",
                path.display()
            ));
        } else if let Some(recent_path) = self.recent_projects_path.as_deref()
            && let Err(error) = forget_recent_project(recent_path, path)
        {
            self.message.push_str(&format!(
                " · Temporary project was discarded, but its Recent Projects entry could not be removed: {error}"
            ));
        }
    }
}

// Backup failure and in-progress cancellation choices for close/open flows.

pub(super) fn handle_backup_failure_key(state: &mut AppState, key: KeyEvent) -> bool {
    if state.prompt.starts_with("Backup is still running")
        && !matches!(key.code, KeyCode::Char('x' | 'X'))
    {
        if key.code == KeyCode::Esc {
            let opening_project = state.prompt.contains("Open Anyway");
            let closing_project = state.prompt.contains("Close Anyway");
            state.mode = None;
            state.prompt.clear();
            state.message = if opening_project {
                "Project open cancelled; the backup continues in the background".into()
            } else if closing_project {
                "Project close cancelled; the backup continues in the background".into()
            } else {
                "Exit cancelled; the backup continues in the background".into()
            };
        }
        // The worker has not completed, so Retry is not offered and cannot
        // start a second writer against the same project/destination.
        return false;
    }
    if state.prompt.starts_with("Creating required") {
        if key.code == KeyCode::Esc {
            let opening_project = state.prompt.contains("project-switch");
            let closing_project = state.prompt.contains("project-close");
            state.mode = None;
            state.prompt.clear();
            state.message = if opening_project {
                "Project switch cancelled; the current project remains open while the backup finishes"
                    .into()
            } else if closing_project {
                "Project close cancelled; the verified backup will finish in the background".into()
            } else {
                "Exit cancelled; the verified backup will finish in the background".into()
            };
        }
        return false;
    }

    let opening_project = state.prompt.contains("Open Anyway");
    let closing_project = state.prompt.contains("Close Anyway");
    let project_transition = opening_project || closing_project;
    match key.code {
        KeyCode::Esc => {
            state.mode = None;
            state.prompt.clear();
            state.message = if opening_project {
                "Project open cancelled; the current project remains open after backup failure"
                    .into()
            } else if closing_project {
                "Project close cancelled; the project remains open after backup failure".into()
            } else {
                "Exit cancelled; the project remains open after backup failure".into()
            };
        }
        KeyCode::Char('r' | 'R') => {
            state.mode = None;
            state.prompt.clear();
            state.message = "Retrying the required whole-project backup…".into();
        }
        KeyCode::Char('x' | 'X') => {
            state.mode = None;
            state.prompt.clear();
            if opening_project {
                state.message =
                    "Opening the selected project without a verified backup by explicit choice"
                        .into();
            } else if closing_project {
                state.message =
                    "Closing project without a verified backup by explicit choice".into();
                state.project_transition.set_discard_project_changes(true);
            } else {
                state.project_transition.set_discard_project_changes(true);
                state.project_transition.set_quit_requested(true);
                state.message = "Exiting without the requested backup by explicit choice".into();
                return !project_transition;
            }
        }
        _ => {}
    }
    false
}
