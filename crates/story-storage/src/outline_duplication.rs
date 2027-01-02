//! Identity-preserving structural subtree duplication.

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use story_core::{ContentUnitId, NodeId, SceneId};
use uuid::Uuid;

use super::outline_order::{
    MixedOutlineItem, query_mixed_outline_siblings, stage_mixed_outline_siblings,
    write_mixed_outline_order,
};
use super::{
    ObservedTransaction, ProjectStore, Result, StorageError, hash_bytes, now, sync_dir,
    table_column_names, write_synced,
};

impl ProjectStore {
    pub fn duplicate_structural_node(&mut self, id: NodeId) -> Result<NodeId> {
        let mut copied_files = Vec::<PathBuf>::new();
        let mut committed = false;
        let result = (|| -> Result<NodeId> {
            type NodeRow = (
                String,
                Option<String>,
                String,
                String,
                u32,
                Option<u32>,
                String,
            );
            let root: Option<NodeRow> = self
                .conn
                .query_row(
                    "SELECT id,parent_id,kind,title,position,target_words,word_budget_mode FROM structural_node WHERE id=?1 AND archived=0",
                    [id.to_string()],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?)),
                )
                .optional()?;
            let Some(root) = root else {
                return Err(StorageError::NotFound(format!("structural node {id}")));
            };
            let root_parent_scene: Option<String> = self.conn.query_row(
                "SELECT parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                [&root.0],
                |row| row.get(0),
            )?;

            #[derive(Clone, Debug, Eq, Hash, PartialEq)]
            enum CopyParent {
                Structural(String),
                Scene(String),
            }
            #[derive(Clone, Debug)]
            enum CopyItem {
                Structural(String),
                Scene(String),
            }
            let mut nodes = vec![root.clone()];
            let mut node_ids = HashMap::from([(root.0.clone(), NodeId::new().to_string())]);
            let mut node_parent_scenes =
                HashMap::from([(root.0.clone(), root_parent_scene.clone())]);
            let mut scene_ids = HashMap::<String, String>::new();
            let mut scene_parentage = HashMap::<String, (Option<String>, Option<String>)>::new();
            let mut scene_sources = Vec::<(String, String, i64, String, Vec<u8>)>::new();
            let mut copy_order = vec![CopyItem::Structural(root.0.clone())];
            let mut pending = vec![CopyParent::Structural(root.0.clone())];
            let mut visited = std::collections::HashSet::new();
            while let Some(parent) = pending.pop() {
                if !visited.insert(parent.clone()) {
                    continue;
                }
                let parent_key = match &parent {
                    CopyParent::Structural(id) => Some(id.clone()),
                    CopyParent::Scene(id) => Some(format!("scene:{id}")),
                };
                for child in query_mixed_outline_siblings(&self.conn, parent_key.as_deref())? {
                    match child {
                        MixedOutlineItem::Structural(child_id) => {
                            if node_ids.contains_key(&child_id) {
                                continue;
                            }
                            let child_row: NodeRow = self.conn.query_row(
                                "SELECT id,parent_id,kind,title,position,target_words,word_budget_mode FROM structural_node WHERE id=?1 AND archived=0",
                                [&child_id],
                                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?)),
                            )?;
                            let parent_scene: Option<String> = self.conn.query_row(
                                "SELECT parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                                [&child_id],
                                |row| row.get(0),
                            )?;
                            node_ids.insert(child_id.clone(), NodeId::new().to_string());
                            node_parent_scenes.insert(child_id.clone(), parent_scene);
                            nodes.push(child_row);
                            copy_order.push(CopyItem::Structural(child_id.clone()));
                            pending.push(CopyParent::Structural(child_id));
                        }
                        MixedOutlineItem::Scene(child_id) => {
                            if scene_ids.contains_key(&child_id) {
                                continue;
                            }
                            let (chapter, parent_scene, position, relative_path): (
                                Option<String>,
                                Option<String>,
                                i64,
                                String,
                            ) = self.conn.query_row(
                                "SELECT p.chapter_id,p.parent_scene_id,p.position,c.relative_path FROM scene s JOIN scene_placement p ON p.scene_id=s.id JOIN scene_content c ON c.scene_id=s.id WHERE s.id=?1 AND s.archived=0",
                                [&child_id],
                                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                            )?;
                            let source_path = self.safe_path(Path::new(&relative_path))?;
                            let bytes = fs::read(source_path)?;
                            let duplicate_id = SceneId::new().to_string();
                            scene_ids.insert(child_id.clone(), duplicate_id.clone());
                            scene_parentage.insert(child_id.clone(), (chapter, parent_scene));
                            scene_sources.push((
                                child_id.clone(),
                                duplicate_id,
                                position,
                                relative_path,
                                bytes,
                            ));
                            copy_order.push(CopyItem::Scene(child_id.clone()));
                            pending.push(CopyParent::Scene(child_id));
                        }
                    }
                }
            }

            let mut unit_sources = Vec::<(String, String, String, i64, String, Vec<u8>)>::new();
            for (parent, _, _, _, _, _, _) in &nodes {
                let mut statement = self.conn.prepare(
                    "SELECT id,kind,position,relative_path FROM content_unit WHERE parent_node_id=?1 AND archived=0 ORDER BY position,id",
                )?;
                let rows = statement
                    .query_map([parent], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, String>(3)?,
                        ))
                    })?
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                for (source_id, kind, position, relative_path) in rows {
                    let source_path = self.safe_path(Path::new(&relative_path))?;
                    let bytes = fs::read(source_path)?;
                    unit_sources.push((
                        source_id.clone(),
                        ContentUnitId::new().to_string(),
                        kind,
                        position,
                        relative_path,
                        bytes,
                    ));
                }
            }

            for (_source_id, duplicate_id, _, source_relative, bytes) in &mut scene_sources {
                let relative = PathBuf::from(format!("manuscript/{duplicate_id}.md"));
                let destination = self.safe_path(&relative)?;
                if destination.exists() {
                    return Err(StorageError::Conflict(
                        "duplicate manuscript file already exists".into(),
                    ));
                }
                if let Err(error) = write_synced(&destination, bytes) {
                    let _ = fs::remove_file(&destination);
                    return Err(error);
                }
                if let Some(parent) = destination.parent()
                    && let Err(error) = sync_dir(parent)
                {
                    let _ = fs::remove_file(&destination);
                    return Err(error);
                }
                copied_files.push(destination);
                *source_relative = relative.to_string_lossy().into_owned();
            }

            let mut unit_ids = HashMap::new();
            for (source_id, duplicate_id, _, _, source_relative, bytes) in &mut unit_sources {
                *duplicate_id = ContentUnitId::new().to_string();
                unit_ids.insert(source_id.clone(), duplicate_id.clone());
                let relative = PathBuf::from(format!("manuscript/content-{duplicate_id}.md"));
                let destination = self.safe_path(&relative)?;
                if destination.exists() {
                    return Err(StorageError::Conflict(
                        "duplicate manuscript file already exists".into(),
                    ));
                }
                if let Err(error) = write_synced(&destination, bytes) {
                    let _ = fs::remove_file(&destination);
                    return Err(error);
                }
                if let Some(parent) = destination.parent()
                    && let Err(error) = sync_dir(parent)
                {
                    let _ = fs::remove_file(&destination);
                    return Err(error);
                }
                copied_files.push(destination);
                *source_relative = relative.to_string_lossy().into_owned();
            }

            let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
            let parent_key = root.1.clone().or_else(|| {
                root_parent_scene
                    .as_ref()
                    .map(|parent| format!("scene:{parent}"))
            });
            let staged_end = stage_mixed_outline_siblings(&tx, parent_key.as_deref())?;
            let siblings = query_mixed_outline_siblings(&tx, parent_key.as_deref())?;
            let insertion = siblings
                .iter()
                .position(|sibling| sibling == &MixedOutlineItem::Structural(root.0.clone()))
                .map(|position| position + 1)
                .ok_or_else(|| StorageError::NotFound(format!("structural node {id}")))?;
            let mut ordered = siblings.clone();
            ordered.insert(
                insertion,
                MixedOutlineItem::Structural(node_ids[&root.0].clone()),
            );
            let timestamp = now();
            let scene_columns = table_column_names(&tx, "scene")?;
            for item in &copy_order {
                match item {
                    CopyItem::Structural(source_id) => {
                        let node = nodes
                            .iter()
                            .find(|node| node.0 == *source_id)
                            .expect("collected structural item has its source row");
                        let new_id = &node_ids[source_id];
                        let parent = node
                            .1
                            .as_deref()
                            .and_then(|parent| node_ids.get(parent).map(String::as_str))
                            .or(node.1.as_deref());
                        let source_parent_scene =
                            node_parent_scenes.get(source_id).and_then(Option::as_deref);
                        let parent_scene = source_parent_scene
                            .and_then(|parent| scene_ids.get(parent).map(String::as_str))
                            .or(source_parent_scene);
                        let position = if source_id == &root.0 {
                            staged_end
                        } else {
                            i64::from(node.4)
                        };
                        tx.execute(
                            "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,position,target_words,word_budget_mode,created_at,updated_at,archived) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?9,0)",
                            params![
                                new_id,
                                parent,
                                parent_scene,
                                node.2,
                                if source_id == &root.0 { format!("{} (copy)", node.3) } else { node.3.clone() },
                                position,
                                node.5,
                                node.6,
                                timestamp
                            ],
                        )?;
                        let synopsis: String = tx.query_row(
                            "SELECT synopsis FROM structural_node WHERE id=?1",
                            [source_id],
                            |row| row.get(0),
                        )?;
                        tx.execute(
                            "UPDATE structural_node SET synopsis=?2 WHERE id=?1",
                            params![new_id, synopsis],
                        )?;
                        tx.execute(
                            "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) SELECT owner_kind,?1,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs FROM custom_field_owner_value WHERE owner_kind IN('section','chapter') AND owner_id=?2",
                            params![new_id, source_id],
                        )?;
                    }
                    CopyItem::Scene(source_id) => {
                        let (source_id, duplicate_id, position, relative_path, bytes) =
                            scene_sources
                                .iter()
                                .find(|(source, ..)| source == source_id)
                                .expect("collected Scene has its source record");
                        let columns = scene_columns.join(",");
                        let values = scene_columns
                            .iter()
                            .map(|column| match column.as_str() {
                                "id" => "?1".to_owned(),
                                "created_at" | "updated_at" => "?2".to_owned(),
                                "archived" => "0".to_owned(),
                                _ => column.clone(),
                            })
                            .collect::<Vec<_>>()
                            .join(",");
                        let sql = format!(
                            "INSERT INTO scene ({columns}) SELECT {values} FROM scene WHERE id=?3"
                        );
                        tx.execute(&sql, params![duplicate_id, timestamp, source_id])?;
                        let relative = PathBuf::from(relative_path);
                        let digest = hash_bytes(bytes);
                        tx.execute(
                            "INSERT INTO scene_content(scene_id,relative_path,sha256,byte_length,generation) VALUES(?1,?2,?3,?4,0)",
                            params![duplicate_id, relative.to_string_lossy(), digest, bytes.len() as i64],
                        )?;
                        let (source_chapter, source_parent_scene) = &scene_parentage[source_id];
                        let chapter_id = source_chapter
                            .as_deref()
                            .and_then(|parent| node_ids.get(parent).map(String::as_str))
                            .or(source_chapter.as_deref());
                        let parent_scene_id = source_parent_scene
                            .as_deref()
                            .and_then(|parent| scene_ids.get(parent).map(String::as_str))
                            .or(source_parent_scene.as_deref());
                        tx.execute(
                            "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position) VALUES(?1,?2,?3,?4)",
                            params![duplicate_id, chapter_id, parent_scene_id, position],
                        )?;
                    }
                }
            }

            for (source_id, duplicate_id, _, _, _) in &scene_sources {
                tx.execute(
                    "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) SELECT owner_kind,?1,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs FROM custom_field_owner_value WHERE owner_kind='scene' AND owner_id=?2",
                    params![duplicate_id, source_id],
                )?;
                for table in [
                    "scene_character",
                    "scene_plotline",
                    "scene_event",
                    "scene_issue",
                    "scene_character_absence",
                    "custom_field_value",
                    "custom_field_entity_ref",
                    "scene_interval_boundary",
                ] {
                    let columns = table_column_names(&tx, table)?;
                    if columns.iter().any(|column| column == "scene_id") {
                        let column_list = columns.join(",");
                        let select_list = columns
                            .iter()
                            .map(|column| if column == "scene_id" { "?1" } else { column })
                            .collect::<Vec<_>>()
                            .join(",");
                        let sql = format!(
                            "INSERT INTO {table} ({column_list}) SELECT {select_list} FROM {table} WHERE scene_id=?2"
                        );
                        tx.execute(&sql, params![duplicate_id, source_id])?;
                    }
                }
                let excluded: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM scene_exclusion WHERE scene_id=?1)",
                    [source_id],
                    |row| row.get(0),
                )?;
                if excluded {
                    tx.execute(
                        "INSERT INTO scene_exclusion(scene_id,excluded_at) VALUES(?1,?2)",
                        params![duplicate_id, timestamp],
                    )?;
                }
                tx.execute(
                    "UPDATE scene_search_content SET content=(SELECT content FROM scene_search_content WHERE scene_id=?2) WHERE scene_id=?1",
                    params![duplicate_id, source_id],
                )?;
            }
            for (source_id, duplicate_id, kind, position, relative_path, bytes) in &unit_sources {
                let columns = table_column_names(&tx, "content_unit")?;
                let column_list = columns.join(",");
                let select_list = columns
                    .iter()
                    .map(|column| match column.as_str() {
                        "id" => "?1".to_owned(),
                        "parent_node_id" => "?2".to_owned(),
                        "position" => "?3".to_owned(),
                        "relative_path" => "?4".to_owned(),
                        "sha256" => "?5".to_owned(),
                        "byte_length" => "?6".to_owned(),
                        "generation" => "0".to_owned(),
                        "archived" => "0".to_owned(),
                        "created_at" | "updated_at" => "?7".to_owned(),
                        _ => column.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let sql = format!(
                    "INSERT INTO content_unit ({column_list}) SELECT {select_list} FROM content_unit WHERE id=?8"
                );
                let source_parent: String = tx.query_row(
                    "SELECT parent_node_id FROM content_unit WHERE id=?1",
                    [source_id],
                    |row| row.get(0),
                )?;
                let parent = &node_ids[&source_parent];
                tx.execute(
                    &sql,
                    params![
                        duplicate_id,
                        parent,
                        position,
                        relative_path,
                        hash_bytes(bytes),
                        bytes.len() as i64,
                        timestamp,
                        source_id
                    ],
                )?;
                tx.execute(
                    "INSERT INTO content_unit_search_content(content_unit_id,content) SELECT ?1,content FROM content_unit_search_content WHERE content_unit_id=?2",
                    params![duplicate_id, source_id],
                )?;
                let excluded: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM content_unit_exclusion WHERE content_unit_id=?1)",
                    [source_id],
                    |row| row.get(0),
                )?;
                if excluded {
                    tx.execute(
                        "INSERT INTO content_unit_exclusion(content_unit_id,excluded_at) VALUES(?1,?2)",
                        params![duplicate_id, timestamp],
                    )?;
                }
                let _ = kind;
            }
            write_mixed_outline_order(&tx, parent_key.as_deref(), &ordered)?;
            // A subtree duplicate is one logical structural creation. Reuse
            // the existing guarded batch history so Ctrl+Z can retire the
            // complete copied branch and Ctrl+Y can restore the same stable
            // identities, rather than leaving a duplicate with no structural
            // undo route. Scene descendants rooted beneath another Scene are
            // outside the Beta 1 leaf-Scene model and cannot be represented
            // by this history table's structural parent contract.
            let mut copied_scenes_have_structural_parents = true;
            for (_, duplicate_id, ..) in &scene_sources {
                let structurally_placed: bool = tx.query_row(
                    "SELECT chapter_id IS NOT NULL AND parent_scene_id IS NULL FROM scene_placement WHERE scene_id=?1",
                    [duplicate_id],
                    |row| row.get(0),
                )?;
                copied_scenes_have_structural_parents &= structurally_placed;
            }
            let copied_nodes_have_structural_parents =
                node_parent_scenes.values().all(Option::is_none);
            if root_parent_scene.is_none()
                && copied_nodes_have_structural_parents
                && copied_scenes_have_structural_parents
            {
                let batch_id = Uuid::new_v4();
                tx.execute(
                    "INSERT INTO structural_batch_creation(id,root_node_id,created_at) VALUES(?1,?2,?3)",
                    params![batch_id.to_string(), node_ids[&root.0], now()],
                )?;
                for duplicate_id in node_ids.values() {
                    let (parent_id, position): (Option<String>, i64) = tx.query_row(
                        "SELECT parent_id,position FROM structural_node WHERE id=?1",
                        [duplicate_id],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )?;
                    tx.execute(
                        "INSERT INTO structural_batch_creation_node(batch_id,node_id,parent_id,position) VALUES(?1,?2,?3,?4)",
                        params![batch_id.to_string(), duplicate_id, parent_id, position],
                    )?;
                }
                for (_, duplicate_id, ..) in &scene_sources {
                    let (chapter_id, position, content_hash): (String, i64, String) = tx.query_row(
                        "SELECT placement.chapter_id,placement.position,content.sha256 FROM scene_placement placement JOIN scene_content content ON content.scene_id=placement.scene_id WHERE placement.scene_id=?1",
                        [duplicate_id],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                    )?;
                    tx.execute(
                        "INSERT INTO structural_batch_creation_scene(batch_id,scene_id,chapter_id,position,initial_sha256) VALUES(?1,?2,?3,?4,?5)",
                        params![batch_id.to_string(), duplicate_id, chapter_id, position, content_hash],
                    )?;
                }
                for duplicate_id in unit_ids.values() {
                    let (parent_node_id, position, content_hash): (String, i64, String) = tx
                        .query_row(
                            "SELECT parent_node_id,position,sha256 FROM content_unit WHERE id=?1",
                            [duplicate_id],
                            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                        )?;
                    tx.execute(
                        "INSERT INTO structural_batch_creation_content_unit(batch_id,content_unit_id,parent_node_id,position,initial_sha256) VALUES(?1,?2,?3,?4,?5)",
                        params![batch_id.to_string(), duplicate_id, parent_node_id, position, content_hash],
                    )?;
                }
            }
            tx.commit()?;
            committed = true;
            self.rebuild_scene_index()?;
            let duplicate = uuid::Uuid::parse_str(&node_ids[&root.0])
                .map(NodeId)
                .map_err(|error| StorageError::Invalid(error.to_string()))?;
            Ok(duplicate)
        })();
        if result.is_err() && !committed {
            for path in copied_files {
                let _ = fs::remove_file(path);
            }
        }
        result
    }
}
