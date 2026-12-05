//! Recursive geometry model for terminal panes.
//!
//! The tree stores geometry leaf identities. Stable pane identities, buffers,
//! and interaction state are associated separately by the terminal application,
//! so changing focus never moves or swaps content.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Orientation {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PaneRect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PaneNode {
    Leaf(u64),
    Split {
        orientation: Orientation,
        /// Basis points assigned to the first child (1..=9999).
        ratio: u16,
        first: Box<PaneNode>,
        second: Box<PaneNode>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PaneLayout {
    root: PaneNode,
    focused: u64,
    next_id: u64,
    /// Numbered pane slots remain unchanged for the lifetime of each pane.
    /// Older saved layouts have no map and are assigned numbers on first use.
    #[serde(default)]
    numbers: BTreeMap<u64, u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutError {
    UnknownPane,
    InsufficientSpace,
    CannotCloseOnlyPane,
    NoParentSplit,
    ResizeLimitReached,
    PaneIdExhausted,
    PaneLimitReached,
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::UnknownPane => "the selected window no longer exists",
            Self::InsufficientSpace => "the terminal area is too small for another split",
            Self::CannotCloseOnlyPane => "there is only one window open",
            Self::NoParentSplit => "the focused window has no divider to resize",
            Self::ResizeLimitReached => "the focused window has reached its resize limit",
            Self::PaneIdExhausted => "no more window identifiers are available",
            Self::PaneLimitReached => "WIDE supports up to four visible windows",
        };
        f.write_str(message)
    }
}

impl std::error::Error for LayoutError {}

impl Default for PaneLayout {
    fn default() -> Self {
        Self {
            root: PaneNode::Leaf(1),
            focused: 1,
            next_id: 2,
            numbers: BTreeMap::from([(1, 1)]),
        }
    }
}

impl PaneLayout {
    /// Create a single-pane tree for an already registered pane identity.
    /// Runtime callers must not assume that the first pane is always ID 1.
    pub fn single(pane_id: u64) -> Result<Self, LayoutError> {
        let next_id = pane_id.checked_add(1).ok_or(LayoutError::PaneIdExhausted)?;
        Ok(Self {
            root: PaneNode::Leaf(pane_id),
            focused: pane_id,
            next_id,
            numbers: BTreeMap::from([(pane_id, 1)]),
        })
    }

    pub fn root(&self) -> &PaneNode {
        &self.root
    }

    pub fn focused(&self) -> u64 {
        self.focused
    }

    pub fn pane_count(&self) -> usize {
        leaves(&self.root).len()
    }

    pub fn panes(&self) -> Vec<u64> {
        leaves(&self.root)
    }

    pub fn number(&self, id: u64) -> Option<u8> {
        self.numbers.get(&id).copied().or_else(|| {
            self.panes()
                .iter()
                .position(|pane| *pane == id)
                .map(|index| index as u8 + 1)
        })
    }

    pub fn focus_number(&mut self, number: u8) -> Result<(), LayoutError> {
        self.normalize_numbers();
        let id = self
            .panes()
            .into_iter()
            .find(|id| self.numbers.get(id) == Some(&number))
            .ok_or(LayoutError::UnknownPane)?;
        self.focus(id)
    }

    fn normalize_numbers(&mut self) {
        let mut used = std::collections::BTreeSet::new();
        let mut normalized = BTreeMap::new();
        for id in self.panes() {
            let number = self
                .numbers
                .get(&id)
                .copied()
                .filter(|number| (1..=4).contains(number) && !used.contains(number))
                .or_else(|| (1..=4).find(|number| !used.contains(number)));
            if let Some(number) = number {
                used.insert(number);
                normalized.insert(id, number);
            }
        }
        self.numbers = normalized;
    }

    pub fn focus(&mut self, id: u64) -> Result<(), LayoutError> {
        if !contains(&self.root, id) {
            return Err(LayoutError::UnknownPane);
        }
        self.focused = id;
        Ok(())
    }

    pub fn focus_next(&mut self, reverse: bool) {
        let panes = self.panes();
        if panes.len() < 2 {
            return;
        }
        let index = panes.iter().position(|id| *id == self.focused).unwrap_or(0);
        let next = if reverse {
            (index + panes.len() - 1) % panes.len()
        } else {
            (index + 1) % panes.len()
        };
        self.focused = panes[next];
    }

