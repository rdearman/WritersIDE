//! Pane identity, pane-local view state, and document buffer registry.
//!
//! Workspace selection is owned by each registered pane. The terminal's
//! focused-pane dereference exposes that view to existing command handlers;
//! `AppState` does not keep a second active-workspace field. Some older
//! primary/additional consumers remain and are tracked in DEVELOPMENT_STATUS.

use super::*;

/// In-memory manuscript texts indexed by stable document identity. Panes refer
/// to these identities through `source_key`; focusing another view selects a
/// buffer without moving its text out of or into a pane.
#[derive(Clone, Debug)]
pub(super) struct DocumentBuffers {
    active_id: String,
    documents: BTreeMap<String, DocumentBuffer>,
}

#[derive(Clone, Debug)]
pub(super) struct DocumentBuffer {
    lines: Vec<String>,
    loaded: bool,
    pub(super) saved_hash: String,
    pub(super) dirty: bool,
    pub(super) undo_stack: Vec<EditorSnapshot>,
    pub(super) redo_stack: Vec<EditorSnapshot>,
}

impl Default for DocumentBuffers {
    fn default() -> Self {
        let initial = DocumentBuffer {
            loaded: true,
            ..DocumentBuffer::default()
        };
        Self {
            active_id: "manuscript-editor".into(),
            documents: BTreeMap::from([("manuscript-editor".into(), initial)]),
        }
    }
}

impl From<Vec<String>> for DocumentBuffers {
    fn from(lines: Vec<String>) -> Self {
        let mut buffers = Self::default();
        buffers.replace_active(lines);
        buffers
    }
}

impl Default for DocumentBuffer {
    fn default() -> Self {
        Self {
            lines: vec![String::new()],
            loaded: false,
            saved_hash: String::new(),
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
}

impl std::ops::Deref for DocumentBuffer {
    type Target = Vec<String>;

    fn deref(&self) -> &Self::Target {
        &self.lines
    }
}

impl std::ops::DerefMut for DocumentBuffer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.lines
    }
}

impl DocumentBuffers {
    pub(super) fn active_id(&self) -> &str {
        &self.active_id
    }

    pub(super) fn activate(&mut self, id: impl Into<String>) {
        self.active_id = id.into();
        let buffer = self.documents.entry(self.active_id.clone()).or_default();
        if self.active_id.starts_with("scratch-buffer:") {
            buffer.loaded = true;
        }
    }

    pub(super) fn seed_loaded_buffer(&mut self, id: impl Into<String>, lines: Vec<String>) {
        let id = id.into();
        let buffer = self.documents.entry(id).or_default();
        buffer.lines = lines;
        buffer.loaded = true;
        buffer.saved_hash.clear();
        buffer.dirty = false;
        buffer.undo_stack.clear();
        buffer.redo_stack.clear();
    }

    pub(super) fn replace_active(&mut self, lines: Vec<String>) {
        let buffer = self
            .documents
            .get_mut(&self.active_id)
            .expect("active document buffer must be registered");
        buffer.lines = lines;
        buffer.loaded = true;
    }

    pub(super) fn get_buffer(&self, id: &str) -> Option<&DocumentBuffer> {
        self.documents.get(id).filter(|buffer| buffer.loaded)
    }

    pub(super) fn dirty_manuscript_buffers(&self) -> Vec<(String, Vec<String>, String)> {
        self.documents
            .iter()
            .filter(|(id, buffer)| {
                buffer.dirty && (id.starts_with("scene:") || id.starts_with("content-unit:"))
            })
            .map(|(id, buffer)| (id.clone(), buffer.lines.clone(), buffer.saved_hash.clone()))
            .collect()
    }

    pub(super) fn has_dirty_manuscript_buffers(&self) -> bool {
        self.documents.iter().any(|(id, buffer)| {
            buffer.dirty && (id.starts_with("scene:") || id.starts_with("content-unit:"))
        })
    }

    pub(super) fn has_dirty_buffers(&self) -> bool {
        self.documents.values().any(|buffer| buffer.dirty)
    }

    pub(super) fn mark_saved(&mut self, id: &str, hash: String) {
        if let Some(buffer) = self.documents.get_mut(id) {
            buffer.saved_hash = hash;
            buffer.dirty = false;
        }
    }

    pub(super) fn discard_dirty_buffers(&mut self) {
        for buffer in self.documents.values_mut() {
            buffer.dirty = false;
        }
    }
}

impl std::ops::Deref for DocumentBuffers {
    type Target = DocumentBuffer;

    fn deref(&self) -> &Self::Target {
        self.documents
            .get(&self.active_id)
            .expect("active document buffer must be registered")
    }
}

impl std::ops::DerefMut for DocumentBuffers {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.documents
            .get_mut(&self.active_id)
            .expect("active document buffer must be registered")
    }
}

impl<T, const N: usize> PartialEq<[T; N]> for DocumentBuffers
where
    String: PartialEq<T>,
{
    fn eq(&self, other: &[T; N]) -> bool {
        self.lines_eq(other.as_slice())
    }
}

impl<T> PartialEq<Vec<T>> for DocumentBuffers
where
    String: PartialEq<T>,
{
    fn eq(&self, other: &Vec<T>) -> bool {
        self.lines_eq(other.as_slice())
    }
}

