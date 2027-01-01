//! Last-used file browser location shared across dialog sessions.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub(super) struct FileBrowserLocationState {
    last_directory: Option<PathBuf>,
}

impl FileBrowserLocationState {
    pub(super) fn last_directory(&self) -> Option<&Path> {
        self.last_directory.as_deref()
    }

    pub(super) fn remember(&mut self, directory: Option<PathBuf>) {
        self.last_directory = directory;
    }
}

#[cfg(test)]
mod tests {
    use super::FileBrowserLocationState;
    use std::path::PathBuf;

    #[test]
    fn remembered_directory_can_be_replaced_and_cleared() {
        let first = PathBuf::from("/tmp/first");
        let second = PathBuf::from("/tmp/second");
        let mut state = FileBrowserLocationState::default();
        state.remember(Some(first));
        assert_eq!(
            state.last_directory(),
            Some(std::path::Path::new("/tmp/first"))
        );
        state.remember(Some(second));
        assert_eq!(
            state.last_directory(),
            Some(std::path::Path::new("/tmp/second"))
        );
        state.remember(None);
        assert_eq!(state.last_directory(), None);
    }
}
