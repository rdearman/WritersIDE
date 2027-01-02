//! Owned state for the Find/Replace activity and its staged review previews.

use super::{FindPanel, SceneId};

#[derive(Clone, Debug)]
pub(super) struct MultiReplacePreview {
    pub(super) buffer_id: String,
    pub(super) source: String,
    pub(super) proposed: String,
    pub(super) ranges: Vec<std::ops::Range<usize>>,
}

#[derive(Clone, Debug)]
pub(super) struct ReplaceTarget {
    pub(super) scene: SceneId,
    pub(super) title: String,
    pub(super) expected_hash: String,
    pub(super) original: String,
    pub(super) proposed: String,
    pub(super) replacements: usize,
    pub(super) pattern: String,
    pub(super) replacement: String,
    pub(super) options: story_core::FindOptions,
    pub(super) language_tag: String,
    pub(super) accent_sensitive: bool,
    pub(super) selected_file: bool,
    pub(super) selected_matches: Vec<bool>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct FindReplaceState {
    panel: Option<FindPanel>,
    pending_targets: Option<Vec<ReplaceTarget>>,
    preview_target: usize,
    preview_match: usize,
    multi_preview: Option<MultiReplacePreview>,
}

impl FindReplaceState {
    pub(super) fn panel(&self) -> Option<&FindPanel> {
        self.panel.as_ref()
    }

    pub(super) fn panel_mut(&mut self) -> Option<&mut FindPanel> {
        self.panel.as_mut()
    }

    pub(super) fn set_panel(&mut self, panel: FindPanel) {
        self.panel = Some(panel);
    }

    pub(super) fn close_panel(&mut self) {
        self.panel = None;
    }

    pub(super) fn is_open(&self) -> bool {
        self.panel.is_some()
    }

    pub(super) fn is_closed(&self) -> bool {
        self.panel.is_none()
    }

    pub(super) fn pending_targets(&self) -> Option<&[ReplaceTarget]> {
        self.pending_targets.as_deref()
    }

    pub(super) fn pending_targets_cloned(&self) -> Option<Vec<ReplaceTarget>> {
        self.pending_targets.clone()
    }

    pub(super) fn pending_targets_mut(&mut self) -> Option<&mut Vec<ReplaceTarget>> {
        self.pending_targets.as_mut()
    }

    pub(super) fn set_pending_targets(&mut self, targets: Option<Vec<ReplaceTarget>>) {
        self.pending_targets = targets;
    }

    pub(super) fn take_pending_targets(&mut self) -> Option<Vec<ReplaceTarget>> {
        self.pending_targets.take()
    }

    pub(super) fn has_pending_targets(&self) -> bool {
        self.pending_targets.is_some()
    }

    pub(super) fn target_index(&self) -> usize {
        self.preview_target
    }

    pub(super) fn match_index(&self) -> usize {
        self.preview_match
    }

    pub(super) fn set_target_index(&mut self, index: usize) {
        self.preview_target = index;
    }

    pub(super) fn set_match_index(&mut self, index: usize) {
        self.preview_match = index;
    }

    pub(super) fn set_preview_position(&mut self, target: usize, matched: usize) {
        self.preview_target = target;
        self.preview_match = matched;
    }

    pub(super) fn multi_preview(&self) -> Option<&MultiReplacePreview> {
        self.multi_preview.as_ref()
    }

    pub(super) fn multi_preview_cloned(&self) -> Option<MultiReplacePreview> {
        self.multi_preview.clone()
    }

    pub(super) fn set_multi_preview(&mut self, preview: Option<MultiReplacePreview>) {
        self.multi_preview = preview;
    }

    pub(super) fn has_multi_preview(&self) -> bool {
        self.multi_preview.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::FindReplaceState;

    #[test]
    fn staged_preview_selection_and_position_are_owned_by_the_activity() {
        let mut state = FindReplaceState::default();
        assert!(state.is_closed());
        assert!(!state.has_pending_targets());
        assert!(!state.has_multi_preview());

        state.set_preview_position(3, 7);
        assert_eq!(state.target_index(), 3);
        assert_eq!(state.match_index(), 7);

        state.set_preview_position(0, 0);
        assert_eq!((state.target_index(), state.match_index()), (0, 0));
    }
}
