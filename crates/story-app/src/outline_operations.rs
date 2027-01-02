//! Structural outline creation, movement, removal, duplication and history use cases.

use super::{AppError, Result, WriterApp};
use story_core::{NodeId, NodeKind, SceneId};

impl WriterApp {
    pub fn create_structural_node(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        Ok(self.store.create_node(parent, kind, title, position)?)
    }
    pub fn archive_empty_structural_node(&mut self, id: NodeId) -> Result<()> {
        Ok(self.store.archive_empty_structural_node(id)?)
    }
    pub fn restore_archived_structural_node(&mut self, id: NodeId) -> Result<()> {
        Ok(self.store.restore_archived_structural_node(id)?)
    }
    pub fn archive_structural_subtree(&mut self, id: NodeId) -> Result<uuid::Uuid> {
        Ok(self.store.archive_structural_subtree(id)?)
    }
    pub fn remove_chapter_rehome_scenes(
        &mut self,
        chapter: NodeId,
        destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self
            .store
            .remove_chapter_rehome_scenes(chapter, destination)?)
    }
    pub fn remove_chapter_rehome_scenes_and_prose(
        &mut self,
        chapter: NodeId,
        scene_destination: Option<NodeId>,
        prose_destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self.store.remove_chapter_rehome_scenes_and_prose(
            chapter,
            scene_destination,
            prose_destination,
        )?)
    }
    pub fn promote_section_children(&mut self, section: NodeId) -> Result<uuid::Uuid> {
        Ok(self.store.promote_section_children(section)?)
    }
    pub fn promote_section_children_to(
        &mut self,
        section: NodeId,
        destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self
            .store
            .promote_section_children_to(section, destination)?)
    }
    pub fn promote_section_children_and_rehome_prose(
        &mut self,
        section: NodeId,
        destination: Option<NodeId>,
        prose_destination: Option<NodeId>,
    ) -> Result<uuid::Uuid> {
        Ok(self.store.promote_section_children_to_and_rehome_prose(
            section,
            destination,
            prose_destination,
        )?)
    }
    pub fn restore_structural_subtree(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.restore_structural_subtree(id)?)
    }
    pub fn restore_latest_structural_removal(&mut self, root: NodeId) -> Result<()> {
        Ok(self.store.restore_latest_structural_removal(root)?)
    }
    pub fn latest_structural_removal(
        &self,
        restored: bool,
    ) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_structural_removal(restored)?)
    }
    pub fn redo_structural_removal(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_structural_removal(id)?)
    }
    pub fn latest_structural_batch_creation(
        &self,
        undone: bool,
    ) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_structural_batch_creation(undone)?)
    }
    pub fn latest_structural_reorder(&self, undone: bool) -> Result<Option<uuid::Uuid>> {
        Ok(self.store.latest_structural_reorder(undone)?)
    }
    pub fn undo_structural_reorder(&mut self, id: uuid::Uuid) -> Result<()> {
        Ok(self.store.undo_structural_reorder(id)?)
    }
    pub fn redo_structural_reorder(&mut self, id: uuid::Uuid) -> Result<()> {
        Ok(self.store.redo_structural_reorder(id)?)
    }
    pub fn undo_structural_batch_creation(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.undo_structural_batch_creation(id)?)
    }
    pub fn redo_structural_batch_creation(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_structural_batch_creation(id)?)
    }

    pub fn create_section(&mut self, title: &str, position: u32) -> Result<NodeId> {
        Ok(self
            .store
            .create_node(None, NodeKind::Section, title, position)?)
    }
    pub fn create_chapter(
        &mut self,
        parent: Option<NodeId>,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        Ok(self
            .store
            .create_node(parent, NodeKind::Chapter, title, position)?)
    }
    pub fn create_structural_nodes_batch(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        titles: &[String],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self
            .store
            .create_nodes_batch(parent, kind, titles, position)?)
    }
    pub fn create_structural_nodes_batch_under_outline(
        &mut self,
        parent: story_storage::OutlineParent,
        kind: NodeKind,
        titles: &[String],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self
            .store
            .create_nodes_batch_under_outline(parent, kind, titles, position)?)
    }
    pub fn create_structural_nodes_batch_under_outline_with_synopses(
        &mut self,
        parent: story_storage::OutlineParent,
        kind: NodeKind,
        titles: &[String],
        synopses: &[Option<String>],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self.store.create_nodes_batch_under_outline_with_synopses(
            parent, kind, titles, synopses, position,
        )?)
    }
    /// Create a mixed sequence of structural siblings in one storage
    /// transaction and one persistent structural Undo/Redo operation.
    pub fn create_mixed_structural_nodes_batch_under_outline(
        &mut self,
        parent: story_storage::OutlineParent,
        items: &[(NodeKind, String, Option<String>)],
        position: u32,
    ) -> Result<Vec<NodeId>> {
        Ok(self
            .store
            .create_mixed_nodes_batch_under_outline(parent, items, position)?)
    }
    pub fn create_chapters_with_scenes_batch(
        &mut self,
        parent: Option<NodeId>,
        chapter_titles: &[String],
        scene_titles: &[Vec<String>],
        position: u32,
    ) -> Result<Vec<(NodeId, Vec<SceneId>)>> {
        Ok(self.store.create_chapters_with_scenes_batch(
            parent,
            chapter_titles,
            scene_titles,
            position,
        )?)
    }
    pub fn create_chapters_with_scenes_batch_under_outline(
        &mut self,
        parent: story_storage::OutlineParent,
        chapter_titles: &[String],
        scene_titles: &[Vec<String>],
        position: u32,
    ) -> Result<Vec<(NodeId, Vec<SceneId>)>> {
        Ok(self.store.create_chapters_with_scenes_batch_under_outline(
            parent,
            chapter_titles,
            scene_titles,
            position,
        )?)
    }
    pub fn move_structural_node(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_node(node, parent, position)?)
    }
    pub fn move_structural_node_with_history(
        &mut self,
        node: NodeId,
        parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_node_with_history(node, parent, position)?)
    }
    pub fn move_structural_node_to_scene(
        &mut self,
        node: NodeId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_node_to_scene(node, parent, position)?)
    }
    pub fn move_structural_node_to_scene_with_history(
        &mut self,
        node: NodeId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        Ok(self
            .store
            .move_node_to_scene_with_history(node, parent, position)?)
    }
    pub fn move_outline_selection_one_position(
        &mut self,
        selection: &[story_storage::OutlineItemIdentity],
        move_down: bool,
    ) -> Result<usize> {
        Ok(self
            .store
            .move_outline_selection_one_position(selection, move_down)?)
    }
    pub fn group_outline_items(
        &mut self,
        title: &str,
        selection: &[story_storage::OutlineItemIdentity],
    ) -> Result<(uuid::Uuid, NodeId)> {
        Ok(self.store.group_outline_items(title, selection)?)
    }
    pub fn ungroup_outline_group(&mut self, group: NodeId) -> Result<uuid::Uuid> {
        Ok(self.store.ungroup_outline_group(group)?)
    }
    pub fn latest_outline_group(&self, undone: bool) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_outline_group(undone)?)
    }
    pub fn undo_outline_group(&mut self, operation: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.undo_outline_group(operation)?)
    }
    pub fn redo_outline_group(&mut self, operation: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_outline_group(operation)?)
    }
    pub fn duplicate_structural_node(&mut self, node: NodeId) -> Result<NodeId> {
        Ok(self.store.duplicate_structural_node(node)?)
    }
    /// Duplicate a set of independent Outline roots as one author operation.
    ///
    /// Source documents are loaded before the first copy is written, so stale
    /// or unreadable source content cannot leave a partial result. If a later
    /// copy still fails (for example, because storage rejects a write), copies
    /// already created by this call are moved to recoverable Removed Documents
    /// before the error is returned. Existing author content is never removed.
    pub fn duplicate_outline_items(
        &mut self,
        items: &[story_storage::OutlineItemIdentity],
    ) -> Result<Vec<story_storage::OutlineItemIdentity>> {
        if items.is_empty() {
            return Err(AppError::Domain(
                "select at least one Outline item to duplicate".into(),
            ));
        }
        let all_nodes = self.store.list_structural_nodes()?;
        let all_scenes = self.store.list_scene_placement_summaries(false)?;
        let all_units = self.store.list_content_units(false)?;
        let mut unique = std::collections::HashSet::new();
        for item in items {
            if !unique.insert(*item) {
                return Err(AppError::Domain(
                    "the same Outline item was selected more than once".into(),
                ));
            }
            match item {
                story_storage::OutlineItemIdentity::Structural(id) => {
                    if !all_nodes.iter().any(|node| node.id == *id) {
                        return Err(AppError::Domain(format!(
                            "selected structural item {id} no longer exists; nothing was duplicated"
                        )));
                    }
                }
                story_storage::OutlineItemIdentity::Scene(id) => {
                    self.store.get_scene(*id)?;
                }
            }
        }

        // Preflight every selected subtree's stored text before any mutation.
        // This catches missing/corrupt managed manuscript files across later
        // selections before the first copy is created.
        let mut node_ids = std::collections::HashSet::<NodeId>::new();
        let mut scene_ids = std::collections::HashSet::<SceneId>::new();
        for item in items {
            match item {
                story_storage::OutlineItemIdentity::Structural(root) => {
                    node_ids.insert(*root);
                }
                story_storage::OutlineItemIdentity::Scene(root) => {
                    scene_ids.insert(*root);
                }
            }
        }
        loop {
            let before_nodes = node_ids.len();
            let before_scenes = scene_ids.len();
            for node in &all_nodes {
                if node
                    .parent_id
                    .is_some_and(|parent| node_ids.contains(&parent))
                    || node
                        .parent_scene_id
                        .is_some_and(|parent| scene_ids.contains(&parent))
                {
                    node_ids.insert(node.id);
                }
            }
            for scene in &all_scenes {
                if scene
                    .parent_id
                    .is_some_and(|parent| node_ids.contains(&parent))
                    || scene
                        .parent_scene_id
                        .is_some_and(|parent| scene_ids.contains(&parent))
                {
                    scene_ids.insert(scene.scene_id);
                }
            }
            if node_ids.len() == before_nodes && scene_ids.len() == before_scenes {
                break;
            }
        }
        for id in &scene_ids {
            self.store.load_text(*id)?;
        }
        for unit in &all_units {
            if unit
                .parent_id
                .is_some_and(|parent| node_ids.contains(&parent))
            {
                self.store.load_content_unit_text(unit.id)?;
            }
        }

        let mut copies = Vec::with_capacity(items.len());
        let group_structural_history = items.len() > 1
            && items
                .iter()
                .all(|item| matches!(item, story_storage::OutlineItemIdentity::Structural(_)));
        let mut structural_history = Vec::with_capacity(items.len());
        for item in items {
            let result = match item {
                story_storage::OutlineItemIdentity::Structural(id) => self
                    .store
                    .duplicate_structural_node(*id)
                    .map(story_storage::OutlineItemIdentity::Structural)
                    .map_err(AppError::from),
                story_storage::OutlineItemIdentity::Scene(id) => self
                    .store
                    .duplicate_scene(*id)
                    .map(story_storage::OutlineItemIdentity::Scene)
                    .map_err(AppError::from),
            };
            match result {
                Ok(copy) => {
                    if group_structural_history {
                        match self.store.latest_structural_batch_creation(false) {
                            Ok(Some((history, root)))
                                if copy == story_storage::OutlineItemIdentity::Structural(root) =>
                            {
                                structural_history.push(history);
                            }
                            Ok(_) => {}
                            Err(error) => {
                                copies.push(copy);
                                let rollback_errors = copies
                                    .iter()
                                    .rev()
                                    .filter_map(|copy| match copy {
                                        story_storage::OutlineItemIdentity::Structural(id) => {
                                            self.store.archive_structural_subtree(*id).err().map(
                                                |rollback_error| {
                                                    format!("{copy:?}: {rollback_error}")
                                                },
                                            )
                                        }
                                        story_storage::OutlineItemIdentity::Scene(_) => None,
                                    })
                                    .collect::<Vec<_>>();
                                return if rollback_errors.is_empty() {
                                    Err(AppError::Domain(format!(
                                        "Outline items were copied, but creation history could not be read; copies were moved to recoverable Removed Documents: {error}"
                                    )))
                                } else {
                                    Err(AppError::Domain(format!(
                                        "Outline copy history could not be read ({error}); rollback was incomplete for {}. The copies remain recoverable and were not deleted.",
                                        rollback_errors.join(", ")
                                    )))
                                };
                            }
                        }
                    }
                    copies.push(copy);
                }
                Err(error) => {
                    let mut rollback_errors = Vec::new();
                    for copy in copies.iter().rev() {
                        let rollback = match copy {
                            story_storage::OutlineItemIdentity::Structural(id) => {
                                self.store.archive_structural_subtree(*id).map(|_| ())
                            }
                            story_storage::OutlineItemIdentity::Scene(id) => {
                                self.store.archive_scene(*id)
                            }
                        };
                        if let Err(rollback_error) = rollback {
                            rollback_errors.push(format!("{copy:?}: {rollback_error}"));
                        }
                    }
                    return if rollback_errors.is_empty() {
                        Err(AppError::Domain(format!(
                            "Outline duplication failed and earlier copies were moved to recoverable Removed Documents: {error}"
                        )))
                    } else {
                        Err(AppError::Domain(format!(
                            "Outline duplication failed ({error}); rollback was incomplete for {}. The copies remain recoverable and were not deleted.",
                            rollback_errors.join(", ")
                        )))
                    };
                }
            }
        }
        if group_structural_history
            && structural_history.len() == copies.len()
            && let Err(error) = self
                .store
                .merge_structural_batch_creation_history(&structural_history)
        {
            let mut rollback_errors = Vec::new();
            for copy in copies.iter().rev() {
                if let story_storage::OutlineItemIdentity::Structural(id) = copy
                    && let Err(rollback_error) = self.store.archive_structural_subtree(*id)
                {
                    rollback_errors.push(format!("{copy:?}: {rollback_error}"));
                }
            }
            return if rollback_errors.is_empty() {
                Err(AppError::Domain(format!(
                    "Outline items were duplicated but their Undo history could not be grouped; the copies were moved to recoverable Removed Documents: {error}"
                )))
            } else {
                Err(AppError::Domain(format!(
                    "Outline history grouping failed ({error}); rollback was incomplete for {}. The copies remain recoverable and were not deleted.",
                    rollback_errors.join(", ")
                )))
            };
        }
        Ok(copies)
    }
}
