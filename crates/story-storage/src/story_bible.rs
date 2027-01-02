//! Story Bible templates/profiles and narrative-object persistence.

use super::{ProjectStore, Result, StorageError, StoryObjectRecord, sync_dir, write_synced};
use rusqlite::params;
use std::{
    fs,
    path::{Path, PathBuf},
};
use story_core::{
    StoryBibleEntityKind, StoryBibleFieldType, StoryBibleFieldValue, StoryBibleProfile,
    StoryBibleTemplate, StoryBibleTemplateId, StoryObjectId,
};
use uuid::Uuid;

impl ProjectStore {
    pub fn create_story_object(&mut self, name: &str, description: &str) -> Result<StoryObjectId> {
        if name.trim().is_empty() {
            return Err(StorageError::Invalid("object name cannot be empty".into()));
        }
        let id = StoryObjectId::new();
        self.conn.execute(
            "INSERT INTO story_object(id,name,description) VALUES(?1,?2,?3)",
            params![id.to_string(), name.trim(), description],
        )?;
        Ok(id)
    }

    fn story_bible_template_path(&self, id: StoryBibleTemplateId) -> Result<PathBuf> {
        self.safe_path(
            &Path::new("templates")
                .join("story-bible")
                .join(format!("{id}.toml")),
        )
    }

    pub fn save_story_bible_template(&self, template: &StoryBibleTemplate) -> Result<()> {
        validate_story_bible_template(template)?;
        let target = self.story_bible_template_path(template.id)?;
        fs::create_dir_all(target.parent().unwrap())?;
        let temporary = target.with_extension(format!("{}.tmp", Uuid::new_v4()));
        let bytes = toml::to_string_pretty(template)
            .map_err(|error| StorageError::Invalid(error.to_string()))?;
        write_synced(&temporary, bytes.as_bytes())?;
        fs::rename(&temporary, &target)?;
        sync_dir(target.parent().unwrap())?;
        Ok(())
    }

    pub fn load_story_bible_template(
        &self,
        id: StoryBibleTemplateId,
    ) -> Result<StoryBibleTemplate> {
        let path = self.story_bible_template_path(id)?;
        let text = fs::read_to_string(path)?;
        let template: StoryBibleTemplate = toml::from_str(&text).map_err(|error| {
            StorageError::Invalid(format!("invalid Story Bible template {id}: {error}"))
        })?;
        if template.id != id {
            return Err(StorageError::Config(
                "Story Bible template filename and stable identity disagree".into(),
            ));
        }
        validate_story_bible_template(&template)?;
        Ok(template)
    }

