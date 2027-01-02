//! Persistent passage bookmarks and session-only manuscript marks.

use std::collections::BTreeMap;

use super::EditorBookmark;

#[derive(Default)]
pub(super) struct PassageMarkState {
    saved: BTreeMap<String, EditorBookmark>,
    temporary: BTreeMap<String, EditorBookmark>,
}

impl PassageMarkState {
    pub(super) fn from_saved(saved: BTreeMap<String, EditorBookmark>) -> Self {
        Self {
            saved,
            temporary: BTreeMap::new(),
        }
    }

    pub(super) fn saved(&self) -> &BTreeMap<String, EditorBookmark> {
        &self.saved
    }

    pub(super) fn saved_mark(&self, name: &str) -> Option<&EditorBookmark> {
        self.saved.get(name)
    }

    pub(super) fn insert_saved(&mut self, name: String, mark: EditorBookmark) {
        self.saved.insert(name, mark);
    }

    pub(super) fn temporary(&self) -> &BTreeMap<String, EditorBookmark> {
        &self.temporary
    }

    pub(super) fn temporary_mark(&self, name: &str) -> Option<&EditorBookmark> {
        self.temporary.get(name)
    }

    pub(super) fn insert_temporary(&mut self, name: String, mark: EditorBookmark) {
        self.temporary.insert(name, mark);
    }

    pub(super) fn remove_temporary(&mut self, name: &str) -> Option<EditorBookmark> {
        self.temporary.remove(name)
    }

    #[cfg(test)]
    pub(super) fn temporary_is_empty(&self) -> bool {
        self.temporary.is_empty()
    }
}