    /// Move two panes between geometry slots without changing their numbers
    /// or the focused pane identity.
    pub fn swap_positions(&mut self, first_id: u64, second_id: u64) -> Result<(), LayoutError> {
        if !contains(&self.root, first_id) || !contains(&self.root, second_id) {
            return Err(LayoutError::UnknownPane);
        }
        fn swap(node: &mut PaneNode, first_id: u64, second_id: u64) {
            match node {
                PaneNode::Leaf(id) if *id == first_id => *id = second_id,
                PaneNode::Leaf(id) if *id == second_id => *id = first_id,
                PaneNode::Leaf(_) => {}
                PaneNode::Split { first, second, .. } => {
                    swap(first, first_id, second_id);
                    swap(second, first_id, second_id);
                }
            }
        }
        swap(&mut self.root, first_id, second_id);
        Ok(())
    }

    /// Split the focused leaf, retaining its identity as the first child.
    /// Focus remains on the original pane; callers must explicitly focus the
    /// new pane if that is the requested operation. Existing sibling geometry
    /// is unchanged because only this leaf is replaced.
    pub fn split(
        &mut self,
        orientation: Orientation,
        ratio: u16,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
    ) -> Result<u64, LayoutError> {
        if self.pane_count() >= 4 {
            return Err(LayoutError::PaneLimitReached);
        }
        if !can_split(bounds, orientation, ratio, min_width, min_height) {
            return Err(LayoutError::InsufficientSpace);
        }
        self.normalize_numbers();
        let number = (1..=4)
            .find(|number| !self.numbers.values().any(|existing| existing == number))
            .ok_or(LayoutError::PaneLimitReached)?;
        let new_id = self.next_id;
        let next_id = new_id.checked_add(1).ok_or(LayoutError::PaneIdExhausted)?;
        let replacement = PaneNode::Split {
            orientation,
            ratio: ratio.clamp(1, 9_999),
            first: Box::new(PaneNode::Leaf(self.focused)),
            second: Box::new(PaneNode::Leaf(new_id)),
        };
        if !replace_leaf(&mut self.root, self.focused, replacement) {
            return Err(LayoutError::UnknownPane);
        }
        self.next_id = next_id;
        self.numbers.insert(new_id, number);
        Ok(new_id)
    }

    /// Split the focused pane and place the new pane before it in reading
    /// order. The existing pane keeps its identity and number. This is used
    /// when restoring the editor's outline sidebar as a real pane to the left
    /// of the manuscript editor.
    pub fn split_before_focused(
        &mut self,
        orientation: Orientation,
        ratio: u16,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
    ) -> Result<u64, LayoutError> {
        let focused = self.focused;
        let new_id = self.split(orientation, ratio, bounds, min_width, min_height)?;
        if !swap_split_children(&mut self.root, focused, new_id) {
            return Err(LayoutError::UnknownPane);
        }
        Ok(new_id)
    }

    /// Split the focused leaf using the caller's stable pane identity and
    /// place that new pane before it in reading order. Pane registries use
    /// this to keep layout leaves and registered pane IDs identical.
    pub fn split_before_focused_with_existing_id(
        &mut self,
        orientation: Orientation,
        ratio: u16,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
        id: u64,
    ) -> Result<(), LayoutError> {
        let focused = self.focused;
        self.split_with_existing_id(orientation, ratio, bounds, min_width, min_height, id)?;
        if !swap_split_children(&mut self.root, focused, id) {
            return Err(LayoutError::UnknownPane);
        }
        Ok(())
    }

    /// Adds a pane with an existing stable ID beside the focused leaf. This is
    /// used to restore a document view that was closed while its document
    /// remained open in the application state.
    pub fn split_with_existing_id(
        &mut self,
        orientation: Orientation,
        ratio: u16,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
        id: u64,
    ) -> Result<(), LayoutError> {
        if contains(&self.root, id) {
            return Err(LayoutError::UnknownPane);
        }
        let old_new_id = self.split(orientation, ratio, bounds, min_width, min_height)?;
        if !replace_leaf(&mut self.root, old_new_id, PaneNode::Leaf(id)) {
            return Err(LayoutError::UnknownPane);
        }
        let number = self.numbers.remove(&old_new_id).unwrap_or(1);
        self.numbers.insert(id, number);
        self.next_id = self.next_id.max(id.saturating_add(1));
        Ok(())
    }

