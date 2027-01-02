//! Author-defined metadata field lifecycle and typed value persistence.

use super::{
    CharacterId, CustomFieldDefinition, CustomFieldOwner, CustomFieldOwnerKind,
    CustomFieldStorageColumns, CustomFieldValueColumns, FieldId, FieldType, FieldValue,
    ObservedTransaction, ProjectStore, Result, SceneId, StorageError, custom_field_owner_kind,
    custom_field_value_columns, custom_field_value_from_columns, field_type, insert_ref,
    parse_field_type, query_field_ids, query_ref_ids, validate_entity_ref,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::collections::BTreeSet;
use uuid::Uuid;

impl ProjectStore {
    pub fn define_custom_field(&mut self, def: &CustomFieldDefinition) -> Result<()> {
        self.define_custom_field_for_owners(def, &[CustomFieldOwnerKind::Scene])
    }

    /// Define one typed custom field for one or more supported owner types.
    /// The field definition, enum options and validation are shared; owner
    /// applicability is recorded separately from values.
    pub fn define_custom_field_for_owners(
        &mut self,
        def: &CustomFieldDefinition,
        owners: &[CustomFieldOwnerKind],
    ) -> Result<()> {
        if owners.is_empty() {
            return Err(StorageError::Invalid(
                "custom metadata must apply to at least one manuscript type".into(),
            ));
        }
        let mut applicable_owners = Vec::new();
        for owner in owners.iter().copied() {
            if !applicable_owners.contains(&owner) {
                applicable_owners.push(owner);
            }
        }
        let name_reserved: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM custom_field_definition d JOIN archived_custom_field a ON a.field_id=d.id WHERE d.name=?1)",
            [&def.name],
            |row| row.get(0),
        )?;
        if name_reserved {
            return Err(StorageError::Invalid(
                "that field name belongs to a deleted field; restore it or choose another name"
                    .into(),
            ));
        }
        if def.required && def.default_value.is_none() {
            return Err(StorageError::Invalid(
                "required fields need a default for every applicable manuscript item".into(),
            ));
        }
        if def.field_type == FieldType::Enum
            && (def.enum_values.is_empty() || def.enum_values.iter().any(|v| v.contains('\n')))
        {
            return Err(StorageError::Invalid(
                "enum fields need non-empty single-line options".into(),
            ));
        }
        if matches!(def.field_type, FieldType::EntityRef | FieldType::EntityRefs)
            && !matches!(
                def.reference_kind.as_deref(),
                Some("character" | "location" | "plotline" | "event" | "scene")
            )
        {
            return Err(StorageError::Invalid(
                "entity reference field requires a supported target kind".into(),
            ));
        }
        if def.field_type == FieldType::EntityRefs && def.default_value.is_some() {
            return Err(StorageError::Invalid(
                "multiple entity references do not support scalar defaults".into(),
            ));
        }
        if let Some(default) = def.default_value.as_ref() {
            def.validate(default)
                .map_err(|e| StorageError::Invalid(e.to_string()))?;
        }
        let enum_values = def.enum_values.join("\n");
        let (dt, di, dd, db) = match def.default_value.as_ref() {
            Some(
                FieldValue::Text(v)
                | FieldValue::DateTime(v)
                | FieldValue::Enum(v)
                | FieldValue::EntityRef(v),
            ) => (Some(v.as_str()), None, None, None),
            Some(FieldValue::Integer(v)) => (None, Some(*v), None, None),
            Some(FieldValue::Decimal(v)) => (None, None, Some(v.as_str()), None),
            Some(FieldValue::Boolean(v)) => (None, None, None, Some(*v)),
            _ => (None, None, None, None),
        };
        if let (Some(kind), Some(FieldValue::EntityRef(target))) =
            (def.reference_kind.as_deref(), def.default_value.as_ref())
        {
            validate_entity_ref(&self.conn, Some(kind), target)?;
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute("INSERT INTO custom_field_definition(id,name,field_type,required,default_text,default_integer,default_decimal,default_boolean,enum_values,reference_kind) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",params![def.id.to_string(),def.name,field_type(def.field_type),def.required,dt,di,dd,db,enum_values,def.reference_kind])?;
        for owner in &applicable_owners {
            tx.execute(
                "INSERT INTO custom_field_applicability(field_id,owner_kind) VALUES(?1,?2)",
                params![def.id.to_string(), custom_field_owner_kind(*owner)],
            )?;
        }
        if applicable_owners.contains(&CustomFieldOwnerKind::Scene)
            && let Some(default) = def.default_value.as_ref()
        {
            let (text, entity_ref) = match default {
                FieldValue::EntityRef(value) => (None, Some(value.as_str())),
                _ => (dt, None),
            };
            tx.execute(
                "INSERT INTO custom_field_value(scene_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref)
                 SELECT id,?1,?2,?3,?4,?5,?6 FROM scene",
                params![def.id.to_string(), text, di, dd, db, entity_ref],
            )?;
            if let FieldValue::EntityRef(target) = default {
                let scenes: Vec<String> = {
                    let mut q = tx.prepare("SELECT id FROM scene")?;
                    q.query_map([], |r| r.get(0))?
                        .collect::<std::result::Result<_, _>>()?
                };
                for id in scenes {
                    let scene = SceneId(
                        Uuid::parse_str(&id).map_err(|e| StorageError::Invalid(e.to_string()))?,
                    );
                    insert_ref(
                        &tx,
                        scene,
                        def.id,
                        0,
                        def.reference_kind.as_deref().unwrap(),
                        target,
                    )?;
                }
            }
        }
        if let Some(default) = def.default_value.as_ref() {
            let (text, integer, decimal, boolean, entity_ref, entity_refs) =
                custom_field_value_columns(default)?;
            for owner in applicable_owners
                .iter()
                .filter(|owner| **owner != CustomFieldOwnerKind::Scene)
            {
                let owner_kind = custom_field_owner_kind(*owner);
                let owner_ids: Vec<String> = match owner {
                    CustomFieldOwnerKind::Book => {
                        let mut statement =
                            tx.prepare("SELECT id FROM project WHERE singleton=1")?;
                        statement
                            .query_map([], |row| row.get(0))?
                            .collect::<std::result::Result<_, _>>()?
                    }
                    CustomFieldOwnerKind::Section | CustomFieldOwnerKind::Chapter => {
                        let mut statement = tx.prepare(
                            "SELECT id FROM structural_node WHERE kind=?1 AND archived=0 ORDER BY position,id",
                        )?;
                        statement
                            .query_map([owner_kind], |row| row.get(0))?
                            .collect::<std::result::Result<_, _>>()?
                    }
                    CustomFieldOwnerKind::Character => {
                        let mut statement =
                            tx.prepare("SELECT id FROM character ORDER BY name COLLATE NOCASE,id")?;
                        statement
                            .query_map([], |row| row.get(0))?
                            .collect::<std::result::Result<_, _>>()?
                    }
                    CustomFieldOwnerKind::Scene => unreachable!(),
                };
                for owner_id in owner_ids {
                    tx.execute(
                        "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                        params![owner_kind, owner_id, def.id.to_string(), text, integer, decimal, boolean, entity_ref, entity_refs],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn rename_custom_field(&mut self, field: FieldId, name: &str) -> Result<()> {
        self.require_active_custom_field(field)?;
        let name = name.trim();
        if name.is_empty() {
            return Err(StorageError::Invalid(
                "custom field name cannot be empty".into(),
            ));
        }
        let name_reserved: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM custom_field_definition d JOIN archived_custom_field a ON a.field_id=d.id WHERE d.name=?1)",
            [name],
            |row| row.get(0),
        )?;
        if name_reserved {
            return Err(StorageError::Invalid(
                "that field name belongs to a deleted field; restore it or choose another name"
                    .into(),
            ));
        }
        let updated = self.conn.execute(
            "UPDATE custom_field_definition SET name=?1 WHERE id=?2",
            params![name, field.to_string()],
        )?;
        if updated == 0 {
            return Err(StorageError::NotFound(field.to_string()));
        }
        Ok(())
    }
    pub fn update_custom_field_required(&mut self, field: FieldId, required: bool) -> Result<()> {
        self.require_active_custom_field(field)?;
        let transaction =
            ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let has_default: bool = transaction
            .query_row(
                "SELECT default_text IS NOT NULL OR default_integer IS NOT NULL
                        OR default_decimal IS NOT NULL OR default_boolean IS NOT NULL
                 FROM custom_field_definition WHERE id=?1",
                [field.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if required {
            if !has_default {
                return Err(StorageError::Invalid(
                    "set a default for new scenes before requiring this field".into(),
                ));
            }
            let missing_values: i64 = transaction.query_row(
                "SELECT COUNT(*) FROM scene s
                 WHERE NOT EXISTS (
                     SELECT 1 FROM custom_field_value v
                     WHERE v.scene_id=s.id AND v.field_id=?1
                 )",
                [field.to_string()],
                |row| row.get(0),
            )?;
            if missing_values > 0 {
                return Err(StorageError::Invalid(
                    "every existing scene needs a value before this field can be required".into(),
                ));
            }
        }
        transaction.execute(
            "UPDATE custom_field_definition SET required=?1 WHERE id=?2",
            params![required, field.to_string()],
        )?;
        transaction.commit()?;
        Ok(())
    }
    pub fn update_custom_field_default(
        &mut self,
        field: FieldId,
        default: Option<&FieldValue>,
    ) -> Result<()> {
        self.require_active_custom_field(field)?;
        let transaction =
            ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (name, raw_type, enum_values, reference_kind, required): (
            String,
            String,
            String,
            Option<String>,
            bool,
        ) = transaction
            .query_row(
                "SELECT name,field_type,enum_values,reference_kind,required
                 FROM custom_field_definition WHERE id=?1",
                [field.to_string()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if required && default.is_none() {
            return Err(StorageError::Invalid(
                "make the field optional before removing its default".into(),
            ));
        }
        let definition = CustomFieldDefinition {
            id: field,
            name,
            field_type: parse_field_type(&raw_type)?,
            required: false,
            default_value: None,
            enum_values: enum_values.lines().map(str::to_owned).collect(),
            reference_kind,
        };
        if let Some(value) = default {
            if definition.field_type == FieldType::EntityRefs {
                return Err(StorageError::Invalid(
                    "multiple entity references do not support scalar defaults".into(),
                ));
            }
            definition
                .validate(value)
                .map_err(|error| StorageError::Invalid(error.to_string()))?;
            if let (Some(kind), FieldValue::EntityRef(target)) =
                (definition.reference_kind.as_deref(), value)
            {
                validate_entity_ref(&transaction, Some(kind), target)?;
            }
        }
        let (default_text, default_integer, default_decimal, default_boolean) = match default {
            Some(
                FieldValue::Text(value)
                | FieldValue::DateTime(value)
                | FieldValue::Enum(value)
                | FieldValue::EntityRef(value),
            ) => (Some(value.as_str()), None, None, None),
            Some(FieldValue::Integer(value)) => (None, Some(*value), None, None),
            Some(FieldValue::Decimal(value)) => (None, None, Some(value.as_str()), None),
            Some(FieldValue::Boolean(value)) => (None, None, None, Some(*value)),
            Some(FieldValue::EntityRefs(_)) | None => (None, None, None, None),
        };
        transaction.execute(
            "UPDATE custom_field_definition
             SET default_text=?1,default_integer=?2,default_decimal=?3,default_boolean=?4
             WHERE id=?5",
            params![
                default_text,
                default_integer,
                default_decimal,
                default_boolean,
                field.to_string()
            ],
        )?;
        transaction.commit()?;
        Ok(())
    }
    pub fn update_custom_field_enum_values(
        &mut self,
        field: FieldId,
        values: &[String],
    ) -> Result<()> {
        self.require_active_custom_field(field)?;
        let values = values
            .iter()
            .map(|value| value.trim().to_owned())
            .collect::<Vec<_>>();
        let unique = values.iter().collect::<std::collections::BTreeSet<_>>();
        if values.is_empty()
            || values
                .iter()
                .any(|value| value.is_empty() || value.contains(['\n', '\r', ';']))
            || unique.len() != values.len()
        {
            return Err(StorageError::Invalid(
                "choice fields need unique, non-empty, single-line options".into(),
            ));
        }

        let transaction =
            ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (field_type, default): (String, Option<String>) = transaction
            .query_row(
                "SELECT field_type,default_text FROM custom_field_definition WHERE id=?1",
                [field.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if parse_field_type(&field_type)? != FieldType::Enum {
            return Err(StorageError::Invalid(
                "only choice fields have editable options".into(),
            ));
        }
        let allowed = values.iter().collect::<std::collections::BTreeSet<_>>();
        if default
            .as_ref()
            .is_some_and(|value| !allowed.contains(&value))
        {
            return Err(StorageError::Invalid(
                "a choice used as the default cannot be removed".into(),
            ));
        }
        let existing_values = {
            let mut statement = transaction.prepare(
                "SELECT DISTINCT text_value FROM custom_field_value
                 WHERE field_id=?1 AND text_value IS NOT NULL",
            )?;
            statement
                .query_map([field.to_string()], |row| row.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?
        };
        if existing_values.iter().any(|value| !allowed.contains(value)) {
            return Err(StorageError::Invalid(
                "a choice currently used by manuscript metadata cannot be removed".into(),
            ));
        }
        let updated = transaction.execute(
            "UPDATE custom_field_definition SET enum_values=?1 WHERE id=?2",
            params![values.join("\n"), field.to_string()],
        )?;
        if updated == 0 {
            return Err(StorageError::NotFound(field.to_string()));
        }
        transaction.commit()?;
        Ok(())
    }
    pub fn list_custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>> {
        self.list_custom_field_definitions_by_archived(false)
    }
    fn require_active_custom_field(&self, field: FieldId) -> Result<()> {
        let active: bool = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM custom_field_definition d WHERE d.id=?1 AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=d.id))",
            [field.to_string()], |row| row.get(0),
        )?;
        if !active {
            return Err(StorageError::Invalid(
                "custom metadata field is missing or archived; restore it first".into(),
            ));
        }
        Ok(())
    }
    pub fn list_archived_custom_field_definitions(&self) -> Result<Vec<CustomFieldDefinition>> {
        self.list_custom_field_definitions_by_archived(true)
    }
    fn list_custom_field_definitions_by_archived(
        &self,
        archived: bool,
    ) -> Result<Vec<CustomFieldDefinition>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,name,field_type,required,default_text,default_integer,default_decimal,default_boolean,enum_values,reference_kind FROM custom_field_definition d WHERE EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=d.id)=?1 ORDER BY name,id",
        )?;
        let rows = stmt
            .query_map([archived], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<i64>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<bool>>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, Option<String>>(9)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(
                |(
                    id,
                    name,
                    raw_type,
                    required,
                    default_text,
                    default_integer,
                    default_decimal,
                    default_boolean,
                    enum_values,
                    reference_kind,
                )| {
                    let field_type = parse_field_type(&raw_type)?;
                    let default_value = match field_type {
                        FieldType::Text | FieldType::LongText => default_text.map(FieldValue::Text),
                        FieldType::Integer => default_integer.map(FieldValue::Integer),
                        FieldType::Decimal => default_decimal.map(FieldValue::Decimal),
                        FieldType::Boolean => default_boolean.map(FieldValue::Boolean),
                        FieldType::DateTime => default_text.map(FieldValue::DateTime),
                        FieldType::Enum => default_text.map(FieldValue::Enum),
                        FieldType::EntityRef => default_text.map(FieldValue::EntityRef),
                        FieldType::EntityRefs => None,
                    };
                    Ok(CustomFieldDefinition {
                        id: FieldId(
                            Uuid::parse_str(&id)
                                .map_err(|error| StorageError::Invalid(error.to_string()))?,
                        ),
                        name,
                        field_type,
                        required,
                        default_value,
                        enum_values: enum_values.lines().map(str::to_owned).collect(),
                        reference_kind,
                    })
                },
            )
            .collect()
    }
    pub fn archive_custom_field(&mut self, field: FieldId) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "INSERT INTO archived_custom_field(field_id) SELECT id FROM custom_field_definition WHERE id=?1 AND NOT EXISTS(SELECT 1 FROM archived_custom_field WHERE field_id=?1)",
            [field.to_string()],
        )?;
        if changed != 1 {
            return Err(StorageError::Invalid(
                "custom field does not exist or is already archived".into(),
            ));
        }
        tx.execute(
            "INSERT INTO archived_custom_field_scene(field_id,scene_id) SELECT ?1,id FROM scene",
            [field.to_string()],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn restore_custom_field(&mut self, field: FieldId) -> Result<()> {
        let definition = self
            .list_archived_custom_field_definitions()?
            .into_iter()
            .find(|definition| definition.id == field)
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if let Some(FieldValue::EntityRef(target)) = definition.default_value.as_ref() {
            validate_entity_ref(&self.conn, definition.reference_kind.as_deref(), target)?;
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        if let Some(default) = definition.default_value.as_ref() {
            let scenes: Vec<String> = {
                let mut stmt = tx.prepare("SELECT id FROM scene s WHERE NOT EXISTS(SELECT 1 FROM archived_custom_field_scene a WHERE a.field_id=?1 AND a.scene_id=s.id) AND NOT EXISTS(SELECT 1 FROM custom_field_value v WHERE v.field_id=?1 AND v.scene_id=s.id)")?;
                stmt.query_map([field.to_string()], |row| row.get(0))?
                    .collect::<std::result::Result<_, _>>()?
            };
            for id in scenes {
                let (text, integer, decimal, boolean, entity) = match default {
                    FieldValue::Text(v) | FieldValue::DateTime(v) | FieldValue::Enum(v) => {
                        (Some(v.as_str()), None, None, None, None)
                    }
                    FieldValue::Integer(v) => (None, Some(*v), None, None, None),
                    FieldValue::Decimal(v) => (None, None, Some(v.as_str()), None, None),
                    FieldValue::Boolean(v) => (None, None, None, Some(*v), None),
                    FieldValue::EntityRef(v) => (None, None, None, None, Some(v.as_str())),
                    FieldValue::EntityRefs(_) => {
                        return Err(StorageError::Invalid(
                            "multiple entity references do not support defaults".into(),
                        ));
                    }
                };
                tx.execute("INSERT INTO custom_field_value(scene_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref) VALUES(?1,?2,?3,?4,?5,?6,?7)", params![id,field.to_string(),text,integer,decimal,boolean,entity])?;
                if let FieldValue::EntityRef(target) = default {
                    let scene = SceneId(
                        Uuid::parse_str(&id)
                            .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    );
                    insert_ref(
                        &tx,
                        scene,
                        field,
                        0,
                        definition.reference_kind.as_deref().ok_or_else(|| {
                            StorageError::Invalid("missing reference kind".into())
                        })?,
                        target,
                    )?;
                }
            }
        } else if definition.required {
            return Err(StorageError::Invalid(
                "required field has no default for scenes created while it was archived".into(),
            ));
        }
        if tx.execute(
            "DELETE FROM archived_custom_field WHERE field_id=?1",
            [field.to_string()],
        )? != 1
        {
            return Err(StorageError::NotFound(field.to_string()));
        }
        tx.commit()?;
        Ok(())
    }
    /// Return every project-defined scene field with an explicit `None` for
    /// unset values. Empty text, zero, false and empty reference lists remain
    /// distinct from an unset field.
    pub fn scene_custom_field_values(
        &self,
        scene: SceneId,
    ) -> Result<Vec<(CustomFieldDefinition, Option<FieldValue>)>> {
        self.get_scene(scene)?;
        self.custom_field_definitions_for_owner(CustomFieldOwnerKind::Scene)?
            .into_iter()
            .map(|definition| {
                let row: Option<CustomFieldStorageColumns> = self
                    .conn
                    .query_row(
                        "SELECT text_value,integer_value,decimal_value,boolean_value,entity_ref
                         FROM custom_field_value WHERE scene_id=?1 AND field_id=?2",
                        params![scene.to_string(), definition.id.to_string()],
                        |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                            ))
                        },
                    )
                    .optional()?;
                let value = match (definition.field_type, row) {
                    (_, None) => None,
                    (FieldType::Text | FieldType::LongText, Some((Some(value), ..))) => {
                        Some(FieldValue::Text(value))
                    }
                    (FieldType::Integer, Some((_, Some(value), ..))) => {
                        Some(FieldValue::Integer(value))
                    }
                    (FieldType::Decimal, Some((_, _, Some(value), ..))) => {
                        Some(FieldValue::Decimal(value))
                    }
                    (FieldType::Boolean, Some((_, _, _, Some(value), _))) => {
                        Some(FieldValue::Boolean(value))
                    }
                    (FieldType::DateTime, Some((Some(value), ..))) => {
                        Some(FieldValue::DateTime(value))
                    }
                    (FieldType::Enum, Some((Some(value), ..))) => Some(FieldValue::Enum(value)),
                    (FieldType::EntityRef, Some((_, _, _, _, Some(value)))) => {
                        Some(FieldValue::EntityRef(value))
                    }
                    (FieldType::EntityRefs, Some(_)) => {
                        let mut statement = self.conn.prepare(
                            "SELECT target_id FROM custom_field_entity_ref
                             WHERE scene_id=?1 AND field_id=?2 ORDER BY ordinal",
                        )?;
                        let references = statement
                            .query_map(
                                params![scene.to_string(), definition.id.to_string()],
                                |row| row.get::<_, String>(0),
                            )?
                            .collect::<std::result::Result<Vec<_>, _>>()?;
                        Some(FieldValue::EntityRefs(references))
                    }
                    _ => {
                        return Err(StorageError::Invalid(format!(
                            "stored value for custom field ‘{}’ does not match its declared type",
                            definition.name
                        )));
                    }
                };
                Ok((definition, value))
            })
            .collect()
    }

    pub fn custom_field_definitions_for_owner(
        &self,
        owner: CustomFieldOwnerKind,
    ) -> Result<Vec<CustomFieldDefinition>> {
        let applicable: BTreeSet<String> = {
            let mut statement = self
                .conn
                .prepare("SELECT field_id FROM custom_field_applicability WHERE owner_kind=?1")?;
            statement
                .query_map([custom_field_owner_kind(owner)], |row| row.get(0))?
                .collect::<std::result::Result<_, _>>()?
        };
        Ok(self
            .list_custom_field_definitions()?
            .into_iter()
            .filter(|definition| applicable.contains(&definition.id.to_string()))
            .collect())
    }

    /// Read typed values for a Book, Section, Chapter, Scene or Character using the same
    /// field definitions and validation rules. Scene values continue to use
    /// their established scene tables while structural owners use the tagged
    /// owner-value table introduced in schema 62.
    pub fn custom_field_values_for_owner(
        &self,
        owner: CustomFieldOwner,
    ) -> Result<Vec<(CustomFieldDefinition, Option<FieldValue>)>> {
        self.validate_custom_field_owner(owner)?;
        if let CustomFieldOwner::Scene(scene) = owner {
            return self.scene_custom_field_values(scene);
        }
        let kind = owner.kind();
        let id = owner.id();
        self.custom_field_definitions_for_owner(kind)?
            .into_iter()
            .map(|definition| {
                let row: Option<CustomFieldValueColumns> = self.conn.query_row(
                    "SELECT text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs FROM custom_field_owner_value WHERE owner_kind=?1 AND owner_id=?2 AND field_id=?3",
                    params![custom_field_owner_kind(kind), id, definition.id.to_string()],
                    |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?,row.get(5)?)),
                ).optional()?;
                let value = row.map(|columns| custom_field_value_from_columns(definition.field_type, columns)).transpose()?;
                Ok((definition, value))
            })
            .collect()
    }

    /// Read the populated Enum value for each Character in one query. Cast
    /// grouping uses this to avoid one metadata lookup per visible list row.
    pub fn character_enum_values_for_field(
        &self,
        field: FieldId,
    ) -> Result<Vec<(CharacterId, String)>> {
        self.character_values_for_field(field, false)
    }

    /// Read populated scalar text/choice values for Characters in one query.
    /// These fields are eligible for virtual cast grouping; multi-valued and
    /// long-text metadata deliberately remain outside this index.
    pub fn character_categorical_values_for_field(
        &self,
        field: FieldId,
    ) -> Result<Vec<(CharacterId, String)>> {
        self.character_values_for_field(field, true)
    }

    fn character_values_for_field(
        &self,
        field: FieldId,
        allow_text: bool,
    ) -> Result<Vec<(CharacterId, String)>> {
        let definition = self
            .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)?
            .into_iter()
            .find(|definition| definition.id == field)
            .ok_or_else(|| {
                StorageError::Invalid("custom field does not apply to Characters".into())
            })?;
        if definition.field_type != FieldType::Enum
            && !(allow_text && definition.field_type == FieldType::Text)
        {
            return Err(StorageError::Invalid(
                if allow_text {
                    "character grouping requires a scalar Text or Enum custom field"
                } else {
                    "character grouping requires an Enum custom field"
                }
                .into(),
            ));
        }
        let mut statement = self.conn.prepare(
            "SELECT owner_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs
             FROM custom_field_owner_value WHERE owner_kind='character' AND field_id=?1",
        )?;
        let rows = statement
            .query_map([field.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<bool>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(
                |(owner_id, text, integer, decimal, boolean, entity_ref, entity_refs)| {
                    let id = owner_id
                        .parse::<uuid::Uuid>()
                        .map(CharacterId)
                        .map_err(|error| {
                            StorageError::Invalid(format!("invalid Character identity: {error}"))
                        })?;
                    let value = custom_field_value_from_columns(
                        definition.field_type,
                        (text, integer, decimal, boolean, entity_ref, entity_refs),
                    )?;
                    match value {
                        FieldValue::Enum(value) | FieldValue::Text(value) => Ok((id, value)),
                        _ => Err(StorageError::Invalid(
                            "stored character grouping value is not scalar text".into(),
                        )),
                    }
                },
            )
            .collect()
    }

    pub fn set_custom_field_for_owner(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        self.validate_custom_field_owner(owner)?;
        if let CustomFieldOwner::Scene(scene) = owner {
            let applicable = self
                .custom_field_definitions_for_owner(CustomFieldOwnerKind::Scene)?
                .iter()
                .any(|definition| definition.id == field);
            if !applicable {
                return Err(StorageError::Invalid(
                    "custom field does not apply to this Scene".into(),
                ));
            }
            return self.set_custom_field(scene, field, value);
        }
        let definition = self
            .custom_field_definitions_for_owner(owner.kind())?
            .into_iter()
            .find(|definition| definition.id == field)
            .ok_or_else(|| {
                StorageError::Invalid("custom field does not apply to this manuscript item".into())
            })?;
        definition
            .validate(value)
            .map_err(|error| StorageError::Invalid(error.to_string()))?;
        match value {
            FieldValue::EntityRef(target) => {
                validate_entity_ref(&self.conn, definition.reference_kind.as_deref(), target)?;
            }
            FieldValue::EntityRefs(targets) => {
                for target in targets {
                    validate_entity_ref(&self.conn, definition.reference_kind.as_deref(), target)?;
                }
            }
            _ => {}
        }
        let (text, integer, decimal, boolean, entity_ref, entity_refs) =
            custom_field_value_columns(value)?;
        self.conn.execute(
            "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9) ON CONFLICT(owner_kind,owner_id,field_id) DO UPDATE SET text_value=excluded.text_value,integer_value=excluded.integer_value,decimal_value=excluded.decimal_value,boolean_value=excluded.boolean_value,entity_ref=excluded.entity_ref,entity_refs=excluded.entity_refs",
            params![custom_field_owner_kind(owner.kind()),owner.id(),field.to_string(),text,integer,decimal,boolean,entity_ref,entity_refs],
        )?;
        Ok(())
    }

    /// Clear an optional typed value for any supported metadata owner while
    /// retaining the shared field definition and its applicability.
    pub fn clear_custom_field_for_owner(
        &mut self,
        owner: CustomFieldOwner,
        field: FieldId,
    ) -> Result<()> {
        self.validate_custom_field_owner(owner)?;
        if let CustomFieldOwner::Scene(scene) = owner {
            return self.clear_custom_field(scene, field);
        }
        let applicable = self
            .custom_field_definitions_for_owner(owner.kind())?
            .iter()
            .any(|definition| definition.id == field);
        if !applicable {
            return Err(StorageError::Invalid(
                "custom field does not apply to this manuscript item".into(),
            ));
        }
        let definition = self
            .list_custom_field_definitions()?
            .into_iter()
            .find(|definition| definition.id == field)
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if definition.required {
            return Err(StorageError::Invalid(
                "a required custom field cannot be cleared".into(),
            ));
        }
        self.conn.execute(
            "DELETE FROM custom_field_owner_value WHERE owner_kind=?1 AND owner_id=?2 AND field_id=?3",
            params![custom_field_owner_kind(owner.kind()), owner.id(), field.to_string()],
        )?;
        Ok(())
    }

    fn validate_custom_field_owner(&self, owner: CustomFieldOwner) -> Result<()> {
        let id = owner.id();
        let exists = match owner {
            CustomFieldOwner::Book(project) => self.get_project()?.id == project,
            CustomFieldOwner::Section(_) => self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND kind='section' AND archived=0)",
                [&id], |row| row.get::<_, bool>(0),
            )?,
            CustomFieldOwner::Chapter(_) => self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND kind='chapter' AND archived=0)",
                [&id], |row| row.get::<_, bool>(0),
            )?,
            CustomFieldOwner::Scene(scene) => {
                self.conn.query_row("SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",[scene.to_string()],|row|row.get::<_,bool>(0))?
            }
            CustomFieldOwner::Character(character) => self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM character WHERE id=?1)",
                [character.to_string()],
                |row| row.get::<_, bool>(0),
            )?,
        };
        if !exists {
            return Err(StorageError::NotFound(format!(
                "active {:?} manuscript item {id}",
                owner.kind()
            )));
        }
        Ok(())
    }

    /// Return one scalar custom field for every active scene. This supports
    /// presentation sorting without an N+1 metadata read in the terminal event
    /// loop; callers should key the results by the stable scene identity.
    pub fn list_scene_custom_field_sort_values(
        &self,
        field: FieldId,
    ) -> Result<Vec<(SceneId, Option<FieldValue>)>> {
        let definition = self
            .list_custom_field_definitions()?
            .into_iter()
            .find(|definition| definition.id == field)
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if !matches!(
            definition.field_type,
            FieldType::Text
                | FieldType::LongText
                | FieldType::Integer
                | FieldType::Decimal
                | FieldType::Boolean
                | FieldType::DateTime
                | FieldType::Enum
        ) {
            return Err(StorageError::Invalid(
                "sorting requires a scalar text, number, Boolean, date or choice field".into(),
            ));
        }
        let mut statement = self.conn.prepare(
            "SELECT s.id,v.text_value,v.integer_value,v.decimal_value,v.boolean_value
             FROM scene s
             LEFT JOIN custom_field_value v ON v.scene_id=s.id AND v.field_id=?1
             WHERE s.archived=0",
        )?;
        let rows = statement
            .query_map([field.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<bool>>(4)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(|(id, text, integer, decimal, boolean)| {
                let scene = SceneId(
                    Uuid::parse_str(&id)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                );
                let value = match definition.field_type {
                    FieldType::Text | FieldType::LongText => text.map(FieldValue::Text),
                    FieldType::Integer => integer.map(FieldValue::Integer),
                    FieldType::Decimal => decimal.map(FieldValue::Decimal),
                    FieldType::Boolean => boolean.map(FieldValue::Boolean),
                    FieldType::DateTime => text.map(FieldValue::DateTime),
                    FieldType::Enum => text.map(FieldValue::Enum),
                    _ => unreachable!("non-scalar fields were rejected above"),
                };
                Ok((scene, value))
            })
            .collect()
    }

    pub fn set_custom_field(
        &mut self,
        scene: SceneId,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        self.set_custom_field_for_scenes(&[scene], field, value)
    }

    /// Set one typed custom metadata value for several scenes atomically.
    /// Every target is validated before the transaction commits, so a stale
    /// identity or invalid reference cannot leave only part of a selection
    /// updated.
    pub fn set_custom_field_for_scenes(
        &mut self,
        scenes: &[SceneId],
        field: FieldId,
        value: &FieldValue,
    ) -> Result<()> {
        if scenes.is_empty() {
            return Err(StorageError::Invalid(
                "select at least one scene before editing custom metadata".into(),
            ));
        }
        self.require_active_custom_field(field)?;
        let (ty,enum_blob,ref_kind):(String,String,Option<String>)=self.conn.query_row("SELECT field_type,enum_values,reference_kind FROM custom_field_definition WHERE id=?1",[field.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|StorageError::NotFound(field.to_string()))?;
        let ft = parse_field_type(&ty)?;
        let options: Vec<String> = enum_blob
            .split('\n')
            .filter(|x| !x.is_empty())
            .map(str::to_owned)
            .collect();
        let def = CustomFieldDefinition {
            id: field,
            name: String::new(),
            field_type: ft,
            required: false,
            default_value: None,
            enum_values: options,
            reference_kind: ref_kind.clone(),
        };
        def.validate(value)
            .map_err(|e| StorageError::Invalid(e.to_string()))?;
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        for scene in scenes {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1)",
                [scene.to_string()],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(StorageError::NotFound(scene.to_string()));
            }
            tx.execute(
                "DELETE FROM custom_field_value WHERE scene_id=?1 AND field_id=?2",
                params![scene.to_string(), field.to_string()],
            )?;
            match value {
                FieldValue::Text(v) => {
                    tx.execute(
                        "INSERT INTO custom_field_value(scene_id,field_id,text_value) VALUES(?1,?2,?3)",
                        params![scene.to_string(), field.to_string(), v],
                    )?;
                }
                FieldValue::Integer(v) => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,integer_value) VALUES(?1,?2,?3)",params![scene.to_string(),field.to_string(),v])?;
                }
                FieldValue::Decimal(v) => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,decimal_value) VALUES(?1,?2,?3)",params![scene.to_string(),field.to_string(),v])?;
                }
                FieldValue::Boolean(v) => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,boolean_value) VALUES(?1,?2,?3)",params![scene.to_string(),field.to_string(),v])?;
                }
                FieldValue::DateTime(v) | FieldValue::Enum(v) => {
                    tx.execute(
                        "INSERT INTO custom_field_value(scene_id,field_id,text_value) VALUES(?1,?2,?3)",
                        params![scene.to_string(), field.to_string(), v],
                    )?;
                }
                FieldValue::EntityRef(v) => {
                    validate_entity_ref(&tx, ref_kind.as_deref(), v)?;
                    tx.execute(
                        "INSERT INTO custom_field_value(scene_id,field_id,entity_ref) VALUES(?1,?2,?3)",
                        params![scene.to_string(), field.to_string(), v],
                    )?;
                    insert_ref(&tx, *scene, field, 0, ref_kind.as_deref().unwrap(), v)?;
                }
                FieldValue::EntityRefs(vs) => {
                    tx.execute(
                        "INSERT INTO custom_field_value(scene_id,field_id) VALUES(?1,?2)",
                        params![scene.to_string(), field.to_string()],
                    )?;
                    for (i, v) in vs.iter().enumerate() {
                        validate_entity_ref(&tx, ref_kind.as_deref(), v)?;
                        insert_ref(
                            &tx,
                            *scene,
                            field,
                            i as i64,
                            ref_kind.as_deref().unwrap(),
                            v,
                        )?;
                    }
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
    pub fn clear_custom_field(&mut self, scene: SceneId, field: FieldId) -> Result<()> {
        self.clear_custom_field_for_scenes(&[scene], field)
    }

    /// Clear a custom field from several scenes atomically.
    pub fn clear_custom_field_for_scenes(
        &mut self,
        scenes: &[SceneId],
        field: FieldId,
    ) -> Result<()> {
        if scenes.is_empty() {
            return Err(StorageError::Invalid(
                "select at least one scene before clearing custom metadata".into(),
            ));
        }
        self.require_active_custom_field(field)?;
        let required: bool = self
            .conn
            .query_row(
                "SELECT required FROM custom_field_definition WHERE id=?1",
                [field.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(field.to_string()))?;
        if required {
            return Err(StorageError::Invalid(
                "required custom metadata cannot be cleared".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        for scene in scenes {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1)",
                [scene.to_string()],
                |row| row.get(0),
            )?;
            if !exists {
                return Err(StorageError::NotFound(scene.to_string()));
            }
            tx.execute(
                "DELETE FROM custom_field_entity_ref WHERE scene_id=?1 AND field_id=?2",
                params![scene.to_string(), field.to_string()],
            )?;
            tx.execute(
                "DELETE FROM custom_field_value WHERE scene_id=?1 AND field_id=?2",
                params![scene.to_string(), field.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn filter_scenes_by_custom_field(
        &self,
        field: FieldId,
        value: &FieldValue,
    ) -> Result<Vec<SceneId>> {
        self.require_active_custom_field(field)?;
        let (ty,enum_blob,ref_kind):(String,String,Option<String>)=self.conn.query_row("SELECT field_type,enum_values,reference_kind FROM custom_field_definition WHERE id=?1",[field.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).map_err(|_|StorageError::NotFound(field.to_string()))?;
        let def = CustomFieldDefinition {
            id: field,
            name: String::new(),
            field_type: parse_field_type(&ty)?,
            required: false,
            default_value: None,
            enum_values: enum_blob
                .split('\n')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
            reference_kind: ref_kind,
        };
        def.validate(value)
            .map_err(|e| StorageError::Invalid(e.to_string()))?;
        let ids: Vec<String> = match value {
            FieldValue::Text(v) => {
                query_field_ids(&self.conn, "text_value", &field.to_string(), v)?
            }
            FieldValue::Integer(v) => query_field_ids(
                &self.conn,
                "integer_value",
                &field.to_string(),
                &v.to_string(),
            )?,
            FieldValue::Decimal(v) => {
                query_field_ids(&self.conn, "decimal_value", &field.to_string(), v)?
            }
            FieldValue::Boolean(v) => query_field_ids(
                &self.conn,
                "boolean_value",
                &field.to_string(),
                if *v { "1" } else { "0" },
            )?,
            FieldValue::DateTime(v) | FieldValue::Enum(v) => {
                query_field_ids(&self.conn, "text_value", &field.to_string(), v)?
            }
            FieldValue::EntityRef(v) => query_ref_ids(&self.conn, field, v)?,
            FieldValue::EntityRefs(vs) => {
                let mut result = std::collections::BTreeSet::new();
                for v in vs {
                    result.extend(query_ref_ids(&self.conn, field, v)?);
                }
                result.into_iter().collect()
            }
        };
        ids.into_iter()
            .map(|s| {
                Uuid::parse_str(&s)
                    .map(SceneId)
                    .map_err(|e| StorageError::Invalid(e.to_string()))
            })
            .collect()
    }
}
