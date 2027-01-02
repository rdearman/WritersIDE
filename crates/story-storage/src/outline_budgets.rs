//! Structural synopsis, title and hierarchical word-budget storage use cases.

use rusqlite::{OptionalExtension, TransactionBehavior, params};
use story_core::{NodeId, ProjectId, WordBudgetOwner};
use uuid::Uuid;

use super::{
    ProjectStore, Result, StorageError, WordBudgetAllocation, WordBudgetSummary, now,
    parse_word_budget_mode, recalculate_word_budget_tree, set_word_budget_owner_row,
    word_budget_owner_row, word_budget_parent_owner,
};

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
