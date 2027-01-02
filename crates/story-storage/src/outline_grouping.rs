//! Atomic grouping, ungrouping, and history for mixed outline selections.

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use story_core::{NodeId, SceneId, WordBudgetOwner};
use uuid::Uuid;

use super::outline_budgets::{recalculate_word_budget_tree, word_budget_owner_for_parent_id};
use super::outline_order::{
    MixedOutlineItem, query_mixed_outline_siblings, stage_mixed_outline_siblings,
    write_mixed_outline_order,
};
use super::{
    ObservedTransaction, OutlineItemIdentity, ProjectStore, Result, StorageError,
    insert_structural_custom_field_defaults, now,
};

impl ProjectStore {
    /// Wrap selected direct siblings in one Group while retaining every
    /// selected item's stable identity and mixed Scene/structural ordering.
    /// The complete transformation and its guarded Undo/Redo record are one
    /// SQLite transaction.
    pub fn group_outline_items(
        &mut self,
        title: &str,
        selection: &[OutlineItemIdentity],
    ) -> Result<(Uuid, NodeId)> {
        let title = title.trim();
        if title.is_empty() || title.len() > 512 || title.contains('\0') {
            return Err(StorageError::Invalid(
                "Group title must contain 1–512 characters".into(),
            ));
        }
        if selection.len() < 2 {
            return Err(StorageError::Invalid(
                "select at least two Outline siblings to group".into(),
            ));
        }
        let mut selected = std::collections::HashSet::with_capacity(selection.len());
        for identity in selection {
            let item = match identity {
                OutlineItemIdentity::Structural(id) => MixedOutlineItem::Structural(id.to_string()),
                OutlineItemIdentity::Scene(id) => MixedOutlineItem::Scene(id.to_string()),
            };
            if !selected.insert(item) {
                return Err(StorageError::Invalid(
                    "the same Outline item is selected more than once".into(),
                ));
            }
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let parent_key: Option<String> = match selection[0] {
            OutlineItemIdentity::Structural(id) => tx
                .query_row(
                    "SELECT CASE WHEN parent_scene_id IS NOT NULL THEN 'scene:'||parent_scene_id ELSE parent_id END FROM structural_node WHERE id=?1 AND archived=0",
                    [id.to_string()],
                    |row| row.get(0),
                )
                .optional()?
                .ok_or_else(|| StorageError::NotFound(id.to_string()))?,
            OutlineItemIdentity::Scene(id) => tx
                .query_row(
                    "SELECT CASE WHEN parent_scene_id IS NOT NULL THEN 'scene:'||parent_scene_id ELSE chapter_id END FROM scene_placement WHERE scene_id=?1 AND EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                    [id.to_string()],
                    |row| row.get(0),
                )
                .optional()?
                .ok_or_else(|| StorageError::NotFound(id.to_string()))?,
        };
        for identity in selection.iter().skip(1) {
            let item_parent: Option<String> = match identity {
                OutlineItemIdentity::Structural(id) => tx
                    .query_row(
                        "SELECT CASE WHEN parent_scene_id IS NOT NULL THEN 'scene:'||parent_scene_id ELSE parent_id END FROM structural_node WHERE id=?1 AND archived=0",
                        [id.to_string()],
                        |row| row.get(0),
                    )
                    .optional()?
                    .ok_or_else(|| StorageError::NotFound(id.to_string()))?,
                OutlineItemIdentity::Scene(id) => tx
                    .query_row(
                        "SELECT CASE WHEN parent_scene_id IS NOT NULL THEN 'scene:'||parent_scene_id ELSE chapter_id END FROM scene_placement WHERE scene_id=?1 AND EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                        [id.to_string()],
                        |row| row.get(0),
                    )
                    .optional()?
                    .ok_or_else(|| StorageError::NotFound(id.to_string()))?,
            };
            if item_parent != parent_key {
                return Err(StorageError::Invalid(
                    "grouped Outline items must be siblings under the same parent".into(),
                ));
            }
        }
        let before = query_mixed_outline_siblings(&tx, parent_key.as_deref())?;
        if selected.iter().any(|item| !before.contains(item)) {
            return Err(StorageError::RecoveryConflict(
                "a selected Outline item is no longer a direct sibling".into(),
            ));
        }
        let group_position = before
            .iter()
            .position(|item| selected.contains(item))
            .ok_or_else(|| StorageError::Invalid("no selected Outline siblings found".into()))?;
        let members = before
            .iter()
            .filter(|item| selected.contains(*item))
            .cloned()
            .collect::<Vec<_>>();
        let mut after = before
            .iter()
            .filter(|item| !selected.contains(*item))
            .cloned()
            .collect::<Vec<_>>();

        let parent_id = parent_key
            .as_deref()
            .filter(|key| !key.starts_with("scene:"))
            .map(|key| key.parse::<Uuid>().map(NodeId))
            .transpose()
            .map_err(|error| StorageError::Invalid(error.to_string()))?;
        let parent_scene_id = parent_key
            .as_deref()
            .and_then(|key| key.strip_prefix("scene:"))
            .map(|key| key.parse::<Uuid>().map(SceneId))
            .transpose()
            .map_err(|error| StorageError::Invalid(error.to_string()))?;
        if parent_scene_id.is_some_and(|id| {
            !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM scene WHERE id=?1 AND archived=0)",
                [id.to_string()],
                |row| row.get::<_, bool>(0),
            )
            .unwrap_or(false)
        }) {
            return Err(StorageError::NotFound("active Scene parent".into()));
        }

