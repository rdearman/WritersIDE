//! Author-visible plugin command, configuration, and permission dialogues.

use std::collections::BTreeSet;

use story_plugin_host::{PermissionRequest, PluginParameter};

#[derive(Clone, Debug, Default)]
pub(super) struct PluginCommandUiState {
    host_error: Option<String>,
    permission_review: Option<PluginPermissionReview>,
    command_choices: Vec<PluginCommandChoice>,
    parameter_dialog: Option<PluginParameterDialog>,
    shortcut_dialog: Option<PluginShortcutDialog>,
}

impl PluginCommandUiState {
    pub(super) fn with_host_error(host_error: Option<String>) -> Self {
        Self {
            host_error,
            ..Self::default()
        }
    }

    pub(super) fn host_error(&self) -> Option<&str> {
        self.host_error.as_deref()
    }
    pub(super) fn permission_review(&self) -> Option<&PluginPermissionReview> {
        self.permission_review.as_ref()
    }
    pub(super) fn permission_review_mut(&mut self) -> Option<&mut PluginPermissionReview> {
        self.permission_review.as_mut()
    }
    pub(super) fn set_permission_review(&mut self, review: PluginPermissionReview) {
        self.permission_review = Some(review);
    }
    pub(super) fn take_permission_review(&mut self) -> Option<PluginPermissionReview> {
        self.permission_review.take()
    }
    pub(super) fn clear_permission_review(&mut self) {
        self.permission_review = None;
    }

    pub(super) fn command_choices(&self) -> &[PluginCommandChoice] {
        &self.command_choices
    }
    pub(super) fn set_command_choices(&mut self, choices: Vec<PluginCommandChoice>) {
        self.command_choices = choices;
    }
    pub(super) fn clear_command_choices(&mut self) {
        self.command_choices.clear();
    }

    pub(super) fn parameter_dialog(&self) -> Option<&PluginParameterDialog> {
        self.parameter_dialog.as_ref()
    }
    pub(super) fn set_parameter_dialog(&mut self, dialog: PluginParameterDialog) {
        self.parameter_dialog = Some(dialog);
    }
    pub(super) fn take_parameter_dialog(&mut self) -> Option<PluginParameterDialog> {
        self.parameter_dialog.take()
    }
    pub(super) fn clear_parameter_dialog(&mut self) {
        self.parameter_dialog = None;
    }

    pub(super) fn shortcut_dialog(&self) -> Option<&PluginShortcutDialog> {
        self.shortcut_dialog.as_ref()
    }
    pub(super) fn set_shortcut_dialog(&mut self, dialog: PluginShortcutDialog) {
        self.shortcut_dialog = Some(dialog);
    }
    pub(super) fn take_shortcut_dialog(&mut self) -> Option<PluginShortcutDialog> {
        self.shortcut_dialog.take()
    }
    pub(super) fn clear_shortcut_dialog(&mut self) {
        self.shortcut_dialog = None;
    }
}

#[derive(Clone, Debug)]
pub(super) struct PluginPermissionReview {
    pub(super) plugin_id: String,
    pub(super) permissions: Vec<PermissionRequest>,
    pub(super) approved: BTreeSet<PermissionRequest>,
    pub(super) trust_unsandboxed: bool,
    pub(super) selected: usize,
}

#[derive(Clone, Debug)]
pub(super) struct PluginCommandChoice {
    pub(super) plugin_id: String,
    pub(super) command_id: String,
    pub(super) label: String,
    pub(super) context: String,
    pub(super) menu: Option<String>,
    pub(super) parameters: Vec<PluginParameter>,
    pub(super) requires: Vec<String>,
    pub(super) terminal_access: bool,
    pub(super) shortcuts: Vec<String>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginParameterDialog {
    pub(super) choice: PluginCommandChoice,
    pub(super) values: Vec<serde_json::Value>,
    pub(super) selected: usize,
    pub(super) edit_buffer: Option<String>,
    pub(super) configure: bool,
    pub(super) local_ai_model: bool,
}

#[derive(Clone, Debug)]
pub(super) struct PluginShortcutDialog {
    pub(super) plugin_id: String,
    pub(super) choices: Vec<PluginCommandChoice>,
    pub(super) selected: usize,
    pub(super) capturing: bool,
}