    pub fn list_story_bible_templates(&self) -> Result<Vec<StoryBibleTemplate>> {
        let directory = self.safe_path(Path::new("templates").join("story-bible").as_path())?;
        if !directory.exists() {
            return Ok(Vec::new());
        }
        let mut templates = Vec::new();
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "toml")
            {
                let id = StoryBibleTemplateId(
                    Uuid::parse_str(
                        entry
                            .path()
                            .file_stem()
                            .and_then(|name| name.to_str())
                            .unwrap_or_default(),
                    )
                    .map_err(|error| {
                        StorageError::Invalid(format!(
                            "invalid Story Bible template file name: {error}"
                        ))
                    })?,
                );
                templates.push(self.load_story_bible_template(id)?);
            }
        }
        templates.sort_by(|first, second| {
            first
                .name
                .to_lowercase()
                .cmp(&second.name.to_lowercase())
                .then(first.id.cmp(&second.id))
        });
        Ok(templates)
    }

    fn story_bible_profile_path(
        &self,
        kind: StoryBibleEntityKind,
        entity_id: &str,
    ) -> Result<PathBuf> {
        let entity = Uuid::parse_str(entity_id).map_err(|error| {
            StorageError::Invalid(format!("invalid story-bible entity ID: {error}"))
        })?;
        self.safe_path(
            &Path::new(".writers-ide")
                .join("story-bible-profiles")
                .join(format!("{}-{entity}.json", kind.as_str())),
        )
    }

    pub fn save_story_bible_profile(&mut self, profile: &StoryBibleProfile) -> Result<()> {
        self.validate_story_bible_entity(profile.entity_kind, &profile.entity_id)?;
        let template = self.load_story_bible_template(profile.template_id)?;
        if template.entity_kind != profile.entity_kind {
            return Err(StorageError::Invalid(
                "profile entity kind does not match its template".into(),
            ));
        }
        validate_story_bible_values(&template, &profile.values)?;
        self.validate_story_bible_profile_references(&template, &profile.values)?;
        let path = self.story_bible_profile_path(profile.entity_kind, &profile.entity_id)?;
        fs::create_dir_all(path.parent().unwrap())?;
        let temporary = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
        let bytes = serde_json::to_vec_pretty(profile)
            .map_err(|error| StorageError::Invalid(error.to_string()))?;
        write_synced(&temporary, &bytes)?;
        fs::rename(&temporary, &path)?;
        sync_dir(path.parent().unwrap())?;
        Ok(())
    }

    pub fn load_story_bible_profile(
        &self,
        kind: StoryBibleEntityKind,
        entity_id: &str,
    ) -> Result<StoryBibleProfile> {
        self.validate_story_bible_entity(kind, entity_id)?;
        let path = self.story_bible_profile_path(kind, entity_id)?;
        let bytes = fs::read(path)?;
        let profile: StoryBibleProfile = serde_json::from_slice(&bytes).map_err(|error| {
            StorageError::Invalid(format!("invalid Story Bible profile: {error}"))
        })?;
        if profile.entity_kind != kind || profile.entity_id != entity_id {
            return Err(StorageError::Config(
                "Story Bible profile identity mismatch".into(),
            ));
        }
        let template = self.load_story_bible_template(profile.template_id)?;
        if template.entity_kind != kind {
            return Err(StorageError::Invalid(
                "profile entity kind does not match its template".into(),
            ));
        }
        validate_story_bible_values(&template, &profile.values)?;
        self.validate_story_bible_profile_references(&template, &profile.values)?;
        Ok(profile)
    }

    fn validate_story_bible_profile_references(
        &self,
        template: &StoryBibleTemplate,
        values: &std::collections::BTreeMap<String, StoryBibleFieldValue>,
    ) -> Result<()> {
        for (field_id, value) in values {
            let Some(field) = template.fields.iter().find(|field| field.id == *field_id) else {
                continue;
            };
            if !matches!(
                field.field_type,
                StoryBibleFieldType::EntityRef | StoryBibleFieldType::EntityRefs
            ) {
                continue;
            }
            let targets: Vec<&str> = match value {
                StoryBibleFieldValue::EntityRef(id) => vec![id],
                StoryBibleFieldValue::EntityRefs(ids) => ids.iter().map(String::as_str).collect(),
                _ => Vec::new(),
            };
            let kind = field.reference_kind.ok_or_else(|| {
                StorageError::Invalid("reference field has no target kind".into())
            })?;
            for target in targets {
                self.validate_story_bible_entity(kind, target)?;
            }
        }
        Ok(())
    }

    fn validate_story_bible_entity(&self, kind: StoryBibleEntityKind, id: &str) -> Result<()> {
        let table = match kind {
            StoryBibleEntityKind::Character => "character",
            StoryBibleEntityKind::Location => "location",
            StoryBibleEntityKind::Object => "story_object",
            StoryBibleEntityKind::Plotline => "plotline",
            StoryBibleEntityKind::Event => "story_event",
        };
        let exists: bool = self.conn.query_row(
            &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id=?1)"),
            [id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(StorageError::NotFound(format!("{} {id}", kind.as_str())));
        }
        Ok(())
    }

    pub fn list_story_objects(&self) -> Result<Vec<StoryObjectRecord>> {
        let mut query = self.conn.prepare(
            "SELECT id,name,description FROM story_object ORDER BY name COLLATE NOCASE,id",
        )?;
        let rows = query.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        rows.map(|row| {
            let (id, name, description) = row?;
            Ok(StoryObjectRecord {
                id: StoryObjectId(Uuid::parse_str(&id).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                name,
                description,
            })
        })
        .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()
        .map_err(StorageError::from)
    }
}