        let staging = stage_mixed_outline_siblings(&tx, parent_key.as_deref())?;
        let group_id = NodeId::new();
        let timestamp = now();
        tx.execute(
            "INSERT INTO structural_node(id,parent_id,parent_scene_id,kind,title,position,created_at,updated_at) VALUES(?1,?2,?3,'group',?4,?5,?6,?6)",
            params![group_id.to_string(), parent_id.map(|id| id.to_string()), parent_scene_id.map(|id| id.to_string()), title, staging.saturating_add(1), timestamp],
        )?;
        insert_structural_custom_field_defaults(&tx, group_id, "group")?;
        after.insert(
            group_position,
            MixedOutlineItem::Structural(group_id.to_string()),
        );
        write_mixed_outline_order(&tx, Some(&group_id.to_string()), &members)?;
        write_mixed_outline_order(&tx, parent_key.as_deref(), &after)?;

        let operation_id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO outline_group_operation(id,operation_type,group_node_id,parent_key,group_position,created_at) VALUES(?1,'group',?2,?3,?4,?5)",
            params![operation_id.to_string(), group_id.to_string(), parent_key.as_deref().unwrap_or("book"), group_position as i64, now()],
        )?;
        for (position, item) in before.iter().enumerate() {
            let is_selected = selected.contains(item);
            let (kind, item_id) = match item {
                MixedOutlineItem::Structural(id) => ("structural", id),
                MixedOutlineItem::Scene(id) => ("scene", id),
            };
            let nested_position = is_selected.then(|| {
                members
                    .iter()
                    .position(|member| member == item)
                    .unwrap_or(0) as i64
            });
            tx.execute(
                "INSERT INTO outline_group_operation_item(operation_id,item_kind,item_id,before_position,selected,group_position) VALUES(?1,?2,?3,?4,?5,?6)",
                params![operation_id.to_string(), kind, item_id, position as i64, is_selected, nested_position],
            )?;
        }
        for (position, item) in members.iter().enumerate() {
            let (kind, item_id) = match item {
                MixedOutlineItem::Structural(id) => ("structural", id),
                MixedOutlineItem::Scene(id) => ("scene", id),
            };
            tx.execute(
                "INSERT INTO outline_group_operation_member(operation_id,item_kind,item_id,group_position) VALUES(?1,?2,?3,?4)",
                params![operation_id.to_string(), kind, item_id, position as i64],
            )?;
        }
        tx.execute(
            "INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('group',?1)",
            [operation_id.to_string()],
        )?;
        let mut owners = vec![word_budget_owner_for_parent_id(&tx, parent_key.as_deref())?];
        owners.push(WordBudgetOwner::Section(group_id));
        for owner in owners {
            recalculate_word_budget_tree(&tx, owner)?;
        }
        tx.commit()?;
        Ok((operation_id, group_id))
    }

    /// Remove an active Group wrapper while preserving its children as
    /// siblings at the wrapper's former position. Groups that own prose are
    /// rejected so ungrouping cannot hide or detach that prose. Child IDs,
    /// content, metadata and associations are untouched.
    pub fn ungroup_outline_group(&mut self, group_id: NodeId) -> Result<Uuid> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (kind, archived, parent_key): (String, bool, Option<String>) = tx
            .query_row(
                "SELECT kind,archived,CASE WHEN parent_scene_id IS NOT NULL THEN 'scene:'||parent_scene_id ELSE parent_id END FROM structural_node WHERE id=?1",
                [group_id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(group_id.to_string()))?;
        if kind != "group" || archived {
            return Err(StorageError::Invalid(
                "select an active Group to ungroup".into(),
            ));
        }
        let owns_prose: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM content_unit WHERE parent_node_id=?1 AND archived=0)",
            [group_id.to_string()],
            |row| row.get(0),
        )?;
        if owns_prose {
            return Err(StorageError::Invalid(
                "this Group owns manuscript prose; move that prose before ungrouping".into(),
            ));
        }
        let children = query_mixed_outline_siblings(&tx, Some(&group_id.to_string()))?;
        if children.is_empty() {
            return Err(StorageError::Invalid(
                "an empty Group cannot be ungrouped".into(),
            ));
        }
        let parent = parent_key.as_deref();
        let before = query_mixed_outline_siblings(&tx, parent)?;
        let group_item = MixedOutlineItem::Structural(group_id.to_string());
        let group_position = before
            .iter()
            .position(|item| item == &group_item)
            .ok_or_else(|| {
                StorageError::RecoveryConflict("Group is missing from its parent order".into())
            })?;
        let mut after = before.clone();
        after.remove(group_position);
        after.splice(group_position..group_position, children.iter().cloned());
        stage_mixed_outline_siblings(&tx, parent)?;
        stage_mixed_outline_siblings(&tx, Some(&group_id.to_string()))?;
        write_mixed_outline_order(&tx, parent, &after)?;
        tx.execute(
            "UPDATE structural_node SET archived=1,updated_at=?2 WHERE id=?1",
            params![group_id.to_string(), now()],
        )?;

        let operation_id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO outline_group_operation(id,operation_type,group_node_id,parent_key,group_position,created_at) VALUES(?1,'ungroup',?2,?3,?4,?5)",
            params![operation_id.to_string(), group_id.to_string(), parent.unwrap_or("book"), group_position as i64, now()],
        )?;
        for (position, item) in before.iter().enumerate() {
            let child_position = children.iter().position(|child| child == item);
            let (kind, item_id) = match item {
                MixedOutlineItem::Structural(id) => ("structural", id),
                MixedOutlineItem::Scene(id) => ("scene", id),
            };
            tx.execute(
                "INSERT INTO outline_group_operation_item(operation_id,item_kind,item_id,before_position,selected,group_position) VALUES(?1,?2,?3,?4,?5,?6)",
                params![operation_id.to_string(), kind, item_id, position as i64, child_position.is_some(), child_position.map(|position| position as i64)],
            )?;
        }
        for (position, item) in children.iter().enumerate() {
            let (kind, item_id) = match item {
                MixedOutlineItem::Structural(id) => ("structural", id),
                MixedOutlineItem::Scene(id) => ("scene", id),
            };
            tx.execute(
                "INSERT INTO outline_group_operation_member(operation_id,item_kind,item_id,group_position) VALUES(?1,?2,?3,?4)",
                params![operation_id.to_string(), kind, item_id, position as i64],
            )?;
        }
        tx.execute(
            "INSERT INTO structural_history_order(operation_kind,operation_id) VALUES('group',?1)",
            [operation_id.to_string()],
        )?;
        recalculate_word_budget_tree(&tx, word_budget_owner_for_parent_id(&tx, parent)?)?;
        tx.commit()?;
        Ok(operation_id)
    }

    pub fn latest_outline_group(&self, undone: bool) -> Result<Option<(Uuid, NodeId)>> {
        let record: Option<(String, String)> = self.conn.query_row(
            "SELECT operation.id,operation.group_node_id FROM outline_group_operation operation
             JOIN structural_history_order history ON history.operation_kind='group' AND history.operation_id=operation.id
             WHERE (operation.undone_at IS NOT NULL)=?1
               AND history.sequence=(SELECT MAX(sequence) FROM structural_history_order)
             ORDER BY operation.rowid DESC LIMIT 1",
            [undone],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?;
        record
            .map(|(operation, group)| {
                Ok((
                    Uuid::parse_str(&operation)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    NodeId(
                        Uuid::parse_str(&group)
                            .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    ),
                ))
            })
            .transpose()
    }

    pub fn undo_outline_group(&mut self, operation_id: Uuid) -> Result<NodeId> {
        self.apply_outline_group_history(operation_id, false)
    }

    pub fn redo_outline_group(&mut self, operation_id: Uuid) -> Result<NodeId> {
        self.apply_outline_group_history(operation_id, true)
    }

    fn apply_outline_group_history(&mut self, operation_id: Uuid, redo: bool) -> Result<NodeId> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (operation_type, group_text, parent_key, group_position, undone_at): (String, String, String, i64, Option<String>) = tx
            .query_row(
                "SELECT operation_type,group_node_id,parent_key,group_position,undone_at FROM outline_group_operation WHERE id=?1",
                [operation_id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("Outline group operation {operation_id}")))?;
        if undone_at.is_some() != redo {
            return Err(StorageError::Invalid(if redo {
                "this Outline grouping is not currently undone".into()
            } else {
                "this Outline grouping is already undone".into()
            }));
        }
        let latest: Option<(String, String)> = tx.query_row(
            "SELECT operation_kind,operation_id FROM structural_history_order ORDER BY sequence DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?;
        if latest.as_ref() != Some(&("group".to_owned(), operation_id.to_string())) {
            return Err(StorageError::RecoveryConflict(
                "a newer structural operation prevents safe group Undo/Redo".into(),
            ));
        }
        let group_id = NodeId(
            Uuid::parse_str(&group_text)
                .map_err(|error| StorageError::Invalid(error.to_string()))?,
        );
        let parent = (parent_key != "book").then_some(parent_key.as_str());
        let group_parent_key = Some(group_text.as_str());
        let current_group_active = if operation_type == "group" {
            !redo
        } else {
            redo
        };
        let group_kind: Option<(String, bool)> = tx
            .query_row(
                "SELECT kind,archived FROM structural_node WHERE id=?1",
                [group_text.as_str()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let group_active = if operation_type == "group" {
            redo
        } else {
            !redo
        };
        if group_kind != Some(("group".to_owned(), !current_group_active)) {
            return Err(StorageError::RecoveryConflict(
                "the Group changed type or active state since grouping".into(),
            ));
        }
        let mut items_statement = tx.prepare(
            "SELECT item_kind,item_id,before_position,selected,group_position FROM outline_group_operation_item WHERE operation_id=?1 ORDER BY before_position",
        )?;
        let rows = items_statement
            .query_map([operation_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, bool>(3)?,
                    row.get::<_, Option<i64>>(4)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        drop(items_statement);
        if rows.is_empty() {
            return Err(StorageError::RecoveryConflict(
                "Outline grouping history is empty".into(),
            ));
        }
        let to_item = |kind: &str, id: &str| -> Result<MixedOutlineItem> {
            match kind {
                "structural" => Ok(MixedOutlineItem::Structural(id.to_owned())),
                "scene" => Ok(MixedOutlineItem::Scene(id.to_owned())),
                _ => Err(StorageError::RecoveryConflict(
                    "invalid Outline group history item".into(),
                )),
            }
        };
        let before = rows
            .iter()
            .map(|(kind, id, _, _, _)| to_item(kind, id))
            .collect::<Result<Vec<_>>>()?;
        let selected = {
            let mut statement = tx.prepare(
                "SELECT item_kind,item_id FROM outline_group_operation_member WHERE operation_id=?1 ORDER BY group_position",
            )?;
            let rows = statement.query_map([operation_id.to_string()], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            let mut items = Vec::new();
            for row in rows {
                let (kind, id) = row?;
                items.push(to_item(&kind, &id)?);
            }
            items
        };
        if selected.len() < 2 {
            return Err(StorageError::RecoveryConflict(
                "Outline grouping has fewer than two members".into(),
            ));
        }
        let position = usize::try_from(group_position)
            .map_err(|error| StorageError::Invalid(error.to_string()))?;
        let after = if operation_type == "group" {
            let mut after = before
                .iter()
                .filter(|item| !selected.contains(item))
                .cloned()
                .collect::<Vec<_>>();
            after.insert(position, MixedOutlineItem::Structural(group_text.clone()));
            after
        } else {
            let mut after = before.clone();
            let group_item = MixedOutlineItem::Structural(group_text.clone());
            if after.get(position) != Some(&group_item) {
                return Err(StorageError::RecoveryConflict(
                    "Group position changed since ungrouping".into(),
                ));
            }
            after.remove(position);
            after.splice(position..position, selected.iter().cloned());
            after
        };
        let expected_parent = if current_group_active == (operation_type == "group") {
            &after
        } else {
            &before
        };
        if query_mixed_outline_siblings(&tx, parent)? != *expected_parent {
            return Err(StorageError::RecoveryConflict(
                "the original Outline sibling order changed since grouping".into(),
            ));
        }
        let expected_group = if current_group_active {
            selected.clone()
        } else {
            Vec::new()
        };
        if query_mixed_outline_siblings(&tx, group_parent_key.as_deref())? != expected_group {
            return Err(StorageError::RecoveryConflict(
                "the Group's child identities or order changed since grouping".into(),
            ));
        }
        if group_active {
            let dependents: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM content_unit WHERE parent_node_id=?1 AND archived=0)",
                [group_text.as_str()],
                |row| row.get(0),
            )?;
            if dependents {
                return Err(StorageError::RecoveryConflict(
                    "the Group now owns prose and cannot be redone safely".into(),
                ));
            }
            stage_mixed_outline_siblings(&tx, parent)?;
            tx.execute(
                "UPDATE structural_node SET archived=0,updated_at=?2 WHERE id=?1",
                params![group_text, now()],
            )?;
            write_mixed_outline_order(&tx, group_parent_key.as_deref(), &selected)?;
            let grouped_parent = if operation_type == "group" {
                &after
            } else {
                &before
            };
            write_mixed_outline_order(&tx, parent, grouped_parent)?;
        } else {
            let dependents: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM content_unit WHERE parent_node_id=?1 AND archived=0)",
                [group_text.as_str()],
                |row| row.get(0),
            )?;
            if dependents {
                return Err(StorageError::RecoveryConflict(
                    "the Group now owns prose and cannot be undone safely".into(),
                ));
            }
            stage_mixed_outline_siblings(&tx, parent)?;
            stage_mixed_outline_siblings(&tx, group_parent_key.as_deref())?;
            let ungrouped_parent = if operation_type == "ungroup" {
                &after
            } else {
                &before
            };
            write_mixed_outline_order(&tx, parent, ungrouped_parent)?;
            tx.execute(
                "UPDATE structural_node SET archived=1,updated_at=?2 WHERE id=?1",
                params![group_text, now()],
            )?;
        }
        if redo {
            tx.execute(
                "UPDATE outline_group_operation SET undone_at=NULL WHERE id=?1",
                [operation_id.to_string()],
            )?;
        } else {
            tx.execute(
                "UPDATE outline_group_operation SET undone_at=?2 WHERE id=?1",
                params![operation_id.to_string(), now()],
            )?;
        }
        let mut owners = vec![word_budget_owner_for_parent_id(&tx, parent)?];
        if group_active {
            owners.push(WordBudgetOwner::Section(group_id));
        }
        for owner in owners {
            recalculate_word_budget_tree(&tx, owner)?;
        }
        tx.commit()?;
        Ok(group_id)
    }
}
