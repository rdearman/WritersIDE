//! Persisted split-ratio preferences owned by pane layout interaction.

use crate::pane_layout::{Orientation, PaneRect};

/// Geometry and persisted split preferences for the terminal's pane tree.
///
/// The owner keeps the terminal viewport bounds and the ratios used to lay
/// out that viewport together; consumers can query or update these values
/// without reaching through `AppState` to independent fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PaneLayoutState {
    bounds: PaneRect,
    ratios: PaneLayoutRatios,
}

impl Default for PaneLayoutState {
    fn default() -> Self {
        Self {
            bounds: PaneRect {
                x: 0,
                y: 1,
                width: 80,
                height: 18,
            },
            ratios: PaneLayoutRatios::default(),
        }
    }
}

impl PaneLayoutState {
    pub(super) fn bounds(self) -> PaneRect {
        self.bounds
    }

    pub(super) fn set_bounds(&mut self, bounds: PaneRect) {
        self.bounds = bounds;
    }

    pub(super) fn ratio_for(self, orientation: Orientation) -> u16 {
        self.ratios.for_orientation(orientation)
    }

    pub(super) fn ratios(self) -> (u16, u16) {
        self.ratios.values()
    }

    pub(super) fn adjust_ratio(&mut self, orientation: Orientation, delta: i16) {
        self.ratios.adjust(orientation, delta);
    }

    pub(super) fn set_ratios(&mut self, horizontal: u16, vertical: u16) {
        self.ratios.set(horizontal, vertical);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PaneLayoutRatios {
    horizontal: u16,
    vertical: u16,
}

impl Default for PaneLayoutRatios {
    fn default() -> Self {
        Self::new(super::default_split_ratio(), super::default_split_ratio())
    }
}

impl PaneLayoutRatios {
    pub(super) fn new(horizontal: u16, vertical: u16) -> Self {
        Self {
            horizontal: horizontal.clamp(20, 80),
            vertical: vertical.clamp(20, 80),
        }
    }

    pub(super) fn for_orientation(self, orientation: Orientation) -> u16 {
        match orientation {
            Orientation::Horizontal => self.horizontal,
            Orientation::Vertical => self.vertical,
        }
    }

    pub(super) fn values(self) -> (u16, u16) {
        (self.horizontal, self.vertical)
    }

    pub(super) fn adjust(&mut self, orientation: Orientation, delta: i16) {
        let ratio = match orientation {
            Orientation::Horizontal => &mut self.horizontal,
            Orientation::Vertical => &mut self.vertical,
        };
        *ratio = (*ratio as i16 + delta).clamp(20, 80) as u16;
    }

    pub(super) fn set(&mut self, horizontal: u16, vertical: u16) {
        *self = Self::new(horizontal, vertical);
    }
}

#[cfg(test)]
mod tests {
    use super::{PaneLayoutRatios, PaneLayoutState};
    use crate::pane_layout::{Orientation, PaneRect};

    #[test]
    fn split_ratios_clamp_restore_and_adjust_by_orientation() {
        let mut ratios = PaneLayoutRatios::new(10, 90);
        assert_eq!(ratios.values(), (20, 80));
        ratios.adjust(Orientation::Horizontal, 5);
        ratios.adjust(Orientation::Vertical, -5);
        assert_eq!(ratios.for_orientation(Orientation::Horizontal), 25);
        assert_eq!(ratios.for_orientation(Orientation::Vertical), 75);
    }

    #[test]
    fn layout_state_owns_viewport_bounds_and_split_preferences() {
        let mut state = PaneLayoutState::default();
        assert_eq!(
            state.bounds(),
            PaneRect {
                x: 0,
                y: 1,
                width: 80,
                height: 18
            }
        );
        state.set_bounds(PaneRect {
            x: 2,
            y: 3,
            width: 120,
            height: 40,
        });
        state.adjust_ratio(Orientation::Horizontal, 5);
        assert_eq!(
            state.bounds(),
            PaneRect {
                x: 2,
                y: 3,
                width: 120,
                height: 40
            }
        );
        assert_eq!(
            state.ratios().0,
            super::PaneLayoutRatios::default().values().0 + 5
        );
    }
}