fn validate_story_bible_template(template: &StoryBibleTemplate) -> Result<()> {
    if template.name.trim().is_empty() || template.fields.is_empty() {
        return Err(StorageError::Invalid(
            "Story Bible templates need a name and at least one field".into(),
        ));
    }
    let mut ids = std::collections::HashSet::new();
    let mut labels = std::collections::HashSet::new();
    for field in &template.fields {
        if field.id.trim().is_empty()
            || field.id.chars().any(char::is_whitespace)
            || field.label.trim().is_empty()
        {
            return Err(StorageError::Invalid("template field IDs must be nonempty and contain no whitespace; labels are required".into()));
        }
        if !ids.insert(field.id.to_lowercase()) || !labels.insert(field.label.to_lowercase()) {
            return Err(StorageError::Invalid(
                "template field IDs and labels must be unique".into(),
            ));
        }
        match field.field_type {
            StoryBibleFieldType::Enum if field.enum_values.is_empty() => {
                return Err(StorageError::Invalid(format!(
                    "enum field {} needs values",
                    field.id
                )));
            }
            StoryBibleFieldType::Enum => {
                let mut choices = std::collections::HashSet::new();
                if field.enum_values.iter().any(|choice| {
                    choice.trim().is_empty() || !choices.insert(choice.to_lowercase())
                }) {
                    return Err(StorageError::Invalid(format!(
                        "enum field {} has an empty or duplicate choice",
                        field.id
                    )));
                }
            }
            _ if !field.enum_values.is_empty() => {
                return Err(StorageError::Invalid(format!(
                    "non-enum field {} cannot have enum choices",
                    field.id
                )));
            }
            _ => {}
        }
        if matches!(
            field.field_type,
            StoryBibleFieldType::EntityRef | StoryBibleFieldType::EntityRefs
        ) != field.reference_kind.is_some()
        {
            return Err(StorageError::Invalid(format!(
                "entity-reference field {} must declare exactly one target kind",
                field.id
            )));
        }
    }
    Ok(())
}

fn validate_story_bible_values(
    template: &StoryBibleTemplate,
    values: &std::collections::BTreeMap<String, StoryBibleFieldValue>,
) -> Result<()> {
    for field in &template.fields {
        let value = values.get(&field.id);
        if field.required && value.is_none() {
            return Err(StorageError::Invalid(format!(
                "required Story Bible field {} is missing",
                field.id
            )));
        }
        let Some(value) = value else { continue };
        let matches = match (field.field_type, value) {
            (StoryBibleFieldType::Text, StoryBibleFieldValue::Text(text)) => {
                !field.required || !text.trim().is_empty()
            }
            (StoryBibleFieldType::LongText, StoryBibleFieldValue::LongText(text)) => {
                !field.required || !text.trim().is_empty()
            }
            (StoryBibleFieldType::Integer, StoryBibleFieldValue::Integer(_)) => true,
            (StoryBibleFieldType::Decimal, StoryBibleFieldValue::Decimal(number)) => {
                number.parse::<f64>().is_ok_and(f64::is_finite)
            }
            (StoryBibleFieldType::Boolean, StoryBibleFieldValue::Boolean(_)) => true,
            (StoryBibleFieldType::DateTime, StoryBibleFieldValue::DateTime(value)) => {
                (!field.required && value.trim().is_empty())
                    || time::OffsetDateTime::parse(
                        value,
                        &time::format_description::well_known::Rfc3339,
                    )
                    .is_ok()
            }
            (StoryBibleFieldType::Enum, StoryBibleFieldValue::Enum(choice)) => {
                field.enum_values.contains(choice)
            }
            (StoryBibleFieldType::EntityRef, StoryBibleFieldValue::EntityRef(id)) => {
                !id.trim().is_empty()
            }
            (StoryBibleFieldType::EntityRefs, StoryBibleFieldValue::EntityRefs(ids)) => {
                !field.required || !ids.is_empty()
            }
            _ => false,
        };
        if !matches {
            return Err(StorageError::Invalid(format!(
                "value type or value does not satisfy Story Bible field {}",
                field.id
            )));
        }
    }
    if values
        .keys()
        .any(|key| !template.fields.iter().any(|field| &field.id == key))
    {
        return Err(StorageError::Invalid(
            "Story Bible profile contains an unknown template field".into(),
        ));
    }
    Ok(())
}
