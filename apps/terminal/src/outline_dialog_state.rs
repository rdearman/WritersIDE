use super::{ConvertibleOutlineItem, ConvertibleOutlineKind};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BulkItemKind {
    Section,
    Chapter,
    Scene,
}

impl BulkItemKind {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Chapter => Self::Section,
            Self::Section => Self::Scene,
            Self::Scene => Self::Chapter,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Section => "Section",
            Self::Chapter => "Chapter",
            Self::Scene => "Scene",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct StructuralConversionDialog {
    pub(super) item: ConvertibleOutlineItem,
    pub(super) title: String,
    pub(super) current: ConvertibleOutlineKind,
    pub(super) choices: Vec<ConvertibleOutlineKind>,
    pub(super) selected: usize,
}

#[derive(Clone, Debug)]
pub(super) struct BulkNodeInsertDialog {
    pub(super) kind: BulkItemKind,
    pub(super) parent: Option<story_storage::OutlineParent>,
    pub(super) position: u32,
    pub(super) count: String,
    pub(super) first_number: String,
    pub(super) pattern: String,
    pub(super) scenes_per_chapter: String,
    pub(super) scene_pattern: String,
    pub(super) focus: usize,
}

/// Owns transient Outliner structural-operation dialogues as one lifecycle.
/// The operation handlers and renderer may inspect the typed dialogue state,
/// while the application no longer owns unrelated top-level optional fields.
#[derive(Clone, Debug, Default)]
pub(super) struct OutlineDialogState {
    structural_conversion: Option<StructuralConversionDialog>,
    bulk_node_insert: Option<BulkNodeInsertDialog>,
}

impl OutlineDialogState {
    pub(super) fn conversion(&self) -> Option<&StructuralConversionDialog> {
        self.structural_conversion.as_ref()
    }

    pub(super) fn conversion_mut(&mut self) -> Option<&mut StructuralConversionDialog> {
        self.structural_conversion.as_mut()
    }

    pub(super) fn set_conversion(&mut self, dialog: StructuralConversionDialog) {
        self.structural_conversion = Some(dialog);
    }

    pub(super) fn clear_conversion(&mut self) {
        self.structural_conversion = None;
    }

    pub(super) fn bulk_insert(&self) -> Option<&BulkNodeInsertDialog> {
        self.bulk_node_insert.as_ref()
    }

    pub(super) fn bulk_insert_mut(&mut self) -> Option<&mut BulkNodeInsertDialog> {
        self.bulk_node_insert.as_mut()
    }

    pub(super) fn set_bulk_insert(&mut self, dialog: BulkNodeInsertDialog) {
        self.bulk_node_insert = Some(dialog);
    }

    pub(super) fn clear_bulk_insert(&mut self) {
        self.bulk_node_insert = None;
    }

    pub(super) fn is_open(&self) -> bool {
        self.structural_conversion.is_some() || self.bulk_node_insert.is_some()
    }
}
