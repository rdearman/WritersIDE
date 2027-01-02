//! Scene document duplication with atomic file and metadata preservation.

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
    /// Create an adjacent working copy of a scene. The copy receives a new
    /// identity and manuscript file while retaining the complete mixed
    /// descendant hierarchy, authoring fields, inclusion, and associations.
    pub fn duplicate_scene(&mut self, id: SceneId) -> Result<SceneId> {
        type DuplicatePlacementSource = (Option<String>, Option<String>, Option<i64>, String);
        let source_id = id.to_string();
        type NodeRow = (
            String,
            Option<String>,
            String,
            String,
            u32,
            Option<u32>,
            String,
        );
        let source: Option<DuplicatePlacementSource> = self
            .conn
            .query_row(
                "SELECT p.chapter_id,p.parent_scene_id,p.position,c.relative_path FROM scene s JOIN scene_content c ON c.scene_id=s.id LEFT JOIN scene_placement p ON p.scene_id=s.id WHERE s.id=?1 AND s.archived=0",
                [&source_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        let Some((root_chapter, root_parent_scene, root_position, root_relative_path)) = source
        else {
            return Err(StorageError::NotFound(format!("scene {id}")));
        };
        let duplicate_id = SceneId::new().to_string();
        let root_path = self.safe_path(Path::new(&root_relative_path))?;
        let root_bytes = fs::read(root_path)?;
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
        let mut scene_ids = HashMap::from([(source_id.clone(), duplicate_id.clone())]);
        let mut scene_parentage = HashMap::from([(
            source_id.clone(),
            (
                root_chapter.clone(),
                root_parent_scene.clone(),
                root_position,
            ),
        )]);
        let root_parent_key = root_chapter.clone().or_else(|| {
            root_parent_scene
                .as_ref()
                .map(|parent| format!("scene:{parent}"))
        });
        let mut nodes = Vec::<NodeRow>::new();
        let mut node_ids = HashMap::<String, String>::new();
        let mut node_parent_scenes = HashMap::<String, Option<String>>::new();
        let mut scene_sources = vec![(
            source_id.clone(),
            duplicate_id.clone(),
            root_position,
            root_relative_path,
            root_bytes,
        )];
        let mut copy_order = vec![CopyItem::Scene(source_id.clone())];
        let mut pending = vec![CopyParent::Scene(source_id.clone())];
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
                        let new_id = SceneId::new().to_string();
                        scene_ids.insert(child_id.clone(), new_id.clone());
                        scene_parentage
                            .insert(child_id.clone(), (chapter, parent_scene, Some(position)));
                        scene_sources.push((
                            child_id.clone(),
                            new_id,
                            Some(position),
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
            for (source_unit, kind, position, relative_path) in rows {
                let source_path = self.safe_path(Path::new(&relative_path))?;
                let bytes = fs::read(source_path)?;
                unit_sources.push((
                    source_unit.clone(),
                    ContentUnitId::new().to_string(),
                    kind,
                    position,
                    relative_path,
                    bytes,
                ));
            }
        }

        let mut copied_files = Vec::<PathBuf>::new();
        let mut committed = false;
        let result = (|| -> Result<SceneId> {
            for (_, new_scene, _, source_relative, bytes) in &mut scene_sources {
                let relative = PathBuf::from(format!("manuscript/{new_scene}.md"));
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
            for (_, new_unit, _, _, source_relative, bytes) in &mut unit_sources {
                let relative = PathBuf::from(format!("manuscript/content-{new_unit}.md"));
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
            let mut ordered = Vec::new();
            let staged_end = if let Some(parent_key) = root_parent_key.as_deref() {
                let staged = stage_mixed_outline_siblings(&tx, Some(parent_key))?;
                ordered = query_mixed_outline_siblings(&tx, Some(parent_key))?;
                let source_index = ordered
                    .iter()
                    .position(|item| item == &MixedOutlineItem::Scene(source_id.clone()))
                    .ok_or_else(|| StorageError::NotFound(format!("scene {id} placement")))?;
                ordered.insert(
                    source_index + 1,
                    MixedOutlineItem::Scene(duplicate_id.clone()),
                );
                staged.saturating_add(1)
            } else if root_position.is_some() {
                let staged = stage_mixed_outline_siblings(&tx, None)?;
                ordered = query_mixed_outline_siblings(&tx, None)?;
                let source_index = ordered
                    .iter()
                    .position(|item| item == &MixedOutlineItem::Scene(source_id.clone()))
                    .ok_or_else(|| StorageError::NotFound(format!("scene {id} placement")))?;
                ordered.insert(
                    source_index + 1,
                    MixedOutlineItem::Scene(duplicate_id.clone()),
                );
                staged.saturating_add(1)
            } else {
                -1
            };
            let timestamp = now();
            let scene_columns = table_column_names(&tx, "scene")?;
            for item in &copy_order {
                match item {
                    CopyItem::Structural(source_node) => {
                        let node = nodes
                            .iter()
                            .find(|node| node.0 == *source_node)
                            .expect("collected structural item has its source row");
                        let new_node = &node_ids[source_node];
                        let parent_node = node
                            .1
                            .as_deref()
                            .and_then(|parent| node_ids.get(parent).map(String::as_str))
                            .or(node.1.as_deref());
                        let source_parent_scene = node_parent_scenes
                            .get(source_node)
                            .and_then(Option::as_deref);
                        let parent_scene = source_parent_scene
                            .and_then(|parent| scene_ids.get(parent).map(String::as_str))
                            .or(source_parent_scene);
                        tx.execute(
                            "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,position,target_words,word_budget_mode,created_at,updated_at,archived) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?9,0)",
                            params![new_node, parent_node, parent_scene, node.2, node.3, node.4, node.5, node.6, timestamp],
                        )?;
                        let synopsis: String = tx.query_row(
                            "SELECT synopsis FROM structural_node WHERE id=?1",
                            [source_node],
                            |row| row.get(0),
                        )?;
                        tx.execute(
                            "UPDATE structural_node SET synopsis=?2 WHERE id=?1",
                            params![new_node, synopsis],
                        )?;
                        tx.execute(
                            "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) SELECT owner_kind,?1,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs FROM custom_field_owner_value WHERE owner_kind IN('section','chapter') AND owner_id=?2",
                            params![new_node, source_node],
                        )?;
                    }
                    CopyItem::Scene(source_scene) => {
                        let (_, new_scene, source_position, relative_path, bytes) = scene_sources
                            .iter()
                            .find(|(source, ..)| source == source_scene)
                            .expect("collected Scene has its source record");
                        let columns = scene_columns.join(",");
                        let values = scene_columns
                            .iter()
                            .map(|column| match column.as_str() {
                                "id" => "?1".to_owned(),
                                "title" if source_scene == &source_id => {
                                    "title || ' (copy)'".to_owned()
                                }
                                "created_at" | "updated_at" => "?2".to_owned(),
                                "archived" => "0".to_owned(),
                                _ => column.clone(),
                            })
                            .collect::<Vec<_>>()
                            .join(",");
                        let sql = format!(
                            "INSERT INTO scene ({columns}) SELECT {values} FROM scene WHERE id=?3"
                        );
                        tx.execute(&sql, params![new_scene, timestamp, source_scene])?;
                        let relative = PathBuf::from(relative_path);
                        tx.execute(
                            "INSERT INTO scene_content(scene_id,relative_path,sha256,byte_length,generation) VALUES(?1,?2,?3,?4,0)",
                            params![new_scene, relative.to_string_lossy(), hash_bytes(bytes), bytes.len() as i64],
                        )?;
                        let (parent_node_source, parent_scene_source, _) =
                            &scene_parentage[source_scene];
                        let parent_node = parent_node_source
                            .as_deref()
                            .and_then(|parent| node_ids.get(parent).map(String::as_str))
                            .or(parent_node_source.as_deref());
                        let parent_scene = parent_scene_source
                            .as_deref()
                            .and_then(|parent| scene_ids.get(parent).map(String::as_str))
                            .or(parent_scene_source.as_deref());
                        let position = if source_scene == &source_id {
                            root_position.map(|_| staged_end)
                        } else {
                            *source_position
                        };
                        if let Some(position) = position {
                            tx.execute(
                                "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position) VALUES(?1,?2,?3,?4)",
                                params![new_scene, parent_node, parent_scene, position],
                            )?;
                        } else {
                            let position: i64 = tx.query_row(
                                "SELECT COALESCE(MAX(position),-1)+1 FROM unplaced_scene_order",
                                [],
                                |row| row.get(0),
                            )?;
                            tx.execute(
                                "INSERT INTO unplaced_scene_order(scene_id,position) VALUES(?1,?2)",
                                params![new_scene, position],
                            )?;
                        }
                    }
                }
            }

            for (source_scene, new_scene, _, _, _) in &scene_sources {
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
                        tx.execute(&sql, params![new_scene, source_scene])?;
                    }
                }
                tx.execute(
                    "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) SELECT owner_kind,?1,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs FROM custom_field_owner_value WHERE owner_kind='scene' AND owner_id=?2",
                    params![new_scene, source_scene],
                )?;
                let excluded: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM scene_exclusion WHERE scene_id=?1)",
                    [source_scene],
                    |row| row.get(0),
                )?;
                if excluded {
                    tx.execute(
                        "INSERT INTO scene_exclusion(scene_id,excluded_at) VALUES(?1,?2)",
                        params![new_scene, timestamp],
                    )?;
                }
                tx.execute(
                    "UPDATE scene_search_content SET content=(SELECT content FROM scene_search_content WHERE scene_id=?2) WHERE scene_id=?1",
                    params![new_scene, source_scene],
                )?;
            }

            for (source_unit, new_unit, _, position, relative_path, bytes) in &unit_sources {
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
                        "generation" | "archived" => "0".to_owned(),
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
                    [source_unit],
                    |row| row.get(0),
                )?;
                tx.execute(
                    &sql,
                    params![
                        new_unit,
                        node_ids[&source_parent],
                        position,
                        relative_path,
                        hash_bytes(bytes),
                        bytes.len() as i64,
                        timestamp,
                        source_unit
                    ],
                )?;
                tx.execute(
                    "INSERT INTO content_unit_search_content(content_unit_id,content) SELECT ?1,content FROM content_unit_search_content WHERE content_unit_id=?2",
                    params![new_unit, source_unit],
                )?;
                let excluded: bool = tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM content_unit_exclusion WHERE content_unit_id=?1)",
                    [source_unit],
                    |row| row.get(0),
                )?;
                if excluded {
                    tx.execute(
                        "INSERT INTO content_unit_exclusion(content_unit_id,excluded_at) VALUES(?1,?2)",
                        params![new_unit, timestamp],
                    )?;
                }
            }
            if root_position.is_some() {
                write_mixed_outline_order(&tx, root_parent_key.as_deref(), &ordered)?;
            }
            tx.commit()?;
            committed = true;
            self.rebuild_scene_index()?;
            Ok(SceneId::from(Uuid::parse_str(&duplicate_id).map_err(
                |error| StorageError::Invalid(error.to_string()),
            )?))
        })();
        if result.is_err() && !committed {
            for path in copied_files {
                let _ = fs::remove_file(path);
            }
        }
        result
    }
}
