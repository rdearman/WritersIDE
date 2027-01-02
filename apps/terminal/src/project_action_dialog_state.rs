//! Project-level action dialogue lifecycles.

use story_core::{BookType, EntityRef, EventId, SceneId};

#[derive(Clone, Debug, Default)]
pub(super) struct ProjectActionDialogState {
    series_form: Option<SeriesActionForm>,
    book_type: Option<BookType>,
}

impl ProjectActionDialogState {
    pub(super) fn series_form(&self) -> Option<&SeriesActionForm> {
        self.series_form.as_ref()
    }
    pub(super) fn series_form_mut(&mut self) -> Option<&mut SeriesActionForm> {
        self.series_form.as_mut()
    }
    pub(super) fn take_series_form(&mut self) -> Option<SeriesActionForm> {
        self.series_form.take()
    }
    pub(super) fn set_series_form(&mut self, form: SeriesActionForm) {
        self.series_form = Some(form);
    }
    pub(super) fn clear_series_form(&mut self) {
        self.series_form = None;
    }
    pub(super) fn has_series_form(&self) -> bool {
        self.series_form.is_some()
    }

    pub(super) fn book_type(&self) -> Option<BookType> {
        self.book_type
    }
    pub(super) fn has_book_type(&self) -> bool {
        self.book_type.is_some()
    }
    pub(super) fn set_book_type(&mut self, book_type: BookType) {
        self.book_type = Some(book_type);
    }
    pub(super) fn take_book_type(&mut self) -> Option<BookType> {
        self.book_type.take()
    }
    pub(super) fn clear_book_type(&mut self) {
        self.book_type = None;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum SeriesFormKind {
    CreateSeries,
    CreateSeriesThenImport,
    SelectSeries,
    AddCurrentBook,
    NewBook,
    CreateStoryLink,
    CreateCrossReference,
    DeleteStoryLink,
    SetStoryStart,
    SetStoryDeadline,
    SetActiveStoryDeadline,
    CreateWritingGoal,
    CreateTimedStoryEvent,
    EditStoryEventChronology,
}

impl SeriesFormKind {
    pub(super) fn fields(self) -> &'static [&'static str] {
        match self {
            Self::CreateSeries | Self::CreateSeriesThenImport => {
                &["Series directory", "Series title"]
            }
            Self::SelectSeries => &["Series directory"],
            Self::AddCurrentBook => &["Book title"],
            Self::NewBook => &["Book folder", "Book title"],
            Self::CreateStoryLink => &[
                "Source entity name",
                "Target entity name",
                "Relationship type",
                "Label (optional)",
            ],
            Self::CreateCrossReference => &[
                "Destination item",
                "Destination passage (optional; Scene targets only)",
                "Label (optional)",
            ],
            Self::DeleteStoryLink => &[
                "Source entity name",
                "Target entity name",
                "Relationship type",
            ],
            Self::SetStoryStart => &["Fictional start date and time (YYYY-MM-DD HH:MM)"],
            Self::SetStoryDeadline => &[
                "Deadline name",
                "Fictional deadline date and time (YYYY-MM-DD HH:MM)",
            ],
            Self::SetActiveStoryDeadline => &["Active deadline name"],
            Self::CreateWritingGoal => &[
                "Goal title",
                "Start date (YYYY-MM-DD)",
                "End date (YYYY-MM-DD)",
                "Target words",
                "Baseline words",
                "Time zone (UTC or fixed offset)",
                "Success metric (raw or real)",
                "Scope (project or current scene)",
            ],
            Self::CreateTimedStoryEvent => &[
                "Event title",
                "Start story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "End story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "Source-time description",
            ],
            Self::EditStoryEventChronology => &[
                "Story event",
                "Start story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "End story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "Source-time description",
            ],
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct SeriesActionForm {
    pub(super) kind: SeriesFormKind,
    pub(super) values: Vec<String>,
    pub(super) input: String,
    pub(super) entity_choices: Vec<(String, EntityRef)>,
    pub(super) selected_entities: Vec<EntityRef>,
    pub(super) source_passage: Option<PendingCrossReferencePassage>,
    pub(super) event_choices: Vec<(String, EventId)>,
    pub(super) selected_event: Option<EventId>,
    pub(super) selected_choice: usize,
}

#[derive(Clone, Debug)]
pub(super) struct PendingCrossReferencePassage {
    pub(super) scene_id: SceneId,
    pub(super) buffer_id: String,
    pub(super) buffer_revision: u64,
    pub(super) start_byte: u64,
    pub(super) end_byte: u64,
    pub(super) quote: String,
    pub(super) prefix: String,
    pub(super) suffix: String,
}
