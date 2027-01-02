//! Transactional creation of outline items and bulk manuscript structures.

use rusqlite::{TransactionBehavior, params};
use std::{fs, path::Path};
use story_core::{FieldId, NodeId, NodeKind, SceneId};
use uuid::Uuid;

use super::{
    CustomDefaultRow, MixedOutlineItem, ObservedTransaction, OutlineParent, ProjectStore, Result,
    StorageError, atomic_write, hash_bytes, insert_ref, insert_structural_custom_field_defaults,
    now, outline_parent_key, query_mixed_outline_siblings, stage_mixed_outline_siblings,
    validate_entity_ref, write_mixed_outline_order,
};

impl ProjectStore {
    pub fn create_node(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        if title.trim().is_empty() {
            return Err(StorageError::Invalid(
                "outline item title cannot be empty".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        if let Some(parent) = parent {
            let parent_exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND archived=0)",
                [parent.to_string()],
                |row| row.get(0),
            )?;
            if !parent_exists {
                return Err(StorageError::NotFound(parent.to_string()));
            }
        }
        let parent_id = parent.map(|id| id.to_string());
        let mut siblings = query_mixed_outline_siblings(&tx, parent_id.as_deref())?;
        if position as usize > siblings.len() {
            return Err(StorageError::Invalid(
                "outline insertion position is beyond the sibling list".into(),
            ));
        }
        let staging = stage_mixed_outline_siblings(&tx, parent_id.as_deref())?;
        let id = NodeId::new();
        let timestamp = now();
        tx.execute(
            "INSERT INTO structural_node(id,parent_id,kind,title,position,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?6)",
            params![id.to_string(), parent_id, kind.as_str(), title.trim(), staging.saturating_add(1), timestamp],
        )?;
        insert_structural_custom_field_defaults(&tx, id, kind.as_str())?;
        siblings.insert(
            position as usize,
            MixedOutlineItem::Structural(id.to_string()),
        );
        write_mixed_outline_order(&tx, parent_id.as_deref(), &siblings)?;
        tx.commit()?;
        Ok(id)
    }
    /// Insert a contiguous batch of structural siblings atomically. Existing
    /// siblings are shifted out of the unique-index range before positions are
    /// compacted, so SQLite's immediate uniqueness checks cannot observe a
    /// transient collision.
    pub fn create_nodes_batch(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        titles: &[String],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        self.create_nodes_batch_under_outline(
            parent.map_or(OutlineParent::Book, OutlineParent::Structural),
            kind,
            titles,
            position,
        )
    }

    pub fn create_nodes_batch_under_outline(
        &mut self,
        parent: OutlineParent,
        kind: NodeKind,
        titles: &[String],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        let synopses = vec![None; titles.len()];
        self.create_nodes_batch_under_outline_with_synopses(
            parent, kind, titles, &synopses, position,
        )
    }

    /// Atomically create structural siblings, optional synopses and one
    /// persistent guarded Undo/Redo history entry.
    pub fn create_nodes_batch_under_outline_with_synopses(
        &mut self,
        parent: OutlineParent,
        kind: NodeKind,
        titles: &[String],
        synopses: &[Option<String>],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        if synopses.len() != titles.len() {
            return Err(StorageError::Invalid(
                "outline titles and synopses must contain the same number of items".into(),
            ));
        }
        let items = titles
            .iter()
            .zip(synopses)
            .map(|(title, synopsis)| (kind, title.clone(), synopsis.clone()))
            .collect::<Vec<_>>();
        self.create_mixed_nodes_batch_under_outline(parent, &items, position)
    }

    /// Atomically create a bounded sequence of mixed structural siblings,
    /// optional synopses and one persistent guarded Undo/Redo history entry.
    pub fn create_mixed_nodes_batch_under_outline(
        &mut self,
        parent: OutlineParent,
        items: &[(NodeKind, String, Option<String>)],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        if items.is_empty() {
            return Err(StorageError::Invalid(
                "enter at least one outline item title".into(),
            ));
        }
        for (_, title, _) in items {
            if title.trim().is_empty() {
                return Err(StorageError::Invalid(
                    "outline item titles cannot be empty".into(),
                ));
            }
        }
        for (_, _, synopsis) in items {
            let Some(synopsis) = synopsis else { continue };
            if synopsis.len() > 64 * 1024 || synopsis.contains('\0') {
                return Err(StorageError::Invalid(
                    "outline synopsis exceeds 64 KiB or contains NUL".into(),
                ));
            }
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let parent_exists = match parent {
            OutlineParent::Book => true,
            OutlineParent::Structural(id) => tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND archived=0)",
                [id.to_string()],
                |row| row.get(0),
            )?,
            OutlineParent::Scene(id) => tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                [id.to_string()],
                |row| row.get(0),
            )?,
        };
        if !parent_exists {
            return Err(StorageError::NotFound(format!("{parent:?}")));
        }
        let parent_key = outline_parent_key(parent);
        let siblings = query_mixed_outline_siblings(&tx, parent_key.as_deref())?;
        if position as usize > siblings.len() {
            return Err(StorageError::Invalid(
                "outline insertion position is beyond the sibling list".into(),
            ));
        }
        let staging = stage_mixed_outline_siblings(&tx, parent_key.as_deref())?;
        let ids = items.iter().map(|_| NodeId::new()).collect::<Vec<_>>();
        let (parent_id, parent_scene_id) = match parent {
            OutlineParent::Book => (None, None),
            OutlineParent::Structural(id) => (Some(id.to_string()), None),
            OutlineParent::Scene(id) => (None, Some(id.to_string())),
        };
        for (index, (id, (kind, title, synopsis))) in ids.iter().zip(items).enumerate() {
            let temporary_position = staging
                .checked_add(index as i64 + 1)
                .ok_or_else(|| StorageError::Invalid("outline position space exhausted".into()))?;
            let now = now();
            tx.execute(
                "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,synopsis,position,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8)",
                params![id.to_string(), parent_id, parent_scene_id, kind.as_str(), title.trim(), synopsis.as_deref().unwrap_or_default(), temporary_position, now],
            )?;
            insert_structural_custom_field_defaults(&tx, *id, kind.as_str())?;
        }
        let mut ordered = siblings;
        ordered.splice(
            position as usize..position as usize,
            ids.iter()
                .map(|id| MixedOutlineItem::Structural(id.to_string())),
        );
        write_mixed_outline_order(&tx, parent_key.as_deref(), &ordered)?;
        let batch_id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO structural_batch_creation(id,root_node_id,created_at) VALUES(?1,?2,?3)",
            params![batch_id.to_string(), ids[0].to_string(), now()],
        )?;
        for id in &ids {
            let final_position: i64 = tx.query_row(
                "SELECT position FROM structural_node WHERE id=?1",
                [id.to_string()],
                |row| row.get(0),
            )?;
            tx.execute(
                "INSERT INTO structural_batch_creation_node(batch_id,node_id,parent_id,position) VALUES(?1,?2,?3,?4)",
                params![batch_id.to_string(), id.to_string(), parent_id, final_position],
            )?;
        }
        tx.commit()?;
        Ok(ids)
    }

    /// Atomically create a batch of Chapters and their initially empty Scenes.
    /// Scene files are prepared before the database transaction and removed if
    /// any validation or database write fails, so callers never observe a
    /// partially generated outline.
    pub fn create_chapters_with_scenes_batch(
        &mut self,
        parent: Option<NodeId>,
        chapter_titles: &[String],
        scene_titles: &[Vec<String>],
        position: u32,
    ) -> Result<Vec<(NodeId, Vec<SceneId>)>> {
        self.create_chapters_with_scenes_batch_under_outline(
            parent.map_or(OutlineParent::Book, OutlineParent::Structural),
            chapter_titles,
            scene_titles,
            position,
        )
    }

    pub fn create_chapters_with_scenes_batch_under_outline(
        &mut self,
        parent: OutlineParent,
        chapter_titles: &[String],
        scene_titles: &[Vec<String>],
        position: u32,
    ) -> Result<Vec<(NodeId, Vec<SceneId>)>> {
        if chapter_titles.is_empty() || chapter_titles.len() != scene_titles.len() {
            return Err(StorageError::Invalid(
                "chapter titles and scene groups must contain the same non-zero number of items"
                    .into(),
            ));
        }
        if chapter_titles.iter().any(|title| title.trim().is_empty())
            || scene_titles
                .iter()
                .flatten()
                .any(|title| title.trim().is_empty())
        {
            return Err(StorageError::Invalid(
                "generated outline titles cannot be empty".into(),
            ));
        }
        let total_scenes: usize = scene_titles.iter().map(Vec::len).sum();
        if total_scenes > 1_000 {
            return Err(StorageError::Invalid(
                "a single outline generation cannot create more than 1,000 scenes".into(),
            ));
        }

        let chapter_ids = chapter_titles
            .iter()
            .map(|_| NodeId::new())
            .collect::<Vec<_>>();
        let scene_ids = scene_titles
            .iter()
            .map(|titles| titles.iter().map(|_| SceneId::new()).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let mut prepared_paths = Vec::with_capacity(total_scenes);
        for id in scene_ids.iter().flatten() {
            let relative = format!("manuscript/{id}.md");
            let path = self.safe_path(Path::new(&relative))?;
            if path.exists() {
                return Err(StorageError::Invalid(
                    "a generated scene file already exists; no outline items were inserted".into(),
                ));
            }
            prepared_paths.push((relative, path));
        }
        let mut written_paths = Vec::with_capacity(prepared_paths.len());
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
            let parent_exists = match parent {
                OutlineParent::Book => true,
                OutlineParent::Structural(id) => tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM structural_node WHERE id=?1 AND archived=0)",
                    [id.to_string()],
                    |row| row.get(0),
                )?,
                OutlineParent::Scene(id) => tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                    [id.to_string()],
                    |row| row.get(0),
                )?,
            };
            if !parent_exists {
                return Err(StorageError::NotFound(format!("{parent:?}")));
            }
            let parent_key = outline_parent_key(parent);
            let mut siblings = query_mixed_outline_siblings(&tx, parent_key.as_deref())?;
            if position as usize > siblings.len() {
                return Err(StorageError::Invalid(
                    "outline insertion position is beyond the sibling list".into(),
                ));
            }
            let staging = stage_mixed_outline_siblings(&tx, parent_key.as_deref())?;
            let (parent_id, parent_scene_id) = match parent {
                OutlineParent::Book => (None, None),
                OutlineParent::Structural(id) => (Some(id.to_string()), None),
                OutlineParent::Scene(id) => (None, Some(id.to_string())),
            };
            for (index, (id, title)) in chapter_ids.iter().zip(chapter_titles).enumerate() {
                let timestamp = now();
                tx.execute(
                    "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,position,created_at,updated_at) VALUES(?1,?2,?3,'chapter',?4,?5,?6,?6)",
                    params![
                        id.to_string(),
                        parent_id,
                        parent_scene_id,
                        title.trim(),
                        staging.saturating_add(index as i64 + 1),
                        timestamp
                    ],
                )?;
            }
            siblings.splice(
                position as usize..position as usize,
                chapter_ids
                    .iter()
                    .map(|id| MixedOutlineItem::Structural(id.to_string())),
            );
            write_mixed_outline_order(&tx, parent_key.as_deref(), &siblings)?;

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
            let mut path_index = 0;
            for ((chapter_id, chapter_scene_ids), titles) in
                chapter_ids.iter().zip(&scene_ids).zip(scene_titles)
            {
                for (scene_index, (scene_id, title)) in
                    chapter_scene_ids.iter().zip(titles).enumerate()
                {
                    let (relative, _) = &prepared_paths[path_index];
                    let timestamp = now();
                    tx.execute(
                        "INSERT INTO scene(id,title,created_at,updated_at) VALUES(?1,?2,?3,?3)",
                        params![scene_id.to_string(), title.trim(), timestamp],
                    )?;
                    tx.execute(
                        "INSERT INTO scene_placement(scene_id,chapter_id,position) VALUES(?1,?2,?3)",
                        params![scene_id.to_string(), chapter_id.to_string(), scene_index],
                    )?;
                    tx.execute(
                        "INSERT INTO scene_content(scene_id,relative_path,sha256,byte_length) VALUES(?1,?2,?3,0)",
                        params![scene_id.to_string(), relative, hash],
                    )?;
                    for (field_id, field_type, text, integer, decimal, boolean, reference_kind) in
                        &defaults
                    {
                        match field_type.as_str() {
                            "text" | "long_text" | "enum" | "datetime" => {
                                tx.execute("INSERT INTO custom_field_value(scene_id,field_id,text_value) VALUES(?1,?2,?3)", params![scene_id.to_string(), field_id, text])?;
                            }
                            "integer" => {
                                tx.execute("INSERT INTO custom_field_value(scene_id,field_id,integer_value) VALUES(?1,?2,?3)", params![scene_id.to_string(), field_id, integer])?;
                            }
                            "decimal" => {
                                tx.execute("INSERT INTO custom_field_value(scene_id,field_id,decimal_value) VALUES(?1,?2,?3)", params![scene_id.to_string(), field_id, decimal])?;
                            }
                            "boolean" => {
                                tx.execute("INSERT INTO custom_field_value(scene_id,field_id,boolean_value) VALUES(?1,?2,?3)", params![scene_id.to_string(), field_id, boolean])?;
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
                                tx.execute("INSERT INTO custom_field_value(scene_id,field_id,entity_ref) VALUES(?1,?2,?3)", params![scene_id.to_string(), field_id, target])?;
                                insert_ref(
                                    &tx,
                                    *scene_id,
                                    FieldId(Uuid::parse_str(field_id).map_err(|error| {
                                        StorageError::Invalid(error.to_string())
                                    })?),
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
                    path_index += 1;
                }
            }
            // Keep the entire user-visible generation as one persistent
            // structural history entry. Undo/Redo can then act atomically on
            // the 25×3 workflow instead of exposing 100 individual steps.
            let batch_id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO structural_batch_creation(id,root_node_id,created_at) VALUES(?1,?2,?3)",
                params![batch_id.to_string(), chapter_ids[0].to_string(), now()],
            )?;
            for (chapter_index, chapter_id) in chapter_ids.iter().enumerate() {
                let node_position: i64 = tx.query_row(
                    "SELECT position FROM structural_node WHERE id=?1",
                    [chapter_id.to_string()],
                    |row| row.get(0),
                )?;
                tx.execute(
                    "INSERT INTO structural_batch_creation_node(batch_id,node_id,parent_id,position) VALUES(?1,?2,?3,?4)",
                    params![batch_id.to_string(), chapter_id.to_string(), parent_id, node_position],
                )?;
                for (scene_index, scene_id) in scene_ids[chapter_index].iter().enumerate() {
                    tx.execute(
                        "INSERT INTO structural_batch_creation_scene(batch_id,scene_id,chapter_id,position,initial_sha256) VALUES(?1,?2,?3,?4,?5)",
                        params![batch_id.to_string(), scene_id.to_string(), chapter_id.to_string(), scene_index as i64, hash],
                    )?;
                }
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
        Ok(chapter_ids.into_iter().zip(scene_ids).collect())
    }
}
