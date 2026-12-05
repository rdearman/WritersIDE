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
    next_id: u64,
    /// Focus stored in older session and named-layout files. Runtime focus is
    /// owned only by PaneStates; this field is consumed at the restore edge.
    #[serde(default, rename = "focused", skip_serializing)]
    legacy_focused: Option<u64>,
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
            next_id: 2,
            legacy_focused: None,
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
            next_id,
            legacy_focused: None,
            numbers: BTreeMap::from([(pane_id, 1)]),
        })
    }

    pub fn root(&self) -> &PaneNode {
        &self.root
    }

    /// Retrieve a legacy persisted focus value once while migrating a saved
    /// layout. It is never consulted by runtime layout or input operations.
    pub fn take_legacy_focus(&mut self) -> Option<u64> {
        self.legacy_focused.take()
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

    pub fn focus_number(&mut self, number: u8) -> Result<u64, LayoutError> {
        self.normalize_numbers();
        let id = self
            .panes()
            .into_iter()
            .find(|id| self.numbers.get(id) == Some(&number))
            .ok_or(LayoutError::UnknownPane)?;
        Ok(id)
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

    pub fn contains(&self, id: u64) -> bool {
        contains(&self.root, id)
    }

    pub fn focus_next(&self, focused_id: u64, reverse: bool) -> Result<u64, LayoutError> {
        let panes = self.panes();
        let index = panes
            .iter()
            .position(|id| *id == focused_id)
            .ok_or(LayoutError::UnknownPane)?;
        if panes.len() < 2 {
            return Ok(focused_id);
        }
        let next = if reverse {
            (index + panes.len() - 1) % panes.len()
        } else {
            (index + 1) % panes.len()
        };
        Ok(panes[next])
    }

    pub fn validate_focus(&self, id: u64) -> Result<(), LayoutError> {
        if !contains(&self.root, id) {
            return Err(LayoutError::UnknownPane);
        }
        Ok(())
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
        focused_id: u64,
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
            first: Box::new(PaneNode::Leaf(focused_id)),
            second: Box::new(PaneNode::Leaf(new_id)),
        };
        if !replace_leaf(&mut self.root, focused_id, replacement) {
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
        focused_id: u64,
        orientation: Orientation,
        ratio: u16,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
    ) -> Result<u64, LayoutError> {
        let new_id = self.split(
            focused_id,
            orientation,
            ratio,
            bounds,
            min_width,
            min_height,
        )?;
        if !swap_split_children(&mut self.root, focused_id, new_id) {
            return Err(LayoutError::UnknownPane);
        }
        Ok(new_id)
    }

    /// Split the focused leaf using the caller's stable pane identity and
    /// place that new pane before it in reading order. Pane registries use
    /// this to keep layout leaves and registered pane IDs identical.
    #[allow(clippy::too_many_arguments)] // Explicit focused identity avoids hidden layout focus state.
    pub fn split_before_focused_with_existing_id(
        &mut self,
        focused_id: u64,
        orientation: Orientation,
        ratio: u16,
        bounds: PaneRect,
        min_width: u16,
        min_height: u16,
        id: u64,
    ) -> Result<(), LayoutError> {
        self.split_with_existing_id(
            focused_id,
            orientation,
            ratio,
            bounds,
            min_width,
            min_height,
            id,
        )?;
        if !swap_split_children(&mut self.root, focused_id, id) {
            return Err(LayoutError::UnknownPane);
        }
        Ok(())
    }

    /// Adds a pane with an existing stable ID beside the focused leaf. This is
    /// used to restore a document view that was closed while its document
    /// remained open in the application state.
    #[allow(clippy::too_many_arguments)] // Explicit focused identity avoids hidden layout focus state.
    pub fn split_with_existing_id(
        &mut self,
        focused_id: u64,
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
        let old_new_id = self.split(
            focused_id,
            orientation,
            ratio,
            bounds,
            min_width,
            min_height,
        )?;
        if !replace_leaf(&mut self.root, old_new_id, PaneNode::Leaf(id)) {
            return Err(LayoutError::UnknownPane);
        }
        let number = self.numbers.remove(&old_new_id).unwrap_or(1);
        self.numbers.insert(id, number);
        self.next_id = self.next_id.max(id.saturating_add(1));
        Ok(())
    }

    /// Remove one leaf and promote its sibling subtree into the same region.
    pub fn close(&mut self, id: u64, focused_id: u64) -> Result<u64, LayoutError> {
        if self.pane_count() == 1 && focused_id == id {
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
        if focused_id == id {
            focus_after_close.ok_or(LayoutError::UnknownPane)
        } else if contains(&self.root, focused_id) {
            Ok(focused_id)
        } else {
            Err(LayoutError::UnknownPane)
        }
    }

    /// Keep the focused leaf and discard all other layout nodes.
    pub fn only_focused(&mut self, focused_id: u64) -> Result<(), LayoutError> {
        if !contains(&self.root, focused_id) {
            return Err(LayoutError::UnknownPane);
        }
        self.root = PaneNode::Leaf(focused_id);
        self.numbers.retain(|id, _| *id == focused_id);
        Ok(())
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
    pub fn resize_focused_parent(
        &mut self,
        focused_id: u64,
        grow: bool,
    ) -> Result<(), LayoutError> {
        match resize_focused_parent(&mut self.root, focused_id, grow) {
            Some(true) => Ok(()),
            Some(false) => Err(LayoutError::ResizeLimitReached),
            None if contains(&self.root, focused_id) => Err(LayoutError::NoParentSplit),
            None => Err(LayoutError::UnknownPane),
        }
    }

    pub fn rectangles(
        &self,
        focused_id: u64,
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
            return self
                .panes()
                .into_iter()
                .find(|id| *id == focused_id)
                .map(|id| vec![(id, bounds)])
                .unwrap_or_default();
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
        if let Some(focused) = self.legacy_focused.as_mut() {
            remap(focused);
        }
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
    fn geometry_has_no_runtime_focus_and_uses_explicit_focus_for_narrow_fallback() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let third = layout
            .split(second, Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.panes(), [17, second, third]);
        assert_eq!(layout.rectangles(17, WIDE, 20, 8).len(), 3);
        let narrow = PaneRect {
            width: 10,
            height: 4,
            ..WIDE
        };
        assert_eq!(layout.rectangles(third, narrow, 20, 8), [(third, narrow)]);
        assert!(layout.validate_focus(17).is_ok());
        assert_eq!(layout.validate_focus(99), Err(LayoutError::UnknownPane));
    }

    #[test]
    fn focus_traversal_returns_identity_without_mutating_layout_geometry() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        let third = layout
            .split(second, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let before = layout.clone();
        assert_eq!(layout.focus_next(17, false), Ok(second));
        assert_eq!(layout.focus_next(second, false), Ok(third));
        assert_eq!(layout.focus_next(17, true), Ok(third));
        assert_eq!(layout.focus_number(2), Ok(second));
        assert_eq!(layout, before);
        assert_eq!(layout.focus_next(99, false), Err(LayoutError::UnknownPane));
    }

    #[test]
    fn recursive_splits_replace_only_the_requested_geometry_leaf() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 4_000, WIDE, 20, 8)
            .unwrap();
        let left_before = layout.rectangles(17, WIDE, 20, 8)[0].1;
        let third = layout
            .split(second, Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        let regions = layout.rectangles(17, WIDE, 20, 8);
        assert_eq!(
            regions.iter().find(|(id, _)| *id == 17).unwrap().1,
            left_before
        );
        assert_eq!(layout.panes(), [17, second, third]);
    }

    #[test]
    fn swap_and_split_before_preserve_stable_numbers() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split_before_focused(17, Orientation::Vertical, 4_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.panes(), [second, 17]);
        assert_eq!(layout.number(second), Some(2));
        assert_eq!(layout.number(17), Some(1));
        layout.swap_positions(second, 17).unwrap();
        assert_eq!(layout.panes(), [17, second]);
        assert_eq!(layout.number(second), Some(2));
        assert_eq!(
            layout.swap_positions(second, 99),
            Err(LayoutError::UnknownPane)
        );
    }

    #[test]
    fn split_limits_and_invalid_geometry_leave_the_tree_unchanged() {
        let mut layout = PaneLayout::single(17).unwrap();
        let before = layout.clone();
        let narrow = PaneRect { width: 10, ..WIDE };
        assert_eq!(
            layout.split(17, Orientation::Vertical, 5_000, narrow, 20, 8),
            Err(LayoutError::InsufficientSpace)
        );
        assert_eq!(layout, before);
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let third = layout
            .split(second, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let fourth = layout
            .split(third, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let full = layout.clone();
        assert_eq!(
            layout.split(fourth, Orientation::Vertical, 5_000, WIDE, 20, 8),
            Err(LayoutError::PaneLimitReached)
        );
        assert_eq!(layout, full);
    }

    #[test]
    fn closing_returns_surviving_focus_and_never_stores_it_in_layout() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Horizontal, 5_000, WIDE, 20, 8)
            .unwrap();
        let third = layout
            .split(second, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.close(second, second), Ok(third));
        assert_eq!(layout.panes(), [17, third]);
        assert_eq!(layout.close(third, 17), Ok(17));
        assert_eq!(layout.close(17, 17), Err(LayoutError::CannotCloseOnlyPane));
    }

    #[test]
    fn maximize_retains_only_explicit_pane_and_split_can_be_restored() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let full = layout.clone();
        layout.only_focused(second).unwrap();
        assert_eq!(layout.panes(), [second]);
        assert_eq!(full.panes(), [17, second]);
    }

    #[test]
    fn restored_layout_rejects_duplicate_or_unregistered_panes() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert!(layout.is_valid_with_panes(&[17, second]));
        assert!(!layout.is_valid_with_panes(&[17, 23]));
        assert!(!layout.is_valid_with_panes(&[17, 17, second]));
        assert_eq!(
            layout.split_with_existing_id(17, Orientation::Vertical, 5_000, WIDE, 20, 8, second),
            Err(LayoutError::UnknownPane)
        );
    }

    #[test]
    fn resize_changes_nearest_parent_in_expected_direction() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let ratio = |layout: &PaneLayout| match layout.root() {
            PaneNode::Split { ratio, .. } => *ratio,
            _ => panic!("expected split"),
        };
        assert_eq!(layout.resize_focused_parent(second, true), Ok(()));
        assert!(ratio(&layout) < 5_000);
        let before = ratio(&layout);
        assert_eq!(layout.resize_focused_parent(17, true), Ok(()));
        assert!(ratio(&layout) > before);
        layout.only_focused(17).unwrap();
        assert_eq!(
            layout.resize_focused_parent(17, true),
            Err(LayoutError::NoParentSplit)
        );
    }

    #[test]
    fn pane_remapping_is_atomic_and_preserves_stable_slot_assignments() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        let before = layout.clone();
        assert_eq!(
            layout.remap_panes(&[(17, 44), (second, 44)]),
            Err(LayoutError::UnknownPane)
        );
        assert_eq!(layout, before);
        layout.remap_panes(&[(17, 44), (second, 55)]).unwrap();
        assert_eq!(layout.number(44), Some(1));
        assert_eq!(layout.number(55), Some(2));
    }

    #[test]
    fn legacy_focus_deserializes_once_but_is_not_serialized_again() {
        let mut layout: PaneLayout = serde_json::from_str(
            r#"{"root":{"Split":{"orientation":"Vertical","ratio":5000,"first":{"Leaf":17},"second":{"Leaf":23}}},"focused":23,"next_id":24}"#,
        )
        .unwrap();
        assert_eq!(layout.take_legacy_focus(), Some(23));
        assert_eq!(layout.take_legacy_focus(), None);
        let serialized = serde_json::to_value(layout).unwrap();
        assert!(serialized.get("focused").is_none());
    }

    #[test]
    fn remapping_preserves_geometry_and_numbers() {
        let mut layout = PaneLayout::single(17).unwrap();
        let second = layout
            .split(17, Orientation::Vertical, 5_000, WIDE, 20, 8)
            .unwrap();
        assert_eq!(layout.number(17), Some(1));
        assert_eq!(layout.number(second), Some(2));
        layout.remap_panes(&[(17, 101), (second, 202)]).unwrap();
        assert_eq!(layout.panes(), [101, 202]);
        assert_eq!(layout.number(101), Some(1));
        assert_eq!(layout.number(202), Some(2));
        assert!(layout.is_valid_with_panes(&[101, 202]));
    }
}
