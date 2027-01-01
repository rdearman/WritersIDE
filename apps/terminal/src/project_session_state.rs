//! Project-local lifecycle state that outlives an individual close/open action.

#[derive(Default)]
pub(super) struct ProjectSessionState {
    temporary: bool,
    persistence_failed: bool,
    /// Outer `None` means not yet observed; inner `None` means the session
    /// file was observed absent.
    session_revision: Option<Option<String>>,
    scratch_guard: Option<tempfile::TempDir>,
}

impl ProjectSessionState {
    pub(super) fn is_temporary(&self) -> bool {
        self.temporary
    }

    pub(super) fn set_temporary(&mut self, temporary: bool) {
        self.temporary = temporary;
    }

    pub(super) fn persistence_failed(&self) -> bool {
        self.persistence_failed
    }

    pub(super) fn set_persistence_failed(&mut self, failed: bool) {
        self.persistence_failed = failed;
    }

    pub(super) fn session_revision(&self) -> Option<Option<&str>> {
        self.session_revision
            .as_ref()
            .map(|revision| revision.as_deref())
    }

    pub(super) fn set_session_revision(&mut self, revision: Option<Option<String>>) {
        self.session_revision = revision;
    }

    pub(super) fn has_scratch_guard(&self) -> bool {
        self.scratch_guard.is_some()
    }

    pub(super) fn set_scratch_guard(&mut self, guard: Option<tempfile::TempDir>) {
        self.scratch_guard = guard;
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectSessionState;

    #[test]
    fn session_revision_distinguishes_unobserved_missing_and_present() {
        let mut state = ProjectSessionState::default();
        assert_eq!(state.session_revision(), None);
        state.set_session_revision(Some(None));
        assert_eq!(state.session_revision(), Some(None));
        state.set_session_revision(Some(Some("revision".into())));
        assert_eq!(state.session_revision(), Some(Some("revision")));
    }
}
