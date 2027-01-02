//! Editor automation settings and in-session macro recording state.

use std::collections::BTreeMap;

use super::TextExpansionConfig;
use story_core::EditMacroOp;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct RecordedCommand {
    pub(super) command_id: String,
    pub(super) invocation: String,
}

#[derive(Clone, Debug, Default)]
pub(super) struct EditorAutomationState {
    registers: BTreeMap<String, String>,
    macros: BTreeMap<String, Vec<EditMacroOp>>,
    recording_macro: Option<(String, Vec<EditMacroOp>)>,
    command_macros: BTreeMap<String, Vec<RecordedCommand>>,
    recording_command_macro: Option<(String, Vec<RecordedCommand>)>,
    text_expansion: TextExpansionConfig,
    user_text_expansion: TextExpansionConfig,
}

impl EditorAutomationState {
    pub(super) fn new(
        registers: BTreeMap<String, String>,
        macros: BTreeMap<String, Vec<EditMacroOp>>,
        command_macros: BTreeMap<String, Vec<RecordedCommand>>,
        recording_command_macro: Option<(String, Vec<RecordedCommand>)>,
        text_expansion: TextExpansionConfig,
        user_text_expansion: TextExpansionConfig,
    ) -> Self {
        Self {
            registers,
            macros,
            command_macros,
            recording_command_macro,
            text_expansion,
            user_text_expansion,
            ..Self::default()
        }
    }

    pub(super) fn registers(&self) -> &BTreeMap<String, String> {
        &self.registers
    }
    pub(super) fn registers_mut(&mut self) -> &mut BTreeMap<String, String> {
        &mut self.registers
    }
    pub(super) fn macros(&self) -> &BTreeMap<String, Vec<EditMacroOp>> {
        &self.macros
    }
    pub(super) fn macros_mut(&mut self) -> &mut BTreeMap<String, Vec<EditMacroOp>> {
        &mut self.macros
    }
    pub(super) fn recording_macro(&self) -> Option<&(String, Vec<EditMacroOp>)> {
        self.recording_macro.as_ref()
    }
    pub(super) fn recording_macro_mut(&mut self) -> Option<&mut (String, Vec<EditMacroOp>)> {
        self.recording_macro.as_mut()
    }
    pub(super) fn set_recording_macro(&mut self, value: Option<(String, Vec<EditMacroOp>)>) {
        self.recording_macro = value;
    }
    pub(super) fn take_recording_macro(&mut self) -> Option<(String, Vec<EditMacroOp>)> {
        self.recording_macro.take()
    }

    pub(super) fn command_macros(&self) -> &BTreeMap<String, Vec<RecordedCommand>> {
        &self.command_macros
    }
    pub(super) fn command_macros_mut(&mut self) -> &mut BTreeMap<String, Vec<RecordedCommand>> {
        &mut self.command_macros
    }
    pub(super) fn recording_command_macro(&self) -> Option<&(String, Vec<RecordedCommand>)> {
        self.recording_command_macro.as_ref()
    }
    pub(super) fn recording_command_macro_mut(
        &mut self,
    ) -> Option<&mut (String, Vec<RecordedCommand>)> {
        self.recording_command_macro.as_mut()
    }
    pub(super) fn set_recording_command_macro(
        &mut self,
        value: Option<(String, Vec<RecordedCommand>)>,
    ) {
        self.recording_command_macro = value;
    }
    pub(super) fn take_recording_command_macro(
        &mut self,
    ) -> Option<(String, Vec<RecordedCommand>)> {
        self.recording_command_macro.take()
    }

    pub(super) fn text_expansion(&self) -> &TextExpansionConfig {
        &self.text_expansion
    }
    pub(super) fn text_expansion_mut(&mut self) -> &mut TextExpansionConfig {
        &mut self.text_expansion
    }
    pub(super) fn user_text_expansion(&self) -> &TextExpansionConfig {
        &self.user_text_expansion
    }
    pub(super) fn user_text_expansion_mut(&mut self) -> &mut TextExpansionConfig {
        &mut self.user_text_expansion
    }
}
