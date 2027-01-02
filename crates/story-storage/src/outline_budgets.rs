//! Structural synopsis, title and hierarchical word-budget storage use cases.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use story_core::{NodeId, ProjectId, SceneId, WordBudgetMode, WordBudgetOwner};
use uuid::Uuid;

use super::outline_order::split_outline_parent_key;
use super::{ProjectStore, Result, StorageError, WordBudgetAllocation, WordBudgetSummary, now};

impl ProjectStore {
    pub fn rename_structural_node(&mut self, id: NodeId, title: &str) -> Result<()> {
        let title = title.trim();
        if title.is_empty() {
            return Err(StorageError::Invalid(
                "section or chapter title cannot be empty".into(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE structural_node SET title=?2,updated_at=?3 WHERE id=?1 AND archived=0",
            params![id.to_string(), title, now()],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }
    pub fn update_structural_node_synopsis(&mut self, id: NodeId, synopsis: &str) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE structural_node SET synopsis=?2,updated_at=?3 WHERE id=?1 AND archived=0",
            params![id.to_string(), synopsis, now()],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }
    pub fn update_structural_node_target_words(
        &mut self,
        id: NodeId,
        target_words: Option<u64>,
    ) -> Result<()> {
        let kind: String = self
            .conn
            .query_row(
                "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(id.to_string()))?;
        let owner = match kind.as_str() {
            "section" => WordBudgetOwner::Section(id),
            "chapter" => WordBudgetOwner::Chapter(id),
            _ => {
                return Err(StorageError::Invalid(format!(
                    "unsupported budget container {kind:?}"
                )));
            }
        };
        self.set_word_budget_target(owner, target_words).map(|_| ())
    }

    pub fn word_budget_allocation(&self, owner: WordBudgetOwner) -> Result<WordBudgetAllocation> {
        let (target, mode) = word_budget_owner_row(&self.conn, owner)?;
        Ok(WordBudgetAllocation {
            owner,
            target_words: target,
            mode: parse_word_budget_mode(&mode)?,
        })
    }

    /// Set a manual Book/Section/Chapter/Scene target and deterministically
    /// redistribute the remaining budget to calculated descendants. Manual
    /// allocations are never changed by this operation.
    pub fn set_word_budget_target(
        &mut self,
        owner: WordBudgetOwner,
        target_words: Option<u64>,
    ) -> Result<Vec<WordBudgetSummary>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        set_word_budget_owner_row(
            &tx,
            owner,
            target_words,
            if target_words.is_some() {
                "manual"
            } else {
                "unallocated"
            },
        )?;
        let budget_root = word_budget_parent_owner(&tx, owner)?.unwrap_or(owner);
        let summaries = recalculate_word_budget_tree(&tx, budget_root)?;
        tx.commit()?;
        Ok(summaries)
    }

    pub fn recalculate_word_budgets(&mut self) -> Result<Vec<WordBudgetSummary>> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (project_id, target) = tx.query_row(
            "SELECT id,target_words FROM project WHERE singleton=1",
            [],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<u64>>(1)?)),
        )?;
        let owner = WordBudgetOwner::Book(ProjectId::from(
            Uuid::parse_str(&project_id)
                .map_err(|error| StorageError::Invalid(error.to_string()))?,
        ));
        set_word_budget_owner_row(
            &tx,
            owner,
            target,
            if target.is_some() {
                "manual"
            } else {
                "unallocated"
            },
        )?;
        let summaries = recalculate_word_budget_tree(&tx, owner)?;
        tx.commit()?;
        Ok(summaries)
    }
}

// Deterministic integer allocation and hierarchy resolution helpers.
#[derive(Clone)]
struct BudgetChild {
    owner: WordBudgetOwner,
    target_words: Option<u64>,
    mode: WordBudgetMode,
    position: u32,
    tie_break: String,
}

fn parse_word_budget_mode(value: &str) -> Result<WordBudgetMode> {
    match value {
        "manual" => Ok(WordBudgetMode::Manual),
        "calculated" => Ok(WordBudgetMode::Calculated),
        "unallocated" => Ok(WordBudgetMode::Unallocated),
        _ => Err(StorageError::Invalid(format!(
            "unknown word budget mode {value:?}"
        ))),
    }
}

