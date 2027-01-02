//! Transient key-sequence and shortcut-manager interaction state.

use std::time::Instant;

use crossterm::event::KeyEvent;

#[derive(Clone, Debug, Default)]
pub(super) struct KeybindingInteractionState {
    pending_sequence: Option<PendingCommandSequence>,
    manager: Option<KeybindingManagerState>,
}

impl KeybindingInteractionState {
    pub(super) fn pending_sequence(&self) -> Option<&PendingCommandSequence> {
        self.pending_sequence.as_ref()
    }

    #[cfg(test)]
    pub(super) fn pending_sequence_mut(&mut self) -> Option<&mut PendingCommandSequence> {
        self.pending_sequence.as_mut()
    }

    pub(super) fn set_pending_sequence(&mut self, sequence: PendingCommandSequence) {
        self.pending_sequence = Some(sequence);
    }

    pub(super) fn take_pending_sequence(&mut self) -> Option<PendingCommandSequence> {
        self.pending_sequence.take()
    }

    pub(super) fn clear_pending_sequence(&mut self) {
        self.pending_sequence = None;
    }

    pub(super) fn manager(&self) -> Option<&KeybindingManagerState> {
        self.manager.as_ref()
    }

    #[cfg(test)]
    pub(super) fn manager_mut(&mut self) -> Option<&mut KeybindingManagerState> {
        self.manager.as_mut()
    }

    pub(super) fn set_manager(&mut self, manager: KeybindingManagerState) {
        self.manager = Some(manager);
    }

    pub(super) fn take_manager(&mut self) -> Option<KeybindingManagerState> {
        self.manager.take()
    }

    pub(super) fn clear_manager(&mut self) {
        self.manager = None;
    }

    pub(super) fn manager_is_open(&self) -> bool {
        self.manager.is_some()
    }
}

#[derive(Clone, Debug)]
pub(super) struct PendingCommandSequence {
    pub(super) context: String,
    pub(super) sequence: Vec<KeyEvent>,
    pub(super) started: Instant,
}

#[derive(Clone, Debug)]
pub(super) struct KeybindingManagerState {
    pub(super) selected: usize,
    pub(super) context_index: usize,
    pub(super) user_scope: bool,
    pub(super) filter: String,
    pub(super) filtering: bool,
    pub(super) capture_command_id: Option<String>,
    pub(super) capture_sequence: Vec<KeyEvent>,
    pub(super) pending_capture: Option<(String, String)>,
    pub(super) confirm_reset_all: bool,
}