    /// Remove one leaf and promote its sibling subtree into the same region.
    pub fn close(&mut self, id: u64) -> Result<(), LayoutError> {
        if self.pane_count() == 1 && self.focused == id {
            return Err(LayoutError::CannotCloseOnlyPane);
        }
        if !contains(&self.root, id) {
            return Err(LayoutError::UnknownPane);
        }
        self.normalize_numbers();
        let before = self.panes();
        let closed_index = before
            .iter()
            .position(|pane| *pane == id)
            .ok_or(LayoutError::UnknownPane)?;
        let focus_after_close = before
            .iter()
            .skip(closed_index + 1)
            .copied()
            .find(|pane| *pane != id)
            .or_else(|| before[..closed_index].iter().rev().copied().next());
        self.root = remove_leaf(self.root.clone(), id).ok_or(LayoutError::UnknownPane)?;
        self.numbers.remove(&id);
        if self.focused == id {
            self.focused = focus_after_close.ok_or(LayoutError::UnknownPane)?;
        }
        Ok(())
    }

    /// Keep the focused leaf and discard all other layout nodes.
    pub fn only_focused(&mut self) {
        self.root = PaneNode::Leaf(self.focused);
        self.numbers.retain(|id, _| *id == self.focused);
    }

    /// Set the divider ratio on the split immediately containing `id`.
    pub fn resize_parent_split(&mut self, id: u64, ratio: u16) -> Result<(), LayoutError> {
        if resize_parent(&mut self.root, id, ratio.clamp(1, 9_999)) {
            Ok(())
        } else {
            Err(LayoutError::UnknownPane)
        }
    }

    /// Adjusts the nearest divider so the focused pane grows or shrinks by a
    /// small deterministic step. The ratio is stored in basis points.
    pub fn resize_focused_parent(&mut self, grow: bool) -> Result<(), LayoutError> {
        match resize_focused_parent(&mut self.root, self.focused, grow) {
            Some(true) => Ok(()),
            Some(false) => Err(LayoutError::ResizeLimitReached),
            None if contains(&self.root, self.focused) => Err(LayoutError::NoParentSplit),
            None => Err(LayoutError::UnknownPane),
        }
    }

    pub fn rectangles(
        &self,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
    ) -> Vec<(u64, PaneRect)> {
        let mut output = Vec::new();
        layout_node(&self.root, bounds, min_width, min_height, &mut output);
        if output
            .iter()
            .any(|(_, rect)| rect.width < min_width || rect.height < min_height)
        {
            return vec![(self.focused, bounds)];
        }
        output
    }

    pub fn is_valid_with_panes(&self, available: &[u64]) -> bool {
        let mut actual = self.panes();
        actual.sort_unstable();
        let mut expected = available.to_vec();
        expected.sort_unstable();
        actual == expected && self.is_valid_subset_of_panes(available)
    }

    /// Validates a temporarily maximized layout that contains a subset of the
    /// application's open panes. Every referenced pane must still exist.
    pub fn is_valid_subset_of_panes(&self, available: &[u64]) -> bool {
        let actual = self.panes();
        let unique = actual
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        actual.len() <= 4
            && unique.len() == actual.len()
            && valid_node(&self.root)
            && actual.iter().all(|id| available.contains(id))
            && actual.contains(&self.focused)
            && self.next_id > actual.iter().copied().max().unwrap_or(0)
    }

    /// Reassigns pane identities while retaining the recursive split tree.
    /// Every existing leaf must have exactly one mapping, and destination IDs
    /// must be unique. This lets saved layouts reconnect to currently open
    /// views by their stable source keys rather than stale runtime pane IDs.
    pub fn remap_panes(&mut self, mapping: &[(u64, u64)]) -> Result<(), LayoutError> {
        self.normalize_numbers();
        let existing = self.panes();
        let mut destinations = std::collections::BTreeSet::new();
        if mapping.len() != existing.len()
            || existing
                .iter()
                .any(|id| !mapping.iter().any(|(from, _)| from == id))
            || mapping.iter().any(|(from, _)| !existing.contains(from))
            || mapping.iter().any(|(_, to)| !destinations.insert(*to))
        {
            return Err(LayoutError::UnknownPane);
        }
        let remap = |id: &mut u64| {
            if let Some((_, destination)) = mapping.iter().find(|(source, _)| source == id) {
                *id = *destination;
            }
        };
        fn visit(node: &mut PaneNode, remap: &impl Fn(&mut u64)) {
            match node {
                PaneNode::Leaf(id) => remap(id),
                PaneNode::Split { first, second, .. } => {
                    visit(first, remap);
                    visit(second, remap);
                }
            }
        }
        visit(&mut self.root, &remap);
        remap(&mut self.focused);
        self.numbers = mapping
            .iter()
            .filter_map(|(from, to)| self.numbers.get(from).copied().map(|n| (*to, n)))
            .collect();
        self.next_id = destinations
            .iter()
            .copied()
            .max()
            .and_then(|largest| largest.checked_add(1))
            .ok_or(LayoutError::PaneIdExhausted)?;
        Ok(())
    }
}

