//! Shared mixed Scene/structural sibling ordering and subtree queries.

use rusqlite::{Connection, params};
use story_core::{NodeId, ProjectId, SceneId, WordBudgetOwner};
use uuid::Uuid;

use super::outline_budgets::recalculate_word_budget_tree;
use super::{OutlineParent, Result, StorageError};

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) enum MixedOutlineItem {
    Structural(String),
    Scene(String),
}

pub(super) fn outline_parent_key(parent: OutlineParent) -> Option<String> {
    match parent {
        OutlineParent::Book => None,
        OutlineParent::Structural(id) => Some(id.to_string()),
        OutlineParent::Scene(id) => Some(format!("scene:{id}")),
    }
}

pub(super) fn split_outline_parent_key(parent: Option<&str>) -> (Option<&str>, Option<&str>) {
    match parent.and_then(|value| value.strip_prefix("scene:")) {
        Some(scene) => (None, Some(scene)),
        None => (parent, None),
    }
}

/// Structural nodes and placed scenes share one sibling position space. The
/// records remain in their existing tables, while these routines ensure every
/// structural insertion or move writes a single mixed order.
pub(super) fn query_mixed_outline_siblings(
    conn: &Connection,
    parent: Option<&str>,
) -> Result<Vec<MixedOutlineItem>> {
    let (structural_parent, scene_parent) = split_outline_parent_key(parent);
    let mut statement = conn.prepare(
        "SELECT item_kind,id FROM (SELECT 'node' AS item_kind,id,position FROM structural_node WHERE archived=0 AND parent_id IS ?1 AND parent_scene_id IS ?2 UNION ALL SELECT 'scene',placement.scene_id,placement.position FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id WHERE scene.archived=0 AND placement.chapter_id IS ?1 AND placement.parent_scene_id IS ?2) ORDER BY position,CASE item_kind WHEN 'scene' THEN 0 ELSE 1 END,id",
    )?;
    let rows = statement.query_map(params![structural_parent, scene_parent], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    rows.map(|row| {
        let (kind, id) = row?;
        match kind.as_str() {
            "node" => Ok(MixedOutlineItem::Structural(id)),
            "scene" => Ok(MixedOutlineItem::Scene(id)),
            _ => Err(StorageError::Invalid("unknown outline item kind".into())),
        }
    })
    .collect()
}

/// Enumerate a structural root and every Scene/structural descendant in
/// parent-before-child order, including already-archived descendants.
pub(super) fn query_mixed_structural_subtree(
    conn: &Connection,
    root: &str,
) -> Result<Vec<(String, String, i64, bool)>> {
    query_mixed_outline_subtree(conn, "node", root)
}

pub(super) fn query_mixed_scene_subtree(
    conn: &Connection,
    root: &str,
) -> Result<Vec<(String, String, i64, bool)>> {
    query_mixed_outline_subtree(conn, "scene", root)
}

fn query_mixed_outline_subtree(
    conn: &Connection,
    root_kind: &str,
    root: &str,
) -> Result<Vec<(String, String, i64, bool)>> {
    let mut statement = conn.prepare(
        "WITH RECURSIVE tree(kind,id,depth) AS (
            SELECT 'node',id,0 FROM structural_node WHERE ?1='node' AND id=?2
            UNION
            SELECT 'scene',id,0 FROM scene WHERE ?1='scene' AND id=?2
            UNION
            SELECT 'node',child.id,tree.depth+1 FROM structural_node child JOIN tree
              ON (tree.kind='node' AND child.parent_id=tree.id)
              OR (tree.kind='scene' AND child.parent_scene_id=tree.id)
            UNION
            SELECT 'scene',placement.scene_id,tree.depth+1 FROM scene_placement placement JOIN tree
              ON (tree.kind='node' AND placement.chapter_id=tree.id)
              OR (tree.kind='scene' AND placement.parent_scene_id=tree.id)
         )
         SELECT tree.kind,tree.id,tree.depth,CASE tree.kind
           WHEN 'node' THEN node.archived ELSE scene.archived END
         FROM tree
         LEFT JOIN structural_node node ON tree.kind='node' AND node.id=tree.id
         LEFT JOIN scene ON tree.kind='scene' AND scene.id=tree.id
         ORDER BY tree.depth,tree.kind,tree.id",
    )?;
    let rows = statement.query_map(params![root_kind, root], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)?,
            row.get::<_, bool>(3)?,
        ))
    })?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
}

