//! Ownership for the Unicode inspection, policy and paste-review dialogues.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum UnicodeInspectionScope {
    CurrentDocument,
    SelectedBranch,
    EntireManuscript,
}

#[derive(Clone, Debug)]
pub(super) struct UnicodeScopePicker {
    pub(super) choices: Vec<UnicodeInspectionScope>,
    pub(super) selected: usize,
}

#[derive(Clone, Debug)]
pub(super) enum UnicodePolicyDialogStage {
    Scope,
    Policy { language: Option<String> },
}

#[derive(Clone, Debug)]
pub(super) struct UnicodePolicyDialog {
    pub(super) policy: story_core::unicode_hygiene::UnicodeHygienePolicy,
    pub(super) languages: Vec<String>,
    pub(super) stage: UnicodePolicyDialogStage,
    pub(super) selected: usize,
}

#[derive(Clone, Debug)]
pub(super) struct UnicodePasteReview {
    pub(super) source_text: String,
    pub(super) safe_text: Option<String>,
    pub(super) findings: Vec<story_core::unicode_hygiene::UnicodeHygieneFinding>,
    pub(super) selected: usize,
    pub(super) success_message: String,
    pub(super) source_editor: String,
    pub(super) buffer_id: String,
    pub(super) cursor: (usize, usize),
}

#[derive(Default)]
pub(super) struct UnicodeDialogState {
    scope_picker: Option<UnicodeScopePicker>,
    policy_dialog: Option<UnicodePolicyDialog>,
    paste_review: Option<UnicodePasteReview>,
}

impl UnicodeDialogState {
    pub(super) fn scope_picker(&self) -> Option<&UnicodeScopePicker> {
        self.scope_picker.as_ref()
    }

    pub(super) fn scope_picker_mut(&mut self) -> Option<&mut UnicodeScopePicker> {
        self.scope_picker.as_mut()
    }

    pub(super) fn set_scope_picker(&mut self, picker: UnicodeScopePicker) {
        self.scope_picker = Some(picker);
    }

    pub(super) fn clear_scope_picker(&mut self) {
        self.scope_picker = None;
    }

    pub(super) fn policy_dialog(&self) -> Option<&UnicodePolicyDialog> {
        self.policy_dialog.as_ref()
    }

    pub(super) fn take_policy_dialog(&mut self) -> Option<UnicodePolicyDialog> {
        self.policy_dialog.take()
    }

    pub(super) fn set_policy_dialog(&mut self, dialog: UnicodePolicyDialog) {
        self.policy_dialog = Some(dialog);
    }

    pub(super) fn paste_review(&self) -> Option<&UnicodePasteReview> {
        self.paste_review.as_ref()
    }

    pub(super) fn take_paste_review(&mut self) -> Option<UnicodePasteReview> {
        self.paste_review.take()
    }

    pub(super) fn set_paste_review(&mut self, review: UnicodePasteReview) {
        self.paste_review = Some(review);
    }
}

#[cfg(test)]
mod tests {
    use super::{UnicodeDialogState, UnicodeInspectionScope, UnicodeScopePicker};

    #[test]
    fn unicode_dialog_state_keeps_scope_lifecycle_inside_owner() {
        let mut state = UnicodeDialogState::default();
        assert!(state.scope_picker().is_none());
        state.set_scope_picker(UnicodeScopePicker {
            choices: vec![
                UnicodeInspectionScope::CurrentDocument,
                UnicodeInspectionScope::SelectedBranch,
                UnicodeInspectionScope::EntireManuscript,
            ],
            selected: 0,
        });
        assert_eq!(
            state.scope_picker().map(|picker| picker.choices.len()),
            Some(3)
        );
        state.scope_picker_mut().unwrap().selected = 2;
        assert_eq!(state.scope_picker().unwrap().selected, 2);
        state.clear_scope_picker();
        assert!(state.scope_picker().is_none());
    }
}