fn swap_split_children(node: &mut PaneNode, first_id: u64, second_id: u64) -> bool {
    match node {
        PaneNode::Leaf(_) => false,
        PaneNode::Split { first, second, .. } => {
            if matches!(first.as_ref(), PaneNode::Leaf(id) if *id == first_id)
                && matches!(second.as_ref(), PaneNode::Leaf(id) if *id == second_id)
            {
                std::mem::swap(first, second);
                true
            } else {
                swap_split_children(first, first_id, second_id)
                    || swap_split_children(second, first_id, second_id)
            }
        }
    }
}

fn valid_node(node: &PaneNode) -> bool {
    match node {
        PaneNode::Leaf(_) => true,
        PaneNode::Split {
            ratio,
            first,
            second,
            ..
        } => (1..=9_999).contains(ratio) && valid_node(first) && valid_node(second),
    }
}

pub fn can_split(
    bounds: PaneRect,
    orientation: Orientation,
    ratio: u16,
    min_width: u16,
    min_height: u16,
) -> bool {
    let ratio = ratio.clamp(1, 9_999) as u32;
    let extent = match orientation {
        Orientation::Vertical => bounds.width,
        Orientation::Horizontal => bounds.height,
    } as u32;
    let first = extent.saturating_mul(ratio) / 10_000;
    let second = extent.saturating_sub(first);
    match orientation {
        Orientation::Vertical => first >= min_width as u32 && second >= min_width as u32,
        Orientation::Horizontal => first >= min_height as u32 && second >= min_height as u32,
    }
}

fn layout_node(
    node: &PaneNode,
    bounds: PaneRect,
    min_width: u16,
    min_height: u16,
    output: &mut Vec<(u64, PaneRect)>,
) {
    match node {
        PaneNode::Leaf(id) => output.push((*id, bounds)),
        PaneNode::Split {
            orientation,
            ratio,
            first,
            second,
        } => {
            let extent = match orientation {
                Orientation::Vertical => bounds.width,
                Orientation::Horizontal => bounds.height,
            } as u32;
            let mut first_extent = (extent * (*ratio as u32) / 10_000) as u16;
            let min = match orientation {
                Orientation::Vertical => min_width,
                Orientation::Horizontal => min_height,
            };
            if extent >= u32::from(min) * 2 {
                first_extent = first_extent.clamp(min, (extent as u16).saturating_sub(min));
            } else {
                first_extent = (extent / 2) as u16;
            }
            let second_extent = (extent as u16).saturating_sub(first_extent);
            let (first_rect, second_rect) = match orientation {
                Orientation::Vertical => (
                    PaneRect {
                        width: first_extent,
                        ..bounds
                    },
                    PaneRect {
                        x: bounds.x.saturating_add(first_extent),
                        width: second_extent,
                        ..bounds
                    },
                ),
                Orientation::Horizontal => (
                    PaneRect {
                        height: first_extent,
                        ..bounds
                    },
                    PaneRect {
                        y: bounds.y.saturating_add(first_extent),
                        height: second_extent,
                        ..bounds
                    },
                ),
            };
            layout_node(first, first_rect, min_width, min_height, output);
            layout_node(second, second_rect, min_width, min_height, output);
        }
    }
}

fn leaves(node: &PaneNode) -> Vec<u64> {
    match node {
        PaneNode::Leaf(id) => vec![*id],
        PaneNode::Split { first, second, .. } => {
            let mut result = leaves(first);
            result.extend(leaves(second));
            result
        }
    }
}

fn contains(node: &PaneNode, id: u64) -> bool {
    match node {
        PaneNode::Leaf(candidate) => *candidate == id,
        PaneNode::Split { first, second, .. } => contains(first, id) || contains(second, id),
    }
}

