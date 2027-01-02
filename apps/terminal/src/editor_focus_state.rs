//! Focused-editor presentation mode owned by the editor workspace.

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct EditorFocusState {
    enabled: bool,
}

impl EditorFocusState {
    pub(super) const fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub(super) const fn is_enabled(self) -> bool {
        self.enabled
    }

    pub(super) fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub(super) fn toggle(&mut self) -> bool {
        self.enabled = !self.enabled;
        self.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::EditorFocusState;

    #[test]
    fn focus_mode_changes_only_through_owner_operations() {
        let mut state = EditorFocusState::default();
        assert!(!state.is_enabled());
        assert!(state.toggle());
        state.set_enabled(false);
        assert!(!state.is_enabled());
    }
}
