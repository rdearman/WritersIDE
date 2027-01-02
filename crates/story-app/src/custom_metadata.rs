//! Typed custom metadata definitions, values and owner-scoped operations.

use super::{AppError, Result, WriterApp};
use story_core::{
    CharacterId, CustomFieldDefinition, CustomFieldOwner, CustomFieldOwnerKind, FieldId, FieldType,
    FieldValue, SceneId,
};

impl WriterApp {
    pub fn define_custom_field(&mut self, def: &CustomFieldDefinition) -> Result<()> {
        Ok(self.store.define_custom_field(def)?)
    }
    pub fn define_custom_field_for_owners(
        &mut self,
        def: &CustomFieldDefinition,
        owners: &[CustomFieldOwnerKind],
    ) -> Result<()> {
        Ok(self.store.define_custom_field_for_owners(def, owners)?)
    }

    /// Ensure the Book owner has the standard front-matter fields requested
    /// for publication. These are ordinary typed custom fields in the existing
    /// metadata store, so project-level values, Outliner columns and compiler
    /// substitutions all share the same identity and persistence path.
    ///
    /// This is deliberately opt-in: callers should invoke it when an author
    /// opens Book Metadata, not as a side effect of opening an arbitrary
    /// project. Existing same-name fields are reused only when already
    /// applicable to Book; a conflicting field is reported without creating
    /// a partial set of standard fields.
    pub fn ensure_standard_book_publication_fields(&mut self) -> Result<Vec<String>> {
        let fields = [
            ("sub-title", FieldType::Text),
            ("publication-date", FieldType::Text),
            ("publication-year", FieldType::Integer),
            ("publisher-imprint", FieldType::Text),
            ("publisher-details", FieldType::LongText),
            ("isbn", FieldType::Text),
            ("edition", FieldType::Text),
            ("copyright-holder", FieldType::Text),
            ("rights-statement", FieldType::LongText),
            ("disclaimer", FieldType::LongText),
        ];
        let all = self.list_custom_field_definitions()?;
        let archived = self.list_archived_custom_field_definitions()?;
        let book = self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)?;
        let book_ids = book
            .iter()
            .map(|definition| definition.id)
            .collect::<std::collections::BTreeSet<_>>();

        let conflicts = fields
            .iter()
            .filter_map(|(name, _)| {
                all.iter()
                    .chain(archived.iter())
                    .find(|definition| {
                        definition.name == *name && !book_ids.contains(&definition.id)
                    })
                    .map(|definition| definition.name.clone())
            })
            .collect::<Vec<_>>();
        if !conflicts.is_empty() {
            return Err(AppError::Domain(format!(
                "standard Book metadata field names conflict with existing or archived custom fields; rename or restore them before continuing: {}",
                conflicts.join(", ")
            )));
        }