fn word_budget_owner_row(
    conn: &Connection,
    owner: WordBudgetOwner,
) -> Result<(Option<u64>, String)> {
    let row = match owner {
        WordBudgetOwner::Book(id) => conn.query_row(
            "SELECT target_words,word_budget_mode FROM project WHERE singleton=1 AND id=?1",
            [id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ),
        WordBudgetOwner::Section(id) | WordBudgetOwner::Chapter(id) => conn.query_row(
            "SELECT target_words,word_budget_mode FROM structural_node WHERE id=?1 AND kind IN(?2,?3) AND archived=0",
            params![id.to_string(), if matches!(owner, WordBudgetOwner::Section(_)) { "section" } else { "chapter" }, if matches!(owner, WordBudgetOwner::Section(_)) { "group" } else { "chapter" }],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ),
        WordBudgetOwner::Scene(id) => conn.query_row(
            "SELECT target_words,word_budget_mode FROM scene WHERE id=?1 AND archived=0",
            [id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ),
    };
    row.optional()?
        .ok_or_else(|| StorageError::NotFound(format!("word budget owner {owner:?}")))
}

fn set_word_budget_owner_row(
    tx: &Connection,
    owner: WordBudgetOwner,
    target: Option<u64>,
    mode: &str,
) -> Result<()> {
    let changed = match owner {
        WordBudgetOwner::Book(id) => tx.execute(
            "UPDATE project SET target_words=?2,word_budget_mode=?3,updated_at=?4 WHERE singleton=1 AND id=?1",
            params![id.to_string(), target, mode, now()],
        )?,
        WordBudgetOwner::Section(id) | WordBudgetOwner::Chapter(id) => tx.execute(
            "UPDATE structural_node SET target_words=?2,word_budget_mode=?3,updated_at=?4 WHERE id=?1 AND kind IN(?5,?6) AND archived=0",
            params![id.to_string(), target, mode, now(), if matches!(owner, WordBudgetOwner::Section(_)) { "section" } else { "chapter" }, if matches!(owner, WordBudgetOwner::Section(_)) { "group" } else { "chapter" }],
        )?,
        WordBudgetOwner::Scene(id) => tx.execute(
            "UPDATE scene SET target_words=?2,word_budget_mode=?3,updated_at=?4 WHERE id=?1 AND archived=0",
            params![id.to_string(), target, mode, now()],
        )?,
    };
    if changed == 0 {
        return Err(StorageError::NotFound(format!(
            "word budget owner {owner:?}"
        )));
    }
    Ok(())
}

pub(super) fn word_budget_parent_owner(
    tx: &Connection,
    owner: WordBudgetOwner,
) -> Result<Option<WordBudgetOwner>> {
    let parent_id: Option<String> = match owner {
        WordBudgetOwner::Book(_) => return Ok(None),
        WordBudgetOwner::Section(id) | WordBudgetOwner::Chapter(id) => tx
            .query_row(
                "SELECT parent_id,parent_scene_id FROM structural_node WHERE id=?1 AND archived=0",
                [id.to_string()],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                    ))
                },
            )
            .optional()?
            .and_then(|(parent, scene)| scene.map(|scene| format!("scene:{scene}")).or(parent)),
        WordBudgetOwner::Scene(id) => tx
            .query_row(
                "SELECT chapter_id,parent_scene_id FROM scene_placement WHERE scene_id=?1",
                [id.to_string()],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                    ))
                },
            )
            .optional()?
            .and_then(|(parent, scene)| scene.map(|scene| format!("scene:{scene}")).or(parent)),
    };
    Ok(Some(word_budget_owner_for_parent_id(
        tx,
        parent_id.as_deref(),
    )?))
}

pub(super) fn word_budget_owner_for_parent_id(
    tx: &Connection,
    parent_id: Option<&str>,
) -> Result<WordBudgetOwner> {
    let Some(parent_id) = parent_id else {
        let project_id: String =
            tx.query_row("SELECT id FROM project WHERE singleton=1", [], |row| {
                row.get(0)
            })?;
        return Ok(WordBudgetOwner::Book(ProjectId::from(
            Uuid::parse_str(&project_id)
                .map_err(|error| StorageError::Invalid(error.to_string()))?,
        )));
    };
    if let Some(scene_id) = parent_id.strip_prefix("scene:") {
        return Ok(WordBudgetOwner::Scene(SceneId(
            Uuid::parse_str(scene_id).map_err(|error| StorageError::Invalid(error.to_string()))?,
        )));
    }
    let kind: String = tx.query_row(
        "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
        [parent_id],
        |row| row.get(0),
    )?;
    let id = NodeId::from(
        Uuid::parse_str(parent_id).map_err(|error| StorageError::Invalid(error.to_string()))?,
    );
    Ok(if kind == "section" || kind == "group" {
        WordBudgetOwner::Section(id)
    } else {
        WordBudgetOwner::Chapter(id)
    })
}

pub(super) fn word_budget_owner_for_structural_node(
    tx: &Connection,
    id: NodeId,
) -> Result<WordBudgetOwner> {
    let kind: String = tx.query_row(
        "SELECT kind FROM structural_node WHERE id=?1 AND archived=0",
        [id.to_string()],
        |row| row.get(0),
    )?;
    match kind.as_str() {
        "section" | "group" => Ok(WordBudgetOwner::Section(id)),
        "chapter" => Ok(WordBudgetOwner::Chapter(id)),
        _ => Err(StorageError::Invalid(format!(
            "unsupported structural word-budget owner kind {kind:?}"
        ))),
    }
}

