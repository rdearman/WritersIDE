//! Pane identity and view state registry.
//!
//! This module is the current boundary for pane lifecycle state. It is being
//! migrated incrementally; the terminal still has legacy primary/additional
//! consumers which are tracked as architectural debt in DEVELOPMENT_STATUS.

use super::*;

#[derive(Clone, Debug)]
pub(super) struct PaneState {
    pub(super) pane_id: u64,
    pub(super) layout_id: Option<u64>,
    pub(super) workspace: Workspace,
    pub(super) selected: usize,
    pub(super) selection_key: Option<String>,
    pub(super) source_key: String,
    pub(super) scene_id: Option<SceneId>,
    pub(super) title: String,
    pub(super) content: String,
    pub(super) scroll: usize,
    pub(super) follow_context: bool,
    pub(super) shared_scene: bool,
    pub(super) cursor: (usize, usize),
    pub(super) selection_anchor: Option<usize>,
    pub(super) text_selection_anchor: Option<(usize, usize)>,
    pub(super) proofreading: Option<ProofreadingReview>,
    pub(super) spelling: Option<SpellCheckReview>,
    pub(super) unicode: Option<UnicodeReview>,
    pub(super) thesaurus: Option<ThesaurusReview>,
    pub(super) editor_selection: Option<(usize, usize)>,
    pub(super) ownership: PaneOwnership,
}

/// Pane ownership controls lifecycle only. Every pane is otherwise an equal,
/// independent buffer and interaction context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum PaneOwnership {
    Author,
    ApplicationTemporary { activity_id: String },
}

impl PaneState {
    pub(super) fn primary() -> Self {
        Self {
            pane_id: 1,
            layout_id: Some(1),
            workspace: Workspace::Editor,
            selected: 0,
            selection_key: None,
            source_key: "manuscript-editor".into(),
            scene_id: None,
            title: "Manuscript".into(),
            content: String::new(),
            scroll: 0,
            follow_context: false,
            shared_scene: false,
            cursor: (0, 0),
            selection_anchor: None,
            text_selection_anchor: None,
            proofreading: None,
            spelling: None,
            unicode: None,
            thesaurus: None,
            editor_selection: None,
            ownership: PaneOwnership::Author,
        }
    }
}

/// Panes are stored homogeneously and addressed by stable identity. The
/// compatibility accessors remain temporarily while call sites migrate.
#[derive(Clone, Debug)]
pub(super) struct PaneStates {
    pub(super) panes: Vec<PaneState>,
    pub(super) focused_id: u64,
    /// Stable identity of the most recently chosen non-manuscript pane.
    pub(super) selected_additional_id: Option<u64>,
}

impl Default for PaneStates {
    fn default() -> Self {
        Self {
            panes: vec![PaneState::primary()],
            focused_id: 1,
            selected_additional_id: None,
        }
    }
}

impl PaneStates {
    pub(super) fn get(&self, pane_id: u64) -> Option<&PaneState> {
        self.panes.iter().find(|pane| pane.pane_id == pane_id)
    }

    pub(super) fn get_mut(&mut self, pane_id: u64) -> Option<&mut PaneState> {
        self.panes.iter_mut().find(|pane| pane.pane_id == pane_id)
    }

    pub(super) fn pane_one(&self) -> &PaneState {
        self.get(1).expect("pane 1 is always present")
    }

    pub(super) fn pane_one_mut(&mut self) -> &mut PaneState {
        self.get_mut(1).expect("pane 1 is always present")
    }

    pub(super) fn additional(&self) -> &[PaneState] {
        self.panes.get(1..).unwrap_or_default()
    }

    pub(super) fn additional_mut(&mut self) -> &mut [PaneState] {
        self.panes.get_mut(1..).unwrap_or_default()
    }

    pub(super) fn focused_additional_index(&self) -> usize {
        let target = if self.focused_id != 1 {
            self.focused_id
        } else {
            self.selected_additional_id
                .or_else(|| self.additional().first().map(|pane| pane.pane_id))
                .unwrap_or(0)
        };
        self.additional()
            .iter()
            .position(|pane| pane.pane_id == target || pane.layout_id == Some(target))
            .unwrap_or(0)
    }

    pub(super) fn select_additional_index(&mut self, index: usize) -> bool {
        let Some(pane) = self.additional().get(index) else {
            return false;
        };
        self.selected_additional_id = Some(pane.pane_id);
        true
    }

    pub(super) fn push(&mut self, pane: PaneState) {
        self.panes.push(pane);
    }

    pub(super) fn remove_id(&mut self, pane_id: u64) -> Option<PaneState> {
        let index = self.panes.iter().position(|pane| pane.pane_id == pane_id)?;
        if self.selected_additional_id == Some(pane_id) {
            self.selected_additional_id = self
                .additional()
                .iter()
                .find(|pane| pane.pane_id != pane_id)
                .map(|pane| pane.pane_id);
        }
        if index == 0 {
            self.panes
                .get_mut(index)
                .map(|pane| pane.layout_id = None)?;
            None
        } else {
            Some(self.panes.remove(index))
        }
    }

    pub(super) fn focused_secondary(&self) -> Option<&PaneState> {
        if self.focused_id == 1 {
            return None;
        }
        self.get(self.focused_id)
            .or_else(|| self.additional().get(self.focused_additional_index()))
    }

    pub(super) fn focused_secondary_mut(&mut self) -> Option<&mut PaneState> {
        if self.focused_id == 1 {
            return None;
        }
        let focused_id = self.focused_id;
        if self.get(focused_id).is_some() {
            self.get_mut(focused_id)
        } else {
            let index = self.focused_additional_index();
            self.additional_mut().get_mut(index)
        }
    }
}
