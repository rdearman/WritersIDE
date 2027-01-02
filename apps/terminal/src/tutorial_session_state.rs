//! Per-process tutorial preference path and active progress label.

use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(super) struct TutorialSessionState {
    preferences_path: PathBuf,
    progress_label: Option<String>,
}

impl TutorialSessionState {
    pub(super) fn new(preferences_path: PathBuf) -> Self {
        Self {
            preferences_path,
            progress_label: None,
        }
    }

    pub(super) fn preferences_path(&self) -> &Path {
        &self.preferences_path
    }

    pub(super) fn set_preferences_path(&mut self, path: PathBuf) {
        self.preferences_path = path;
    }

    pub(super) fn progress_label(&self) -> Option<&str> {
        self.progress_label.as_deref()
    }

    pub(super) fn set_progress_label(&mut self, label: Option<String>) {
        self.progress_label = label;
    }

    pub(super) fn clear_progress_label(&mut self) {
        self.progress_label = None;
    }
}
