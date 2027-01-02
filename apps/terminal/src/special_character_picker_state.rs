//! Owns temporary special-character picker interaction state.

#[derive(Clone, Debug)]
pub(super) struct SpecialCharacterPicker {
    pub(super) query: String,
    pub(super) selected: usize,
}

#[derive(Default)]
pub(super) struct SpecialCharacterPickerState {
    picker: Option<SpecialCharacterPicker>,
}

impl SpecialCharacterPickerState {
    pub(super) fn open(&mut self) {
        self.picker = Some(SpecialCharacterPicker {
            query: String::new(),
            selected: 0,
        });
    }

    pub(super) fn is_open(&self) -> bool {
        self.picker.is_some()
    }

    pub(super) fn current(&self) -> Option<&SpecialCharacterPicker> {
        self.picker.as_ref()
    }

    pub(super) fn current_mut(&mut self) -> Option<&mut SpecialCharacterPicker> {
        self.picker.as_mut()
    }

    pub(super) fn take(&mut self) -> Option<SpecialCharacterPicker> {
        self.picker.take()
    }

    pub(super) fn restore(&mut self, picker: SpecialCharacterPicker) {
        self.picker = Some(picker);
    }
}

#[cfg(test)]
mod tests {
    use super::SpecialCharacterPickerState;

    #[test]
    fn picker_owner_opens_takes_restores_and_closes_one_dialog() {
        let mut state = SpecialCharacterPickerState::default();
        assert!(!state.is_open());
        state.open();
        assert_eq!(state.current().map(|picker| picker.selected), Some(0));
        let mut picker = state.take().unwrap();
        picker.query.push('x');
        assert!(!state.is_open());
        state.restore(picker);
        assert_eq!(
            state.current().map(|picker| picker.query.as_str()),
            Some("x")
        );
        assert!(state.take().is_some());
        assert!(!state.is_open());
    }
}
