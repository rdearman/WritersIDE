//! Lifecycle owner for the interactive Scrivener import wizard.

use super::ScrivenerImportWizard;

#[derive(Default)]
pub(super) struct ScrivenerImportState {
    wizard: Option<ScrivenerImportWizard>,
}

impl ScrivenerImportState {
    pub(super) fn is_open(&self) -> bool {
        self.wizard.is_some()
    }

    pub(super) fn current(&self) -> Option<&ScrivenerImportWizard> {
        self.wizard.as_ref()
    }

    pub(super) fn current_mut(&mut self) -> Option<&mut ScrivenerImportWizard> {
        self.wizard.as_mut()
    }

    pub(super) fn start(&mut self, wizard: ScrivenerImportWizard) {
        self.wizard = Some(wizard);
    }

    pub(super) fn clear(&mut self) {
        self.wizard = None;
    }
}
