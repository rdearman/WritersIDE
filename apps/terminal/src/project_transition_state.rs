//! Pending close, quit and project-open transition state.

use super::FileBrowserPurpose;
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;

#[derive(Clone, Debug, Default)]
pub(super) struct ProjectTransitionState {
    quit_requested: bool,
    discard_project_changes: bool,
    quit_after_save: bool,
    close_after_save: bool,
    pending_project_open: Option<PathBuf>,
    pending_project_browser: Option<FileBrowserPurpose>,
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
}