fn replace_leaf(node: &mut PaneNode, id: u64, replacement: PaneNode) -> bool {
    match node {
        PaneNode::Leaf(candidate) if *candidate == id => {
            *node = replacement;
            true
        }
        PaneNode::Leaf(_) => false,
        PaneNode::Split { first, second, .. } => {
            replace_leaf(first, id, replacement.clone()) || replace_leaf(second, id, replacement)
        }
    }
}

fn resize_parent(node: &mut PaneNode, id: u64, ratio: u16) -> bool {
    match node {
        PaneNode::Leaf(_) => false,
        PaneNode::Split {
            ratio: current,
            first,
            second,
            ..
        } => {
            if contains(first, id) || contains(second, id) {
                if matches!(first.as_ref(), PaneNode::Leaf(child) if *child == id)
                    || matches!(second.as_ref(), PaneNode::Leaf(child) if *child == id)
                {
                    *current = ratio;
                    true
                } else {
                    resize_parent(first, id, ratio) || resize_parent(second, id, ratio)
                }
            } else {
                false
            }
        }
    }
}

fn resize_focused_parent(node: &mut PaneNode, id: u64, grow: bool) -> Option<bool> {
    let PaneNode::Split {
        ratio,
        first,
        second,
        ..
    } = node
    else {
        return None;
    };
    let first_focused = matches!(first.as_ref(), PaneNode::Leaf(child) if *child == id);
    let second_focused = matches!(second.as_ref(), PaneNode::Leaf(child) if *child == id);
    if first_focused || second_focused {
        let previous = *ratio;
        let increase = first_focused == grow;
        if increase && *ratio < 9_000 {
            *ratio = ratio.saturating_add(500).min(9_000);
        } else if !increase && *ratio > 1_000 {
            *ratio = ratio.saturating_sub(500).max(1_000);
        }
        return Some(*ratio != previous);
    }
    if contains(first, id) {
        resize_focused_parent(first, id, grow)
    } else {
        resize_focused_parent(second, id, grow)
    }
}

