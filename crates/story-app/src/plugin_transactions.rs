//! Validated external-plugin mutations and conflict-checked Undo/Redo records.

use super::{AppError, Result, WriterApp};
use std::collections::{BTreeMap, BTreeSet};
use story_core::{
    Character, CharacterId, CharacterRelationship, CustomFieldDefinition, CustomFieldOwner,
    CustomFieldOwnerKind, FieldId, FieldValue, ParticipationRole, PlotlineId, SceneId,
};
use story_storage::StorageError;

#[derive(Clone)]
struct PluginCharacterCreationUndo {
    characters: Vec<PluginCharacterCreationEntry>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterCreationEntry {
    character: Character,
    custom_metadata: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
}

#[derive(Clone)]
struct PluginCharacterAssociationUndo {
    scene: SceneId,
    characters: Vec<CharacterId>,
    before: Vec<(CharacterId, ParticipationRole)>,
    after: Vec<(CharacterId, ParticipationRole)>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterRelationshipUndo {
    changes: Vec<(Option<CharacterRelationship>, Option<CharacterRelationship>)>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCharacterUpdateUndo {
    before: Character,
    after: Character,
    fields: BTreeSet<String>,
    applied: bool,
}

#[derive(Clone)]
struct PluginCustomMetadataUndo {
    owner: CustomFieldOwner,
    field: FieldId,
    before: Option<FieldValue>,
    after: Option<FieldValue>,
    applied: bool,
}

fn plugin_character_field(character: &Character, field: &str) -> Option<serde_json::Value> {
    let value = match field {
        "preferred_name" => serde_json::Value::String(character.preferred_name.clone()),
        "aliases" => serde_json::to_value(&character.aliases).ok()?,
        "description" => serde_json::Value::String(character.description.clone()),
        "background" => serde_json::Value::String(character.background.clone()),
        "goals" => serde_json::Value::String(character.goals.clone()),
        "motivations" => serde_json::Value::String(character.motivations.clone()),
        "secrets" => serde_json::Value::String(character.secrets.clone()),
        "internal_conflict" => serde_json::Value::String(character.internal_conflict.clone()),
        "external_conflict" => serde_json::Value::String(character.external_conflict.clone()),
        "status" => serde_json::Value::String(character.status.clone()),
        "role" => serde_json::Value::String(character.role.clone()),
        "public_mask" => serde_json::Value::String(character.public_mask.clone()),
        "vulnerability" => serde_json::Value::String(character.vulnerability.clone()),
        "moral_boundary" => serde_json::Value::String(character.moral_boundary.clone()),
        "notes" => serde_json::Value::String(character.notes.clone()),
        "primary_plotline_id" => character
            .primary_plotline_id
            .map(|id| serde_json::Value::String(id.to_string()))
            .unwrap_or(serde_json::Value::Null),
        _ => return None,
    };
    Some(value)
}

fn copy_plugin_character_fields(
    target: &mut Character,
    source: &Character,
    fields: &BTreeSet<String>,
) {
    for field in fields {
        match field.as_str() {
            "preferred_name" => target.preferred_name.clone_from(&source.preferred_name),
            "aliases" => target.aliases.clone_from(&source.aliases),
            "description" => target.description.clone_from(&source.description),
            "background" => target.background.clone_from(&source.background),
            "goals" => target.goals.clone_from(&source.goals),
            "motivations" => target.motivations.clone_from(&source.motivations),
            "secrets" => target.secrets.clone_from(&source.secrets),
            "internal_conflict" => target
                .internal_conflict
                .clone_from(&source.internal_conflict),
            "external_conflict" => target
                .external_conflict
                .clone_from(&source.external_conflict),
            "status" => target.status.clone_from(&source.status),
            "role" => target.role.clone_from(&source.role),
            "public_mask" => target.public_mask.clone_from(&source.public_mask),
            "vulnerability" => target.vulnerability.clone_from(&source.vulnerability),
            "moral_boundary" => target.moral_boundary.clone_from(&source.moral_boundary),
            "notes" => target.notes.clone_from(&source.notes),
            "primary_plotline_id" => target.primary_plotline_id = source.primary_plotline_id,
            _ => unreachable!("plugin Character fields are validated before use"),
        }
    }
}

fn plugin_character_fields_match(
    left: &Character,
    right: &Character,
    fields: &BTreeSet<String>,
) -> bool {
    fields
        .iter()
        .all(|field| plugin_character_field(left, field) == plugin_character_field(right, field))
}
#[derive(Default)]
pub(super) struct PluginTransactionState {
    last_plugin_character_creation: Option<PluginCharacterCreationUndo>,
    last_plugin_character_association: Option<PluginCharacterAssociationUndo>,
    last_plugin_character_relationship: Option<PluginCharacterRelationshipUndo>,
    last_plugin_character_update: Option<PluginCharacterUpdateUndo>,
    last_plugin_custom_metadata: Option<PluginCustomMetadataUndo>,
}

impl PluginTransactionState {
    fn clear(&mut self) {
        *self = Self::default();
    }

    fn record_character_creation(&mut self, undo: PluginCharacterCreationUndo) {
        self.clear();
        self.last_plugin_character_creation = Some(undo);
    }

    fn record_character_association(&mut self, undo: PluginCharacterAssociationUndo) {
        self.clear();
        self.last_plugin_character_association = Some(undo);
    }

    fn record_character_relationship(&mut self, undo: PluginCharacterRelationshipUndo) {
        self.clear();
        self.last_plugin_character_relationship = Some(undo);
    }

    fn record_character_update(&mut self, undo: PluginCharacterUpdateUndo) {
        self.clear();
        self.last_plugin_character_update = Some(undo);
    }

    fn record_custom_metadata(&mut self, undo: PluginCustomMetadataUndo) {
        self.clear();
        self.last_plugin_custom_metadata = Some(undo);
    }
}

impl WriterApp {
    /// Create a bounded group of proposed Character dossiers as one storage
    /// transaction and one guarded Undo/Redo operation.
    pub fn create_character_records_from_plugin(
        &mut self,
        characters: &[Character],
    ) -> Result<Vec<CharacterId>> {
        let mut canonical = Vec::with_capacity(characters.len());
        for character in characters {
            let mut value = character.clone();
            value.full_name = value.full_name.trim().to_owned();
            value.preferred_name = value.preferred_name.trim().to_owned();
            value.aliases = value
                .aliases
                .iter()
                .map(|alias| alias.trim().to_owned())
                .collect();
            value.aliases.sort_by_key(|alias| alias.to_lowercase());
            canonical.push(value);
        }
        self.store.add_character_records(&canonical)?;
        let mut created = Vec::with_capacity(canonical.len());
        for character in canonical {
            let custom_metadata = self
                .store
                .custom_field_values_for_owner(CustomFieldOwner::Character(character.id))?;
            created.push(PluginCharacterCreationEntry {
                character,
                custom_metadata,
            });
        }
        let ids = created
            .iter()
            .map(|entry| entry.character.id)
            .collect::<Vec<_>>();
        self.plugin_transactions
            .record_character_creation(PluginCharacterCreationUndo {
                characters: created,
                applied: true,
            });
        Ok(ids)
    }

    pub fn can_undo_plugin_character_creation(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_creation
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn can_redo_plugin_character_creation(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_creation
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_plugin_character_creation(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_creation
            .clone()
        else {
            return Ok(None);
        };
        if !undo.applied {
            return Ok(None);
        }
        let expected = undo
            .characters
            .iter()
            .map(|entry| {
                (
                    entry.character.clone(),
                    entry
                        .custom_metadata
                        .iter()
                        .map(|(definition, value)| (definition.id, value.clone()))
                        .collect(),
                )
            })
            .collect::<Vec<_>>();
        self.store
            .delete_character_records_if_unchanged(&expected)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_creation
            .as_mut()
        {
            current.applied = false;
        }
        Ok(undo.characters.first().map(|entry| entry.character.id))
    }

    pub fn redo_plugin_character_creation(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_creation
            .clone()
        else {
            return Ok(None);
        };
        if undo.applied {
            return Ok(None);
        }
        let current_definitions = self
            .store
            .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?;
        let expected_definitions = undo
            .characters
            .first()
            .map(|entry| {
                entry
                    .custom_metadata
                    .iter()
                    .map(|(definition, _)| definition.clone())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if current_definitions != expected_definitions {
            return Err(StorageError::Conflict(
                "Character metadata definitions changed while the creation was undone; redo was refused".into(),
            ).into());
        }
        self.store.add_character_records(
            &undo
                .characters
                .iter()
                .map(|entry| entry.character.clone())
                .collect::<Vec<_>>(),
        )?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_creation
            .as_mut()
        {
            current.applied = true;
        }
        Ok(undo.characters.first().map(|entry| entry.character.id))
    }

    /// Add a Character to one active Scene through the normal project service.
    /// The inverse is guarded by the full participant set so Undo cannot
    /// silently overwrite later author edits.
    pub fn associate_character_from_plugin(
        &mut self,
        scene: SceneId,
        character: CharacterId,
    ) -> Result<bool> {
        Ok(self
            .associate_characters_from_plugin(scene, &[character])?
            .is_some())
    }

    /// Add a bounded set of Characters to one Scene using one canonical
    /// service write and one conflict-checked Undo/Redo operation.
    pub fn associate_characters_from_plugin(
        &mut self,
        scene: SceneId,
        characters: &[CharacterId],
    ) -> Result<Option<CharacterId>> {
        if characters.is_empty() || characters.len() > 100 {
            return Err(StorageError::Invalid(
                "a plugin Character association batch must contain between 1 and 100 Characters"
                    .into(),
            )
            .into());
        }
        self.get_scene(scene)?;
        let mut unique = BTreeSet::new();
        for character in characters {
            if !unique.insert(*character) {
                return Err(AppError::Domain(
                    "Character association batch contains a duplicate Character".into(),
                ));
            }
            self.get_character(*character)?;
        }
        let mut before = self.scene_character_participation(scene)?;
        before.sort_by_key(|(id, _)| id.to_string());
        if characters
            .iter()
            .any(|character| before.iter().any(|(id, _)| id == character))
        {
            return Err(AppError::Domain(
                "a Character in the association batch is already associated with this Scene".into(),
            ));
        }
        let mut after = before.clone();
        after.extend(
            characters
                .iter()
                .copied()
                .map(|character| (character, ParticipationRole::Mentioned)),
        );
        after.sort_by_key(|(id, _)| id.to_string());
        self.set_scene_characters(scene, &after)?;
        self.plugin_transactions
            .record_character_association(PluginCharacterAssociationUndo {
                scene,
                characters: characters.to_vec(),
                before,
                after,
                applied: true,
            });
        Ok(characters.first().copied())
    }

    pub fn can_undo_plugin_character_association(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_association
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn can_redo_plugin_character_association(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_association
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_plugin_character_association(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_association
            .clone()
        else {
            return Ok(None);
        };
        if !undo.applied {
            return Ok(None);
        }
        let mut current = self.scene_character_participation(undo.scene)?;
        current.sort_by_key(|(id, _)| id.to_string());
        if current != undo.after {
            return Err(StorageError::Conflict(
                "Scene character associations changed after plugin association; Undo was refused to preserve those edits".into(),
            )
            .into());
        }
        self.set_scene_characters(undo.scene, &undo.before)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_association
            .as_mut()
        {
            current.applied = false;
        }
        Ok(undo.characters.first().copied())
    }

    pub fn redo_plugin_character_association(&mut self) -> Result<Option<CharacterId>> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_association
            .clone()
        else {
            return Ok(None);
        };
        if undo.applied {
            return Ok(None);
        }
        let mut current = self.scene_character_participation(undo.scene)?;
        current.sort_by_key(|(id, _)| id.to_string());
        if current != undo.before {
            return Err(StorageError::Conflict(
                "Scene character associations changed after plugin Undo; Redo was refused to preserve those edits".into(),
            )
            .into());
        }
        self.set_scene_characters(undo.scene, &undo.after)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_association
            .as_mut()
        {
            current.applied = true;
        }
        Ok(undo.characters.first().copied())
    }

    /// Set one directed Character relationship through WIDE's application
    /// service. Undo and Redo are refused when a later edit changed the edge.
    pub fn set_character_relationship_from_plugin(
        &mut self,
        after: &CharacterRelationship,
    ) -> Result<()> {
        self.set_character_relationships_from_plugin(std::slice::from_ref(after))
    }

    /// Apply a bounded set of directed plugin relationship proposals as one
    /// guarded persistence and Undo/Redo operation.
    pub fn set_character_relationships_from_plugin(
        &mut self,
        after: &[CharacterRelationship],
    ) -> Result<()> {
        if after.is_empty() || after.len() > 100 {
            return Err(StorageError::Invalid(
                "a plugin relationship batch must contain between 1 and 100 edges".into(),
            )
            .into());
        }
        let mut changes = Vec::with_capacity(after.len());
        for relationship in after {
            self.get_character(relationship.source_character_id)?;
            self.get_character(relationship.target_character_id)?;
            let before = self.store.character_relationship_record(
                relationship.source_character_id,
                relationship.target_character_id,
            )?;
            changes.push((before, Some(relationship.clone())));
        }
        self.store
            .apply_character_relationship_changes_if_unchanged(&changes)?;
        self.plugin_transactions
            .record_character_relationship(PluginCharacterRelationshipUndo {
                changes,
                applied: true,
            });
        Ok(())
    }

    pub fn can_undo_plugin_character_relationship(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_relationship
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn can_redo_plugin_character_relationship(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_relationship
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_plugin_character_relationship(&mut self) -> Result<bool> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_relationship
            .clone()
        else {
            return Ok(false);
        };
        if !undo.applied {
            return Ok(false);
        }
        let reverse = undo
            .changes
            .iter()
            .map(|(before, after)| (after.clone(), before.clone()))
            .collect::<Vec<_>>();
        self.store
            .apply_character_relationship_changes_if_unchanged(&reverse)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_relationship
            .as_mut()
        {
            current.applied = false;
        }
        Ok(true)
    }

    pub fn redo_plugin_character_relationship(&mut self) -> Result<bool> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_relationship
            .clone()
        else {
            return Ok(false);
        };
        if undo.applied {
            return Ok(false);
        }
        self.store
            .apply_character_relationship_changes_if_unchanged(&undo.changes)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_relationship
            .as_mut()
        {
            current.applied = true;
        }
        Ok(true)
    }

    /// Return the result of applying a validated plugin dossier patch without
    /// persisting it. The plugin boundary uses this for its author-facing
    /// proposal preview; callers still apply only through the service below.
    pub fn preview_plugin_character_update(
        &self,
        id: CharacterId,
        fields: &BTreeMap<String, serde_json::Value>,
    ) -> Result<story_core::Character> {
        if fields.is_empty() || fields.len() > 24 {
            return Err(AppError::Domain(
                "Character update must contain between 1 and 24 fields".into(),
            ));
        }
        let mut character = self.get_character(id)?;
        for (field, value) in fields {
            if field == "aliases" {
                let aliases = value
                    .as_array()
                    .ok_or_else(|| AppError::Domain("aliases must be a list of strings".into()))?;
                if aliases.len() > 64
                    || aliases.iter().any(|alias| {
                        alias.as_str().is_none_or(|text| {
                            text.trim().is_empty() || text.len() > 256 || text.contains('\0')
                        })
                    })
                {
                    return Err(AppError::Domain(
                        "aliases must contain at most 64 non-empty strings of 256 bytes or fewer"
                            .into(),
                    ));
                }
            } else if field != "primary_plotline_id"
                && value
                    .as_str()
                    .is_some_and(|text| text.len() > 16 * 1024 || text.contains('\0'))
            {
                return Err(AppError::Domain(format!(
                    "Character field '{field}' exceeds limits or contains NUL"
                )));
            }
            let text = || {
                value.as_str().ok_or_else(|| {
                    AppError::Domain(format!("Character field '{field}' must be text"))
                })
            };
            match field.as_str() {
                "preferred_name" => character.preferred_name = text()?.trim().into(),
                "description" => character.description = text()?.into(),
                "background" => character.background = text()?.into(),
                "goals" => character.goals = text()?.into(),
                "motivations" => character.motivations = text()?.into(),
                "secrets" => character.secrets = text()?.into(),
                "internal_conflict" => character.internal_conflict = text()?.into(),
                "external_conflict" => character.external_conflict = text()?.into(),
                "status" => character.status = text()?.into(),
                "role" => {
                    character.role = match text()?.trim().to_ascii_lowercase().as_str() {
                        "major" => "major",
                        "supporting" => "supporting",
                        "walk_on" => "walk_on",
                        _ => {
                            return Err(AppError::Domain(
                                "role must be major, supporting, or walk_on".into(),
                            ));
                        }
                    }
                    .into();
                }
                "public_mask" => character.public_mask = text()?.into(),
                "vulnerability" => character.vulnerability = text()?.into(),
                "moral_boundary" => character.moral_boundary = text()?.into(),
                "notes" => character.notes = text()?.into(),
                "aliases" => {
                    let aliases = serde_json::from_value::<Vec<String>>(value.clone())
                        .map_err(|error| AppError::Domain(format!("invalid aliases: {error}")))?;
                    character.aliases = aliases
                        .into_iter()
                        .map(|alias| alias.trim().to_owned())
                        .filter(|alias| !alias.is_empty())
                        .collect();
                }
                "primary_plotline_id" => {
                    character.primary_plotline_id = match value {
                        serde_json::Value::Null => None,
                        serde_json::Value::String(id) => {
                            let id = PlotlineId(uuid::Uuid::parse_str(id).map_err(|error| {
                                AppError::Domain(format!("invalid plotline identity: {error}"))
                            })?);
                            if !self
                                .list_plotlines()?
                                .iter()
                                .any(|plotline| plotline.id == id)
                            {
                                return Err(AppError::Domain(
                                    "primary plotline does not exist in this project".into(),
                                ));
                            }
                            Some(id)
                        }
                        _ => {
                            return Err(AppError::Domain(
                                "primary_plotline_id must be a WIDE plotline identity or null"
                                    .into(),
                            ));
                        }
                    };
                }
                _ => {
                    return Err(AppError::Domain(format!(
                        "unsupported Character update field '{field}'"
                    )));
                }
            }
        }
        Ok(character)
    }

    /// Apply an author-approved partial Character dossier update. Undo and
    /// Redo compare only the fields changed by this proposal, so unrelated
    /// later author edits are retained while conflicts on targeted fields fail
    /// closed.
    pub fn update_character_from_plugin(
        &mut self,
        id: CharacterId,
        fields: &BTreeMap<String, serde_json::Value>,
    ) -> Result<()> {
        let before = self.get_character(id)?;
        let after = self.preview_plugin_character_update(id, fields)?;
        let changed_fields = fields.keys().cloned().collect::<BTreeSet<_>>();
        self.update_character(&after)?;
        self.plugin_transactions
            .record_character_update(PluginCharacterUpdateUndo {
                before,
                after,
                fields: changed_fields,
                applied: true,
            });
        Ok(())
    }

    pub fn can_undo_plugin_character_update(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_update
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn can_redo_plugin_character_update(&self) -> bool {
        self.plugin_transactions
            .last_plugin_character_update
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_plugin_character_update(&mut self) -> Result<bool> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_update
            .clone()
        else {
            return Ok(false);
        };
        if !undo.applied {
            return Ok(false);
        }
        let mut current = self.get_character(undo.after.id)?;
        if !plugin_character_fields_match(&current, &undo.after, &undo.fields) {
            return Err(StorageError::Conflict(
                "a Character field changed after the plugin update; Undo was refused to preserve that edit".into(),
            )
            .into());
        }
        copy_plugin_character_fields(&mut current, &undo.before, &undo.fields);
        self.update_character(&current)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_update
            .as_mut()
        {
            current.applied = false;
        }
        Ok(true)
    }

    pub fn redo_plugin_character_update(&mut self) -> Result<bool> {
        let Some(undo) = self
            .plugin_transactions
            .last_plugin_character_update
            .clone()
        else {
            return Ok(false);
        };
        if undo.applied {
            return Ok(false);
        }
        let mut current = self.get_character(undo.before.id)?;
        if !plugin_character_fields_match(&current, &undo.before, &undo.fields) {
            return Err(StorageError::Conflict(
                "a Character field changed after plugin Undo; Redo was refused to preserve that edit".into(),
            )
            .into());
        }
        copy_plugin_character_fields(&mut current, &undo.after, &undo.fields);
        self.update_character(&current)?;
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_character_update
            .as_mut()
        {
            current.applied = true;
        }
        Ok(true)
    }

    /// Validate a selected-owner custom metadata proposal and return its
    /// canonical definition plus before/after values without writing.
    pub fn preview_plugin_custom_metadata(
        &self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: Option<FieldValue>,
    ) -> Result<(
        CustomFieldDefinition,
        Option<FieldValue>,
        Option<FieldValue>,
    )> {
        let values = self.custom_field_values_for_owner(owner)?;
        let (definition, before) = values
            .into_iter()
            .find(|(definition, _)| definition.id == field)
            .ok_or_else(|| {
                AppError::Domain(
                    "custom field is missing or does not apply to the selected item".into(),
                )
            })?;
        match &value {
            Some(value) => definition
                .validate(value)
                .map_err(|error| AppError::Domain(error.to_string()))?,
            None if definition.required => {
                return Err(AppError::Domain(
                    "a required custom metadata field cannot be cleared".into(),
                ));
            }
            None => {}
        }
        Ok((definition, before, value))
    }

    /// Apply one reviewed typed metadata value using the existing storage
    /// service. The inverse is conflict-checked against this exact field.
    pub fn set_custom_metadata_from_plugin(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: Option<FieldValue>,
    ) -> Result<()> {
        let (_, before, after) = self.preview_plugin_custom_metadata(owner, field, value)?;
        match &after {
            Some(value) => self.set_custom_field_for_owner(owner, field, value)?,
            None => self.clear_custom_field_for_owner(owner, field)?,
        }
        self.plugin_transactions
            .record_custom_metadata(PluginCustomMetadataUndo {
                owner,
                field,
                before,
                after,
                applied: true,
            });
        Ok(())
    }

    pub fn can_undo_plugin_custom_metadata(&self) -> bool {
        self.plugin_transactions
            .last_plugin_custom_metadata
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn can_redo_plugin_custom_metadata(&self) -> bool {
        self.plugin_transactions
            .last_plugin_custom_metadata
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_plugin_custom_metadata(&mut self) -> Result<bool> {
        let Some(undo) = self.plugin_transactions.last_plugin_custom_metadata.clone() else {
            return Ok(false);
        };
        if !undo.applied {
            return Ok(false);
        }
        let current = self
            .custom_field_values_for_owner(undo.owner)?
            .into_iter()
            .find(|(definition, _)| definition.id == undo.field)
            .map(|(_, value)| value)
            .ok_or_else(|| {
                StorageError::Conflict(
                    "custom metadata definition or owner changed after plugin update".into(),
                )
            })?;
        if current != undo.after {
            return Err(StorageError::Conflict(
                "custom metadata changed after plugin update; Undo was refused to preserve that edit".into(),
            )
            .into());
        }
        match &undo.before {
            Some(value) => self.set_custom_field_for_owner(undo.owner, undo.field, value)?,
            None => self.clear_custom_field_for_owner(undo.owner, undo.field)?,
        }
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_custom_metadata
            .as_mut()
        {
            current.applied = false;
        }
        Ok(true)
    }

    pub fn redo_plugin_custom_metadata(&mut self) -> Result<bool> {
        let Some(undo) = self.plugin_transactions.last_plugin_custom_metadata.clone() else {
            return Ok(false);
        };
        if undo.applied {
            return Ok(false);
        }
        let current = self
            .custom_field_values_for_owner(undo.owner)?
            .into_iter()
            .find(|(definition, _)| definition.id == undo.field)
            .map(|(_, value)| value)
            .ok_or_else(|| {
                StorageError::Conflict(
                    "custom metadata definition or owner changed while plugin update was undone"
                        .into(),
                )
            })?;
        if current != undo.before {
            return Err(StorageError::Conflict(
                "custom metadata changed after plugin Undo; Redo was refused to preserve that edit"
                    .into(),
            )
            .into());
        }
        match &undo.after {
            Some(value) => self.set_custom_field_for_owner(undo.owner, undo.field, value)?,
            None => self.clear_custom_field_for_owner(undo.owner, undo.field)?,
        }
        if let Some(current) = self
            .plugin_transactions
            .last_plugin_custom_metadata
            .as_mut()
        {
            current.applied = true;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::{PluginCharacterCreationUndo, PluginTransactionState};

    #[test]
    fn recording_a_new_plugin_mutation_replaces_the_previous_undo_domain() {
        use super::PluginCharacterAssociationUndo;
        use story_core::SceneId;

        let mut state = PluginTransactionState::default();
        state.record_character_creation(PluginCharacterCreationUndo {
            characters: Vec::new(),
            applied: true,
        });
        assert!(state.last_plugin_character_creation.is_some());
        state.record_character_association(PluginCharacterAssociationUndo {
            scene: SceneId::new(),
            characters: Vec::new(),
            before: Vec::new(),
            after: Vec::new(),
            applied: true,
        });
        assert!(state.last_plugin_character_creation.is_none());
        assert!(state.last_plugin_character_association.is_some());
    }
}
