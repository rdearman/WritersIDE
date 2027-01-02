//! Pending, validated plugin proposals awaiting author review or approval.

use story_core::{
    Character, CharacterId, CharacterRelationship, CustomFieldDefinition, CustomFieldOwner,
    FieldValue, NodeKind, SceneId,
};
use story_storage::OutlineParent;

#[derive(Clone, Debug, Default)]
pub(super) struct PluginProposalState {
    proposal: Option<PluginProposalPreview>,
    character_creation: Option<PluginCharacterProposalPreview>,
    character_update: Option<PluginCharacterUpdatePreview>,
    custom_metadata: Option<PluginCustomMetadataPreview>,
    character_association: Option<PluginCharacterAssociationPreview>,
    outline_creation: Option<PluginOutlineProposalPreview>,
    outline_movement: Option<PluginOutlineMovePreview>,
    relationships: Option<PluginRelationshipProposalPreview>,
    ai_request: Option<PluginAiRequestPreview>,
    pending_ai_request: Option<PluginAiRequestPreview>,
}

impl PluginProposalState {
    pub(super) fn proposal(&self) -> Option<&PluginProposalPreview> {
        self.proposal.as_ref()
    }
    pub(super) fn take_proposal(&mut self) -> Option<PluginProposalPreview> {
        self.proposal.take()
    }
    pub(super) fn set_proposal(&mut self, value: PluginProposalPreview) {
        self.proposal = Some(value);
    }

    #[cfg(test)]
    pub(super) fn character_creation(&self) -> Option<&PluginCharacterProposalPreview> {
        self.character_creation.as_ref()
    }
    pub(super) fn take_character_creation(&mut self) -> Option<PluginCharacterProposalPreview> {
        self.character_creation.take()
    }
    pub(super) fn set_character_creation(&mut self, value: PluginCharacterProposalPreview) {
        self.character_creation = Some(value);
    }

    pub(super) fn take_character_update(&mut self) -> Option<PluginCharacterUpdatePreview> {
        self.character_update.take()
    }
    pub(super) fn set_character_update(&mut self, value: PluginCharacterUpdatePreview) {
        self.character_update = Some(value);
    }

    pub(super) fn take_custom_metadata(&mut self) -> Option<PluginCustomMetadataPreview> {
        self.custom_metadata.take()
    }
    pub(super) fn set_custom_metadata(&mut self, value: PluginCustomMetadataPreview) {
        self.custom_metadata = Some(value);
    }

    pub(super) fn take_character_association(
        &mut self,
    ) -> Option<PluginCharacterAssociationPreview> {
        self.character_association.take()
    }
    pub(super) fn set_character_association(&mut self, value: PluginCharacterAssociationPreview) {
        self.character_association = Some(value);
    }

    pub(super) fn take_outline_creation(&mut self) -> Option<PluginOutlineProposalPreview> {
        self.outline_creation.take()
    }
    pub(super) fn set_outline_creation(&mut self, value: PluginOutlineProposalPreview) {
        self.outline_creation = Some(value);
    }

    pub(super) fn take_outline_movement(&mut self) -> Option<PluginOutlineMovePreview> {
        self.outline_movement.take()
    }
    pub(super) fn set_outline_movement(&mut self, value: PluginOutlineMovePreview) {
        self.outline_movement = Some(value);
    }

    pub(super) fn take_relationships(&mut self) -> Option<PluginRelationshipProposalPreview> {
        self.relationships.take()
    }
    pub(super) fn set_relationships(&mut self, value: PluginRelationshipProposalPreview) {
        self.relationships = Some(value);
    }

    pub(super) fn take_ai_request(&mut self) -> Option<PluginAiRequestPreview> {
        self.ai_request.take()
    }
    pub(super) fn set_ai_request(&mut self, value: PluginAiRequestPreview) {
        self.ai_request = Some(value);
    }

    pub(super) fn take_pending_ai_request(&mut self) -> Option<PluginAiRequestPreview> {
        self.pending_ai_request.take()
    }
    pub(super) fn set_pending_ai_request(&mut self, value: PluginAiRequestPreview) {
        self.pending_ai_request = Some(value);
    }
}

#[derive(Clone, Debug)]
pub(super) struct PluginProposalPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) buffer_id: String,
    pub(super) buffer_revision: u64,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) byte_offset: usize,
    pub(super) replace_range: Option<(usize, usize)>,
    pub(super) cursor: (usize, usize),
    pub(super) source: String,
    pub(super) text: String,
}

#[derive(Clone, Debug)]
pub(super) struct PluginCharacterProposalPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) characters: Vec<Character>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginCharacterUpdatePreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) before: Character,
    pub(super) after: Character,
    pub(super) fields: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginCustomMetadataPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) owner: CustomFieldOwner,
    pub(super) definition: CustomFieldDefinition,
    pub(super) before: Option<FieldValue>,
    pub(super) after: Option<FieldValue>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginCharacterAssociationPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) scene_id: SceneId,
    pub(super) scene_title: String,
    pub(super) characters: Vec<(CharacterId, String)>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginOutlineProposalPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) parent_id: String,
    pub(super) parent: OutlineParent,
    pub(super) position: u32,
    pub(super) items: Vec<(NodeKind, String, Option<String>)>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginOutlineMovePreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) item_id: String,
    pub(super) item_title: String,
    pub(super) direction: String,
}

#[derive(Clone, Debug)]
pub(super) struct PluginRelationshipProposalPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) project_id: String,
    pub(super) project_revision: String,
    pub(super) relationships: Vec<(CharacterRelationship, String, String)>,
}

#[derive(Clone, Debug)]
pub(super) struct PluginAiRequestPreview {
    pub(super) plugin_name: String,
    pub(super) command_label: String,
    pub(super) model: String,
    pub(super) instruction: String,
    pub(super) source_text: String,
}
