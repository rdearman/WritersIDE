/// Owns the transient top-level menu interaction state.
///
/// Menu selection is UI state: other workflows may query whether a menu is
/// open or close it, while menu navigation owns changing the current item.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct MenuInteractionState {
    current: Option<MenuState>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct MenuState {
    pub(super) top: usize,
    pub(super) selected: usize,
}

impl MenuInteractionState {
    pub(super) fn current(&self) -> Option<MenuState> {
        self.current
    }

    pub(super) fn set_selected(&mut self, selected: usize) -> bool {
        let Some(menu) = self.current.as_mut() else {
            return false;
        };
        menu.selected = selected;
        true
    }

    pub(super) fn set_top(&mut self, top: usize) -> bool {
        let Some(menu) = self.current.as_mut() else {
            return false;
        };
        menu.top = top;
        true
    }

    pub(super) fn is_open(&self) -> bool {
        self.current.is_some()
    }

    pub(super) fn is_closed(&self) -> bool {
        self.current.is_none()
    }

    pub(super) fn open(&mut self, top: usize, selected: usize) {
        self.current = Some(MenuState { top, selected });
    }

    pub(super) fn set(&mut self, menu: MenuState) {
        self.current = Some(menu);
    }

    pub(super) fn close(&mut self) {
        self.current = None;
    }

    pub(super) fn take(&mut self) -> Option<MenuState> {
        self.current.take()
    }
}

#[cfg(test)]
mod tests {
    use super::MenuInteractionState;

    #[test]
    fn menu_owner_transitions_open_update_take_and_close() {
        let mut state = MenuInteractionState::default();
        assert!(state.is_closed());

        state.open(3, 2);
        assert_eq!(
            state.current().map(|menu| (menu.top, menu.selected)),
            Some((3, 2))
        );
        assert!(state.set_selected(4));
        assert_eq!(state.current().unwrap().selected, 4);

        let taken = state.take().unwrap();
        assert_eq!((taken.top, taken.selected), (3, 4));
        assert!(state.is_closed());

        state.open(1, 0);
        state.close();
        assert!(state.is_closed());
    }
}
