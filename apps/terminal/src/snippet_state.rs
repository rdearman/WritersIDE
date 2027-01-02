//! Project/personal snippet data and its temporary insertion UI lifecycle.

use super::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub(super) struct SnippetPreview {
    pub(super) buffer_id: String,
    pub(super) name: String,
    pub(super) scope: String,
    pub(super) source: String,
    pub(super) proposed: String,
    pub(super) cursor_byte: usize,
    pub(super) expansion_cursor_byte: usize,
}

#[derive(Clone, Debug)]
pub(super) struct SnippetChoice {
    pub(super) name: String,
    pub(super) personal: bool,
}

#[derive(Clone, Debug)]
pub(super) struct SnippetChooser {
    pub(super) choices: Vec<SnippetChoice>,
    pub(super) selected: usize,
}

#[derive(Default)]
pub(super) struct SnippetState {
    project: BTreeMap<String, String>,
    personal: BTreeMap<String, String>,
    personal_path: PathBuf,
    preview: Option<SnippetPreview>,
    chooser: Option<SnippetChooser>,
}

impl SnippetState {
    pub(super) fn new(
        project: BTreeMap<String, String>,
        personal: BTreeMap<String, String>,
        personal_path: PathBuf,
    ) -> Self {
        Self {
            project,
            personal,
            personal_path,
            preview: None,
            chooser: None,
        }
    }

    pub(super) fn project(&self) -> &BTreeMap<String, String> {
        &self.project
    }

    pub(super) fn personal(&self) -> &BTreeMap<String, String> {
        &self.personal
    }

    pub(super) fn personal_path(&self) -> &Path {
        &self.personal_path
    }

    #[cfg(test)]
    pub(super) fn set_personal_path(&mut self, path: PathBuf) {
        self.personal_path = path;
    }

    pub(super) fn set_project(&mut self, name: String, body: String) {
        self.project.insert(name, body);
    }

    #[cfg(test)]
    pub(super) fn set_personal(&mut self, name: String, body: String) {
        self.personal.insert(name, body);
    }

    pub(super) fn replace_personal(&mut self, snippets: BTreeMap<String, String>) {
        self.personal = snippets;
    }

    pub(super) fn preview(&self) -> Option<&SnippetPreview> {
        self.preview.as_ref()
    }

    pub(super) fn set_preview(&mut self, preview: SnippetPreview) {
        self.preview = Some(preview);
    }

    pub(super) fn clear_preview(&mut self) {
        self.preview = None;
    }

    pub(super) fn chooser(&self) -> Option<&SnippetChooser> {
        self.chooser.as_ref()
    }

    pub(super) fn take_chooser(&mut self) -> Option<SnippetChooser> {
        self.chooser.take()
    }

    pub(super) fn set_chooser(&mut self, chooser: SnippetChooser) {
        self.chooser = Some(chooser);
    }

    pub(super) fn has_chooser(&self) -> bool {
        self.chooser.is_some()
    }
}
