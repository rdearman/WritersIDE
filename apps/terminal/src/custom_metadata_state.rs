//! Lifecycle owner for an in-progress custom-field definition or edit.

use story_core::{CustomFieldOwner, CustomFieldOwnerKind, FieldId, FieldType, SceneId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CustomFieldDefinitionStage {
    Applicability,
    Name,
    EnumValues,
    EditChoices,
    EditDefault,
    ReferenceKind,
    Rename,
}

pub(super) struct PendingCustomFieldDefinition {
    pub(super) scene_id: SceneId,
    pub(super) owner: Option<CustomFieldOwner>,
    pub(super) applicable_owners: Option<Vec<CustomFieldOwnerKind>>,
    pub(super) field_id: Option<FieldId>,
    pub(super) field_type: Option<FieldType>,
    pub(super) name: Option<String>,
    pub(super) enum_values: Vec<String>,
    pub(super) reference_kind: Option<String>,
    pub(super) stage: CustomFieldDefinitionStage,
}

#[derive(Default)]
pub(super) struct CustomMetadataState {
    pending_definition: Option<PendingCustomFieldDefinition>,
    pending_scene_value: Option<(SceneId, FieldId)>,
    pending_scene_value_targets: Vec<SceneId>,
    pending_owner_value: Option<(CustomFieldOwner, FieldId)>,
    pending_owner_management: Option<(CustomFieldOwner, FieldId)>,
}

impl CustomMetadataState {
    pub(super) fn pending(&self) -> Option<&PendingCustomFieldDefinition> {
        self.pending_definition.as_ref()
    }

    pub(super) fn pending_mut(&mut self) -> Option<&mut PendingCustomFieldDefinition> {
        self.pending_definition.as_mut()
    }

    pub(super) fn set_pending(&mut self, pending: PendingCustomFieldDefinition) {
        self.pending_definition = Some(pending);
    }

    pub(super) fn clear_pending(&mut self) {
        self.pending_definition = None;
    }

    pub(super) fn pending_scene_value(&self) -> Option<(SceneId, FieldId)> {
        self.pending_scene_value
    }

    pub(super) fn set_scene_value(&mut self, pending: Option<(SceneId, FieldId)>) {
        self.pending_scene_value = pending;
    }

    pub(super) fn take_scene_value(&mut self) -> Option<(SceneId, FieldId)> {
        self.pending_scene_value.take()
    }

    pub(super) fn clear_scene_value(&mut self) {
        self.pending_scene_value = None;
    }

    pub(super) fn scene_value_targets(&self) -> &[SceneId] {
        &self.pending_scene_value_targets
    }

    pub(super) fn set_scene_value_targets(&mut self, targets: Vec<SceneId>) {
        self.pending_scene_value_targets = targets;
    }

    pub(super) fn clear_scene_value_targets(&mut self) {
        self.pending_scene_value_targets.clear();
    }

    pub(super) fn pending_owner_value(&self) -> Option<(CustomFieldOwner, FieldId)> {
        self.pending_owner_value
    }

    pub(super) fn set_owner_value(&mut self, pending: Option<(CustomFieldOwner, FieldId)>) {
        self.pending_owner_value = pending;
    }

    pub(super) fn take_owner_value(&mut self) -> Option<(CustomFieldOwner, FieldId)> {
        self.pending_owner_value.take()
    }

    pub(super) fn pending_owner_management(&self) -> Option<(CustomFieldOwner, FieldId)> {
        self.pending_owner_management
    }

    pub(super) fn set_owner_management(&mut self, pending: Option<(CustomFieldOwner, FieldId)>) {
        self.pending_owner_management = pending;
    }

    pub(super) fn take_owner_management(&mut self) -> Option<(CustomFieldOwner, FieldId)> {
        self.pending_owner_management.take()
    }
}

#[cfg(test)]
mod tests {
    use super::{CustomFieldDefinitionStage, CustomMetadataState, PendingCustomFieldDefinition};
    use story_core::SceneId;

    #[test]
    fn pending_custom_field_lifecycle_is_owned_and_cleared_atomically() {
        let mut state = CustomMetadataState::default();
        assert!(state.pending().is_none());

        state.set_pending(PendingCustomFieldDefinition {
            scene_id: SceneId::new(),
            owner: None,
            applicable_owners: None,
            field_id: None,
            field_type: None,
            name: Some("audience".into()),
            enum_values: Vec::new(),
            reference_kind: None,
            stage: CustomFieldDefinitionStage::Name,
        });
        assert!(state.pending().is_some());
        assert_eq!(
            state.pending().and_then(|pending| pending.name.as_deref()),
            Some("audience")
        );

        state.pending_mut().unwrap().stage = CustomFieldDefinitionStage::EnumValues;
        assert_eq!(
            state.pending().unwrap().stage,
            CustomFieldDefinitionStage::EnumValues
        );
        state.clear_pending();
        assert!(state.pending().is_none());
    }

    #[test]
    fn pending_metadata_value_edits_and_targets_are_owned_together() {
        use story_core::{CustomFieldOwner, FieldId};

        let scene = SceneId::new();
        let field = FieldId::new();
        let other_scene = SceneId::new();
        let owner = CustomFieldOwner::Book(story_core::ProjectId::new());
        let mut state = CustomMetadataState::default();

        state.set_scene_value(Some((scene, field)));
        state.set_scene_value_targets(vec![scene, other_scene]);
        state.set_owner_value(Some((owner, field)));
        state.set_owner_management(Some((owner, field)));

        assert_eq!(state.pending_scene_value(), Some((scene, field)));
        assert_eq!(state.scene_value_targets(), &[scene, other_scene]);
        assert_eq!(state.pending_owner_value(), Some((owner, field)));
        assert_eq!(state.take_owner_management(), Some((owner, field)));
        assert_eq!(state.take_owner_management(), None);

        assert_eq!(state.take_scene_value(), Some((scene, field)));
        state.clear_scene_value_targets();
        assert!(state.pending_scene_value().is_none());
        assert!(state.scene_value_targets().is_empty());
    }
}
