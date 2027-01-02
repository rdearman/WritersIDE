//! Lifecycle state for choosing a manuscript scene to open in the focused pane.

use story_core::SceneId;

#[derive(Clone, Debug)]
pub(super) struct SceneOpenPicker {
    pub(super) scenes: Vec<(SceneId, String)>,
    pub(super) selected: usize,
}

#[derive(Default)]
pub(super) struct SceneOpenPickerState {
    picker: Option<SceneOpenPicker>,
}

impl SceneOpenPickerState {
    pub(super) fn is_open(&self) -> bool {
        self.picker.is_some()
    }

    pub(super) fn open(&mut self, scenes: Vec<(SceneId, String)>, selected: usize) {
        self.picker = Some(SceneOpenPicker { scenes, selected });
    }

    pub(super) fn current(&self) -> Option<&SceneOpenPicker> {
        self.picker.as_ref()
    }

    pub(super) fn current_mut(&mut self) -> Option<&mut SceneOpenPicker> {
        self.picker.as_mut()
    }

    pub(super) fn close(&mut self) {
        self.picker = None;
    }
}
