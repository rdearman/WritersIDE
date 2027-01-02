use std::path::PathBuf;

#[derive(Clone, Debug)]
pub(super) struct RecentProjectPicker {
    pub(super) paths: Vec<PathBuf>,
    pub(super) selected: usize,
}

#[derive(Clone, Debug, Default)]
pub(super) struct RecentProjectPickerState {
    current: Option<RecentProjectPicker>,
}

impl RecentProjectPickerState {
    pub(super) fn current(&self) -> Option<&RecentProjectPicker> {
        self.current.as_ref()
    }

    pub(super) fn current_mut(&mut self) -> Option<&mut RecentProjectPicker> {
        self.current.as_mut()
    }

    pub(super) fn open(&mut self, paths: Vec<PathBuf>) {
        self.current = Some(RecentProjectPicker { paths, selected: 0 });
    }

    pub(super) fn clear(&mut self) {
        self.current = None;
    }

    pub(super) fn is_open(&self) -> bool {
        self.current.is_some()
    }
}
