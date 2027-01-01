//! Pending close, quit and project-open transition state.

use super::{FileBrowserPurpose, WriterApp};
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct ProjectTransitionState {
    quit_requested: bool,
    discard_project_changes: bool,
    quit_after_save: bool,
    close_after_save: bool,
    pending_project_open: Option<PathBuf>,
    pending_project_browser: Option<FileBrowserPurpose>,
    pending_close_check: Option<PendingProjectCloseCheck>,
    pending_start_screen: Option<PendingCloseStartScreen>,
}

struct PendingProjectCloseCheck {
    receiver: mpsc::Receiver<Result<bool, String>>,
    cancelled: bool,
    started: Instant,
}

struct PendingCloseStartScreen {
    receiver: mpsc::Receiver<Result<(WriterApp, tempfile::TempDir), String>>,
    discarded_stage: Option<PathBuf>,
    started: Instant,
    cancelled: Arc<AtomicBool>,
}

pub(super) enum ProjectCloseCheckPoll {
    Pending,
    Cancelled,
    Finished {
        elapsed: Duration,
        result: Result<bool, String>,
    },
    Disconnected {
        cancelled: bool,
        elapsed: Duration,
    },
}

pub(super) enum CloseStartScreenFailure {
    ProjectCreation(String),
    Disconnected,
}

pub(super) enum CloseStartScreenPoll {
    Pending,
    Ready {
        elapsed: Duration,
        app: WriterApp,
        scratch: tempfile::TempDir,
        discarded_stage: Option<PathBuf>,
    },
    Failed {
        elapsed: Duration,
        failure: CloseStartScreenFailure,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_requests_are_consumed_by_the_transition_owner() {
        let mut state = ProjectTransitionState::default();
        let target = PathBuf::from("/tmp/next-project");

        state.set_pending_project_open(Some(target.clone()));
        assert!(state.has_pending_project_open());
        assert_eq!(state.pending_project_open(), Some(target.as_path()));
        assert_eq!(state.take_pending_project_open(), Some(target));
        assert!(!state.has_pending_project_open());

        state.set_quit_requested(true);
        assert!(state.quit_requested());
        assert!(state.take_quit_requested());
        assert!(!state.quit_requested());
    }

    #[test]
    fn pending_project_browser_is_consumed_only_by_the_transition_owner() {
        let mut state = ProjectTransitionState::default();
        assert!(!state.has_pending_project_browser());

        state.set_pending_project_browser(Some(FileBrowserPurpose::OpenProject));

        assert_eq!(
            state.pending_project_browser(),
            Some(FileBrowserPurpose::OpenProject)
        );
        assert_eq!(
            state.take_pending_project_browser(),
            Some(FileBrowserPurpose::OpenProject)
        );
        assert!(!state.has_pending_project_browser());
    }

    #[test]
    fn project_close_check_keeps_cancellation_and_completion_with_its_owner() {
        let (sender, receiver) = mpsc::channel();
        let mut state = ProjectTransitionState::default();
        state.start_project_close_check(receiver, Instant::now());
        assert!(state.project_close_check_pending());
        assert!(matches!(
            state.poll_project_close_check(),
            ProjectCloseCheckPoll::Pending
        ));
        state.cancel_project_close_check();
        sender.send(Ok(true)).unwrap();
        assert!(matches!(
            state.poll_project_close_check(),
            ProjectCloseCheckPoll::Cancelled
        ));
        assert!(!state.project_close_check_pending());
    }

    #[test]
    fn close_start_screen_cancellation_is_owned_and_discards_the_pending_task() {
        let (sender, receiver) = mpsc::channel();
        let cancelled = Arc::new(AtomicBool::new(false));
        let mut state = ProjectTransitionState::default();
        state.start_close_start_screen(receiver, None, Instant::now(), Arc::clone(&cancelled));

        assert!(state.close_start_screen_pending());
        assert!(state.cancel_close_start_screen().is_some());
        assert!(cancelled.load(Ordering::Relaxed));
        assert!(!state.close_start_screen_pending());
        drop(sender);
    }

    #[test]
    fn close_start_screen_owner_distinguishes_creation_failure_and_disconnect() {
        let (sender, receiver) = mpsc::channel();
        let mut state = ProjectTransitionState::default();
        state.start_close_start_screen(
            receiver,
            None,
            Instant::now(),
            Arc::new(AtomicBool::new(false)),
        );
        sender.send(Err("synthetic create failure".into())).unwrap();
        assert!(matches!(
            state.poll_close_start_screen(),
            CloseStartScreenPoll::Failed {
                failure: CloseStartScreenFailure::ProjectCreation(message),
                ..
            } if message == "synthetic create failure"
        ));

        let (sender, receiver) = mpsc::channel();
        state.start_close_start_screen(
            receiver,
            None,
            Instant::now(),
            Arc::new(AtomicBool::new(false)),
        );
        drop(sender);
        assert!(matches!(
            state.poll_close_start_screen(),
            CloseStartScreenPoll::Failed {
                failure: CloseStartScreenFailure::Disconnected,
                ..
            }
        ));
    }
}

impl ProjectTransitionState {
    pub(super) fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    pub(super) fn set_quit_requested(&mut self, requested: bool) {
        self.quit_requested = requested;
    }

    pub(super) fn take_quit_requested(&mut self) -> bool {
        std::mem::take(&mut self.quit_requested)
    }

    pub(super) fn discarding_project_changes(&self) -> bool {
        self.discard_project_changes
    }

    pub(super) fn set_discard_project_changes(&mut self, discard: bool) {
        self.discard_project_changes = discard;
    }

