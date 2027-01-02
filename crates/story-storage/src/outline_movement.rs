//! Transactional movement and reordering for mixed outline siblings.

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::collections::HashMap;
use story_core::{NodeId, SceneId};
use uuid::Uuid;

use super::outline_budgets::{recalculate_word_budget_tree, word_budget_owner_for_parent_id};
use super::outline_order::{
    MixedOutlineItem, outline_parent_key, query_mixed_outline_siblings,
    stage_mixed_outline_siblings, write_mixed_outline_order,
};
use super::{
    ObservedTransaction, OutlineItemIdentity, OutlineParent, ProjectStore, Result, StorageError,
    now,
};

impl ProjectStore {
    pub fn move_node(
        &mut self,
        id: NodeId,
        new_parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        let destination = new_parent.map_or(OutlineParent::Book, OutlineParent::Structural);
        self.move_node_to_outline_parent(id, destination, position)
    }

    /// Move a structural item and journal the exact sibling-order change so
    /// the author can undo or redo a cross-parent move as one operation.
    pub fn move_node_with_history(
        &mut self,
        id: NodeId,
        new_parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        self.move_node_to_outline_parent_with_history(
            id,
            new_parent.map_or(OutlineParent::Book, OutlineParent::Structural),
            position,
        )
    }

    pub fn move_node_to_scene(&mut self, id: NodeId, parent: SceneId, position: u32) -> Result<()> {
        self.move_node_to_outline_parent(id, OutlineParent::Scene(parent), position)
    }

    pub fn move_node_to_scene_with_history(
        &mut self,
        id: NodeId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        self.move_node_to_outline_parent_with_history(id, OutlineParent::Scene(parent), position)
    }

    fn move_node_to_outline_parent(
        &mut self,
        id: NodeId,
        destination: OutlineParent,
        position: u32,
    ) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (old_node_parent, old_scene_parent): (Option<String>, Option<String>) = tx
            .query_row(
                "SELECT parent_id,parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(id.to_string()))?;
        let old_parent = old_scene_parent
            .map(|parent| format!("scene:{parent}"))
            .or(old_node_parent);
        let new_parent = outline_parent_key(destination);
        let moving_item = MixedOutlineItem::Structural(id.to_string());
        let mut src = query_mixed_outline_siblings(&tx, old_parent.as_deref())?;
        src.retain(|item| item != &moving_item);
        let same_parent = old_parent == new_parent;
        let mut dst = if same_parent {
            src.clone()
        } else {
            query_mixed_outline_siblings(&tx, new_parent.as_deref())?
        };
        if position as usize > dst.len() {
            return Err(StorageError::Invalid(
                "position beyond sibling count".into(),
            ));
        }
        dst.insert(position as usize, moving_item);
        if same_parent {
            stage_mixed_outline_siblings(&tx, old_parent.as_deref())?;
            write_mixed_outline_order(&tx, old_parent.as_deref(), &dst)?;
        } else {
            stage_mixed_outline_siblings(&tx, old_parent.as_deref())?;
            let destination_staging = stage_mixed_outline_siblings(&tx, new_parent.as_deref())?;
            let (node_parent, scene_parent) = match destination {
                OutlineParent::Book => (None, None),
                OutlineParent::Structural(parent) => (Some(parent.to_string()), None),
                OutlineParent::Scene(parent) => (None, Some(parent.to_string())),
            };
            tx.execute(
                "UPDATE structural_node SET parent_id=?2,parent_scene_id=?3,position=?4 WHERE id=?1",
                params![
                    id.to_string(),
                    node_parent,
                    scene_parent,
                    destination_staging.saturating_add(1)
                ],
            )?;
            write_mixed_outline_order(&tx, old_parent.as_deref(), &src)?;
            write_mixed_outline_order(&tx, new_parent.as_deref(), &dst)?;
        }
        tx.commit()?;
        Ok(())
    }

