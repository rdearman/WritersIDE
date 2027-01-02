//! Transactional creation of outline items and bulk manuscript structures.

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::{collections::BTreeMap, fs, path::Path};
use story_core::{FieldId, NodeId, NodeKind, SceneId};
use uuid::Uuid;

use super::outline_budgets::{recalculate_word_budget_tree, word_budget_owner_for_parent_id};
use super::outline_order::{
    MixedOutlineItem, outline_parent_key, query_mixed_outline_siblings,
    stage_mixed_outline_siblings, write_mixed_outline_order,
};
use super::{
    CustomDefaultRow, ObservedTransaction, OutlineParent, ProjectStore, Result, StorageError,
    atomic_write, hash_bytes, insert_ref, insert_structural_custom_field_defaults, now,
    validate_entity_ref,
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

    /// Return the newest structural batch creation when it is the latest
    /// structural history entry. `undone` selects the state expected by Undo
    /// or Redo. Creation batches are one logical operation, even when they
    /// contain many Chapters and Scenes.
    pub fn latest_structural_batch_creation(&self, undone: bool) -> Result<Option<(Uuid, NodeId)>> {
        let record: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT batch.id,batch.root_node_id FROM structural_batch_creation batch
             JOIN structural_history_order history
               ON history.operation_kind='batch_creation' AND history.operation_id=batch.id
             WHERE (batch.undone_at IS NOT NULL)=?1
               AND history.sequence=(SELECT MAX(sequence) FROM structural_history_order)
             ORDER BY batch.rowid DESC LIMIT 1",
                [undone],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        record
            .map(|(id, root)| {
                let id = Uuid::parse_str(&id)
                    .map_err(|error| StorageError::Invalid(error.to_string()))?;
                let root = Uuid::parse_str(&root)
                    .map_err(|error| StorageError::Invalid(error.to_string()))?;
                Ok((id, NodeId(root)))
            })
            .transpose()
    }

    /// Combine freshly created structural copies into one guarded Undo/Redo
    /// operation. The individual copies are already committed because each
    /// copy also writes managed manuscript files; this transaction changes
    /// only their history records. Callers must preflight all source content
    /// before creating any copy.
    pub fn merge_structural_batch_creation_history(&mut self, batches: &[Uuid]) -> Result<Uuid> {
        if batches.len() < 2 {
            return Err(StorageError::Invalid(
                "at least two structural copies are required to group history".into(),
            ));
        }
        let survivor = *batches
            .last()
            .ok_or_else(|| StorageError::Invalid("structural history is empty".into()))?;
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let newest: Option<(String, String)> = tx
            .query_row(
                "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if newest.as_ref() != Some(&("batch_creation".to_owned(), survivor.to_string())) {
            return Err(StorageError::RecoveryConflict(
                "another structural change prevents grouping the copied Outline items".into(),
            ));
        }
        let mut unique = std::collections::HashSet::new();
        let mut history_sequences = Vec::with_capacity(batches.len());
        for batch in batches {
            if !unique.insert(*batch) {
                return Err(StorageError::Invalid(
                    "structural copy history contains a duplicate batch".into(),
                ));
            }
            let active: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM structural_batch_creation WHERE id=?1 AND undone_at IS NULL)",
                [batch.to_string()],
                |row| row.get(0),
            )?;
            if !active {
                return Err(StorageError::RecoveryConflict(
                    "one of the copied Outline items no longer has active creation history".into(),
                ));
            }
            let sequence: i64 = tx.query_row(
                "SELECT sequence FROM structural_history_order WHERE operation_kind='batch_creation' AND operation_id=?1",
                [batch.to_string()],
                |row| row.get(0),
            )?;
            history_sequences.push(sequence);
        }
        if history_sequences
            .windows(2)
            .any(|pair| pair[0].checked_add(1) != Some(pair[1]))
        {
            return Err(StorageError::RecoveryConflict(
                "another structural operation separates these Outline copies".into(),
            ));
        }
        for batch in batches.iter().take(batches.len() - 1) {
            tx.execute(
                "INSERT INTO structural_batch_creation_node(batch_id,node_id,parent_id,position)
                 SELECT ?1,node_id,parent_id,position FROM structural_batch_creation_node WHERE batch_id=?2",
                params![survivor.to_string(), batch.to_string()],
            )?;
            tx.execute(
                "INSERT INTO structural_batch_creation_scene(batch_id,scene_id,chapter_id,position,initial_sha256)
                 SELECT ?1,scene_id,chapter_id,position,initial_sha256 FROM structural_batch_creation_scene WHERE batch_id=?2",
                params![survivor.to_string(), batch.to_string()],
            )?;
            tx.execute(
                "INSERT INTO structural_batch_creation_content_unit(batch_id,content_unit_id,parent_node_id,position,initial_sha256)
                 SELECT ?1,content_unit_id,parent_node_id,position,initial_sha256 FROM structural_batch_creation_content_unit WHERE batch_id=?2",
                params![survivor.to_string(), batch.to_string()],
            )?;
        }
        // Earlier copies may have shifted when later copies were inserted
        // beside their source. Store their actual final root positions.
        tx.execute(
            "UPDATE structural_batch_creation_node
             SET parent_id=(SELECT parent_id FROM structural_node WHERE id=node_id),
                 position=(SELECT position FROM structural_node WHERE id=node_id)
             WHERE batch_id=?1",
            [survivor.to_string()],
        )?;
        for batch in batches.iter().take(batches.len() - 1) {
            tx.execute(
                "DELETE FROM structural_batch_creation_content_unit WHERE batch_id=?1",
                [batch.to_string()],
            )?;
            tx.execute(
                "DELETE FROM structural_batch_creation_scene WHERE batch_id=?1",
                [batch.to_string()],
            )?;
            tx.execute(
                "DELETE FROM structural_batch_creation_node WHERE batch_id=?1",
                [batch.to_string()],
            )?;
            tx.execute(
                "DELETE FROM structural_batch_creation WHERE id=?1",
                [batch.to_string()],
            )?;
        }
        tx.commit()?;
        Ok(survivor)
    }

    /// Return the newest collective Outline movement when it is the latest
    /// structural history entry. `undone` selects the state used by Redo.
    pub fn latest_structural_reorder(&self, undone: bool) -> Result<Option<Uuid>> {
        let record: Option<String> = self
            .conn
            .query_row(
                "SELECT operation.id FROM structural_reorder_operation operation
             JOIN structural_history_order history
               ON history.operation_kind='reorder' AND history.operation_id=operation.id
             WHERE (operation.undone_at IS NOT NULL)=?1
               AND history.sequence=(SELECT MAX(sequence) FROM structural_history_order)
             ORDER BY operation.rowid DESC LIMIT 1",
                [undone],
                |row| row.get(0),
            )
            .optional()?;
        record
            .map(|id| {
                Uuid::parse_str(&id).map_err(|error| StorageError::Invalid(error.to_string()))
            })
            .transpose()
    }

    /// Undo one collective sibling movement. The operation is rejected
    /// atomically if any affected sibling set or position has since changed.
    pub fn undo_structural_reorder(&mut self, id: Uuid) -> Result<()> {
        self.apply_structural_reorder_history(id, false)
    }

    /// Redo one collective sibling movement after validating its exact source
    /// order and identities.
    pub fn redo_structural_reorder(&mut self, id: Uuid) -> Result<()> {
        self.apply_structural_reorder_history(id, true)
    }

    fn apply_structural_reorder_history(&mut self, id: Uuid, redo: bool) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let undone_at: Option<String> = tx
            .query_row(
                "SELECT undone_at FROM structural_reorder_operation WHERE id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("structural reorder {id}")))?;
        if undone_at.is_some() != redo {
            return Err(StorageError::Invalid(if redo {
                "this Outline movement is not currently undone".into()
            } else {
                "this Outline movement is already undone".into()
            }));
        }
        let latest: Option<(String, String)> = tx.query_row(
            "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
            [], |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?;
        if latest
            .as_ref()
            .is_none_or(|(kind, operation)| kind != "reorder" || operation != &id.to_string())
        {
            return Err(StorageError::RecoveryConflict(
                "a newer structural operation prevents safe Outline movement undo/redo".into(),
            ));
        }
        let mut statement = tx.prepare(
            "SELECT parent_key,item_kind,item_id,before_position,after_position
               FROM structural_reorder_item WHERE operation_id=?1
              ORDER BY parent_key,before_position",
        )?;
        let snapshots = statement
            .query_map([id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        drop(statement);
        if snapshots.is_empty() {
            return Err(StorageError::RecoveryConflict(
                "Outline movement history is empty".into(),
            ));
        }
        let mut groups = BTreeMap::<String, Vec<(String, String, i64, i64)>>::new();
        for (parent, kind, item, before, after) in snapshots {
            groups
                .entry(parent)
                .or_default()
                .push((kind, item, before, after));
        }
        let mut restored_orders = Vec::new();
        for (parent_key, rows) in groups {
            let parent = if parent_key == "book" {
                None
            } else {
                Some(parent_key.as_str())
            };
            let expected_position =
                |row: &(String, String, i64, i64)| if redo { row.2 } else { row.3 };
            let target_position =
                |row: &(String, String, i64, i64)| if redo { row.3 } else { row.2 };
            let current = query_mixed_outline_siblings(&tx, parent)?;
            let expected_rows = rows
                .iter()
                .filter(|row| expected_position(row) != i64::MAX)
                .count();
            if current.len() != expected_rows {
                return Err(StorageError::RecoveryConflict(
                    "Outline sibling membership changed since the recorded movement".into(),
                ));
            }
            let target_len = rows
                .iter()
                .map(target_position)
                .filter(|position| *position != i64::MAX)
                .max()
                .map(|position| {
                    usize::try_from(position)
                        .ok()
                        .filter(|position| *position < rows.len())
                        .and_then(|position| position.checked_add(1))
                        .ok_or_else(|| {
                            StorageError::RecoveryConflict(
                                "invalid Outline movement target position".into(),
                            )
                        })
                })
                .transpose()?
                .unwrap_or(0);
            let mut target = vec![None; target_len];
            for row in &rows {
                let current_identity = match row.0.as_str() {
                    "structural" => MixedOutlineItem::Structural(row.1.clone()),
                    "scene" => MixedOutlineItem::Scene(row.1.clone()),
                    _ => {
                        return Err(StorageError::RecoveryConflict(
                            "invalid Outline history item kind".into(),
                        ));
                    }
                };
                let expected_value = expected_position(row);
                if expected_value != i64::MAX {
                    let expected = usize::try_from(expected_value).map_err(|_| {
                        StorageError::RecoveryConflict("invalid Outline history position".into())
                    })?;
                    if current.get(expected) != Some(&current_identity) {
                        return Err(StorageError::RecoveryConflict(
                            "Outline sibling order changed since the recorded movement".into(),
                        ));
                    }
                } else if current.contains(&current_identity) {
                    return Err(StorageError::RecoveryConflict(
                        "Outline item appears in an unexpected parent since the recorded movement"
                            .into(),
                    ));
                }
                let target_value = target_position(row);
                if target_value != i64::MAX {
                    let position = usize::try_from(target_value).map_err(|_| {
                        StorageError::RecoveryConflict("invalid Outline history position".into())
                    })?;
                    if position >= target.len()
                        || target[position].replace(current_identity).is_some()
                    {
                        return Err(StorageError::RecoveryConflict(
                            "invalid Outline movement snapshot".into(),
                        ));
                    }
                }
            }
            let target = target
                .into_iter()
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| {
                    StorageError::RecoveryConflict("incomplete Outline movement snapshot".into())
                })?;
            restored_orders.push((parent_key, target));
        }
        // Stage every affected parent before writing any restored order. This
        // prevents a cross-parent move from colliding with the item's current
        // unique position while it is being transferred back.
        for (parent_key, _) in &restored_orders {
            let parent = (parent_key != "book").then_some(parent_key.as_str());
            stage_mixed_outline_siblings(&tx, parent)?;
        }
        for (parent_key, target) in &restored_orders {
            let parent = (parent_key != "book").then_some(parent_key.as_str());
            write_mixed_outline_order(&tx, parent, target)?;
        }
        let mut budget_owners = Vec::new();
        for (parent_key, _) in &restored_orders {
            let parent = (parent_key != "book").then_some(parent_key.as_str());
            let owner = word_budget_owner_for_parent_id(&tx, parent)?;
            if !budget_owners.contains(&owner) {
                recalculate_word_budget_tree(&tx, owner)?;
                budget_owners.push(owner);
            }
        }
        tx.execute(
            "UPDATE structural_reorder_operation SET undone_at=?2 WHERE id=?1",
            params![id.to_string(), if redo { None } else { Some(now()) }],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Atomically undo one complete generated Chapter/Scene batch. Refuse to
    /// archive the generated structure if its prose or placement changed
    /// after creation; the author can then keep the edits instead of losing
    /// them behind a successful Undo.
    pub fn undo_structural_batch_creation(&mut self, id: Uuid) -> Result<NodeId> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (root, undone): (String, Option<String>) = tx
            .query_row(
                "SELECT root_node_id,undone_at FROM structural_batch_creation WHERE id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("structural batch {id}")))?;
        if undone.is_some() {
            return Err(StorageError::Invalid(
                "this structural batch is already undone".into(),
            ));
        }
        let newest: Option<(String, String)> = tx
            .query_row(
                "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
                [], |row| Ok((row.get(0)?,row.get(1)?)),
            )
            .optional()?;
        if newest.as_ref() != Some(&("batch_creation".to_owned(), id.to_string())) {
            return Err(StorageError::Invalid(
                "a newer structural operation prevents undoing this batch".into(),
            ));
        }
        let nodes: Vec<(String, Option<String>, i64, bool)> = {
            let mut statement = tx.prepare(
                "WITH RECURSIVE copied_depth(node_id,depth) AS (
                    SELECT root.node_id,0 FROM structural_batch_creation_node root
                    WHERE root.batch_id=?1 AND (root.parent_id IS NULL OR root.parent_id NOT IN
                        (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1))
                    UNION ALL
                    SELECT child.id,copied_depth.depth+1 FROM structural_node child
                    JOIN copied_depth ON child.parent_id=copied_depth.node_id
                    WHERE child.id IN (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1)
                 )
                 SELECT history.node_id,history.parent_id,history.position,node.archived
                 FROM structural_batch_creation_node history
                 JOIN structural_node node ON node.id=history.node_id
                 LEFT JOIN copied_depth ON copied_depth.node_id=history.node_id
                 WHERE history.batch_id=?1
                 ORDER BY copied_depth.depth DESC,history.position DESC,history.node_id",
            )?;
            statement
                .query_map([id.to_string()], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                })?
                .collect::<std::result::Result<_, _>>()?
        };
        let scenes: Vec<(String, String, i64, String, String, bool)> = {
            let mut statement = tx.prepare(
                "SELECT history.scene_id,history.chapter_id,history.position,history.initial_sha256,content.sha256,scene.archived
                 FROM structural_batch_creation_scene history
                 JOIN scene ON scene.id=history.scene_id JOIN scene_content content ON content.scene_id=scene.id
                 WHERE history.batch_id=?1 ORDER BY history.chapter_id,history.position",
            )?;
            statement
                .query_map([id.to_string()], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                })?
                .collect::<std::result::Result<_, _>>()?
        };
        let content_units: Vec<(String, String, i64, String, bool)> = {
            let mut statement = tx.prepare(
                "SELECT history.content_unit_id,history.parent_node_id,history.position,history.initial_sha256,unit.archived
                 FROM structural_batch_creation_content_unit history
                 JOIN content_unit unit ON unit.id=history.content_unit_id
                 WHERE history.batch_id=?1 ORDER BY history.parent_node_id,history.position,history.content_unit_id",
            )?;
            statement
                .query_map([id.to_string()], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })?
                .collect::<std::result::Result<_, _>>()?
        };
        if nodes.is_empty() {
            return Err(StorageError::Invalid(
                "structural batch history is incomplete".into(),
            ));
        }
        for (node, parent, position, archived) in &nodes {
            let current: (Option<String>, i64) = tx.query_row(
                "SELECT parent_id,position FROM structural_node WHERE id=?1",
                [node],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if *archived || current != (parent.clone(), *position) {
                return Err(StorageError::RecoveryConflict(format!(
                    "generated Chapter {node} has moved or changed; batch was not undone"
                )));
            }
        }
        for (scene, chapter, position, initial, current_hash, archived) in &scenes {
            let current: (String, i64) = tx.query_row(
                "SELECT chapter_id,position FROM scene_placement WHERE scene_id=?1",
                [scene],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if *archived || current != (chapter.clone(), *position) || initial != current_hash {
                return Err(StorageError::RecoveryConflict(format!(
                    "generated Scene {scene} has changed; batch was not undone"
                )));
            }
        }
        for (unit, parent, position, initial, archived) in &content_units {
            let current: (String, i64, String, bool) = tx.query_row(
                "SELECT parent_node_id,position,sha256,archived FROM content_unit WHERE id=?1",
                [unit],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )?;
            if *archived || current != (parent.clone(), *position, initial.clone(), false) {
                return Err(StorageError::RecoveryConflict(format!(
                    "copied manuscript unit {unit} has changed; structural creation was not undone"
                )));
            }
        }
        let has_unjournaled_structure: bool = tx.query_row(
            "SELECT EXISTS(
                 SELECT 1 FROM structural_node child
                 WHERE child.archived=0 AND (
                    child.parent_id IN (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1)
                    OR child.parent_scene_id IN (SELECT scene_id FROM structural_batch_creation_scene WHERE batch_id=?1)
                  ) AND child.id NOT IN (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1)
               ) OR EXISTS(
                 SELECT 1 FROM scene_placement placement JOIN scene child ON child.id=placement.scene_id
                  WHERE child.archived=0 AND (
                    placement.chapter_id IN (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1)
                    OR placement.parent_scene_id IN (SELECT scene_id FROM structural_batch_creation_scene WHERE batch_id=?1)
                  ) AND placement.scene_id NOT IN (SELECT scene_id FROM structural_batch_creation_scene WHERE batch_id=?1)
               ) OR EXISTS(
                 SELECT 1 FROM content_unit unit
                  WHERE unit.archived=0
                    AND unit.parent_node_id IN (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1)
                    AND unit.id NOT IN (SELECT content_unit_id FROM structural_batch_creation_content_unit WHERE batch_id=?1)
               )",
            [id.to_string()],
            |row| row.get(0),
        )?;
        if has_unjournaled_structure {
            return Err(StorageError::RecoveryConflict(
                "generated Chapters now contain manuscript items outside the original batch; nothing was undone".into(),
            ));
        }
        let parents: Vec<Option<String>> = {
            let mut statement = tx.prepare(
                "SELECT DISTINCT parent_id FROM structural_batch_creation_node
                 WHERE batch_id=?1 AND (parent_id IS NULL OR parent_id NOT IN
                    (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1))",
            )?;
            statement
                .query_map([id.to_string()], |row| row.get(0))?
                .collect::<std::result::Result<_, _>>()?
        };
        let parent_budgets = parents
            .iter()
            .map(|parent| word_budget_owner_for_parent_id(&tx, parent.as_deref()))
            .collect::<Result<Vec<_>>>()?;
        for (scene, ..) in &scenes {
            tx.execute(
                "UPDATE scene SET status_before_archive=status,status='archived',archived=1,updated_at=?2 WHERE id=?1",
                params![scene, now()],
            )?;
        }
        for (unit, ..) in &content_units {
            tx.execute(
                "UPDATE content_unit SET archived=1,updated_at=?2 WHERE id=?1",
                params![unit, now()],
            )?;
        }
        for (node, ..) in &nodes {
            tx.execute(
                "UPDATE structural_node SET archived=1,updated_at=?2 WHERE id=?1",
                params![node, now()],
            )?;
        }
        tx.execute(
            "UPDATE structural_batch_creation SET undone_at=?2 WHERE id=?1",
            params![id.to_string(), now()],
        )?;
        for parent_budget in parent_budgets {
            recalculate_word_budget_tree(&tx, parent_budget)?;
        }
        tx.commit()?;
        Uuid::parse_str(&root)
            .map(NodeId)
            .map_err(|error| StorageError::Invalid(error.to_string()))
    }

    /// Redo a complete generated Chapter/Scene batch after checking that its
    /// original positions and content are still available.
    pub fn redo_structural_batch_creation(&mut self, id: Uuid) -> Result<NodeId> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (root, undone): (String, Option<String>) = tx
            .query_row(
                "SELECT root_node_id,undone_at FROM structural_batch_creation WHERE id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("structural batch {id}")))?;
        if undone.is_none() {
            return Err(StorageError::Invalid(
                "this structural batch has not been undone".into(),
            ));
        }
        let newest: Option<(String, String)> = tx
            .query_row(
                "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
                [], |row| Ok((row.get(0)?,row.get(1)?)),
            )
            .optional()?;
        if newest.as_ref() != Some(&("batch_creation".to_owned(), id.to_string())) {
            return Err(StorageError::Invalid(
                "a newer structural operation prevents redoing this batch".into(),
            ));
        }
        let nodes: Vec<(String, Option<String>, i64)> = {
            let mut statement = tx.prepare(
                "WITH RECURSIVE copied_depth(node_id,depth) AS (
                    SELECT root.node_id,0 FROM structural_batch_creation_node root
                    WHERE root.batch_id=?1 AND (root.parent_id IS NULL OR root.parent_id NOT IN
                        (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1))
                    UNION ALL
                    SELECT child.id,copied_depth.depth+1 FROM structural_node child
                    JOIN copied_depth ON child.parent_id=copied_depth.node_id
                    WHERE child.id IN (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1)
                 )
                 SELECT history.node_id,history.parent_id,history.position
                 FROM structural_batch_creation_node history
                 LEFT JOIN copied_depth ON copied_depth.node_id=history.node_id
                 WHERE history.batch_id=?1
                 ORDER BY copied_depth.depth,history.position,history.node_id",
            )?;
            statement
                .query_map([id.to_string()], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })?
                .collect::<std::result::Result<_, _>>()?
        };
        let scenes: Vec<(String, String, i64, String)> = {
            let mut statement = tx.prepare("SELECT history.scene_id,history.chapter_id,history.position,history.initial_sha256 FROM structural_batch_creation_scene history WHERE history.batch_id=?1 ORDER BY history.chapter_id,history.position")?;
            statement
                .query_map([id.to_string()], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                })?
                .collect::<std::result::Result<_, _>>()?
        };
        let content_units: Vec<(String, String, i64, String)> = {
            let mut statement = tx.prepare(
                "SELECT content_unit_id,parent_node_id,position,initial_sha256 FROM structural_batch_creation_content_unit WHERE batch_id=?1 ORDER BY parent_node_id,position,content_unit_id",
            )?;
            statement
                .query_map([id.to_string()], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                })?
                .collect::<std::result::Result<_, _>>()?
        };
        for (node, parent, position) in &nodes {
            let (archived, actual_parent, actual_position): (bool, Option<String>, i64) = tx
                .query_row(
                    "SELECT archived,parent_id,position FROM structural_node WHERE id=?1",
                    [node],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )?;
            let occupied: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM structural_node WHERE archived=0 AND parent_id IS ?1 AND position=?2 AND id!=?3)",
                params![parent, position, node], |row| row.get(0),
            )?;
            if !archived || actual_parent != *parent || actual_position != *position || occupied {
                return Err(StorageError::RecoveryConflict(format!(
                    "generated Chapter {node} position is no longer available for Redo"
                )));
            }
        }
        for (scene, chapter, position, initial) in &scenes {
            let (archived, current_hash, actual_chapter, actual_position): (bool,String,String,i64) = tx.query_row(
                "SELECT scene.archived,content.sha256,placement.chapter_id,placement.position FROM scene JOIN scene_content content ON content.scene_id=scene.id JOIN scene_placement placement ON placement.scene_id=scene.id WHERE scene.id=?1",
                [scene], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)),
            )?;
            if !archived
                || current_hash != *initial
                || actual_chapter != *chapter
                || actual_position != *position
            {
                return Err(StorageError::RecoveryConflict(format!(
                    "generated Scene {scene} changed while its batch was undone"
                )));
            }
            let occupied: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id WHERE placement.chapter_id=?1 AND placement.position=?2 AND scene.archived=0 AND scene.id!=?3)",
                params![chapter, position, scene], |row| row.get(0),
            )?;
            if occupied {
                return Err(StorageError::RecoveryConflict(format!(
                    "generated Scene {scene} position is no longer available for Redo"
                )));
            }
        }
        for (unit, parent, position, initial) in &content_units {
            let (archived, actual_parent, actual_position, current_hash): (
                bool,
                String,
                i64,
                String,
            ) = tx.query_row(
                "SELECT archived,parent_node_id,position,sha256 FROM content_unit WHERE id=?1",
                [unit],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )?;
            let occupied: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM content_unit WHERE archived=0 AND parent_node_id=?1 AND position=?2 AND id!=?3)",
                params![parent, position, unit],
                |row| row.get(0),
            )?;
            if !archived
                || actual_parent != *parent
                || actual_position != *position
                || current_hash != *initial
                || occupied
            {
                return Err(StorageError::RecoveryConflict(format!(
                    "copied manuscript unit {unit} changed or its position is occupied; nothing was redone"
                )));
            }
        }
        let parents: Vec<Option<String>> = {
            let mut statement = tx.prepare(
                "SELECT DISTINCT parent_id FROM structural_batch_creation_node
                 WHERE batch_id=?1 AND (parent_id IS NULL OR parent_id NOT IN
                    (SELECT node_id FROM structural_batch_creation_node WHERE batch_id=?1))",
            )?;
            statement
                .query_map([id.to_string()], |row| row.get(0))?
                .collect::<std::result::Result<_, _>>()?
        };
        let parent_budgets = parents
            .iter()
            .map(|parent| word_budget_owner_for_parent_id(&tx, parent.as_deref()))
            .collect::<Result<Vec<_>>>()?;
        for (node, ..) in &nodes {
            tx.execute(
                "UPDATE structural_node SET archived=0,updated_at=?2 WHERE id=?1",
                params![node, now()],
            )?;
        }
        for (scene, ..) in &scenes {
            tx.execute(
                "UPDATE scene SET archived=0,status=COALESCE(status_before_archive,'planned'),status_before_archive=NULL,updated_at=?2 WHERE id=?1",
                params![scene, now()],
            )?;
        }
        for (unit, ..) in &content_units {
            tx.execute(
                "UPDATE content_unit SET archived=0,updated_at=?2 WHERE id=?1",
                params![unit, now()],
            )?;
        }
        tx.execute(
            "UPDATE structural_batch_creation SET undone_at=NULL WHERE id=?1",
            [id.to_string()],
        )?;
        for parent_budget in parent_budgets {
            recalculate_word_budget_tree(&tx, parent_budget)?;
        }
        tx.commit()?;
        Uuid::parse_str(&root)
            .map(NodeId)
            .map_err(|error| StorageError::Invalid(error.to_string()))
    }

    pub fn create_node_under_scene(
        &mut self,
        parent: SceneId,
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
        let parent_exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
            [parent.to_string()],
            |row| row.get(0),
        )?;
        if !parent_exists {
            return Err(StorageError::NotFound(parent.to_string()));
        }
        let parent_key = outline_parent_key(OutlineParent::Scene(parent));
        let mut siblings = query_mixed_outline_siblings(&tx, parent_key.as_deref())?;
        if position as usize > siblings.len() {
            return Err(StorageError::Invalid(
                "outline insertion position is beyond the sibling list".into(),
            ));
        }
        let staging = stage_mixed_outline_siblings(&tx, parent_key.as_deref())?;
        let id = NodeId::new();
        let timestamp = now();
        tx.execute(
            "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,position,created_at,updated_at) VALUES(?1,NULL,?2,?3,?4,?5,?6,?6)",
            params![id.to_string(), parent.to_string(), kind.as_str(), title.trim(), staging.saturating_add(1), timestamp],
        )?;
        insert_structural_custom_field_defaults(&tx, id, kind.as_str())?;
        siblings.insert(
            position as usize,
            MixedOutlineItem::Structural(id.to_string()),
        );
        write_mixed_outline_order(&tx, parent_key.as_deref(), &siblings)?;
        tx.commit()?;
        Ok(id)
    }
}
