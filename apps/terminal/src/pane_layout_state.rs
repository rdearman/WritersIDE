//! Persisted split-ratio preferences owned by pane layout interaction.

use crate::pane_layout::Orientation;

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

    #[cfg(test)]
    pub(super) fn set(&mut self, horizontal: u16, vertical: u16) {
        *self = Self::new(horizontal, vertical);
    }
}

#[cfg(test)]
mod tests {
    use super::PaneLayoutRatios;
    use crate::pane_layout::Orientation;

    #[test]
    fn split_ratios_clamp_restore_and_adjust_by_orientation() {
        let mut ratios = PaneLayoutRatios::new(10, 90);
        assert_eq!(ratios.values(), (20, 80));
        ratios.adjust(Orientation::Horizontal, 5);
        ratios.adjust(Orientation::Vertical, -5);
        assert_eq!(ratios.for_orientation(Orientation::Horizontal), 25);
        assert_eq!(ratios.for_orientation(Orientation::Vertical), 75);
    }
}
