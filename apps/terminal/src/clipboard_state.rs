//! WIDE clipboard contents and pending terminal clipboard delivery.

use super::pane_registry::InlineFormatState;

#[derive(Default)]
pub(super) struct ClipboardState {
    text: String,
    formatting: Option<InlineFormatState>,
    pending_terminal_text: Option<String>,
}

impl ClipboardState {
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn text_mut(&mut self) -> &mut String {
        &mut self.text
    }

    pub(super) fn set_text(&mut self, text: String) {
        self.text = text;
    }

    pub(super) fn formatting(&self) -> Option<InlineFormatState> {
        self.formatting
    }

    pub(super) fn set_formatting(&mut self, formatting: InlineFormatState) {
        self.formatting = Some(formatting);
    }

    #[cfg(test)]
    pub(super) fn pending_terminal_text(&self) -> Option<&str> {
        self.pending_terminal_text.as_deref()
    }

    pub(super) fn set_pending_terminal_text(&mut self, text: String) {
        self.pending_terminal_text = Some(text);
    }

    pub(super) fn take_pending_terminal_text(&mut self) -> Option<String> {
        self.pending_terminal_text.take()
    }
}

#[cfg(test)]
mod tests {
    use super::ClipboardState;

    #[test]
    fn pending_terminal_delivery_is_consumed_once_without_clearing_wide_clipboard() {
        let mut state = ClipboardState::default();
        state.set_text("WIDE text".into());
        state.set_pending_terminal_text("terminal payload".into());

        assert_eq!(state.take_pending_terminal_text().as_deref(), Some("terminal payload"));
        assert_eq!(state.take_pending_terminal_text(), None);
        assert_eq!(state.text(), "WIDE text");
    }
}