    pub(super) fn quit_after_save(&self) -> bool {
        self.quit_after_save
    }

    pub(super) fn set_quit_after_save(&mut self, quit: bool) {
        self.quit_after_save = quit;
    }

    pub(super) fn close_after_save(&self) -> bool {
        self.close_after_save
    }

    pub(super) fn set_close_after_save(&mut self, close: bool) {
        self.close_after_save = close;
    }

    #[cfg(test)]
    pub(super) fn pending_project_open(&self) -> Option<&Path> {
        self.pending_project_open.as_deref()
    }

    pub(super) fn pending_project_open_cloned(&self) -> Option<PathBuf> {
        self.pending_project_open.clone()
    }

    pub(super) fn has_pending_project_open(&self) -> bool {
        self.pending_project_open.is_some()
    }

    pub(super) fn set_pending_project_open(&mut self, path: Option<PathBuf>) {
        self.pending_project_open = path;
    }

    pub(super) fn take_pending_project_open(&mut self) -> Option<PathBuf> {
        self.pending_project_open.take()
    }

    pub(super) fn pending_project_browser(&self) -> Option<FileBrowserPurpose> {
        self.pending_project_browser
    }

    pub(super) fn has_pending_project_browser(&self) -> bool {
        self.pending_project_browser.is_some()
    }

    pub(super) fn set_pending_project_browser(&mut self, purpose: Option<FileBrowserPurpose>) {
        self.pending_project_browser = purpose;
    }

    pub(super) fn take_pending_project_browser(&mut self) -> Option<FileBrowserPurpose> {
        self.pending_project_browser.take()
    }

    pub(super) fn project_close_check_pending(&self) -> bool {
        self.pending_close_check.is_some()
    }

    pub(super) fn close_check_accepts_input(&self) -> bool {
        self.pending_close_check
            .as_ref()
            .is_some_and(|pending| !pending.cancelled)
    }

    pub(super) fn start_project_close_check(
        &mut self,
        receiver: mpsc::Receiver<Result<bool, String>>,
        started: Instant,
    ) {
        self.pending_close_check = Some(PendingProjectCloseCheck {
            receiver,
            cancelled: false,
            started,
        });
    }

    pub(super) fn cancel_project_close_check(&mut self) {
        if let Some(pending) = self.pending_close_check.as_mut() {
            pending.cancelled = true;
        }
    }

    pub(super) fn poll_project_close_check(&mut self) -> ProjectCloseCheckPoll {
        let Some(pending) = self.pending_close_check.as_ref() else {
            return ProjectCloseCheckPoll::Pending;
        };
        let cancelled = pending.cancelled;
        match pending.receiver.try_recv() {
            Ok(result) => {
                let pending = self
                    .pending_close_check
                    .take()
                    .expect("the completed close check remains registered");
                if cancelled {
                    ProjectCloseCheckPoll::Cancelled
                } else {
                    ProjectCloseCheckPoll::Finished {
                        elapsed: pending.started.elapsed(),
                        result,
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => ProjectCloseCheckPoll::Pending,
            Err(mpsc::TryRecvError::Disconnected) => {
                let pending = self
                    .pending_close_check
                    .take()
                    .expect("the disconnected close check remains registered");
                ProjectCloseCheckPoll::Disconnected {
                    cancelled,
                    elapsed: pending.started.elapsed(),
                }
            }
        }
    }

    pub(super) fn close_start_screen_pending(&self) -> bool {
        self.pending_start_screen.is_some()
    }

    pub(super) fn start_close_start_screen(
        &mut self,
        receiver: mpsc::Receiver<Result<(WriterApp, tempfile::TempDir), String>>,
        discarded_stage: Option<PathBuf>,
        started: Instant,
        cancelled: Arc<AtomicBool>,
    ) {
        self.pending_start_screen = Some(PendingCloseStartScreen {
            receiver,
            discarded_stage,
            started,
            cancelled,
        });
    }

    pub(super) fn poll_close_start_screen(&mut self) -> CloseStartScreenPoll {
        let Some(pending) = self.pending_start_screen.as_ref() else {
            return CloseStartScreenPoll::Pending;
        };
        match pending.receiver.try_recv() {
            Ok(Ok((app, scratch))) => {
                let pending = self
                    .pending_start_screen
                    .take()
                    .expect("completed start-screen task remains registered");
                CloseStartScreenPoll::Ready {
                    elapsed: pending.started.elapsed(),
                    app,
                    scratch,
                    discarded_stage: pending.discarded_stage,
                }
            }
            Ok(Err(error)) => {
                let pending = self
                    .pending_start_screen
                    .take()
                    .expect("failed start-screen task remains registered");
                CloseStartScreenPoll::Failed {
                    elapsed: pending.started.elapsed(),
                    failure: CloseStartScreenFailure::ProjectCreation(error),
                }
            }
            Err(mpsc::TryRecvError::Empty) => CloseStartScreenPoll::Pending,
            Err(mpsc::TryRecvError::Disconnected) => {
                let pending = self
                    .pending_start_screen
                    .take()
                    .expect("disconnected start-screen task remains registered");
                CloseStartScreenPoll::Failed {
                    elapsed: pending.started.elapsed(),
                    failure: CloseStartScreenFailure::Disconnected,
                }
            }
        }
    }

    pub(super) fn cancel_close_start_screen(&mut self) -> Option<Duration> {
        let pending = self.pending_start_screen.take()?;
        pending.cancelled.store(true, Ordering::Relaxed);
        Some(pending.started.elapsed())
    }
}
