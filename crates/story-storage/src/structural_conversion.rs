//! Atomic structural item conversion and conversion-history operations.

use super::{
    ObservedTransaction, ProjectStore, Result, StorageError, atomic_write, count_words_with_policy,
    custom_field_value_columns, custom_field_value_from_columns, hash_bytes, insert_ref, now,
    parse_field_type, validate_entity_ref,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::{fs, path::Path};
use story_core::{FieldId, FieldType, FieldValue, NodeId, NodeKind, SceneId, WordCountPolicy};
use uuid::Uuid;

impl ProjectStore {
    /// Convert a selected structural Section or Chapter into a Scene. The item
    /// must be a leaf; the transaction preserves identity, position, manuscript
    /// bytes and custom metadata while keeping the archived Scene row available
    /// for an exact reverse conversion.
    pub fn convert_structural_node_to_scene(&mut self, id: NodeId) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (kind, parent_id, parent_scene_id, archived): (
            String,
            Option<String>,
            Option<String>,
            bool,
        ) = tx
            .query_row(
                "SELECT kind,parent_id,parent_scene_id,archived FROM structural_node WHERE id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .map_err(|_| StorageError::NotFound(id.to_string()))?;
        if archived {
            return Err(StorageError::Invalid(
                "restore the outline item before changing its type".into(),
            ));
        }
        if !matches!(kind.as_str(), "section" | "chapter") {
            return Err(StorageError::Invalid(
                "only Sections and Chapters can become Scenes".into(),
            ));
        }
        if parent_scene_id.is_some() {
            return Err(StorageError::Invalid(
                "Scenes cannot be nested beneath another Scene in the Beta 1 outline".into(),
            ));
        }
        let parent = parent_id
            .map(|value| {
                Uuid::parse_str(&value)
                    .map(NodeId)
                    .map_err(|error| StorageError::Invalid(error.to_string()))
            })
            .transpose()?;
        let operation_id = Uuid::new_v4();
        let before_outline = structural_conversion_scope_items(&tx, parent)?;
        convert_leaf_structural_items_to_scenes(&tx, parent, &kind, Some(id), &self.root)?;
        record_direct_conversion(
            &tx,
            DirectConversionRecord {
                operation_id,
                root: id,
                source: &kind,
                target: "scene",
                parent,
                before: before_outline,
                source_unplaced_position: None,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Convert a selected Scene to a Section or Chapter in its current parent.
    /// Parent compatibility and all persistence changes are checked in the
    /// same immediate transaction, so a rejected conversion leaves the item
    /// untouched.
    pub fn convert_scene_to_structural_node(
        &mut self,
        id: SceneId,
        target: NodeKind,
    ) -> Result<()> {
        if !matches!(target, NodeKind::Section | NodeKind::Chapter) {
            return Err(StorageError::Invalid(
                "Scenes can become Sections or Chapters".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (parent, parent_scene, position, archived, placement_id): (
            Option<String>,
            Option<String>,
            Option<i64>,
            bool,
            Option<String>,
        ) = tx
            .query_row(
                "SELECT placement.chapter_id,placement.parent_scene_id,placement.position,scene.archived,placement.scene_id
                 FROM scene LEFT JOIN scene_placement placement ON placement.scene_id=scene.id WHERE scene.id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            )
            .map_err(|_| StorageError::NotFound(id.to_string()))?;
        if archived {
            return Err(StorageError::Invalid(
                "restore the Scene before changing its type".into(),
            ));
        }
        if parent_scene.is_some() {
            return Err(StorageError::Invalid(
                "Scenes cannot be nested beneath another Scene in the Beta 1 outline".into(),
            ));
        }
        let parent = parent
            .map(|value| {
                Uuid::parse_str(&value)
                    .map(NodeId)
                    .map_err(|error| StorageError::Invalid(error.to_string()))
            })
            .transpose()?;
        let target_name = target.as_str();
        let operation_id = Uuid::new_v4();
        let before_outline = structural_conversion_scope_items(&tx, parent)?;
        let source_unplaced_position: Option<i64> = if position.is_none() {
            tx.query_row(
                "SELECT position FROM unplaced_scene_order WHERE scene_id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?
        } else {
            None
        };
        if position.is_none() {
            let next_root_position: i64 = tx.query_row(
                "SELECT COALESCE(MAX(position),-1)+1 FROM (
                   SELECT position FROM structural_node WHERE parent_id IS NULL AND archived=0
                   UNION ALL
                   SELECT placement.position FROM scene_placement placement
                     JOIN scene ON scene.id=placement.scene_id
                    WHERE placement.chapter_id IS NULL AND placement.parent_scene_id IS NULL AND scene.archived=0
                 )",
                [],
                |row| row.get(0),
            )?;
            if placement_id.is_some() {
                tx.execute(
                    "UPDATE scene_placement SET chapter_id=NULL,parent_scene_id=NULL,position=?2 WHERE scene_id=?1",
                    params![id.to_string(), next_root_position],
                )?;
            } else {
                tx.execute(
                    "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position) VALUES(?1,NULL,NULL,?2)",
                    params![id.to_string(), next_root_position],
                )?;
            }
            tx.execute(
                "DELETE FROM unplaced_scene_order WHERE scene_id=?1",
                [id.to_string()],
            )?;
        }
        if target == NodeKind::Chapter
            && let Some(parent) = parent
        {
            let parent_kind: String = tx.query_row(
                "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
                [parent.to_string()],
                |row| row.get(0),
            )?;
            if parent_kind == "chapter" {
                return Err(StorageError::Invalid("a Chapter cannot contain another Chapter; choose Section or move the item first".into()));
            }
        }
        convert_direct_scenes_to_structural_children(&tx, parent, target, Some(id), &self.root)?;
        record_direct_conversion(
            &tx,
            DirectConversionRecord {
                operation_id,
                root: NodeId(id.0),
                source: "scene",
                target: target_name,
                parent,
                before: before_outline,
                source_unplaced_position,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Change a structural node's kind without replacing its stable identity,
    /// title, parent, sibling position, descendants, placed scenes, or attached
    /// metadata. Direct prose documents retain their identity and bytes while
    /// their semantic body kind follows the converted structural owner.
    pub fn convert_structural_node(&mut self, id: NodeId, target: NodeKind) -> Result<()> {
        let project_root = self.root.clone();
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let source: String = tx
            .query_row(
                "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
                [id.to_string()],
                |row| row.get(0),
            )
            .map_err(|_| StorageError::NotFound(id.to_string()))?;
        if source == target.as_str() {
            return Ok(());
        }
        let operation_id = Uuid::new_v4();
        let before_outline = structural_conversion_outline_items(&tx, id)?;
        let preserved_scenes: Vec<String> = if source == "section" && target == NodeKind::Chapter {
            let mut statement = tx.prepare(
                "SELECT placement.scene_id FROM scene_placement placement
                 JOIN scene ON scene.id=placement.scene_id
                 WHERE placement.chapter_id=?1 AND placement.parent_scene_id IS NULL
                   AND scene.archived=0 ORDER BY placement.position,placement.scene_id",
            )?;
            statement
                .query_map([id.to_string()], |row| row.get(0))?
                .collect::<std::result::Result<_, _>>()?
        } else {
            Vec::new()
        };
        Self::apply_structural_node_conversion(&tx, &project_root, id, target)?;
        tx.execute(
            "INSERT INTO structural_conversion_operation(id,root_node_id,source_kind,target_kind,created_at)
             VALUES(?1,?2,?3,?4,?5)",
            params![operation_id.to_string(), id.to_string(), source, target.as_str(), now()],
        )?;
        for scene_id in preserved_scenes {
            tx.execute(
                "INSERT INTO structural_conversion_preserved_scene(operation_id,scene_id) VALUES(?1,?2)",
                params![operation_id.to_string(), scene_id],
            )?;
        }
        let after_outline = structural_conversion_outline_items(&tx, id)?;
        for (side, items) in [("before", before_outline), ("after", after_outline)] {
            for (item_kind, item_id, kind, position) in items {
                tx.execute(
                    "INSERT INTO structural_conversion_outline_item(operation_id,side,item_kind,item_id,kind,position)
                     VALUES(?1,?2,?3,?4,?5,?6)",
                    params![operation_id.to_string(), side, item_kind, item_id, kind, position],
                )?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn apply_structural_node_conversion(
        tx: &rusqlite::Transaction<'_>,
        project_root: &Path,
        id: NodeId,
        target: NodeKind,
    ) -> Result<String> {
        let (source, archived): (String, bool) = tx
            .query_row(
                "SELECT kind,archived FROM structural_node WHERE id=?1",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|_| StorageError::NotFound(id.to_string()))?;
        if archived {
            return Err(StorageError::Invalid(
                "restore the outline item before changing its type".into(),
            ));
        }
        if source == target.as_str() {
            return Ok(source);
        }
        if !matches!(source.as_str(), "group" | "section" | "chapter")
            || !matches!(
                target,
                NodeKind::Group | NodeKind::Section | NodeKind::Chapter
            )
        {
            return Err(StorageError::Invalid(
                "only Sections and Chapters can be converted with structural history".into(),
            ));
        }
        if source == "section" && target == NodeKind::Chapter {
            convert_leaf_structural_items_to_scenes(tx, Some(id), "chapter", None, project_root)?;
        }
        if target == NodeKind::Chapter {
            let incompatible_child: Option<String> = tx
                .query_row(
                    "SELECT title FROM structural_node WHERE parent_id=?1 AND archived=0
                       AND kind NOT IN ('section','group') ORDER BY position LIMIT 1",
                    [id.to_string()],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(title) = incompatible_child {
                return Err(StorageError::Invalid(format!(
                    "convert or relocate child ‘{title}’ before changing this item to Chapter; no changes made"
                )));
            }
        }
        let body_kind: Option<String> = tx
            .query_row(
                "SELECT kind FROM content_unit WHERE parent_node_id=?1 AND kind IN('section_body','chapter_body') AND archived=0",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?;
        let converted_body_kind =
            match (body_kind.as_deref(), target) {
                (Some("section_body"), NodeKind::Chapter) => Some("chapter_body"),
                (Some("chapter_body"), NodeKind::Section) => Some("section_body"),
                (Some(_), _) => return Err(StorageError::Invalid(
                    "this outline type cannot retain its direct prose document after conversion"
                        .into(),
                )),
                (None, _) => None,
            };
        tx.execute(
            "INSERT OR IGNORE INTO custom_field_applicability(field_id,owner_kind)
             SELECT field_id,?2 FROM custom_field_owner_value WHERE owner_id=?1 AND owner_kind=?3",
            params![id.to_string(), target.as_str(), source],
        )?;
        tx.execute_batch(
            "DROP TRIGGER structural_node_kind_conversion_guard;
             DROP TRIGGER structural_node_kind_not_content_unit;",
        )?;
        tx.execute(
            "UPDATE structural_node SET kind=?2,updated_at=?3 WHERE id=?1 AND archived=0",
            params![id.to_string(), target.as_str(), now()],
        )?;
        if let Some(body_kind) = converted_body_kind {
            tx.execute(
                "UPDATE content_unit SET kind=?2,updated_at=?3 WHERE parent_node_id=?1 AND archived=0 AND kind IN('section_body','chapter_body')",
                params![id.to_string(), body_kind, now()],
            )?;
        }
        tx.execute(
            "UPDATE custom_field_owner_value SET owner_kind=?2 WHERE owner_id=?1 AND owner_kind=?3",
            params![id.to_string(), target.as_str(), source],
        )?;
        if source == "chapter" && target == NodeKind::Section {
            convert_direct_scenes_to_structural_children(
                tx,
                Some(id),
                NodeKind::Chapter,
                None,
                project_root,
            )?;
        }
        tx.execute_batch(
            "CREATE TRIGGER structural_node_kind_not_content_unit BEFORE UPDATE OF kind ON structural_node BEGIN
               SELECT CASE WHEN EXISTS(SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND
                 ((kind='chapter_body' AND NEW.kind<>'chapter') OR (kind='section_body' AND NEW.kind<>'section')))
                 THEN RAISE(ABORT,'structural kind conflicts with existing direct prose') END;
             END;
             CREATE TRIGGER structural_node_kind_conversion_guard
             BEFORE UPDATE OF kind ON structural_node WHEN NEW.kind<>OLD.kind BEGIN
               SELECT CASE WHEN NEW.kind='chapter' AND EXISTS(
                 SELECT 1 FROM structural_node WHERE parent_id=OLD.id AND archived=0 AND kind NOT IN ('section','group')
               ) THEN RAISE(ABORT,'convert or relocate incompatible child items before converting to Chapter') END;
               SELECT CASE WHEN NEW.kind<>'chapter' AND EXISTS(
                 SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='chapter_body'
               ) THEN RAISE(ABORT,'move or preserve the chapter prose before converting it') END;
               SELECT CASE WHEN NEW.kind<>'section' AND EXISTS(
                 SELECT 1 FROM content_unit WHERE parent_node_id=OLD.id AND kind='section_body'
               ) THEN RAISE(ABORT,'move or preserve the section prose before converting it') END;
             END;",
        )?;
        Ok(source)
    }

    /// Undo the latest Section/Chapter conversion as one SQLite transaction.
    /// The inverse conversion and operation state change commit together; a
    /// failure leaves both hierarchy and redo state unchanged.
    pub fn undo_structural_conversion(&mut self, id: Uuid) -> Result<NodeId> {
        let project_root = self.root.clone();
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (root, source, target, scope_parent, source_unplaced_position, undone): (
            String,
            String,
            String,
            Option<String>,
            Option<i64>,
            Option<String>,
        ) = tx
            .query_row(
                "SELECT root_node_id,source_kind,target_kind,scope_parent_id,source_unplaced_position,undone_at
                 FROM structural_conversion_operation WHERE id=?1",
                [id.to_string()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("structural conversion {id}")))?;
        if undone.is_some() {
            return Err(StorageError::Invalid(
                "this structural conversion is already undone".into(),
            ));
        }
        let latest: Option<(String, String)> = tx
            .query_row(
                "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if latest.as_ref() != Some(&("conversion".into(), id.to_string())) {
            return Err(StorageError::RecoveryConflict(
                "a newer structural operation prevents safe conversion undo".into(),
            ));
        }
        let root_id = NodeId(
            Uuid::parse_str(&root).map_err(|error| StorageError::Invalid(error.to_string()))?,
        );
        if source == "scene" || target == "scene" {
            let parent = scope_parent
                .map(|value| {
                    Uuid::parse_str(&value)
                        .map(NodeId)
                        .map_err(|error| StorageError::Invalid(error.to_string()))
                })
                .transpose()?;
            validate_direct_conversion_outline_state(&tx, id, "after", parent)?;
            match (source.as_str(), target.as_str()) {
                ("scene", "section" | "chapter") => {
                    let kind = if target == "section" {
                        NodeKind::Section
                    } else {
                        NodeKind::Chapter
                    };
                    convert_leaf_structural_items_to_scenes(
                        &tx,
                        parent,
                        kind.as_str(),
                        Some(root_id),
                        &project_root,
                    )?;
                    if let Some(unplaced_position) = source_unplaced_position {
                        tx.execute(
                            "DELETE FROM scene_placement WHERE scene_id=?1",
                            [root_id.to_string()],
                        )?;
                        tx.execute(
                            "INSERT INTO unplaced_scene_order(scene_id,position) VALUES(?1,?2)",
                            params![root_id.to_string(), unplaced_position],
                        )?;
                    }
                }
                ("section" | "chapter", "scene") => {
                    let kind = if source == "section" {
                        NodeKind::Section
                    } else {
                        NodeKind::Chapter
                    };
                    convert_direct_scenes_to_structural_children(
                        &tx,
                        parent,
                        kind,
                        Some(SceneId(root_id.0)),
                        &project_root,
                    )?;
                }
                _ => {
                    return Err(StorageError::Invalid(format!(
                        "invalid direct conversion history {source} to {target}"
                    )));
                }
            }
            validate_direct_conversion_outline_state(&tx, id, "before", parent)?;
            tx.execute(
                "UPDATE structural_conversion_operation SET undone_at=?2 WHERE id=?1",
                params![id.to_string(), now()],
            )?;
            tx.commit()?;
            return Ok(root_id);
        }
        validate_structural_conversion_outline_state(&tx, id, "after", root_id)?;
        let source_kind = match source.as_str() {
            "group" => NodeKind::Group,
            "section" => NodeKind::Section,
            "chapter" => NodeKind::Chapter,
            _ => {
                return Err(StorageError::Invalid(format!(
                    "invalid conversion source {source}"
                )));
            }
        };
        let target_kind = match target.as_str() {
            "group" => NodeKind::Group,
            "section" => NodeKind::Section,
            "chapter" => NodeKind::Chapter,
            _ => {
                return Err(StorageError::Invalid(format!(
                    "invalid conversion target {target}"
                )));
            }
        };
        Self::apply_structural_node_conversion(&tx, &project_root, root_id, source_kind)?;
        if source_kind == NodeKind::Section && target_kind == NodeKind::Chapter {
            let preserved: Vec<String> = {
                let mut statement = tx.prepare(
                    "SELECT scene_id FROM structural_conversion_preserved_scene
                     WHERE operation_id=?1 ORDER BY scene_id",
                )?;
                statement
                    .query_map([id.to_string()], |row| row.get(0))?
                    .collect::<std::result::Result<_, _>>()?
            };
            for scene in preserved {
                let scene_id = NodeId(
                    Uuid::parse_str(&scene)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                );
                convert_leaf_structural_items_to_scenes(
                    &tx,
                    Some(root_id),
                    "chapter",
                    Some(scene_id),
                    &project_root,
                )?;
            }
        }
        validate_structural_conversion_outline_state(&tx, id, "before", root_id)?;
        tx.execute(
            "UPDATE structural_conversion_operation SET undone_at=?2 WHERE id=?1",
            params![id.to_string(), now()],
        )?;
        tx.commit()?;
        Ok(root_id)
    }

    /// Redo a structural conversion only while its inverse remains the newest
    /// structural operation, preserving the original operation identity.
    pub fn redo_structural_conversion(&mut self, id: Uuid) -> Result<NodeId> {
        let project_root = self.root.clone();
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (root, source, target, scope_parent, source_unplaced_position, undone): (
            String,
            String,
            String,
            Option<String>,
            Option<i64>,
            Option<String>,
        ) = tx
            .query_row(
                "SELECT root_node_id,source_kind,target_kind,scope_parent_id,source_unplaced_position,undone_at
                 FROM structural_conversion_operation WHERE id=?1",
                [id.to_string()],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("structural conversion {id}")))?;
        if undone.is_none() {
            return Err(StorageError::Invalid(
                "this structural conversion is not currently undone".into(),
            ));
        }
        let latest: Option<(String, String)> = tx
            .query_row(
                "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        if latest.as_ref() != Some(&("conversion".into(), id.to_string())) {
            return Err(StorageError::RecoveryConflict(
                "a newer structural operation prevents safe conversion redo".into(),
            ));
        }
        let root_id = NodeId(
            Uuid::parse_str(&root).map_err(|error| StorageError::Invalid(error.to_string()))?,
        );
        if source == "scene" || target == "scene" {
            let parent = scope_parent
                .map(|value| {
                    Uuid::parse_str(&value)
                        .map(NodeId)
                        .map_err(|error| StorageError::Invalid(error.to_string()))
                })
                .transpose()?;
            validate_direct_conversion_outline_state(&tx, id, "before", parent)?;
            match (source.as_str(), target.as_str()) {
                ("scene", "section" | "chapter") => {
                    let kind = if target == "section" {
                        NodeKind::Section
                    } else {
                        NodeKind::Chapter
                    };
                    if source_unplaced_position.is_some() {
                        let position = direct_conversion_saved_position(
                            &tx,
                            id,
                            "after",
                            "structural",
                            root_id,
                        )?;
                        tx.execute(
                            "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position)
                             VALUES(?1,?2,NULL,?3)",
                            params![root_id.to_string(), parent.map(|parent| parent.to_string()), position],
                        )?;
                        tx.execute(
                            "DELETE FROM unplaced_scene_order WHERE scene_id=?1",
                            [root_id.to_string()],
                        )?;
                    }
                    convert_direct_scenes_to_structural_children(
                        &tx,
                        parent,
                        kind,
                        Some(SceneId(root_id.0)),
                        &project_root,
                    )?;
                }
                ("section" | "chapter", "scene") => {
                    let kind = if source == "section" {
                        NodeKind::Section
                    } else {
                        NodeKind::Chapter
                    };
                    convert_leaf_structural_items_to_scenes(
                        &tx,
                        parent,
                        kind.as_str(),
                        Some(root_id),
                        &project_root,
                    )?;
                }
                _ => {
                    return Err(StorageError::Invalid(format!(
                        "invalid direct conversion history {source} to {target}"
                    )));
                }
            }
            validate_direct_conversion_outline_state(&tx, id, "after", parent)?;
            tx.execute(
                "UPDATE structural_conversion_operation SET undone_at=NULL WHERE id=?1",
                [id.to_string()],
            )?;
            tx.commit()?;
            return Ok(root_id);
        }
        validate_structural_conversion_outline_state(&tx, id, "before", root_id)?;
        let target_kind = match target.as_str() {
            "group" => NodeKind::Group,
            "section" => NodeKind::Section,
            "chapter" => NodeKind::Chapter,
            _ => {
                return Err(StorageError::Invalid(format!(
                    "invalid conversion target {target}"
                )));
            }
        };
        Self::apply_structural_node_conversion(&tx, &project_root, root_id, target_kind)?;
        validate_structural_conversion_outline_state(&tx, id, "after", root_id)?;
        tx.execute(
            "UPDATE structural_conversion_operation SET undone_at=NULL WHERE id=?1",
            [id.to_string()],
        )?;
        tx.commit()?;
        Ok(root_id)
    }

    pub fn latest_structural_conversion(&self, undone: bool) -> Result<Option<(Uuid, NodeId)>> {
        let record: Option<(String, String)> = self
            .conn
            .query_row(
                "SELECT conversion.id,conversion.root_node_id
                 FROM structural_conversion_operation conversion
                 JOIN structural_history_order history
                   ON history.operation_kind='conversion' AND history.operation_id=conversion.id
                 WHERE (conversion.undone_at IS NOT NULL)=?1
                   AND history.sequence=(SELECT MAX(sequence) FROM structural_history_order)
                 ORDER BY conversion.rowid DESC LIMIT 1",
                [undone],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        record
            .map(|(id, root)| {
                Ok((
                    Uuid::parse_str(&id)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    NodeId(
                        Uuid::parse_str(&root)
                            .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    ),
                ))
            })
            .transpose()
    }
}

// Transaction-local conversion helpers are kept beside the operations that use them.
/// Copy an active Chapter's typed metadata into the Scene metadata tables
/// before its structural row is replaced by the Scene row with the same
/// stable identity. Structural owners use `custom_field_owner_value`, while
/// Scenes still use `custom_field_value` plus normalized entity-reference
/// rows. Updating only `owner_kind` leaves the value invisible to the Scene
/// inspector and silently loses it from the author's perspective.
fn transfer_structural_metadata_to_scene(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
    source_kind: &str,
) -> Result<()> {
    let scene = id.parse::<uuid::Uuid>().map(SceneId).map_err(|error| {
        StorageError::Invalid(format!(
            "invalid Chapter identity during conversion: {error}"
        ))
    })?;
    let source_rows = {
        let mut query = tx.prepare(
            "SELECT v.field_id,d.field_type,d.reference_kind,v.text_value,v.integer_value,
                    v.decimal_value,v.boolean_value,v.entity_ref,v.entity_refs
             FROM custom_field_owner_value v
             JOIN custom_field_definition d ON d.id=v.field_id
             WHERE v.owner_kind=?1 AND v.owner_id=?2 ORDER BY v.field_id",
        )?;
        query
            .query_map(params![source_kind, id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<bool>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, Option<String>>(8)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?
    };
    tx.execute(
        "INSERT OR IGNORE INTO custom_field_applicability(field_id,owner_kind)
         SELECT field_id,'scene' FROM custom_field_owner_value
         WHERE owner_kind=?1 AND owner_id=?2",
        params![source_kind, id],
    )?;

    // An archived Scene row may exist for the same identity after an earlier
    // reverse conversion. The active Chapter is authoritative, including
    // unset fields, so discard that historical projection before replacing it.
    tx.execute("DELETE FROM custom_field_value WHERE scene_id=?1", [id])?;
    tx.execute(
        "DELETE FROM custom_field_entity_ref WHERE scene_id=?1",
        [id],
    )?;
    for (
        field_id,
        field_type,
        reference_kind,
        text,
        integer,
        decimal,
        boolean,
        entity_ref,
        entity_refs,
    ) in source_rows
    {
        let field = field_id
            .parse::<uuid::Uuid>()
            .map(FieldId)
            .map_err(|error| {
                StorageError::Invalid(format!(
                    "invalid custom field identity during conversion: {error}"
                ))
            })?;
        let field_type = parse_field_type(&field_type)?;
        let entity_refs: Option<Vec<String>> = entity_refs
            .map(|serialized| serde_json::from_str(&serialized))
            .transpose()
            .map_err(|error| {
                StorageError::Invalid(format!(
                    "invalid entity-reference metadata during conversion: {error}"
                ))
            })?;
        let value = custom_field_value_from_columns(
            field_type,
            (
                text,
                integer,
                decimal,
                boolean,
                entity_ref,
                entity_refs
                    .map(|references| serde_json::to_string(&references))
                    .transpose()
                    .map_err(|error| {
                        StorageError::Invalid(format!(
                            "could not encode entity-reference metadata during conversion: {error}"
                        ))
                    })?,
            ),
        )?;
        let (text, integer, decimal, boolean, entity_ref, _) = custom_field_value_columns(&value)?;
        match &value {
            FieldValue::EntityRefs(references) => {
                tx.execute(
                    "INSERT INTO custom_field_value(scene_id,field_id) VALUES(?1,?2)",
                    params![id, field_id],
                )?;
                let kind = reference_kind.as_deref().ok_or_else(|| {
                    StorageError::Invalid(format!(
                        "custom field ‘{field_id}’ has no entity-reference kind"
                    ))
                })?;
                for (ordinal, target) in references.iter().enumerate() {
                    validate_entity_ref(tx, Some(kind), target)?;
                    insert_ref(tx, scene, field, ordinal as i64, kind, target)?;
                }
            }
            _ => {
                tx.execute(
                    "INSERT INTO custom_field_value(scene_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref) VALUES(?1,?2,?3,?4,?5,?6,?7)",
                    params![id, field_id, text, integer, decimal, boolean, entity_ref],
                )?;
                if let FieldValue::EntityRef(target) = &value {
                    let kind = reference_kind.as_deref().ok_or_else(|| {
                        StorageError::Invalid(format!(
                            "custom field ‘{field_id}’ has no entity-reference kind"
                        ))
                    })?;
                    validate_entity_ref(tx, Some(kind), target)?;
                    insert_ref(tx, scene, field, 0, kind, target)?;
                }
            }
        }
    }
    tx.execute(
        "DELETE FROM custom_field_owner_value WHERE owner_kind=?1 AND owner_id=?2",
        params![source_kind, id],
    )?;
    Ok(())
}

/// Copy a Scene's custom fields into the structural owner-value store when its
/// identity becomes a Chapter. Retain the Scene rows as archived recovery data;
/// a later conversion back to Scene replaces them from the active Chapter.
fn transfer_scene_metadata_to_structural(
    tx: &rusqlite::Transaction<'_>,
    id: &str,
    target_kind: &str,
) -> Result<()> {
    tx.execute(
        "INSERT OR IGNORE INTO custom_field_applicability(field_id,owner_kind)
         SELECT field_id,?2 FROM custom_field_value WHERE scene_id=?1",
        params![id, target_kind],
    )?;
    tx.execute(
        "DELETE FROM custom_field_owner_value WHERE owner_kind=?2 AND owner_id=?1",
        params![id, target_kind],
    )?;
    let scene_rows = {
        let mut query = tx.prepare(
            "SELECT v.field_id,d.field_type,d.reference_kind,v.text_value,v.integer_value,
                    v.decimal_value,v.boolean_value,v.entity_ref
             FROM custom_field_value v JOIN custom_field_definition d ON d.id=v.field_id
             WHERE v.scene_id=?1 ORDER BY v.field_id",
        )?;
        query
            .query_map([id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<bool>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?
    };
    for (field_id, field_type, reference_kind, text, integer, decimal, boolean, entity_ref) in
        scene_rows
    {
        let field = field_id
            .parse::<uuid::Uuid>()
            .map(FieldId)
            .map_err(|error| {
                StorageError::Invalid(format!(
                    "invalid custom field identity during conversion: {error}"
                ))
            })?;
        let field_type = parse_field_type(&field_type)?;
        let entity_refs = if field_type == FieldType::EntityRefs {
            let mut refs = tx.prepare(
                "SELECT target_id FROM custom_field_entity_ref WHERE scene_id=?1 AND field_id=?2 ORDER BY ordinal",
            )?;
            let targets = refs
                .query_map(params![id, field_id], |row| row.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?;
            Some(
                serde_json::to_string(&targets)
                    .map_err(|error| StorageError::Invalid(error.to_string()))?,
            )
        } else {
            None
        };
        let value = custom_field_value_from_columns(
            field_type,
            (text, integer, decimal, boolean, entity_ref, entity_refs),
        )?;
        let (text, integer, decimal, boolean, entity_ref, entity_refs) =
            custom_field_value_columns(&value)?;
        if let Some(kind) = reference_kind.as_deref() {
            match &value {
                FieldValue::EntityRef(target) => validate_entity_ref(tx, Some(kind), target)?,
                FieldValue::EntityRefs(targets) => {
                    for target in targets {
                        validate_entity_ref(tx, Some(kind), target)?;
                    }
                }
                _ => {}
            }
        }
        tx.execute(
            "INSERT INTO custom_field_owner_value(owner_kind,owner_id,field_id,text_value,integer_value,decimal_value,boolean_value,entity_ref,entity_refs) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![target_kind, id, field_id, text, integer, decimal, boolean, entity_ref, entity_refs],
        )?;
        let _ = field; // Parsed above to reject corrupt identities before commit.
    }
    // Scene identity rows use normalized references. Verify those targets
    // against their declared type before the active owner changes.
    let references = {
        let mut query = tx.prepare(
            "SELECT r.field_id,d.reference_kind,r.target_id
             FROM custom_field_entity_ref r JOIN custom_field_definition d ON d.id=r.field_id
             WHERE r.scene_id=?1 ORDER BY r.field_id,r.ordinal",
        )?;
        query
            .query_map([id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?
    };
    for (field_id, kind, target) in references {
        let kind = kind.as_deref().ok_or_else(|| {
            StorageError::Invalid(format!(
                "custom field ‘{field_id}’ has no entity-reference kind"
            ))
        })?;
        validate_entity_ref(tx, Some(kind), &target)?;
    }
    Ok(())
}

/// Convert leaf structural items to Scenes without flattening or discarding
/// subordinate items. `only_node` is used by a direct author conversion;
/// `None` is used when a parent conversion transforms all eligible Chapters.
fn convert_leaf_structural_items_to_scenes(
    tx: &rusqlite::Transaction<'_>,
    parent: Option<NodeId>,
    source_kind: &str,
    only_node: Option<NodeId>,
    project_root: &Path,
) -> Result<()> {
    type Child = (String, String, i64, Option<u64>, String, String, String);
    let children = {
        let mut query = tx.prepare(
            "SELECT id,title,position,target_words,word_budget_mode,synopsis,created_at
             FROM structural_node WHERE parent_id IS ?1 AND archived=0 AND kind=?2
               AND (?3 IS NULL OR id=?3)
             ORDER BY position",
        )?;
        query
            .query_map(
                params![
                    parent.map(|id| id.to_string()),
                    source_kind,
                    only_node.map(|id| id.to_string())
                ],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                    ))
                },
            )?
            .collect::<std::result::Result<Vec<Child>, _>>()?
    };
    for (id, title, position, target_words, budget_mode, synopsis, created_at) in children {
        let descendants: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM structural_node WHERE (parent_id=?1 OR parent_scene_id=?1) AND archived=0)
             OR EXISTS(SELECT 1 FROM scene_placement WHERE chapter_id=?1 OR parent_scene_id=?1)",
            [&id],
            |row| row.get(0),
        )?;
        if descendants {
            return Err(StorageError::Invalid(format!(
                "{source_kind} ‘{title}’ has child outline items and cannot become a leaf Scene; no changes made"
            )));
        }
        let pending_writes: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM content_unit_write_journal WHERE content_unit_id IN
               (SELECT id FROM content_unit WHERE parent_node_id=?1))",
            [&id],
            |row| row.get(0),
        )?;
        if pending_writes {
            return Err(StorageError::Invalid(format!(
                "Chapter ‘{title}’ has an unfinished manuscript save; no changes made"
            )));
        }
        let body: Option<(String, String, u64, u64, i64, String, String)> = tx
            .query_row(
                "SELECT unit.id,unit.relative_path,unit.byte_length,unit.generation,unit.word_count,unit.sha256,COALESCE(search.content,'')
                 FROM content_unit unit LEFT JOIN content_unit_search_content search ON search.content_unit_id=unit.id
                 WHERE unit.parent_node_id=?1 AND unit.kind=?2 AND unit.archived=0",
                params![id, if source_kind == "section" { "section_body" } else { "chapter_body" }],
                |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?,row.get(5)?,row.get(6)?)),
            )
            .optional()?;
        let body_excluded = if let Some((body_id, ..)) = &body {
            tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM content_unit_exclusion WHERE content_unit_id=?1)",
                [body_id],
                |row| row.get::<_, bool>(0),
            )?
        } else {
            false
        };
        let scene_exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1)",
            [&id],
            |row| row.get(0),
        )?;
        if scene_exists {
            let active: bool =
                tx.query_row("SELECT archived=0 FROM scene WHERE id=?1", [&id], |row| {
                    row.get(0)
                })?;
            if active {
                return Err(StorageError::Invalid(format!(
                    "{source_kind} ‘{title}’ identity is already used by an active Scene; no changes made"
                )));
            }
        }

        let existing_content: Option<(String, String, u64, u64)> = tx.query_row(
            "SELECT relative_path,sha256,byte_length,generation FROM scene_content WHERE scene_id=?1",
            [&id],
            |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?)),
            ).optional()?;
        let (relative_path, hash, byte_length, generation) = if let Some((
            _,
            path,
            length,
            generation,
            _,
            hash,
            _,
        )) = &body
        {
            (path.clone(), hash.clone(), *length, *generation)
        } else if let Some(content) = &existing_content {
            content.clone()
        } else {
            let relative = format!("manuscript/{id}.md");
            let absolute = project_root.join(&relative);
            if absolute.exists() {
                return Err(StorageError::Conflict(format!(
                    "untracked manuscript file exists for {source_kind} ‘{title}’; no changes made"
                )));
            }
            atomic_write(&absolute, b"")?;
            (relative, hash_bytes(b""), 0, 0)
        };

        if let Some((body_id, ..)) = &body {
            tx.execute("DELETE FROM content_unit WHERE id=?1", [body_id])?;
        }
        tx.execute("DELETE FROM structural_node WHERE id=?1", [&id])?;
        if scene_exists {
            tx.execute(
                "UPDATE scene SET title=?2,synopsis=?3,target_words=?4,word_budget_mode=?5,archived=0,updated_at=?6 WHERE id=?1",
                params![id,title,synopsis,target_words,budget_mode,now()],
            )?;
        } else {
            tx.execute(
                "INSERT INTO scene(id,title,synopsis,target_words,word_budget_mode,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?6)",
                params![id,title,synopsis,target_words,budget_mode,created_at],
            )?;
        }
        tx.execute(
            "INSERT INTO scene_content(scene_id,relative_path,sha256,byte_length,generation)
             VALUES(?1,?2,?3,?4,?5) ON CONFLICT(scene_id) DO UPDATE SET relative_path=excluded.relative_path,sha256=excluded.sha256,byte_length=excluded.byte_length,generation=excluded.generation",
            params![id,relative_path,hash,byte_length,generation],
        )?;
        if body.is_some() {
            tx.execute("DELETE FROM scene_exclusion WHERE scene_id=?1", [&id])?;
            if body_excluded {
                tx.execute(
                    "INSERT INTO scene_exclusion(scene_id,excluded_at) VALUES(?1,?2)",
                    params![id, now()],
                )?;
            }
        }
        transfer_structural_metadata_to_scene(tx, &id, source_kind)?;
        tx.execute(
            "INSERT INTO scene_placement(scene_id,chapter_id,parent_scene_id,position) VALUES(?1,?2,NULL,?3)",
            params![id,parent.map(|parent| parent.to_string()),position],
        )?;
    }
    Ok(())
}

type StructuralConversionOutlineItem = (String, String, String, i64);

fn structural_conversion_scope_items(
    tx: &rusqlite::Transaction<'_>,
    parent: Option<NodeId>,
) -> Result<Vec<StructuralConversionOutlineItem>> {
    let mut statement = tx.prepare(
        "SELECT item_kind,item_id,kind,position FROM (
           SELECT 'structural' AS item_kind,id AS item_id,kind,position
             FROM structural_node WHERE parent_id IS ?1 AND archived=0
           UNION ALL
           SELECT 'scene' AS item_kind,placement.scene_id AS item_id,'scene' AS kind,placement.position
             FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id
            WHERE placement.chapter_id IS ?1 AND placement.parent_scene_id IS NULL AND scene.archived=0
         ) ORDER BY position,item_kind,item_id",
    )?;
    Ok(statement
        .query_map([parent.map(|id| id.to_string())], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<std::result::Result<_, _>>()?)
}

struct DirectConversionRecord<'a> {
    operation_id: Uuid,
    root: NodeId,
    source: &'a str,
    target: &'a str,
    parent: Option<NodeId>,
    before: Vec<StructuralConversionOutlineItem>,
    source_unplaced_position: Option<i64>,
}

fn record_direct_conversion(
    tx: &rusqlite::Transaction<'_>,
    record: DirectConversionRecord<'_>,
) -> Result<()> {
    tx.execute(
        "INSERT INTO structural_conversion_operation(id,root_node_id,source_kind,target_kind,scope_parent_id,source_unplaced_position,created_at)
         VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![record.operation_id.to_string(), record.root.to_string(), record.source, record.target, record.parent.map(|id| id.to_string()), record.source_unplaced_position, now()],
    )?;
    let after = structural_conversion_scope_items(tx, record.parent)?;
    for (side, items) in [("before", record.before), ("after", after)] {
        for (item_kind, item_id, kind, position) in items {
            tx.execute(
                "INSERT INTO structural_conversion_outline_item(operation_id,side,item_kind,item_id,kind,position)
                 VALUES(?1,?2,?3,?4,?5,?6)",
                params![record.operation_id.to_string(), side, item_kind, item_id, kind, position],
            )?;
        }
    }
    Ok(())
}

fn structural_conversion_outline_items(
    tx: &rusqlite::Transaction<'_>,
    parent: NodeId,
) -> Result<Vec<StructuralConversionOutlineItem>> {
    let mut statement = tx.prepare(
        "SELECT item_kind,item_id,kind,position FROM (
           SELECT 'structural' AS item_kind,id AS item_id,kind,position
             FROM structural_node WHERE parent_id=?1 AND archived=0
           UNION ALL
           SELECT 'scene' AS item_kind,placement.scene_id AS item_id,'scene' AS kind,placement.position
             FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id
            WHERE placement.chapter_id=?1 AND placement.parent_scene_id IS NULL AND scene.archived=0
         ) ORDER BY position,item_kind,item_id",
    )?;
    Ok(statement
        .query_map([parent.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<std::result::Result<_, _>>()?)
}

fn validate_structural_conversion_outline_state(
    tx: &rusqlite::Transaction<'_>,
    operation_id: Uuid,
    side: &str,
    parent: NodeId,
) -> Result<()> {
    let expected: Vec<StructuralConversionOutlineItem> = {
        let mut statement = tx.prepare(
            "SELECT item_kind,item_id,kind,position FROM structural_conversion_outline_item
             WHERE operation_id=?1 AND side=?2 ORDER BY position,item_kind,item_id",
        )?;
        statement
            .query_map(params![operation_id.to_string(), side], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<std::result::Result<_, _>>()?
    };
    let actual = structural_conversion_outline_items(tx, parent)?;
    if actual != expected {
        return Err(StorageError::RecoveryConflict(format!(
            "the {side} Outline structure changed after this type conversion; no undo or redo was applied"
        )));
    }
    Ok(())
}

fn validate_direct_conversion_outline_state(
    tx: &rusqlite::Transaction<'_>,
    operation_id: Uuid,
    side: &str,
    parent: Option<NodeId>,
) -> Result<()> {
    let expected: Vec<StructuralConversionOutlineItem> = {
        let mut statement = tx.prepare(
            "SELECT item_kind,item_id,kind,position FROM structural_conversion_outline_item
             WHERE operation_id=?1 AND side=?2 ORDER BY position,item_kind,item_id",
        )?;
        statement
            .query_map(params![operation_id.to_string(), side], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?
            .collect::<std::result::Result<_, _>>()?
    };
    let actual = structural_conversion_scope_items(tx, parent)?;
    if actual != expected {
        return Err(StorageError::RecoveryConflict(format!(
            "the {side} Outline siblings changed after this direct type conversion; no undo or redo was applied"
        )));
    }
    Ok(())
}

fn direct_conversion_saved_position(
    tx: &rusqlite::Transaction<'_>,
    operation_id: Uuid,
    side: &str,
    item_kind: &str,
    item_id: NodeId,
) -> Result<i64> {
    tx.query_row(
        "SELECT position FROM structural_conversion_outline_item
         WHERE operation_id=?1 AND side=?2 AND item_kind=?3 AND item_id=?4",
        params![
            operation_id.to_string(),
            side,
            item_kind,
            item_id.to_string()
        ],
        |row| row.get(0),
    )
    .map_err(StorageError::from)
}

/// Convert direct Scenes to structural Chapters when a Chapter becomes a
/// Section. Scene history and narrative associations remain in the archived
/// scene row with the same stable UUID. Its file becomes the Chapter prose
/// buffer; reverse conversion restores the original scene row and associations.
fn convert_direct_scenes_to_structural_children(
    tx: &rusqlite::Transaction<'_>,
    parent: Option<NodeId>,
    target_kind: NodeKind,
    only_scene: Option<SceneId>,
    project_root: &Path,
) -> Result<()> {
    type Child = (
        String,
        String,
        String,
        Option<u64>,
        String,
        String,
        String,
        i64,
        String,
        String,
        u64,
        u64,
        i64,
        String,
    );
    let children = {
        let mut query = tx.prepare(
            "SELECT scene.id,scene.title,scene.synopsis,scene.target_words,scene.word_budget_mode,scene.created_at,scene.updated_at,placement.position,content.relative_path,content.sha256,content.byte_length,content.generation,scene.archived,COALESCE(search.content,'')
             FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id JOIN scene_content content ON content.scene_id=scene.id LEFT JOIN scene_search_content search ON search.scene_id=scene.id
             WHERE placement.chapter_id IS ?1 AND placement.parent_scene_id IS NULL AND scene.archived=0
               AND (?2 IS NULL OR scene.id=?2) ORDER BY placement.position",
        )?;
        query
            .query_map(
                params![
                    parent.map(|id| id.to_string()),
                    only_scene.map(|id| id.to_string())
                ],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                        row.get(9)?,
                        row.get(10)?,
                        row.get(11)?,
                        row.get(12)?,
                        row.get(13)?,
                    ))
                },
            )?
            .collect::<std::result::Result<Vec<Child>, _>>()?
    };
    let policy: String = tx.query_row(
        "SELECT word_count_policy FROM project WHERE singleton=1",
        [],
        |row| row.get(0),
    )?;
    let policy = WordCountPolicy::parse(&policy)
        .ok_or_else(|| StorageError::Invalid("invalid project word count policy".into()))?;
    for (
        id,
        title,
        synopsis,
        target_words,
        budget_mode,
        created_at,
        updated_at,
        position,
        path,
        hash,
        length,
        generation,
        _archived,
        search_content,
    ) in children
    {
        let pending_writes: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM write_journal WHERE scene_id=?1)",
            [&id],
            |row| row.get(0),
        )?;
        if pending_writes {
            return Err(StorageError::Invalid(format!(
                "Scene ‘{title}’ has an unfinished manuscript save; no changes made"
            )));
        }
        let scene_excluded: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM scene_exclusion WHERE scene_id=?1)",
            [&id],
            |row| row.get(0),
        )?;
        let staged_position: i64 = tx.query_row(
            "SELECT COALESCE(MAX(position),0)+100 FROM structural_node WHERE parent_id IS ?1",
            [parent.map(|id| id.to_string())],
            |row| row.get(0),
        )?;
        tx.execute("DELETE FROM scene_placement WHERE scene_id=?1", [&id])?;
        tx.execute(
            "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,position,target_words,word_budget_mode,synopsis,created_at,updated_at)
             VALUES(?1,?2,NULL,?3,?4,?5,?6,?7,?8,?9,?10)",
            params![id,parent.map(|id| id.to_string()),target_kind.as_str(),title,staged_position,target_words,budget_mode,synopsis,created_at,updated_at],
        )?;
        // A Scene may have legacy recursive children. Preserve their identity
        // and order under the newly structural Chapter rather than discarding
        // them; scenes themselves remain leaf items in the Beta 1 model.
        tx.execute(
            "UPDATE structural_node SET parent_id=?2,parent_scene_id=NULL WHERE parent_scene_id=?1",
            params![id, id],
        )?;
        tx.execute("UPDATE scene_placement SET chapter_id=?2,parent_scene_id=NULL WHERE parent_scene_id=?1", params![id,id])?;
        tx.execute(
            "UPDATE scene SET archived=1,updated_at=?2 WHERE id=?1",
            params![id, now()],
        )?;
        transfer_scene_metadata_to_structural(tx, &id, target_kind.as_str())?;
        let file_path = project_root.join(&path);
        let manuscript = fs::read_to_string(&file_path).map_err(|error| {
            StorageError::Conflict(format!(
                "cannot convert Scene ‘{title}’ because its manuscript is unavailable: {error}"
            ))
        })?;
        let byte_length = length;
        let word_count = count_words_with_policy(&manuscript, policy);
        tx.execute(
            "INSERT INTO content_unit(id,kind,title,parent_node_id,position,target_words,relative_path,sha256,byte_length,word_count,generation,created_at,updated_at)
             VALUES(?1,?2,?3,?1,0,NULL,?4,?5,?6,?7,?8,?9,?10)",
            params![id,if target_kind == NodeKind::Section { "section_body" } else { "chapter_body" },title,path,hash,byte_length,word_count,generation,created_at,updated_at],
        )?;
        tx.execute(
            "INSERT INTO content_unit_search_content(content_unit_id,content) VALUES(?1,?2)",
            params![id, search_content],
        )?;
        if scene_excluded {
            tx.execute(
                "INSERT INTO content_unit_exclusion(content_unit_id,excluded_at) VALUES(?1,?2)",
                params![id, now()],
            )?;
        }
        tx.execute(
            "UPDATE structural_node SET position=?2 WHERE id=?1",
            params![id, position],
        )?;
    }
    Ok(())
}