fn list_word_budget_children(tx: &Connection, owner: WordBudgetOwner) -> Result<Vec<BudgetChild>> {
    let parent = match owner {
        WordBudgetOwner::Book(id) => id.to_string(),
        WordBudgetOwner::Section(id) | WordBudgetOwner::Chapter(id) => id.to_string(),
        WordBudgetOwner::Scene(id) => format!("scene:{id}"),
    };
    let root = matches!(owner, WordBudgetOwner::Book(_));
    let (structural_parent, scene_parent) =
        split_outline_parent_key((!root).then_some(parent.as_str()));
    let parent_filter = if root {
        "parent_id IS NULL AND parent_scene_id IS NULL"
    } else if scene_parent.is_some() {
        "parent_scene_id=?1 AND parent_id IS NULL"
    } else {
        "parent_id=?1 AND parent_scene_id IS NULL"
    };
    let scene_filter = if root {
        "placement.chapter_id IS NULL AND placement.parent_scene_id IS NULL"
    } else if scene_parent.is_some() {
        "placement.parent_scene_id=?1 AND placement.chapter_id IS NULL"
    } else {
        "placement.chapter_id=?1 AND placement.parent_scene_id IS NULL"
    };
    let node_sql = format!(
        "SELECT id,kind,position,target_words,word_budget_mode FROM structural_node WHERE {parent_filter} AND archived=0"
    );
    let scene_sql = format!(
        "SELECT scene.id,'scene',placement.position,scene.target_words,scene.word_budget_mode FROM scene JOIN scene_placement placement ON placement.scene_id=scene.id WHERE {scene_filter} AND scene.archived=0"
    );
    let mut children = Vec::new();
    for sql in [node_sql, scene_sql] {
        let mut statement = tx.prepare(&sql)?;
        let parameter = scene_parent.or(structural_parent);
        let mut rows = if root {
            statement.query([])?
        } else {
            statement.query([parameter.unwrap_or_default()])?
        };
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let kind: String = row.get(1)?;
            let owner = match kind.as_str() {
                "section" | "group" => WordBudgetOwner::Section(NodeId::from(
                    Uuid::parse_str(&id)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                )),
                "chapter" => WordBudgetOwner::Chapter(NodeId::from(
                    Uuid::parse_str(&id)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                )),
                "scene" => WordBudgetOwner::Scene(SceneId::from(
                    Uuid::parse_str(&id)
                        .map_err(|error| StorageError::Invalid(error.to_string()))?,
                )),
                _ => {
                    return Err(StorageError::Invalid(format!(
                        "invalid budget child kind {kind:?}"
                    )));
                }
            };
            children.push(BudgetChild {
                owner,
                position: row.get(2)?,
                target_words: row.get(3)?,
                mode: parse_word_budget_mode(&row.get::<_, String>(4)?)?,
                tie_break: id,
            });
        }
    }
    children.sort_by_key(|child| (child.position, child.tie_break.clone()));
    Ok(children)
}

pub(super) fn recalculate_word_budget_tree(
    tx: &Connection,
    parent: WordBudgetOwner,
) -> Result<Vec<WordBudgetSummary>> {
    let (parent_target, _) = word_budget_owner_row(tx, parent)?;
    let mut children = list_word_budget_children(tx, parent)?;
    let manual_total = children
        .iter()
        .filter(|child| child.mode == WordBudgetMode::Manual)
        .filter_map(|child| child.target_words)
        .fold(0u64, u64::saturating_add);
    let calculated_count = children
        .iter()
        .filter(|child| child.mode != WordBudgetMode::Manual)
        .count();
    let overallocated = parent_target
        .map(|target| manual_total.saturating_sub(target))
        .unwrap_or(0);
    let remaining = parent_target
        .filter(|target| manual_total <= *target)
        .map(|target| target - manual_total);
    let base = remaining
        .zip((calculated_count > 0).then_some(calculated_count as u64))
        .map(|(remaining, count)| remaining / count);
    let remainder = remaining
        .zip((calculated_count > 0).then_some(calculated_count as u64))
        .map(|(remaining, count)| remaining % count)
        .unwrap_or(0);
    let mut calculated_index = 0u64;
    let mut calculated_total = 0u64;
    let mut unallocated = 0usize;
    for child in &mut children {
        if child.mode != WordBudgetMode::Manual {
            let target = base.map(|base| base + u64::from(calculated_index < remainder));
            calculated_index += 1;
            let mode = if parent_target.is_some() {
                "calculated"
            } else {
                "unallocated"
            };
            set_word_budget_owner_row(tx, child.owner, target, mode)?;
            child.target_words = target;
            child.mode = if parent_target.is_some() {
                WordBudgetMode::Calculated
            } else {
                WordBudgetMode::Unallocated
            };
        }
        match child.mode {
            WordBudgetMode::Manual => {}
            WordBudgetMode::Calculated => calculated_total += child.target_words.unwrap_or(0),
            WordBudgetMode::Unallocated => unallocated += 1,
        }
    }
    let summary = WordBudgetSummary {
        parent,
        target_words: parent_target,
        manually_allocated_words: manual_total,
        calculated_words: calculated_total,
        unallocated_children: unallocated,
        overallocated_words: overallocated,
    };
    let mut summaries = vec![summary];
    for child in children {
        if matches!(
            child.owner,
            WordBudgetOwner::Section(_) | WordBudgetOwner::Chapter(_) | WordBudgetOwner::Scene(_)
        ) {
            summaries.extend(recalculate_word_budget_tree(tx, child.owner)?);
        }
    }
    Ok(summaries)
}
