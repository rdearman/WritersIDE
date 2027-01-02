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
}
