//! Lifecycle owner for in-progress scene association editing dialogs.

use std::collections::BTreeSet;

use super::SceneId;

#[derive(Clone, Debug)]
pub(super) struct PendingScenePlotlineEdit {
    pub(super) scenes: Vec<SceneId>,
    pub(super) choices: Vec<(story_core::PlotlineId, String)>,
    pub(super) selected_plotline_ids: BTreeSet<story_core::PlotlineId>,
    pub(super) mixed_plotline_ids: BTreeSet<story_core::PlotlineId>,
    pub(super) original_selected_plotline_ids: BTreeSet<story_core::PlotlineId>,
    pub(super) original_mixed_plotline_ids: BTreeSet<story_core::PlotlineId>,
    pub(super) selected: usize,
    pub(super) inline_created: bool,
}

#[derive(Clone, Debug)]
pub(super) struct PendingSceneCharacterEdit {
    pub(super) scenes: Vec<SceneId>,
    pub(super) choices: Vec<(story_core::CharacterId, String)>,
    pub(super) roles: Vec<Option<story_core::ParticipationRole>>,
    pub(super) mixed: Vec<bool>,
    pub(super) original_roles: Vec<Option<story_core::ParticipationRole>>,
    pub(super) original_mixed: Vec<bool>,
    pub(super) selected: usize,
    pub(super) inline_created: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BulkSceneAssociationField {
    PovCharacter,
    StartLocation,
    EndLocation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BulkSceneAssociationChoice {
    Character(story_core::CharacterId),
    Location(story_core::LocationId),
}

#[derive(Clone, Debug)]
pub(super) struct PendingBulkSceneAssociationEdit {
    pub(super) scenes: Vec<SceneId>,
    pub(super) field: BulkSceneAssociationField,
    pub(super) choices: Vec<Option<BulkSceneAssociationChoice>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SceneAssociationCreation {
    PovCharacter(SceneId),
    Participant(Vec<SceneId>),
    StartLocation(SceneId),
    EndLocation(SceneId),
    Plotline(Vec<SceneId>),
}

#[derive(Default)]
pub(super) struct SceneAssociationState {
    plotline_edit: Option<PendingScenePlotlineEdit>,
    character_edit: Option<PendingSceneCharacterEdit>,
    creation: Option<SceneAssociationCreation>,
    bulk_edit: Option<PendingBulkSceneAssociationEdit>,
}

impl SceneAssociationState {
    pub(super) fn plotline_edit(&self) -> Option<&PendingScenePlotlineEdit> {
        self.plotline_edit.as_ref()
    }

    pub(super) fn plotline_edit_mut(&mut self) -> Option<&mut PendingScenePlotlineEdit> {
        self.plotline_edit.as_mut()
    }

    pub(super) fn set_plotline_edit(&mut self, edit: Option<PendingScenePlotlineEdit>) {
        self.plotline_edit = edit;
    }

    pub(super) fn character_edit(&self) -> Option<&PendingSceneCharacterEdit> {
        self.character_edit.as_ref()
    }

    pub(super) fn character_edit_mut(&mut self) -> Option<&mut PendingSceneCharacterEdit> {
        self.character_edit.as_mut()
    }

    pub(super) fn set_character_edit(&mut self, edit: Option<PendingSceneCharacterEdit>) {
        self.character_edit = edit;
    }

    pub(super) fn creation(&self) -> Option<&SceneAssociationCreation> {
        self.creation.as_ref()
    }

    pub(super) fn set_creation(&mut self, creation: Option<SceneAssociationCreation>) {
        self.creation = creation;
    }

    pub(super) fn take_creation(&mut self) -> Option<SceneAssociationCreation> {
        self.creation.take()
    }

    pub(super) fn bulk_edit(&self) -> Option<&PendingBulkSceneAssociationEdit> {
        self.bulk_edit.as_ref()
    }

    pub(super) fn set_bulk_edit(&mut self, edit: Option<PendingBulkSceneAssociationEdit>) {
        self.bulk_edit = edit;
    }
}

#[cfg(test)]
mod tests {
    use super::{SceneAssociationCreation, SceneAssociationState};
    use story_core::SceneId;

    #[test]
    fn association_creation_is_taken_from_its_owner_once() {
        let scene = SceneId::new();
        let mut state = SceneAssociationState::default();
        state.set_creation(Some(SceneAssociationCreation::PovCharacter(scene)));
        assert_eq!(
            state.creation(),
            Some(&SceneAssociationCreation::PovCharacter(scene))
        );
        assert_eq!(
            state.take_creation(),
            Some(SceneAssociationCreation::PovCharacter(scene))
        );
        assert!(state.creation().is_none());
    }
}
