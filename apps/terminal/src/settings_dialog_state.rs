//! Modal editing state for project and editor settings.

use super::{EditorPreferences, GrammarProviderDialog};
use story_core::ManuscriptStatusDefinition;

#[derive(Clone, Debug, Default)]
pub(super) struct SettingsDialogState {
    editor_preferences: Option<EditorPreferencesDialog>,
    grammar_provider: Option<GrammarProviderDialog>,
    manuscript_status: Option<ManuscriptStatusSettings>,
}

impl SettingsDialogState {
    pub(super) fn editor_preferences(&self) -> Option<&EditorPreferencesDialog> {
        self.editor_preferences.as_ref()
    }

    pub(super) fn editor_preferences_mut(&mut self) -> Option<&mut EditorPreferencesDialog> {
        self.editor_preferences.as_mut()
    }

    pub(super) fn set_editor_preferences(&mut self, dialog: EditorPreferencesDialog) {
        self.editor_preferences = Some(dialog);
    }

    pub(super) fn take_editor_preferences(&mut self) -> Option<EditorPreferencesDialog> {
        self.editor_preferences.take()
    }

    pub(super) fn grammar_provider(&self) -> Option<&GrammarProviderDialog> {
        self.grammar_provider.as_ref()
    }

    #[cfg(test)]
    pub(super) fn grammar_provider_mut(&mut self) -> Option<&mut GrammarProviderDialog> {
        self.grammar_provider.as_mut()
    }

    pub(super) fn set_grammar_provider(&mut self, dialog: GrammarProviderDialog) {
        self.grammar_provider = Some(dialog);
    }

    pub(super) fn take_grammar_provider(&mut self) -> Option<GrammarProviderDialog> {
        self.grammar_provider.take()
    }

    pub(super) fn manuscript_status(&self) -> Option<&ManuscriptStatusSettings> {
        self.manuscript_status.as_ref()
    }

    pub(super) fn manuscript_status_mut(&mut self) -> Option<&mut ManuscriptStatusSettings> {
        self.manuscript_status.as_mut()
    }

    pub(super) fn set_manuscript_status(&mut self, settings: ManuscriptStatusSettings) {
        self.manuscript_status = Some(settings);
    }

    pub(super) fn clear_manuscript_status(&mut self) {
        self.manuscript_status = None;
    }
}

#[derive(Clone, Debug)]
pub(super) struct EditorPreferencesDialog {
    pub(super) staged: EditorPreferences,
    pub(super) selected: usize,
    pub(super) editing_custom_date: bool,
    pub(super) editing_backup_destination: bool,
    pub(super) backup_destination_cursor: usize,
}

#[derive(Clone, Debug)]
pub(super) struct ManuscriptStatusSettings {
    pub(super) definitions: Vec<ManuscriptStatusDefinition>,
    pub(super) selected: usize,
    pub(super) editing_label: bool,
    pub(super) adding_status: bool,
    pub(super) new_status_label: String,
}
