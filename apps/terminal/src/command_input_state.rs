//! Owns temporary command-input protections and multiline field edit history.

#[derive(Clone, Debug, Default)]
pub(super) struct CommandInputState {
    history: PromptEditHistory,
    hidden_command_prefix_len: Option<usize>,
}

impl CommandInputState {
    pub(super) fn begin_edit(&mut self, text: &str) {
        self.history.begin_if_needed(text);
    }

    pub(super) fn record_edit(&mut self, before: String, after: &str) {
        self.history.record(before, after);
    }

    pub(super) fn undo_edit(&mut self, current: &str) -> Option<String> {
        self.history.undo(current)
    }

    pub(super) fn redo_edit(&mut self, current: &str) -> Option<String> {
        self.history.redo(current)
    }

    pub(super) fn finish_edit(&mut self) {
        self.history.finish();
    }

    pub(super) fn hide_command_prefix(&mut self, prompt: &str) {
        self.hidden_command_prefix_len = Some(prompt.len());
    }

    pub(super) fn clear_hidden_command_prefix(&mut self) {
        self.hidden_command_prefix_len = None;
    }

    pub(super) fn visible_prompt<'a>(&self, prompt: &'a str) -> &'a str {
        self.hidden_command_prefix_len
            .and_then(|prefix_len| prompt.get(prefix_len..))
            .unwrap_or(prompt)
    }

    pub(super) fn has_hidden_command_prefix(&self) -> bool {
        self.hidden_command_prefix_len.is_some()
    }

    pub(super) fn can_backspace(&self, prompt: &str) -> bool {
        prompt.len() > self.hidden_command_prefix_len.unwrap_or(0)
    }
}

#[derive(Clone, Debug, Default)]
struct PromptEditHistory {
    scope: Option<String>,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl PromptEditHistory {
    fn begin_if_needed(&mut self, text: &str) {
        if self.scope.is_none() {
            self.scope = Some(text.to_owned());
            self.undo.clear();
            self.redo.clear();
        }
    }

    fn record(&mut self, before: String, after: &str) {
        if self.scope.is_none() || before == after {
            return;
        }
        self.undo.push(before);
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn undo(&mut self, current: &str) -> Option<String> {
        let previous = self.undo.pop()?;
        self.redo.push(current.to_owned());
        Some(previous)
    }

    fn redo(&mut self, current: &str) -> Option<String> {
        let next = self.redo.pop()?;
        self.undo.push(current.to_owned());
        Some(next)
    }

    fn finish(&mut self) {
        self.scope = None;
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::CommandInputState;

    #[test]
    fn multiline_edit_history_undoes_redoes_and_resets_at_scope_end() {
        let mut state = CommandInputState::default();
        state.begin_edit("first");
        state.record_edit("first".into(), "second");
        assert_eq!(state.undo_edit("second").as_deref(), Some("first"));
        assert_eq!(state.redo_edit("first").as_deref(), Some("second"));
        state.finish_edit();
        assert_eq!(state.undo_edit("second"), None);
    }

    #[test]
    fn hidden_command_prefix_is_not_displayed_or_deleted() {
        let mut state = CommandInputState::default();
        let prompt = "compile profile";
        state.hide_command_prefix("compile ");
        assert_eq!(state.visible_prompt(prompt), "profile");
        assert!(state.can_backspace(prompt));
        assert!(!state.can_backspace("compile "));
        state.clear_hidden_command_prefix();
        assert_eq!(state.visible_prompt(prompt), prompt);
    }
}
