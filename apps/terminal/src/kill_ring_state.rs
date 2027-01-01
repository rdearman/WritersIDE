//! Kill-ring entries and identity-checked yank-pop state for manuscript editing.

use std::ops::Range;

#[derive(Clone, Debug, Default)]
pub(super) struct KillRingState {
    entries: Vec<String>,
    selected: usize,
    last_yank: Option<LastYank>,
}

#[derive(Clone, Debug)]
pub(super) struct LastYank {
    buffer_id: String,
    range: Range<usize>,
    text: String,
}

impl LastYank {
    pub(super) fn new(buffer_id: String, range: Range<usize>, text: String) -> Self {
        Self {
            buffer_id,
            range,
            text,
        }
    }

    pub(super) fn buffer_id(&self) -> &str {
        &self.buffer_id
    }

    pub(super) fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }
}

impl KillRingState {
    pub(super) fn from_entries(entries: Vec<String>) -> Self {
        Self {
            entries,
            ..Self::default()
        }
    }

    pub(super) fn entries(&self) -> &[String] {
        &self.entries
    }

    #[cfg(test)]
    pub(super) fn entry(&self, index: usize) -> Option<&str> {
        self.entries.get(index).map(String::as_str)
    }

    #[cfg(test)]
    pub(super) fn replace_entries(&mut self, entries: Vec<String>) {
        self.entries = entries;
        self.selected = 0;
        self.last_yank = None;
    }

    /// Returns false for empty text, which the existing caller does not persist.
    pub(super) fn remember(&mut self, text: String) -> bool {
        self.last_yank = None;
        if text.is_empty() {
            return false;
        }
        if self.entries.first() != Some(&text) {
            self.entries.insert(0, text);
            self.entries.truncate(32);
        }
        self.selected = 0;
        true
    }

    pub(super) fn select(&mut self, index: usize) -> Option<String> {
        let text = self.entries.get(index)?.clone();
        self.selected = index;
        Some(text)
    }

    pub(super) fn next_entry(&self) -> Option<(usize, String)> {
        if self.entries.len() < 2 {
            return None;
        }
        let index = (self.selected + 1) % self.entries.len();
        Some((index, self.entries[index].clone()))
    }

    pub(super) fn set_selected(&mut self, index: usize) {
        self.selected = index;
    }

    pub(super) fn last_yank(&self) -> Option<&LastYank> {
        self.last_yank.as_ref()
    }

    pub(super) fn set_last_yank(&mut self, yank: LastYank) {
        self.last_yank = Some(yank);
    }

    pub(super) fn clear_last_yank(&mut self) {
        self.last_yank = None;
    }
}

#[cfg(test)]
mod tests {
    use super::{KillRingState, LastYank};

    #[test]
    fn kill_ring_deduplicates_bounds_and_cycles_selected_entry() {
        let mut state = KillRingState::default();
        assert!(!state.remember(String::new()));
        for index in 0..34 {
            assert!(state.remember(format!("entry-{index}")));
        }
        assert_eq!(state.entries().len(), 32);
        assert_eq!(state.entry(0), Some("entry-33"));
        assert_eq!(state.entry(31), Some("entry-2"));
        assert_eq!(state.next_entry(), Some((1, "entry-32".into())));
        assert!(state.remember("entry-33".into()));
        assert_eq!(state.entries().len(), 32);
        assert_eq!(state.next_entry(), Some((1, "entry-32".into())));
    }

    #[test]
    fn yank_record_keeps_document_identity_range_and_source_text_together() {
        let mut state = KillRingState::default();
        state.set_last_yank(LastYank::new("scene:one".into(), 4..9, "words".into()));
        let yank = state.last_yank().unwrap();
        assert_eq!(yank.buffer_id(), "scene:one");
        assert_eq!(yank.range(), 4..9);
        assert_eq!(yank.text(), "words");
        state.clear_last_yank();
        assert!(state.last_yank().is_none());
    }
}