        let mut created = Vec::new();
        for (name, field_type) in fields {
            if book.iter().any(|definition| definition.name == name) {
                continue;
            }
            self.define_custom_field_for_owners(
                &CustomFieldDefinition {
                    id: FieldId::new(),
                    name: name.to_owned(),
                    field_type,
                    required: false,
                    default_value: None,
                    enum_values: Vec::new(),
                    reference_kind: None,
                },
                &[CustomFieldOwnerKind::Book],
            )?;
            created.push(name.to_owned());
        }
        Ok(created)
    }

    /// Ensure the optional Character Gender field exists using the shared
    /// typed metadata model. The author-facing standard choices are Male,
    /// Female and Other; clearing the optional field represents blank. Keep
    /// legacy choices in the schema so upgrading an existing project never
    /// invalidates its stored values, while the Character inspector exposes
    /// only the standard choices.
    pub fn ensure_standard_character_gender_field(&mut self) -> Result<bool> {
        let characters =
            self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?;
        if let Some(definition) = characters
            .iter()
            .find(|definition| definition.name.eq_ignore_ascii_case("Gender"))
        {
            if definition.field_type != FieldType::Enum {
                return Err(AppError::Domain(
                    "the standard Character Gender field must be a choice field".into(),
                ));
            }
            let mut choices = definition.enum_values.clone();
            let mut changed = false;
            for choice in ["Male", "Female", "Other"] {
                if !choices
                    .iter()
                    .any(|existing| existing.eq_ignore_ascii_case(choice))
                {
                    choices.push(choice.into());
                }
            }
            if choices != definition.enum_values {
                self.update_custom_field_enum_values(definition.id, &choices)?;
                changed = true;
            }
            if definition.required {
                self.update_custom_field_required(definition.id, false)?;
                changed = true;
            }
            if matches!(
                definition.default_value.as_ref(),
                Some(FieldValue::Enum(value)) if value.eq_ignore_ascii_case("Unspecified")
            ) {
                self.update_custom_field_default(definition.id, None)?;
                changed = true;
            }
            return Ok(changed);
        }
        if self
            .list_custom_field_definitions()?
            .into_iter()
            .chain(self.list_archived_custom_field_definitions()?)
            .any(|definition| definition.name.eq_ignore_ascii_case("Gender"))
        {
            return Err(AppError::Domain(
                "a non-Character or archived field already uses the name Gender; rename or restore it before adding the standard Character field".into(),
            ));
        }
        self.define_custom_field_for_owners(
            &CustomFieldDefinition {
                id: FieldId::new(),
                name: "Gender".into(),
                field_type: FieldType::Enum,
                required: false,
                default_value: None,
                enum_values: vec!["Male".into(), "Female".into(), "Other".into()],
                reference_kind: None,
            },
            &[CustomFieldOwnerKind::Character],
        )?;
        Ok(true)
    }

    /// Add the author-approved baseline dossier details through the existing
    /// typed Character metadata system. Existing fields and values are never
    /// replaced; the operation is safe to call whenever Characters opens.
    pub fn ensure_standard_character_dossier_fields(&mut self) -> Result<Vec<String>> {
        let definitions = [
            ("Age / age range", FieldType::Text),
            ("Pronunciation", FieldType::Text),
            ("Initials", FieldType::Text),
            ("Pronouns", FieldType::Text),
            ("Occupation / function", FieldType::LongText),
            ("Personality", FieldType::LongText),
            ("Birthplace / origin", FieldType::LongText),
            ("Family situation", FieldType::LongText),
            ("Education", FieldType::LongText),
            ("Formative experience", FieldType::LongText),
        ];
        let character_fields =
            self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?;
        let all_fields = self
            .list_custom_field_definitions()?
            .into_iter()
            .chain(self.list_archived_custom_field_definitions()?)
            .collect::<Vec<_>>();
        for (name, field_type) in definitions {
            if let Some(existing) = character_fields
                .iter()
                .find(|definition| definition.name.eq_ignore_ascii_case(name))
            {
                if existing.field_type != field_type {
                    return Err(AppError::Domain(format!(
                        "the standard Character field '{name}' has an incompatible type"
                    )));
                }
                continue;
            }
            if all_fields
                .iter()
                .any(|definition| definition.name.eq_ignore_ascii_case(name))
            {
                return Err(AppError::Domain(format!(
                    "another or archived field already uses the standard Character name '{name}'"
                )));
            }
        }
        let mut created = Vec::new();
        if self.ensure_standard_character_gender_field()? {
            created.push("Gender".to_owned());
        }
        for (name, field_type) in definitions {
            if character_fields
                .iter()
                .any(|definition| definition.name.eq_ignore_ascii_case(name))
            {
                continue;
            }
            self.define_custom_field_for_owners(
                &CustomFieldDefinition {
                    id: FieldId::new(),
                    name: name.into(),
                    field_type,
                    required: false,
                    default_value: None,
                    enum_values: Vec::new(),
                    reference_kind: None,
                },
                &[CustomFieldOwnerKind::Character],
            )?;
            created.push(name.into());
        }
        Ok(created)
    }
    pub fn rename_custom_field(&mut self, field: FieldId, name: &str) -> Result<()> {
        Ok(self.store.rename_custom_field(field, name)?)
    }
    pub fn update_custom_field_required(&mut self, field: FieldId, required: bool) -> Result<()> {
        Ok(self.store.update_custom_field_required(field, required)?)
    }
    pub fn update_custom_field_default(
        &mut self,
        field: FieldId,
        default: Option<&FieldValue>,
    ) -> Result<()> {
        Ok(self.store.update_custom_field_default(field, default)?)
    }
    pub fn update_custom_field_enum_values(
        &mut self,
        field: FieldId,
        values: &[String],
    ) -> Result<()> {
        Ok(self.store.update_custom_field_enum_values(field, values)?)
    }
    pub fn list_custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>> {
        Ok(self.store.list_custom_field_definitions()?)
    }
    pub fn list_archived_custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>> {
        Ok(self.store.list_archived_custom_field_definitions()?)
    }
    pub fn archive_custom_field(&mut self, field: FieldId) -> Result<()> {
        Ok(self.store.archive_custom_field(field)?)
    }
    pub fn restore_custom_field(&mut self, field: FieldId) -> Result<()> {
        Ok(self.store.restore_custom_field(field)?)
    }
    pub fn scene_custom_field_values(
        &self,
        scene: SceneId,
    ) -> Result<Vec<(CustomFieldDefinition, Option<FieldValue>)>> {
        Ok(self.store.scene_custom_field_values(scene)?)
    }
    pub fn custom_field_definitions_for_owner(
        &self,
        owner: CustomFieldOwnerKind,
    ) -> Result<Vec<CustomFieldDefinition>> {
        Ok(self.store.custom_field_definitions_for_owner(owner)?)
    }
    pub fn custom_field_values_for_owner(
        &self,
        owner: CustomFieldOwner,
    ) -> Result<Vec<(CustomFieldDefinition, Option<FieldValue>)>> {
        Ok(self.store.custom_field_values_for_owner(owner)?)
    }
    pub fn character_enum_values_for_field(
        &self,
        field: FieldId,
    ) -> Result<Vec<(CharacterId, String)>> {
        Ok(self.store.character_enum_values_for_field(field)?)
    }
    pub fn character_categorical_values_for_field(
        &self,
        field: FieldId,
    ) -> Result<Vec<(CharacterId, String)>> {
        Ok(self.store.character_categorical_values_for_field(field)?)
    }
    pub fn set_custom_field_for_owner(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        Ok(self.store.set_custom_field_for_owner(owner, field, value)?)
    }
    pub fn clear_custom_field_for_owner(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
    ) -> Result<()> {
        Ok(self.store.clear_custom_field_for_owner(owner, field)?)
    }
    pub fn list_scene_custom_field_sort_values(
        &self,
        field: FieldId,
    ) -> Result<Vec<(SceneId, Option<FieldValue>)>> {
        Ok(self.store.list_scene_custom_field_sort_values(field)?)
    }
    pub fn set_custom_field(
        &mut self,
        scene: SceneId,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        Ok(self.store.set_custom_field(scene, field, value)?)
    }
    pub fn set_custom_field_for_scenes(
        &mut self,
        scenes: &[SceneId],
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        Ok(self
            .store
            .set_custom_field_for_scenes(scenes, field, value)?)
    }
    pub fn clear_custom_field(&mut self, scene: SceneId, field: FieldId) -> Result<()> {
        Ok(self.store.clear_custom_field(scene, field)?)
    }
    pub fn clear_custom_field_for_scenes(
        &mut self,
        scenes: &[SceneId],
        field: FieldId,
    ) -> Result<()> {
        Ok(self.store.clear_custom_field_for_scenes(scenes, field)?)
    }
    pub fn filter_scenes_by_custom_field(
        &self,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<Vec<SceneId>> {
        Ok(self.store.filter_scenes_by_custom_field(field, value)?)
    }
}
