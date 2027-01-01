//! State and narrow operations for pane-navigation chords and layout choice.

#[derive(Default)]
pub(super) struct PaneNavigationState {
    prefix_active: bool,
    layout_picker: Option<WindowLayoutPickerState>,
}

#[derive(Clone, Debug)]
pub(super) struct WindowLayoutPickerState {
    names: Vec<String>,
    selected: usize,
}

impl WindowLayoutPickerState {
    pub(super) fn new(names: Vec<String>) -> Self {
        Self { names, selected: 0 }
    }

    pub(super) fn names(&self) -> &[String] {
        &self.names
    }

    pub(super) fn selected(&self) -> usize {
        self.selected
    }
}

impl PaneNavigationState {
    pub(super) fn prefix_active(&self) -> bool {
        self.prefix_active
    }

    pub(super) fn set_prefix_active(&mut self, active: bool) {
        self.prefix_active = active;
    }

    pub(super) fn layout_picker(&self) -> Option<&WindowLayoutPickerState> {
        self.layout_picker.as_ref()
    }

    pub(super) fn has_layout_picker(&self) -> bool {
        self.layout_picker.is_some()
    }

    pub(super) fn move_layout_selection(&mut self, delta: isize) {
        let Some(picker) = self.layout_picker.as_mut() else {
            return;
        };
        let last = picker.names.len().saturating_sub(1);
        picker.selected = if delta < 0 {
            picker.selected.saturating_sub(delta.unsigned_abs())
        } else {
            picker.selected.saturating_add(delta as usize).min(last)
        };
    }

    pub(super) fn take_selected_layout(&mut self) -> Option<String> {
        let picker = self.layout_picker.take()?;
        picker.names.get(picker.selected).cloned()
    }

    pub(super) fn set_layout_picker(&mut self, picker: Option<WindowLayoutPickerState>) {
        self.layout_picker = picker;
    }
}
