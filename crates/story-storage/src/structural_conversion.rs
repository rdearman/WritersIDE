//! Atomic structural item conversion and conversion-history operations.

use super::{
    DirectConversionRecord, ObservedTransaction, ProjectStore, Result, StorageError,
    convert_direct_scenes_to_structural_children, convert_leaf_structural_items_to_scenes,
    direct_conversion_saved_position, now, record_direct_conversion,
    structural_conversion_outline_items, structural_conversion_scope_items,
    validate_direct_conversion_outline_state, validate_structural_conversion_outline_state,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::path::Path;
use story_core::{NodeId, NodeKind, SceneId};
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
