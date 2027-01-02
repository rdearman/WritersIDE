//! Pending author inputs that are completed by editing the manuscript.
//!
//! These workflows temporarily retain a stable document selection while an
//! author supplies index or publication text. The owner makes the lifecycle
//! explicit so cancellation and retries cannot silently lose that context.

use story_core::SceneId;

#[derive(Clone, Debug)]
pub(super) struct PendingSemanticIndexEntry {
    pub(super) entry_id: Option<story_core::IndexEntryId>,
    pub(super) scene_id: SceneId,
    pub(super) buffer_id: String,
    pub(super) buffer_revision: u64,
    pub(super) start_byte: u64,
    pub(super) end_byte: u64,
    pub(super) quote: String,
    pub(super) prefix: String,
    pub(super) suffix: String,
    pub(super) stage: u8,
    pub(super) term: String,
    pub(super) subentry: Option<String>,
    pub(super) sort_as: Option<String>,
    pub(super) see: Option<String>,
    pub(super) see_also: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PublicationReplacementInputStage {
    Pattern,
    Replacement,
}

#[derive(Clone, Debug)]
pub(super) struct PendingPublicationReplacement {
    pub(super) profile: String,
    pub(super) existing_index: Option<usize>,
    pub(super) stage: PublicationReplacementInputStage,
    pub(super) rule: story_document::PublicationReplacementRule,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BookPublicationField {
    Title,
    Author,
    Genre,
    QuickCompileFormat,
}

#[derive(Default)]
pub(super) struct DocumentInsertionState {
    semantic_index_entry: Option<PendingSemanticIndexEntry>,
    publication_replacement: Option<PendingPublicationReplacement>,
    book_publication_field: Option<BookPublicationField>,
}

impl DocumentInsertionState {
    pub(super) fn semantic_index_entry(&self) -> Option<&PendingSemanticIndexEntry> {
        self.semantic_index_entry.as_ref()
    }

    pub(super) fn set_semantic_index_entry(&mut self, pending: PendingSemanticIndexEntry) {
        self.semantic_index_entry = Some(pending);
    }

    pub(super) fn take_semantic_index_entry(&mut self) -> Option<PendingSemanticIndexEntry> {
        self.semantic_index_entry.take()
    }

    pub(super) fn clear_semantic_index_entry(&mut self) {
        self.semantic_index_entry = None;
    }

    pub(super) fn publication_replacement(&self) -> Option<&PendingPublicationReplacement> {
        self.publication_replacement.as_ref()
    }

    pub(super) fn take_publication_replacement(&mut self) -> Option<PendingPublicationReplacement> {
        self.publication_replacement.take()
    }

    pub(super) fn set_publication_replacement(&mut self, pending: PendingPublicationReplacement) {
        self.publication_replacement = Some(pending);
    }

    pub(super) fn set_book_publication_field(&mut self, field: BookPublicationField) {
        self.book_publication_field = Some(field);
    }

    pub(super) fn take_book_publication_field(&mut self) -> Option<BookPublicationField> {
        self.book_publication_field.take()
    }

    pub(super) fn has_book_publication_field(&self) -> bool {
        self.book_publication_field.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{BookPublicationField, DocumentInsertionState};

    #[test]
    fn book_field_input_is_consumed_once_and_can_be_rearmed() {
        let mut state = DocumentInsertionState::default();
        assert!(!state.has_book_publication_field());
        state.set_book_publication_field(BookPublicationField::Title);
        assert!(state.has_book_publication_field());
        assert_eq!(
            state.take_book_publication_field(),
            Some(BookPublicationField::Title)
        );
        assert_eq!(state.take_book_publication_field(), None);
    }
}