pub(super) fn validate_structural_removal_membership(
    conn: &Connection,
    removal_id: Uuid,
    members: &[(String, String, i64, bool)],
) -> Result<()> {
    let mut statement = conn.prepare(
        "SELECT 'node',node_id FROM structural_removal_node WHERE removal_id=?1
         UNION ALL
         SELECT 'scene',scene_id FROM structural_removal_scene WHERE removal_id=?1",
    )?;
    let recorded: std::collections::HashSet<(String, String)> = statement
        .query_map([removal_id.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<std::result::Result<_, _>>()?;
    let current: std::collections::HashSet<(String, String)> = members
        .iter()
        .map(|(kind, id, _, _)| (kind.clone(), id.clone()))
        .collect();
    if current != recorded {
        return Err(StorageError::RecoveryConflict(format!(
            "cannot restore or redo structural removal {removal_id} because its descendant hierarchy changed"
        )));
    }
    Ok(())
}

pub(super) fn validate_scene_subtree_removal_membership(
    conn: &Connection,
    removal_id: &str,
    members: &[(String, String, i64, bool)],
) -> Result<()> {
    let mut statement = conn.prepare(
        "SELECT member_kind,member_id FROM scene_subtree_removal_member WHERE removal_id=?1",
    )?;
    let recorded: std::collections::HashSet<(String, String)> = statement
        .query_map([removal_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<std::result::Result<_, _>>()?;
    let current: std::collections::HashSet<(String, String)> = members
        .iter()
        .map(|(kind, id, _, _)| (kind.clone(), id.clone()))
        .collect();
    if current != recorded {
        return Err(StorageError::RecoveryConflict(format!(
            "cannot restore Scene subtree removal {removal_id} because its descendant hierarchy changed"
        )));
    }
    Ok(())
}

pub(super) fn stage_mixed_outline_siblings(conn: &Connection, parent: Option<&str>) -> Result<i64> {
    let (structural_parent, scene_parent) = split_outline_parent_key(parent);
    let maximum: i64 = conn.query_row(
        "SELECT MAX(position) FROM (SELECT position FROM structural_node WHERE archived=0 AND parent_id IS ?1 AND parent_scene_id IS ?2 UNION ALL SELECT placement.position FROM scene_placement placement JOIN scene ON scene.id=placement.scene_id WHERE scene.archived=0 AND placement.chapter_id IS ?1 AND placement.parent_scene_id IS ?2)",
        params![structural_parent, scene_parent],
        |row| row.get::<_, Option<i64>>(0),
    )?.unwrap_or(-1);
    let count = query_mixed_outline_siblings(conn, parent)?.len() as i64;
    let offset = maximum
        .checked_add(count)
        .and_then(|value| value.checked_add(100))
        .ok_or_else(|| StorageError::Invalid("outline position space exhausted".into()))?;
    conn.execute(
        "UPDATE structural_node SET position=position+?3 WHERE archived=0 AND parent_id IS ?1 AND parent_scene_id IS ?2",
        params![structural_parent, scene_parent, offset],
    )?;
    conn.execute(
        "UPDATE scene_placement SET position=position+?3 WHERE chapter_id IS ?1 AND parent_scene_id IS ?2 AND scene_id IN(SELECT id FROM scene WHERE archived=0)",
        params![structural_parent, scene_parent, offset],
    )?;
    maximum
        .checked_add(offset)
        .and_then(|value| value.checked_add(count))
        .ok_or_else(|| StorageError::Invalid("outline position space exhausted".into()))
}

pub(super) fn write_mixed_outline_order(
    conn: &Connection,
    parent: Option<&str>,
    items: &[MixedOutlineItem],
) -> Result<()> {
    let (structural_parent, scene_parent) = split_outline_parent_key(parent);
    for (position, item) in items.iter().enumerate() {
        match item {
            MixedOutlineItem::Structural(id) => {
                conn.execute(
                    "UPDATE structural_node SET parent_id=?2,parent_scene_id=?3,position=?4 WHERE id=?1",
                    params![id, structural_parent, scene_parent, position as i64],
                )?;
            }
            MixedOutlineItem::Scene(id) => {
                conn.execute(
                    "UPDATE scene_placement SET chapter_id=?2,parent_scene_id=?3,position=?4 WHERE scene_id=?1",
                    params![id, structural_parent, scene_parent, position as i64],
                )?;
            }
        }
    }
    let owner = if let Some(parent_id) = scene_parent {
        WordBudgetOwner::Scene(SceneId(
            Uuid::parse_str(parent_id).map_err(|error| StorageError::Invalid(error.to_string()))?,
        ))
    } else if let Some(parent_id) = structural_parent {
        let kind: String = conn.query_row(
            "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
            [parent_id],
            |row| row.get(0),
        )?;
        let id = NodeId::from(
            Uuid::parse_str(parent_id).map_err(|error| StorageError::Invalid(error.to_string()))?,
        );
        if kind == "section" || kind == "group" {
            WordBudgetOwner::Section(id)
        } else if kind == "chapter" {
            WordBudgetOwner::Chapter(id)
        } else {
            return Err(StorageError::Invalid(format!(
                "outline parent {parent_id} has unsupported budget type {kind:?}"
            )));
        }
    } else {
        let project_id: String =
            conn.query_row("SELECT id FROM project WHERE singleton=1", [], |row| {
                row.get(0)
            })?;
        WordBudgetOwner::Book(ProjectId::from(
            Uuid::parse_str(&project_id)
                .map_err(|error| StorageError::Invalid(error.to_string()))?,
        ))
    };
    recalculate_word_budget_tree(conn, owner)?;
    Ok(())
}

#[cfg(test)]
#[cfg(test)]
pub(super) fn query_node_ids(conn: &Connection, parent: Option<&str>) -> Result<Vec<String>> {
    match parent {
        Some(p) => {
            let mut q = conn
                .prepare("SELECT id FROM structural_node WHERE parent_id=?1 ORDER BY position")?;
            Ok(q.query_map([p], |r| r.get(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?)
        }
        None => {
            let mut q = conn.prepare(
                "SELECT id FROM structural_node WHERE parent_id IS NULL ORDER BY position",
            )?;
            Ok(q.query_map([], |r| r.get(0))?
                .collect::<std::result::Result<Vec<_>, _>>()?)
        }
    }
}
