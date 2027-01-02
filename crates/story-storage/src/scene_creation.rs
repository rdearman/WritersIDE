//! Scene document creation and initial outline placement.

use rusqlite::{TransactionBehavior, params};
use std::path::Path;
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
    pub fn create_scene(&mut self, chapter: NodeId, position: u32, title: &str) -> Result<SceneId> {
        self.create_scene_record(Some((OutlineParent::Structural(chapter), position)), title)
    }

    /// Create a Scene directly beneath the Book root at the requested mixed
    /// sibling position. This is a placed manuscript document, distinct from
    /// an unplaced draft Scene.
    pub fn create_book_scene(&mut self, position: u32, title: &str) -> Result<SceneId> {
        self.create_scene_record(Some((OutlineParent::Book, position)), title)
    }

    /// Create a Scene beneath another Scene using the shared mixed outline
    /// order. Scenes can own both manuscript text and subordinate items.
    pub fn create_scene_under_scene(
        &mut self,
        parent: SceneId,
        position: u32,
        title: &str,
    ) -> Result<SceneId> {
        self.create_scene_record(Some((OutlineParent::Scene(parent), position)), title)
    }

    pub fn create_unplaced_scene(&mut self, title: &str) -> Result<SceneId> {
        self.create_scene_record(None, title)
    }

    fn create_scene_record(
        &mut self,
        placement: Option<(OutlineParent, u32)>,
        title: &str,
    ) -> Result<SceneId> {
        if let Some((parent, _)) = placement {
            let parent_exists: bool = match parent {
                OutlineParent::Book => true,
                OutlineParent::Structural(parent) => self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND archived=0)",
                    [parent.to_string()],
                    |row| row.get(0),
                )?,
                OutlineParent::Scene(parent) => self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                    [parent.to_string()],
                    |row| row.get(0),
                )?,
            };
            if !parent_exists {
                return Err(StorageError::Invalid(
                    "scene destination must be active".into(),
                ));
            }
        }
        let id = SceneId::new();
        let now = now();
        let rel = format!("manuscript/{}.md", id);
        let scene_path = self.safe_path(Path::new(&rel))?;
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
            Some((parent, position, staging, siblings))
        } else {
            None
        };
        atomic_write(&scene_path, b"")?;
        let hash = hash_bytes(b"");
        tx.execute(
            "INSERT INTO scene(id,title,created_at,updated_at) VALUES(?1,?2,?3,?3)",
            params![id.to_string(), title, now],
        )?;
        if let Some((parent, _, staging, _)) = existing.as_ref() {
            let (structural_parent, scene_parent) = match parent {
                OutlineParent::Book => (None, None),
                OutlineParent::Structural(id) => (Some(id.to_string()), None),
                OutlineParent::Scene(id) => (None, Some(id.to_string())),
            };
            tx.execute(
                "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position) VALUES(?1,?2,?3,?4)",
                params![
                    id.to_string(),
                    structural_parent,
                    scene_parent,
                    staging.saturating_add(1)
                ],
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
        tx.execute("INSERT INTO scene_content(scene_id,relative_path,sha256,byte_length) VALUES(?1,?2,?3,0)",params![id.to_string(),rel,hash])?;
        if let Some((parent, position, _, siblings)) = existing {
            let mut ordered = siblings;
            ordered.insert(position as usize, MixedOutlineItem::Scene(id.to_string()));
            let parent_key = outline_parent_key(parent);
            write_mixed_outline_order(&tx, parent_key.as_deref(), &ordered)?;
        }
        let defaults: Vec<CustomDefaultRow> = {
            let mut q=tx.prepare("SELECT d.id,d.field_type,d.default_text,d.default_integer,d.default_decimal,d.default_boolean,d.reference_kind FROM custom_field_definition d JOIN custom_field_applicability scope ON scope.field_id=d.id AND scope.owner_kind='scene' WHERE (default_text IS NOT NULL OR default_integer IS NOT NULL OR default_decimal IS NOT NULL OR default_boolean IS NOT NULL) AND NOT EXISTS(SELECT 1 FROM archived_custom_field a WHERE a.field_id=d.id)")?;
            q.query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            })?
            .collect::<std::result::Result<_, _>>()?
        };
        for (fid, ty, text, integer, decimal, boolean, ref_kind) in defaults {
            match ty.as_str() {
                "text" | "long_text" | "enum" | "datetime" => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,text_value) VALUES(?1,?2,?3)",params![id.to_string(),fid,text])?;
                }
                "integer" => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,integer_value) VALUES(?1,?2,?3)",params![id.to_string(),fid,integer])?;
                }
                "decimal" => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,decimal_value) VALUES(?1,?2,?3)",params![id.to_string(),fid,decimal])?;
                }
                "boolean" => {
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,boolean_value) VALUES(?1,?2,?3)",params![id.to_string(),fid,boolean])?;
                }
                "entity_ref" => {
                    let target = text.ok_or_else(|| {
                        StorageError::Invalid("entity reference default must be text ID".into())
                    })?;
                    let rk = ref_kind.as_deref().ok_or_else(|| {
                        StorageError::Invalid("entity reference field lacks target kind".into())
                    })?;
                    validate_entity_ref(&tx, Some(rk), &target)?;
                    tx.execute("INSERT INTO custom_field_value(scene_id,field_id,entity_ref) VALUES(?1,?2,?3)",params![id.to_string(),fid,target])?;
                    insert_ref(
                        &tx,
                        id,
                        FieldId(
                            Uuid::parse_str(&fid)
                                .map_err(|e| StorageError::Invalid(e.to_string()))?,
                        ),
                        0,
                        rk,
                        &target,
                    )?;
                }
                _ => return Err(StorageError::Invalid("unsupported default type".into())),
            }
        }
        tx.commit()?;
        Ok(id)
    }
}