fn remove_leaf(node: PaneNode, id: u64) -> Option<PaneNode> {
    match node {
        PaneNode::Leaf(candidate) if candidate == id => None,
        leaf @ PaneNode::Leaf(_) => Some(leaf),
        PaneNode::Split {
            orientation,
            ratio,
            first,
            second,
        } => {
            let first = remove_leaf(*first, id);
            let second = remove_leaf(*second, id);
            match (first, second) {
                (None, Some(sibling)) | (Some(sibling), None) => Some(sibling),
                (Some(first), Some(second)) => Some(PaneNode::Split {
                    orientation,
                    ratio,
                    first: Box::new(first),
                    second: Box::new(second),
                }),
                (None, None) => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDE: PaneRect = PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 50,
    };

    #[test]
    fn single_registered_pane_does_not_assume_identity_one() {
        let mut layout = PaneLayout::single(17).unwrap();
        assert_eq!(layout.panes(), [17]);
        assert_eq!(layout.focused(), 17);
        assert_eq!(layout.number(17), Some(1));

        let second = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(second, 18);
        assert_eq!(layout.panes(), [17, 18]);
        assert_eq!(layout.number(17), Some(1));
        assert_eq!(layout.number(18), Some(2));
        assert_eq!(
            PaneLayout::single(u64::MAX),
            Err(LayoutError::PaneIdExhausted)
        );
    }

    #[test]
    fn restored_layout_requires_valid_geometry_unique_panes_and_four_pane_limit() {
        let mut layout = PaneLayout::default();
        layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert!(layout.is_valid_with_panes(&[1, 2]));
        assert!(layout.is_valid_subset_of_panes(&[1, 2, 3]));
        if let PaneNode::Split { ratio, .. } = &mut layout.root {
            *ratio = 0;
        }
        assert!(!layout.is_valid_with_panes(&[1, 2]));
        assert!(!layout.is_valid_subset_of_panes(&[1, 2]));
        if let PaneNode::Split { ratio, second, .. } = &mut layout.root {
            *ratio = 5_000;
            **second = PaneNode::Leaf(1);
        }
        assert!(!layout.is_valid_with_panes(&[1, 1]));
        assert!(!layout.is_valid_subset_of_panes(&[1, 1]));

        let excessive = PaneLayout {
            root: PaneNode::Split {
                orientation: Orientation::Vertical,
                ratio: 5_000,
                first: Box::new(PaneNode::Leaf(1)),
                second: Box::new(PaneNode::Split {
                    orientation: Orientation::Vertical,
                    ratio: 5_000,
                    first: Box::new(PaneNode::Leaf(2)),
                    second: Box::new(PaneNode::Split {
                        orientation: Orientation::Vertical,
                        ratio: 5_000,
                        first: Box::new(PaneNode::Leaf(3)),
                        second: Box::new(PaneNode::Split {
                            orientation: Orientation::Vertical,
                            ratio: 5_000,
                            first: Box::new(PaneNode::Leaf(4)),
                            second: Box::new(PaneNode::Leaf(5)),
                        }),
                    }),
                }),
            },
            next_id: 6,
            ..PaneLayout::default()
        };
        assert!(!excessive.is_valid_with_panes(&[1, 2, 3, 4, 5]));
        assert!(!excessive.is_valid_subset_of_panes(&[1, 2, 3, 4, 5]));
    }

    #[test]
    fn undersized_workspace_shows_each_focused_pane_without_rewriting_the_split_tree() {
        let mut layout = PaneLayout::default();
        let first = layout.focused();
        let second = layout
            .split(Orientation::Vertical, 4_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(second).unwrap();
        let third = layout
            .split(Orientation::Horizontal, 3_000, WIDE, 20, 8)
            .unwrap();
        let tree = layout.root().clone();
        let original_regions = layout.rectangles(WIDE, 20, 8);
        for bounds in [
            PaneRect { width: 30, ..WIDE },
            PaneRect { height: 10, ..WIDE },
        ] {
            for id in [first, second, third] {
                layout.focus(id).unwrap();
                assert_eq!(layout.rectangles(bounds, 20, 8), [(id, bounds)]);
                assert_eq!(layout.root(), &tree);
                assert_eq!(layout.number(first), Some(1));
                assert_eq!(layout.number(second), Some(2));
                assert_eq!(layout.number(third), Some(3));
                assert_eq!(layout.rectangles(WIDE, 20, 8), original_regions);
            }
        }
    }

    #[test]
    fn swapping_positions_preserves_numbers_focus_and_rejects_missing_panes_atomically() {
        let mut layout = PaneLayout::default();
        let first = layout.focused();
        let second = layout
            .split(Orientation::Vertical, 4_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(second).unwrap();
        let before = layout.clone();
        let regions = layout.rectangles(WIDE, 20, 8);
        layout.swap_positions(first, second).unwrap();
        assert_eq!(layout.panes(), [second, first]);
        assert_eq!(layout.focused(), second);
        assert_eq!(layout.number(first), before.number(first));
        assert_eq!(layout.number(second), before.number(second));
        assert_eq!(
            layout.rectangles(WIDE, 20, 8),
            [(second, regions[0].1), (first, regions[1].1)]
        );
        let swapped = layout.clone();
        assert_eq!(
            layout.swap_positions(first, 99),
            Err(LayoutError::UnknownPane)
        );
        assert_eq!(layout, swapped);
        layout.swap_positions(first, second).unwrap();
        assert_eq!(layout, before);
    }

    #[test]
    fn recursive_split_changes_only_focused_region() {
        let mut layout = PaneLayout::default();
        let a = layout.focused();
        let b = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(b).unwrap();
        let before = layout.rectangles(WIDE, 20, 8);
        let c = layout
            .split(Orientation::Horizontal, 5_000, before[1].1, 20, 8)
            .unwrap();
        layout.focus(c).unwrap();
        let after = layout.rectangles(WIDE, 20, 8);
        assert_eq!(
            after.iter().find(|(id, _)| *id == a).unwrap().1,
            before[0].1
        );
        let b_rect = after.iter().find(|(id, _)| *id == b).unwrap().1;
        let c_rect = after.iter().find(|(id, _)| *id == c).unwrap().1;
        assert_eq!(b_rect.x, c_rect.x);
        assert_eq!(b_rect.width, c_rect.width);
        assert_eq!(b_rect.y, before[1].1.y);
        assert_eq!(c_rect.y, before[1].1.y + b_rect.height);
        let d = layout
            .split(Orientation::Vertical, 5_000, c_rect, 20, 8)
            .unwrap();
        assert_eq!(layout.panes(), vec![a, b, c, d]);
        let final_rects = layout.rectangles(WIDE, 20, 8);
        assert_eq!(
            final_rects.iter().find(|(id, _)| *id == a).unwrap().1,
            before[0].1
        );
        assert_eq!(
            final_rects.iter().find(|(id, _)| *id == b).unwrap().1,
            b_rect
        );
    }

    #[test]
    fn split_preserves_the_original_focus_and_stable_pane_numbering() {
        let mut layout = PaneLayout::default();
        let original = layout.focused();
        let new_pane = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.focused(), original);
        assert_eq!(layout.number(original), Some(1));
        assert_eq!(layout.number(new_pane), Some(2));
        layout.focus(new_pane).unwrap();
        assert_eq!(layout.focused(), new_pane);
    }

    #[test]
    fn close_promotes_sibling_subtree_and_focuses_next_survivor() {
        let mut layout = PaneLayout::default();
        let a = layout.focused();
        let b = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(b).unwrap();
        let c = layout
            .split(Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(c).unwrap();
        let d = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(c).unwrap();
        layout.close(c).unwrap();
        assert_eq!(layout.panes(), vec![a, b, d]);
        assert_eq!(layout.focused(), d);
        layout.only_focused();
        assert_eq!(layout.root(), &PaneNode::Leaf(d));
        assert_eq!(layout.pane_count(), 1);
        assert_eq!(layout.focused(), d);
    }

    #[test]
    fn focus_cycles_and_unknown_pane_is_rejected() {
        let mut layout = PaneLayout::default();
        let a = layout.focused();
        let b = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.focused(), a);
        layout.focus_next(false);
        assert_eq!(layout.focused(), b);
        layout.focus_next(true);
        assert_eq!(layout.focused(), a);
        assert_eq!(layout.focus(999), Err(LayoutError::UnknownPane));
    }

    #[test]
    fn numbered_pane_slots_remain_stable_when_neighbour_closes_and_limit_is_four() {
        let mut layout = PaneLayout::default();
        let first = layout.focused();
        let second = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let third = layout
            .split(Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.number(first), Some(1));
        assert_eq!(layout.number(second), Some(2));
        assert_eq!(layout.number(third), Some(3));

        layout.close(second).unwrap();
        let fourth = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.number(first), Some(1));
        assert_eq!(layout.number(third), Some(3));
        assert_eq!(layout.number(fourth), Some(2));
        layout.focus_number(3).unwrap();
        assert_eq!(layout.focused(), third);
        layout
            .split(Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.pane_count(), 4);
        assert_eq!(
            layout.split(Orientation::Horizontal, 5_000, WIDE, 20, 8),
            Err(LayoutError::PaneLimitReached)
        );
    }

    #[test]
    fn rejects_small_splits_without_mutating_tree() {
        let mut layout = PaneLayout::default();
        let before = layout.clone();
        assert_eq!(
            layout.split(
                Orientation::Vertical,
                5_000,
                PaneRect { width: 39, ..WIDE },
                20,
                8
            ),
            Err(LayoutError::InsufficientSpace)
        );
        assert_eq!(layout, before);
        assert_eq!(
            layout.close(layout.focused()),
            Err(LayoutError::CannotCloseOnlyPane)
        );
    }

    #[test]
    fn split_before_keeps_existing_pane_identity_and_places_new_leaf_first() {
        let mut layout = PaneLayout::default();
        let editor = layout.focused();
        let outline = layout
            .split_before_focused(Orientation::Vertical, 3_500, WIDE, 20, 8)
            .unwrap();
        let rectangles = layout.rectangles(WIDE, 20, 8);
        assert_eq!(layout.number(editor), Some(1));
        assert_eq!(layout.number(outline), Some(2));
        assert_eq!(rectangles[0].0, outline);
        assert_eq!(rectangles[1].0, editor);
        assert!(rectangles[0].1.x < rectangles[1].1.x);
        assert_eq!(layout.focused(), editor);
    }

    #[test]
    fn split_before_accepts_the_registered_pane_identity() {
        let mut layout = PaneLayout::default();
        let editor = layout.focused();
        let outline = 37;

        layout
            .split_before_focused_with_existing_id(
                Orientation::Vertical,
                3_500,
                WIDE,
                20,
                8,
                outline,
            )
            .unwrap();

        assert_eq!(layout.panes(), vec![outline, editor]);
        assert_eq!(layout.number(outline), Some(2));
        assert_eq!(layout.number(editor), Some(1));
        assert_eq!(layout.focused(), editor);
    }

    #[test]
    fn restores_a_closed_stable_pane_id_without_reusing_ids() {
        let mut layout = PaneLayout::default();
        let reference = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.close(1).unwrap();
        assert_eq!(layout.panes(), vec![reference]);
        layout
            .split_with_existing_id(Orientation::Horizontal, 5_000, WIDE, 20, 8, 1)
            .unwrap();
        assert_eq!(layout.panes(), vec![reference, 1]);
        assert_eq!(layout.focused(), reference);
        let before = layout.clone();
        assert_eq!(
            layout.split_with_existing_id(Orientation::Vertical, 5_000, WIDE, 20, 8, 1),
            Err(LayoutError::UnknownPane)
        );
        assert_eq!(layout, before);
    }

    #[test]
    fn focused_pane_resize_changes_the_nearest_divider_in_expected_direction() {
        let mut layout = PaneLayout::default();
        let first = layout.focused();
        let second = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(second).unwrap();
        layout.resize_focused_parent(true).unwrap();
        let PaneNode::Split { ratio, .. } = layout.root() else {
            panic!("split root expected");
        };
        assert_eq!(*ratio, 4_500, "focused second pane should grow to the left");
        layout.focus(first).unwrap();
        layout.resize_focused_parent(true).unwrap();
        let PaneNode::Split { ratio, .. } = layout.root() else {
            panic!("split root expected");
        };
        assert_eq!(*ratio, 5_000, "focused first pane should grow to the right");
        layout.only_focused();
        assert_eq!(
            layout.resize_focused_parent(true),
            Err(LayoutError::NoParentSplit)
        );
        assert_eq!(layout.focused(), first);
        assert!(second > first);
    }

    #[test]
    fn resize_at_or_beyond_limits_never_moves_in_the_wrong_direction() {
        let mut layout = PaneLayout::default();
        let first = layout.focused();
        let second = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        for (ratio, focus, grow) in [
            (9_000, first, true),
            (9_500, second, false),
            (1_000, first, false),
            (500, second, true),
        ] {
            layout.resize_parent_split(first, ratio).unwrap();
            layout.focus(focus).unwrap();
            let before = layout.clone();
            assert_eq!(
                layout.resize_focused_parent(grow),
                Err(LayoutError::ResizeLimitReached)
            );
            assert_eq!(layout, before);
            layout.resize_focused_parent(!grow).unwrap();
            assert_ne!(layout, before);
        }
    }

    #[test]
    fn resizing_a_leaf_changes_only_its_immediate_parent_split() {
        let mut layout = PaneLayout::default();
        let a = layout.focused();
        let b = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let original = layout.root().clone();
        layout.resize_parent_split(b, 6_000).unwrap();
        let PaneNode::Split { ratio, .. } = layout.root() else {
            panic!("expected root split")
        };
        assert_eq!(*ratio, 6_000);
        assert_eq!(layout.panes(), vec![a, b]);
        assert_ne!(layout.root(), &original);
        assert_eq!(
            layout.resize_parent_split(999, 6_000),
            Err(LayoutError::UnknownPane)
        );
    }

    #[test]
    fn remapping_panes_preserves_tree_and_focus_and_rejects_duplicate_ids() {
        let mut layout = PaneLayout::default();
        let a = layout.focused();
        let b = layout
            .split(Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(b).unwrap();
        let c = layout
            .split(Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        layout.focus(c).unwrap();
        let tree_before = layout.root().clone();
        assert_eq!(layout.focused(), c);

        layout.remap_panes(&[(a, 11), (b, 22), (c, 33)]).unwrap();
        assert_eq!(layout.panes(), vec![11, 22, 33]);
        assert_eq!(layout.focused(), 33);
        assert_ne!(layout.root(), &tree_before);
        assert_eq!(
            layout.split(Orientation::Vertical, 5_000, WIDE, 20, 8),
            Ok(34)
        );

        let mut unchanged = PaneLayout::default();
        let before = unchanged.clone();
        assert_eq!(
            unchanged.remap_panes(&[(1, 4), (1, 4)]),
            Err(LayoutError::UnknownPane)
        );
        assert_eq!(unchanged, before);
    }
}