    fn move_node_to_outline_parent_with_history(
        &mut self,
        id: NodeId,
        destination: OutlineParent,
        position: u32,
    ) -> Result<()> {
        const ABSENT: i64 = i64::MAX;
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let (old_node_parent, old_scene_parent): (Option<String>, Option<String>) = tx
            .query_row(
                "SELECT parent_id,parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                [id.to_string()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(id.to_string()))?;
        let old_parent = old_scene_parent
            .map(|parent| format!("scene:{parent}"))
            .or(old_node_parent);
        let new_parent = outline_parent_key(destination);
        let moving_item = MixedOutlineItem::Structural(id.to_string());
        let before_source = query_mixed_outline_siblings(&tx, old_parent.as_deref())?;
        let mut after_source = before_source.clone();
        let source_index = after_source
            .iter()
            .position(|item| item == &moving_item)
            .ok_or_else(|| StorageError::NotFound(id.to_string()))?;
        after_source.remove(source_index);
        let same_parent = old_parent == new_parent;
        let before_destination = if same_parent {
            before_source.clone()
        } else {
            query_mixed_outline_siblings(&tx, new_parent.as_deref())?
        };
        let mut after_destination = if same_parent {
            after_source.clone()
        } else {
            before_destination.clone()
        };
        if position as usize > after_destination.len() {
            return Err(StorageError::Invalid(
                "position beyond sibling count".into(),
            ));
        }
        after_destination.insert(position as usize, moving_item.clone());
        if same_parent && after_destination == before_source {
            tx.commit()?;
            return Ok(());
        }

        let operation_id = Uuid::new_v4();
        tx.execute(
            "INSERT INTO structural_reorder_operation(id,created_at) VALUES(?1,?2)",
            params![operation_id.to_string(), now()],
        )?;
        let record_group = |parent: Option<&str>,
                            before: &[MixedOutlineItem],
                            after: &[MixedOutlineItem]|
         -> Result<()> {
            let parent_key = parent.unwrap_or("book");
            for item in before.iter().chain(after.iter()) {
                let (kind, item_id) = match item {
                    MixedOutlineItem::Structural(item_id) => ("structural", item_id),
                    MixedOutlineItem::Scene(item_id) => ("scene", item_id),
                };
                let before_position = before
                    .iter()
                    .position(|candidate| candidate == item)
                    .map_or(ABSENT, |index| index as i64);
                let after_position = after
                    .iter()
                    .position(|candidate| candidate == item)
                    .map_or(ABSENT, |index| index as i64);
                if before_position == ABSENT && after_position == ABSENT {
                    continue;
                }
                tx.execute(
                    "INSERT OR IGNORE INTO structural_reorder_item(operation_id,parent_key,item_kind,item_id,before_position,after_position) VALUES(?1,?2,?3,?4,?5,?6)",
                    params![operation_id.to_string(), parent_key, kind, item_id, before_position, after_position],
                )?;
            }
            Ok(())
        };
        record_group(
            old_parent.as_deref(),
            &before_source,
            if same_parent {
                &after_destination
            } else {
                &after_source
            },
        )?;
        if !same_parent {
            record_group(
                new_parent.as_deref(),
                &before_destination,
                &after_destination,
            )?;
        }

        if same_parent {
            stage_mixed_outline_siblings(&tx, old_parent.as_deref())?;
            write_mixed_outline_order(&tx, old_parent.as_deref(), &after_destination)?;
        } else {
            stage_mixed_outline_siblings(&tx, old_parent.as_deref())?;
            let destination_staging = stage_mixed_outline_siblings(&tx, new_parent.as_deref())?;
            let (node_parent, scene_parent) = match destination {
                OutlineParent::Book => (None, None),
                OutlineParent::Structural(parent) => (Some(parent.to_string()), None),
                OutlineParent::Scene(parent) => (None, Some(parent.to_string())),
            };
            tx.execute(
                "UPDATE structural_node SET parent_id=?2,parent_scene_id=?3,position=?4 WHERE id=?1",
                params![id.to_string(), node_parent, scene_parent, destination_staging.saturating_add(1)],
            )?;
            write_mixed_outline_order(&tx, old_parent.as_deref(), &after_source)?;
            write_mixed_outline_order(&tx, new_parent.as_deref(), &after_destination)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Move every selected mixed-outline row one sibling position in the
    /// requested direction. Each parent group is updated in a single SQLite
    /// transaction; selected rows retain their relative order and do not
    /// cross one another. Items at an edge remain in place.
    pub fn move_outline_selection_one_position(
        &mut self,
        selection: &[OutlineItemIdentity],
        move_down: bool,
    ) -> Result<usize> {
        if selection.is_empty() {
            return Err(StorageError::Invalid(
                "select at least one outline item before moving".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let mut groups = HashMap::<Option<String>, Vec<MixedOutlineItem>>::new();
        for item in selection {
            let (parent_node, parent_scene, mixed_item) = match item {
                OutlineItemIdentity::Structural(id) => {
                    let (node, scene): (Option<String>, Option<String>) = tx
                        .query_row(
                            "SELECT parent_id,parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                            [id.to_string()],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .optional()?
                        .ok_or_else(|| StorageError::NotFound(id.to_string()))?;
                    (node, scene, MixedOutlineItem::Structural(id.to_string()))
                }
                OutlineItemIdentity::Scene(id) => {
                    let (node, scene): (Option<String>, Option<String>) = tx
                        .query_row(
                            "SELECT placement.chapter_id,placement.parent_scene_id FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id WHERE placement.scene_id=?1 AND scene.archived=0",
                            [id.to_string()],
                            |row| Ok((row.get(0)?, row.get(1)?)),
                        )
                        .optional()?
                        .ok_or_else(|| StorageError::Invalid(format!(
                            "Scene {id} is unplaced or no longer active in the Outline"
                        )))?;
                    (node, scene, MixedOutlineItem::Scene(id.to_string()))
                }
            };
            let parent = parent_scene
                .map(|scene| format!("scene:{scene}"))
                .or(parent_node);
            let entries = groups.entry(parent).or_default();
            if !entries.contains(&mixed_item) {
                entries.push(mixed_item);
            }
        }

        let mut moved = 0usize;
        let mut reorder_snapshots = Vec::new();
        let mut crossed_parent = false;

        // A contiguous selected block at a parent's edge moves as one unit
        // into the adjacent valid structural container. This keeps the
        // keyboard operation consistent with single-item cross-parent
        // movement while preserving selected order and subtree identity.
        if groups.len() == 1 {
            let (parent, selected) = groups.iter().next().expect("one selection group");
            let siblings = query_mixed_outline_siblings(&tx, parent.as_deref())?;
            if selected.iter().any(|item| !siblings.contains(item)) {
                return Err(StorageError::RecoveryConflict(
                    "selected Outline items changed parent during movement".into(),
                ));
            }
            let selected_set = selected.clone();
            let ordered_selection = siblings
                .iter()
                .filter(|item| selected_set.contains(*item))
                .cloned()
                .collect::<Vec<_>>();
            let positions = ordered_selection
                .iter()
                .filter_map(|item| siblings.iter().position(|sibling| sibling == item))
                .collect::<Vec<_>>();
            let contiguous = positions
                .windows(2)
                .all(|pair| pair[1] == pair[0].saturating_add(1));
            let touches_edge = if move_down {
                positions
                    .last()
                    .is_some_and(|position| *position + 1 == siblings.len())
            } else {
                positions.first() == Some(&0)
            };

            if contiguous && touches_edge && !ordered_selection.is_empty() {
                let container_siblings = if let Some(parent_key) = parent.as_deref() {
                    if parent_key.starts_with("scene:") {
                        Vec::new()
                    } else {
                        let (grand_node, grand_scene): (Option<String>, Option<String>) = tx
                            .query_row(
                                "SELECT parent_id,parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                                [parent_key],
                                |row| Ok((row.get(0)?, row.get(1)?)),
                            )
                            .optional()?
                            .ok_or_else(|| StorageError::NotFound(parent_key.to_owned()))?;
                        let grandparent = grand_scene
                            .map(|scene| format!("scene:{scene}"))
                            .or(grand_node);
                        query_mixed_outline_siblings(&tx, grandparent.as_deref())?
                    }
                } else {
                    siblings.clone()
                };
                let adjacent = if let Some(parent_key) = parent.as_deref() {
                    if parent_key.starts_with("scene:") {
                        None
                    } else {
                        let current_parent = MixedOutlineItem::Structural(parent_key.to_owned());
                        container_siblings
                            .iter()
                            .position(|item| item == &current_parent)
                            .and_then(|position| {
                                if move_down {
                                    container_siblings
                                        .iter()
                                        .skip(position + 1)
                                        .find_map(|item| match item {
                                            MixedOutlineItem::Structural(id) => Some(id.clone()),
                                            MixedOutlineItem::Scene(_) => None,
                                        })
                                } else {
                                    container_siblings[..position]
                                        .iter()
                                        .rev()
                                        .find_map(|item| match item {
                                            MixedOutlineItem::Structural(id) => Some(id.clone()),
                                            MixedOutlineItem::Scene(_) => None,
                                        })
                                }
                            })
                    }
                } else if move_down {
                    positions.last().and_then(|position| {
                        siblings
                            .iter()
                            .skip(position + 1)
                            .find_map(|item| match item {
                                MixedOutlineItem::Structural(id) => Some(id.clone()),
                                MixedOutlineItem::Scene(_) => None,
                            })
                    })
                } else {
                    positions.first().and_then(|position| {
                        siblings[..*position]
                            .iter()
                            .rev()
                            .find_map(|item| match item {
                                MixedOutlineItem::Structural(id) => Some(id.clone()),
                                MixedOutlineItem::Scene(_) => None,
                            })
                    })
                };

                if let Some(destination_id) = adjacent {
                    let destination_kind: String = tx.query_row(
                        "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
                        [&destination_id],
                        |row| row.get(0),
                    )?;
                    let mut valid = true;
                    for item in &ordered_selection {
                        let item_kind = match item {
                            MixedOutlineItem::Scene(_) => "scene".to_owned(),
                            MixedOutlineItem::Structural(id) => tx.query_row(
                                "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
                                [id],
                                |row| row.get(0),
                            )?,
                        };
                        valid &= match destination_kind.as_str() {
                            "section" | "group" => true,
                            "chapter" => item_kind == "scene",
                            _ => false,
                        };
                    }
                    if valid {
                        let source_before = siblings;
                        let source_after = source_before
                            .iter()
                            .filter(|item| !selected_set.contains(*item))
                            .cloned()
                            .collect::<Vec<_>>();
                        let destination_parent = Some(destination_id);
                        let destination_before =
                            query_mixed_outline_siblings(&tx, destination_parent.as_deref())?;
                        let mut destination_after = destination_before.clone();
                        let insertion = if move_down {
                            0
                        } else {
                            destination_after.len()
                        };
                        destination_after.splice(insertion..insertion, ordered_selection.clone());

                        stage_mixed_outline_siblings(&tx, parent.as_deref())?;
                        stage_mixed_outline_siblings(&tx, destination_parent.as_deref())?;
                        write_mixed_outline_order(&tx, parent.as_deref(), &source_after)?;
                        write_mixed_outline_order(
                            &tx,
                            destination_parent.as_deref(),
                            &destination_after,
                        )?;
                        moved = ordered_selection.len();
                        reorder_snapshots.push((parent.clone(), source_before, source_after));
                        reorder_snapshots.push((
                            destination_parent,
                            destination_before,
                            destination_after,
                        ));
                        crossed_parent = true;
                    }
                }
            }
        }

        if !crossed_parent {
            for (parent, selected) in groups {
                let mut siblings = query_mixed_outline_siblings(&tx, parent.as_deref())?;
                if selected.iter().any(|item| !siblings.contains(item)) {
                    return Err(StorageError::RecoveryConflict(
                        "selected Outline items changed parent during movement".into(),
                    ));
                }
                let before = siblings.clone();
                let original_positions = selected
                    .iter()
                    .filter_map(|item| siblings.iter().position(|sibling| sibling == item))
                    .collect::<Vec<_>>();
                if move_down {
                    for index in (0..siblings.len().saturating_sub(1)).rev() {
                        if selected.contains(&siblings[index])
                            && !selected.contains(&siblings[index + 1])
                        {
                            siblings.swap(index, index + 1);
                        }
                    }
                } else {
                    for index in 1..siblings.len() {
                        if selected.contains(&siblings[index])
                            && !selected.contains(&siblings[index - 1])
                        {
                            siblings.swap(index, index - 1);
                        }
                    }
                }
                let new_positions = selected
                    .iter()
                    .filter_map(|item| siblings.iter().position(|sibling| sibling == item))
                    .collect::<Vec<_>>();
                moved += original_positions
                    .iter()
                    .zip(&new_positions)
                    .filter(|(before, after)| before != after)
                    .count();
                if original_positions != new_positions {
                    stage_mixed_outline_siblings(&tx, parent.as_deref())?;
                    write_mixed_outline_order(&tx, parent.as_deref(), &siblings)?;
                    reorder_snapshots.push((parent, before, siblings));
                }
            }
        }
        if moved > 0 {
            if crossed_parent {
                let mut owners = Vec::new();
                for (parent, _, _) in &reorder_snapshots {
                    let owner = word_budget_owner_for_parent_id(&tx, parent.as_deref())?;
                    if !owners.contains(&owner) {
                        recalculate_word_budget_tree(&tx, owner)?;
                        owners.push(owner);
                    }
                }
            }
            let operation_id = Uuid::new_v4();
            tx.execute(
                "INSERT INTO structural_reorder_operation(id,created_at) VALUES(?1,?2)",
                params![operation_id.to_string(), now()],
            )?;
            for (parent, before, after) in reorder_snapshots {
                let parent_key = parent.unwrap_or_else(|| "book".to_owned());
                let mut items = before.clone();
                for item in &after {
                    if !items.contains(item) {
                        items.push(item.clone());
                    }
                }
                for item in items {
                    let (kind, id) = match &item {
                        MixedOutlineItem::Structural(id) => ("structural", id),
                        MixedOutlineItem::Scene(id) => ("scene", id),
                    };
                    let before_position = before
                        .iter()
                        .position(|candidate| candidate == &item)
                        .map_or(i64::MAX, |position| position as i64);
                    let after_position = after
                        .iter()
                        .position(|candidate| candidate == &item)
                        .map_or(i64::MAX, |position| position as i64);
                    if before_position == i64::MAX && after_position == i64::MAX {
                        continue;
                    }
                    tx.execute(
                        "INSERT INTO structural_reorder_item(operation_id,parent_key,item_kind,item_id,before_position,after_position) VALUES(?1,?2,?3,?4,?5,?6)",
                        params![operation_id.to_string(), parent_key, kind, id, before_position, after_position],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(moved)
    }
}
