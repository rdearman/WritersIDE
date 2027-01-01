//! User-level Recent Projects catalogue location shared across project sessions.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub(super) struct RecentProjectsState {
    catalogue_path: Option<PathBuf>,
}

impl RecentProjectsState {
    pub(super) fn path(&self) -> Option<&Path> {
        self.catalogue_path.as_deref()
    }

    pub(super) fn set_path(&mut self, path: Option<PathBuf>) {
        self.catalogue_path = path;
    }

    pub(super) fn copied_path(&self) -> Option<PathBuf> {
        self.catalogue_path.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::RecentProjectsState;
    use std::path::PathBuf;

    #[test]
    fn recent_projects_catalogue_path_is_owned_and_replaceable() {
        let mut state = RecentProjectsState::default();
        assert_eq!(state.path(), None);
        state.set_path(Some(PathBuf::from("/tmp/recent-projects.json")));
        assert_eq!(
            state.path(),
            Some(std::path::Path::new("/tmp/recent-projects.json"))
        );
        assert_eq!(state.copied_path(), state.path().map(PathBuf::from));
        state.set_path(None);
        assert_eq!(state.path(), None);
    }
}
