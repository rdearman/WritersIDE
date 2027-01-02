//! Atomic scene batch creation under structural and Book outline parents.

use rusqlite::{TransactionBehavior, params};
use std::{fs, path::Path};
use story_core::{FieldId, NodeId, SceneId};
use uuid::Uuid;

use super::outline_order::{
    MixedOutlineItem, outline_parent_key, query_mixed_outline_siblings,
    stage_mixed_outline_siblings, write_mixed_outline_order,
};
use super::{
    CustomDefaultRow, ObservedTransaction, OutlineParent, ProjectStore, Result, StorageError,
    atomic_write, hash_bytes, insert_ref, now, validate_entity_ref,
};

impl ProjectStore {
    /// Create several scenes with one database transaction and stable empty
    /// manuscript files. Existing chapter order is shifted as a safe two-phase
    /// renumbering; unplaced scenes append to the unplaced sequence.
    pub fn create_scenes_batch(
        &mut self,
        placement: Option<(NodeId, u32)>,
        titles: &[String],
    ) -> Result<Vec<SceneId>> {
        self.create_scenes_batch_at_outline_parent(
            placement.map(|(parent, position)| (OutlineParent::Structural(parent), position)),
            titles,
        )
    }

    /// Create a contiguous batch of scenes under any outline parent. `None`
    /// preserves the legacy unplaced-scene operation; `Some(Book)` explicitly
    /// inserts scenes as Book-level outline children.
    pub fn create_scenes_batch_at_outline_parent(
        &mut self,
        placement: Option<(OutlineParent, u32)>,
        titles: &[String],
    ) -> Result<Vec<SceneId>> {
        if titles.is_empty() {
            return Err(StorageError::Invalid(
                "enter at least one scene title".into(),
            ));
        }
        if titles.iter().any(|title| title.trim().is_empty()) {
            return Err(StorageError::Invalid("scene titles cannot be empty".into()));
        }
        if let Some((parent, _)) = placement {
            let parent_exists = match parent {
                OutlineParent::Book => true,
                OutlineParent::Structural(id) => self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND archived=0)",
                    [id.to_string()],
                    |row| row.get(0),
                )?,
                OutlineParent::Scene(id) => self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                    [id.to_string()],
                    |row| row.get(0),
                )?,
            };
            if !parent_exists {
                return Err(StorageError::Invalid(
                    "scene destination must be an active outline item".into(),
                ));
            }
        }

        let ids = titles.iter().map(|_| SceneId::new()).collect::<Vec<_>>();
        let mut prepared_paths = Vec::with_capacity(ids.len());
        for id in &ids {
            let relative = format!("manuscript/{id}.md");
            let path = self.safe_path(Path::new(&relative))?;
            if path.exists() {
                return Err(StorageError::Invalid(
                    "a generated scene file already exists; no scenes were inserted".into(),
                ));
            }
            prepared_paths.push((relative, path));
        }
        let mut written_paths = Vec::new();
        for (_, path) in &prepared_paths {
            if let Err(error) = atomic_write(path, b"") {
                let _ = fs::remove_file(path);
                for written in &written_paths {
                    let _ = fs::remove_file(written);
                }
                return Err(error);
            }
            written_paths.push(path.clone());
        }

        let result = (|| -> Result<()> {
            let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
            let existing = if let Some((parent, position)) = placement {
                let parent_key = outline_parent_key(parent);
                let siblings = query_mixed_outline_siblings(&tx, parent_key.as_deref())?;
                if position as usize > siblings.len() {
                    return Err(StorageError::Invalid(
                        "scene insertion position is beyond the outline siblings".into(),
                    ));
                }
                let staging = stage_mixed_outline_siblings(&tx, parent_key.as_deref())?;
                Some((parent, position, staging, siblings, parent_key))
            } else {
                None
            };
            let defaults: Vec<CustomDefaultRow> = {
                let mut query = tx.prepare("SELECT d.id,d.field_type,d.default_text,d.default_integer,d.default_decimal,d.default_boolean,d.reference_kind FROM custom_field_definition d JOIN custom_field_applicability scope ON scope.field_id=d.id AND scope.owner_kind='scene' WHERE (default_text IS NOT NULL OR default_integer IS NOT NULL OR default_decimal IS NOT NULL OR default_boolean IS NOT NULL) AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=d.id)")?;
                query
                    .query_map([], |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                            row.get(5)?,
                            row.get(6)?,
                        ))
                    })?
                    .collect::<std::result::Result<_, _>>()?
            };
            let hash = hash_bytes(b"");
            for (index, ((id, (relative, _)), title)) in
                ids.iter().zip(&prepared_paths).zip(titles).enumerate()
            {
                let timestamp = now();
                tx.execute(
                    "INSERT INTO scene(id,title,created_at,updated_at) VALUES(?1,?2,?3,?3)",
                    params![id.to_string(), title.trim(), timestamp],
                )?;
                if let Some((parent, _, staging, _, _)) = existing.as_ref() {
                    let (chapter_id, parent_scene_id) = match parent {
                        OutlineParent::Book => (None, None),
                        OutlineParent::Structural(id) => (Some(id.to_string()), None),
                        OutlineParent::Scene(id) => (None, Some(id.to_string())),
                    };
                    tx.execute(
                        "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position) VALUES(?1,?2,?3,?4)",
                        params![id.to_string(), chapter_id, parent_scene_id, staging.saturating_add(index as i64 + 1)],
                    )?;
                } else {
                    let position: i64 = tx.query_row(
                        "SELECT COALESCE(MAX(position)+1,0) FROM unplaced_scene_order",
                        [],
                        |row| row.get(0),
                    )?;
                    tx.execute(
                        "INSERT INTO unplaced_scene_order(scene_id,position) VALUES(?1,?2)",
                        params![id.to_string(), position],
                    )?;
                }
                tx.execute(
                    "INSERT INTO scene_content(scene_id,relative_path,sha256,byte_length) VALUES(?1,?2,?3,0)",
                    params![id.to_string(), relative, hash],
                )?;
                for (field_id, field_type, text, integer, decimal, boolean, reference_kind) in
                    &defaults
                {
                    match field_type.as_str() {
                        "text" | "long_text" | "enum" | "datetime" => {
                            tx.execute("INSERT INTO custom_field_value(scene_id,field_id,text_value) VALUES(?1,?2,?3)", params![id.to_string(), field_id, text])?;
                        }
                        "integer" => {
                            tx.execute("INSERT INTO custom_field_value(scene_id,field_id,integer_value) VALUES(?1,?2,?3)", params![id.to_string(), field_id, integer])?;
                        }
                        "decimal" => {
                            tx.execute("INSERT INTO custom_field_value(scene_id,field_id,decimal_value) VALUES(?1,?2,?3)", params![id.to_string(), field_id, decimal])?;
                        }
                        "boolean" => {
                            tx.execute("INSERT INTO custom_field_value(scene_id,field_id,boolean_value) VALUES(?1,?2,?3)", params![id.to_string(), field_id, boolean])?;
                        }
                        "entity_ref" => {
                            let target = text.as_ref().ok_or_else(|| {
                                StorageError::Invalid(
                                    "entity reference default must be text ID".into(),
                                )
                            })?;
                            let target_kind = reference_kind.as_deref().ok_or_else(|| {
                                StorageError::Invalid(
                                    "entity reference field lacks target kind".into(),
                                )
                            })?;
                            validate_entity_ref(&tx, Some(target_kind), target)?;
                            tx.execute("INSERT INTO custom_field_value(scene_id,field_id,entity_ref) VALUES(?1,?2,?3)", params![id.to_string(), field_id, target])?;
                            insert_ref(
                                &tx,
                                *id,
                                FieldId(
                                    Uuid::parse_str(field_id).map_err(|error| {
                                        StorageError::Invalid(error.to_string())
                                    })?,
                                ),
                                0,
                                target_kind,
                                target,
                            )?;
                        }
                        _ => {
                            return Err(StorageError::Invalid(
                                "unsupported custom field default type".into(),
                            ));
                        }
                    }
                }
            }
            if let Some((_parent, position, _, siblings, parent_key)) = existing {
                let mut ordered = siblings;
                ordered.splice(
                    position as usize..position as usize,
                    ids.iter().map(|id| MixedOutlineItem::Scene(id.to_string())),
                );
                write_mixed_outline_order(&tx, parent_key.as_deref(), &ordered)?;
            }
            tx.commit()?;
            Ok(())
        })();
        if let Err(error) = result {
            for path in &written_paths {
                let _ = fs::remove_file(path);
            }
            return Err(error);
        }
        Ok(ids)
    }
}