impl DocumentBuffers {
    fn lines_eq<T>(&self, other: &[T]) -> bool
    where
        String: PartialEq<T>,
    {
        let lines = &self
            .documents
            .get(&self.active_id)
            .expect("active document buffer must be registered")
            .lines;
        lines.len() == other.len() && lines.iter().zip(other).all(|(line, other)| line == other)
    }
}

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
    /// Vertical position within this pane's buffer or view.
    pub(super) scroll: usize,
    pub(super) follow_context: bool,
    pub(super) shared_scene: bool,
    /// Text cursor in this pane; never part of a document undo snapshot.
    pub(super) cursor: (usize, usize),
    /// Selection in a read-only/reference text view.
    pub(super) selection_anchor: Option<usize>,
    pub(super) text_selection_anchor: Option<(usize, usize)>,
    pub(super) proofreading: Option<ProofreadingReview>,
    pub(super) spelling: Option<SpellCheckReview>,
    pub(super) unicode: Option<UnicodeReview>,
    pub(super) thesaurus: Option<ThesaurusReview>,
    /// Selection in editable manuscript text, owned by this pane.
    pub(super) editor_selection: Option<(usize, usize)>,
    /// Editor presentation state belongs to this pane, even when another pane
    /// shows the same document buffer.
    pub(super) narrowed_passage: Option<(usize, usize)>,
    pub(super) extra_cursors: Vec<(usize, usize)>,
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
            narrowed_passage: None,
            extra_cursors: Vec::new(),
            ownership: PaneOwnership::Author,
        }
    }
}

/// Panes are stored homogeneously and addressed by stable identity. Collection
/// order remains only for deterministic presentation and legacy call sites;
/// no pane has a privileged lifecycle position.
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
    pub(super) fn for_workspace(workspace: Workspace) -> Self {
        let mut panes = Self::default();
        panes.panes[0].workspace = workspace;
        panes
    }

    pub(super) fn get(&self, pane_id: u64) -> Option<&PaneState> {
        self.panes.iter().find(|pane| pane.pane_id == pane_id)
    }

    pub(super) fn get_mut(&mut self, pane_id: u64) -> Option<&mut PaneState> {
        self.panes.iter_mut().find(|pane| pane.pane_id == pane_id)
    }

    pub(super) fn for_layout(&self, layout_id: u64) -> Option<&PaneState> {
        self.panes
            .iter()
            .find(|pane| pane.layout_id == Some(layout_id))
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
                .panes
                .iter()
                .find(|pane| pane.pane_id != pane_id && pane.pane_id != self.focused_id)
                .map(|pane| pane.pane_id);
        }
        Some(self.panes.remove(index))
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

#[cfg(test)]
mod tests {
    use super::{DocumentBuffers, PaneState, PaneStates};

    #[test]
    fn document_contents_and_history_stay_with_stable_buffer_identity() {
        let mut buffers = DocumentBuffers::default();
        buffers.activate("scene:first");
        buffers.replace_active(vec!["First draft".into()]);
        buffers.saved_hash = "first-hash".into();
        buffers.dirty = true;
        buffers.undo_stack.push(crate::EditorSnapshot {
            lines: vec!["Before edit".into()],
            pane_view: crate::PaneEditCheckpoint {
                owner_pane_id: 1,
                cursor: (0, 0),
                selection: None,
            },
        });

        buffers.activate("scene:second");
        buffers.replace_active(vec!["Second draft".into()]);
        buffers.saved_hash = "second-hash".into();

        let first = buffers.get_buffer("scene:first").unwrap();
        assert_eq!(first.as_slice(), &["First draft"]);
        assert_eq!(first.saved_hash, "first-hash");
        assert!(first.dirty);
        assert_eq!(first.undo_stack[0].lines, ["Before edit"]);

        let second = buffers.get_buffer("scene:second").unwrap();
        assert_eq!(second.as_slice(), &["Second draft"]);
        assert_eq!(second.saved_hash, "second-hash");
        assert!(!second.dirty);
    }

    #[test]
    fn scratch_buffers_are_initialized_as_loaded_document_buffers() {
        let mut buffers = DocumentBuffers::default();
        buffers.activate("scratch-buffer:author-pane");
        assert!(buffers.get_buffer("scratch-buffer:author-pane").is_some());
    }

    #[test]
    fn restored_scratch_text_is_seeded_into_its_document_buffer() {
        let mut buffers = DocumentBuffers::default();
        buffers.seed_loaded_buffer(
            "scratch-buffer:restored-pane",
            vec!["Recovered notes".into()],
        );
        buffers.activate("scratch-buffer:restored-pane");
        assert_eq!(buffers.join("\n"), "Recovered notes");
        assert_eq!(
            buffers
                .get_buffer("scratch-buffer:restored-pane")
                .unwrap()
                .join("\n"),
            "Recovered notes"
        );
    }

    #[test]
    fn layout_leaf_resolves_to_stable_pane_identity_without_positional_assumptions() {
        let mut panes = PaneStates::default();
        let mut pane = PaneState::primary();
        pane.pane_id = 17;
        pane.layout_id = Some(3);
        pane.title = "Outline".into();
        panes.push(pane);

        assert_eq!(panes.for_layout(3).map(|pane| pane.pane_id), Some(17));
        assert_eq!(
            panes.for_layout(3).map(|pane| pane.title.as_str()),
            Some("Outline")
        );
        assert!(panes.for_layout(17).is_none());
    }

    #[test]
    fn removing_first_registered_pane_uses_same_lifecycle_as_every_other_pane() {
        let mut panes = PaneStates::default();
        let mut second = PaneState::primary();
        second.pane_id = 2;
        second.layout_id = Some(2);
        second.title = "Outline".into();
        panes.push(second);

        let removed = panes.remove_id(1).expect("first pane must be removed");
        assert_eq!(removed.pane_id, 1);
        assert!(panes.get(1).is_none());
        assert_eq!(panes.panes.len(), 1);
        assert_eq!(panes.get(2).unwrap().title, "Outline");
    }
}
