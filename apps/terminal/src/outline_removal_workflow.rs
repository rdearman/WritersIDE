//! Outliner removal, restore and removed-item browsing workflows.

use super::*;

impl AppState {
    pub(super) fn toggle_removed_scenes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let entering_removed = !self.removed_scenes_list;
        if entering_removed {
            let selected_outline_chapter = if self.workspace == Workspace::Outline {
                match outline_rows(self).get(self.selected) {
                    Some(OutlineRow::Chapter { id, .. }) => Some((*id, true)),
                    _ => None,
                }
            } else {
                None
            };
            self.removed_scenes_return = Some(RemovedScenesReturn {
                workspace: self.workspace,
                scene: selected_scene_for_workspace(self),
                chapter: self.selected_card_chapter.or(selected_outline_chapter),
            });
        }
        if self.workspace != Workspace::Cards {
            self.switch(Workspace::Cards);
        }
        self.removed_scenes_list = entering_removed;
        self.selected_card_chapter = None;
        self.selected = 0;
        self.refresh()?;
        if !entering_removed && let Some(previous) = self.removed_scenes_return.take() {
            self.workspace = previous.workspace;
            let previous_chapter = previous.chapter.filter(|(id, _)| {
                self.app
                    .list_structural_nodes()
                    .is_ok_and(|nodes| nodes.iter().any(|node| node.id == *id))
            });
            if self.workspace == Workspace::Cards {
                self.selected_card_chapter = previous_chapter;
            } else if let Some((chapter, _)) = previous_chapter {
                self.selected = outline_rows(self)
                    .iter()
                    .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
                    .unwrap_or(self.selected);
            }
            if let Some(scene) = previous.scene {
                self.selected_card_chapter = None;
                if self.workspace == Workspace::Outline {
                    self.select_scene_in_current_outliner(scene);
                } else {
                    self.selected = scene_card_ids(self)
                        .iter()
                        .position(|candidate| *candidate == scene)
                        .unwrap_or(0);
                }
            }
        }
        self.message = if entering_removed {
            "Removed Scenes · select a scene and choose Restore Selected Scene".into()
        } else {
            "Returned to Outline · previous selection restored where available".into()
        };
        Ok(())
    }
    pub(super) fn begin_scene_removal(
        &mut self,
        restoring: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !matches!(self.workspace, Workspace::Cards | Workspace::Outline) {
            self.message = "Open the manuscript Outline and select a scene first".into();
            return Ok(());
        }
        if restoring != self.removed_scenes_list {
            self.message = if restoring {
                "Show Removed Scenes and select a scene to restore".into()
            } else {
                "Select an active scene to move to Removed Scenes".into()
            };
            return Ok(());
        }
        let Some(id) = selected_scene_for_workspace(self) else {
            self.message = if restoring {
                "There are no removed scenes to restore".into()
            } else {
                "Select a scene to remove".into()
            };
            return Ok(());
        };
        if self.focused_pane_buffer_is_dirty() && self.focused_scene_id() == Some(id) {
            self.message =
                "Save or cancel this scene's unsaved edits before moving it to Removed Scenes"
                    .into();
            return Ok(());
        }
        let scene = self.app.get_scene(id)?;
        self.destructive_actions.set_scene(SceneRemovalDialog {
            id,
            title: scene.scene.title,
            restoring,
        });
        Ok(())
    }
    pub(super) fn finish_scene_removal(
        &mut self,
        dialog: SceneRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if dialog.restoring {
            self.app.restore_archived_scene(dialog.id)?;
            self.removed_scenes_list = false;
            self.removed_scenes_return = None;
        } else {
            self.app.archive_scene(dialog.id)?;
            if self.focused_scene_id() == Some(dialog.id) {
                let return_workspace = self
                    .focused_registered_pane()
                    .map(|pane| pane.workspace)
                    .unwrap_or(self.workspace);
                self.cursor = (0, 0);
                self.clear_focused_manuscript_identity();
                // Clearing the active document normally returns an Editor
                // pane to an empty scratch buffer. When removal was initiated
                // from an authoring browser, keep that browser as the active
                // workspace so its restore and structural commands remain
                // available without a detour through View.
                if matches!(return_workspace, Workspace::Outline | Workspace::Cards) {
                    self.workspace = return_workspace;
                    if let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id()) {
                        pane.workspace = return_workspace;
                    }
                }
            }
        }
        self.destructive_actions.clear_scene();
        self.selected = self.selected.saturating_sub(usize::from(!dialog.restoring));
        self.refresh()?;
        if dialog.restoring {
            self.selected = scene_card_ids(self)
                .iter()
                .position(|scene| *scene == dialog.id)
                .unwrap_or(self.selected);
        }
        self.message = if dialog.restoring {
            format!(
                "Restored scene ‘{}’ to its original manuscript position",
                dialog.title
            )
        } else {
            format!(
                "Moved scene ‘{}’ to Removed Scenes · prose, identity and links preserved",
                dialog.title
            )
        };
        Ok(())
    }
    pub(super) fn toggle_removed_content_units(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            self.switch(Workspace::Outline);
        }
        self.removed_content_units_list = !self.removed_content_units_list;
        self.removed_structural_nodes_list = false;
        self.selected = 0;
        self.message = if self.removed_content_units_list {
            "Removed Prose Documents · select a document and choose Restore Selected Prose Document"
                .into()
        } else {
            "Outline · chapters and sections · chapter prose remains independent of scenes".into()
        };
        Ok(())
    }
    pub(super) fn toggle_removed_structural_nodes(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            self.switch(Workspace::Outline);
        }
        self.removed_structural_nodes_list = !self.removed_structural_nodes_list;
        self.removed_content_units_list = false;
        self.selected = 0;
        self.message = if self.removed_structural_nodes_list {
            "Removed Sections and Chapters · select one and choose Restore Selected Section or Chapter".into()
        } else {
            "Outline · select a section or chapter to remove, move or restore".into()
        };
        Ok(())
    }
    pub(super) fn begin_structural_node_removal(
        &mut self,
        restoring: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if focused_workspace(self) != Workspace::Outline {
            self.message = "Open Outline and select a section or chapter first".into();
            return Ok(());
        }
        if restoring != self.removed_structural_nodes_list {
            self.message = if restoring {
                "Show Removed Sections and Chapters and select one to restore"
            } else {
                "Return to the active Outline first"
            }
            .into();
            return Ok(());
        }
        let Some(row @ (OutlineRow::Section { .. } | OutlineRow::Chapter { .. })) =
            focused_outline_row(self)
        else {
            self.message = "Select a section or chapter first".into();
            return Ok(());
        };
        let id = match row {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => id,
            _ => unreachable!(),
        };
        let node = if restoring {
            self.app.list_archived_structural_nodes()?
        } else {
            self.app.list_structural_nodes()?
        }
        .into_iter()
        .find(|node| node.id == id)
        .ok_or("selected section or chapter no longer exists")?;
        let active_nodes = self.app.list_structural_nodes()?;
        let mut subtree_ids = vec![id];
        let mut changed = true;
        while changed {
            changed = false;
            for candidate in &active_nodes {
                if candidate
                    .parent_id
                    .is_some_and(|parent| subtree_ids.contains(&parent))
                    && !subtree_ids.contains(&candidate.id)
                {
                    subtree_ids.push(candidate.id);
                    changed = true;
                }
            }
        }
        let subtree_chapters: Vec<_> = active_nodes
            .iter()
            .filter(|candidate| subtree_ids.contains(&candidate.id) && candidate.kind == "chapter")
            .map(|candidate| candidate.id)
            .collect();
        let scenes: Vec<_> = self
            .app
            .list_scenes(true)?
            .into_iter()
            .filter(|scene| {
                scene
                    .chapter_id
                    .is_some_and(|chapter| subtree_chapters.contains(&chapter))
            })
            .collect();
        let mut included_scene_count = 0;
        let mut excluded_scene_count = 0;
        for scene in &scenes {
            // Archived scenes are already outside the active manuscript and
            // should not be presented as a change to current Compile output.
            if scene.scene.archived {
                continue;
            }
            if self.app.scene_is_included(scene.scene.id)? {
                included_scene_count += 1;
            } else {
                excluded_scene_count += 1;
            }
        }
        let units: Vec<_> = self
            .app
            .list_content_units(true)?
            .into_iter()
            .filter(|unit| {
                unit.parent_id
                    .is_some_and(|parent| subtree_ids.contains(&parent))
            })
            .collect();
        let owned_units: Vec<_> = units
            .iter()
            .filter(|unit| unit.parent_id == Some(id))
            .collect();
        let descendant_nodes = subtree_ids.len().saturating_sub(1) as u32;
        let can_rehome_scenes = !restoring
            && node.kind == "chapter"
            && descendant_nodes == 0
            && (!scenes.is_empty() || !units.is_empty());
        let direct_children = active_nodes
            .iter()
            .filter(|candidate| candidate.parent_id == Some(id))
            .count();
        let can_promote_children = !restoring
            && self.app.get_project()?.book_type == story_core::BookType::Nonfiction
            && node.kind == "section"
            && direct_children > 0;
        let target_sections = active_nodes
            .iter()
            .filter(|candidate| {
                candidate.kind == "section"
                    && candidate.id != id
                    && Some(candidate.id) != node.parent_id
                    && !subtree_ids.contains(&candidate.id)
            })
            .map(|candidate| candidate.id)
            .collect();
        let target_prose_sections: Vec<story_core::NodeId> = active_nodes
            .iter()
            .filter(|candidate| {
                candidate.kind == "section"
                    && candidate.id != id
                    && !subtree_ids.contains(&candidate.id)
            })
            .map(|candidate| candidate.id)
            .collect();
        let target_chapters: Vec<story_core::NodeId> = active_nodes
            .iter()
            .filter(|candidate| {
                candidate.kind == "chapter"
                    && candidate.id != id
                    && !subtree_ids.contains(&candidate.id)
            })
            .map(|candidate| candidate.id)
            .collect();
        let keep_chapter_prose = !units.is_empty() && !target_chapters.is_empty();
        let can_rehome_section_prose = !restoring
            && node.kind == "section"
            && owned_units.iter().any(|unit| !unit.archived)
            && !target_prose_sections.is_empty();
        let keep_section_prose = can_rehome_section_prose;
        let target_prose_section_index = node
            .parent_id
            .and_then(|parent| target_prose_sections.iter().position(|id| *id == parent))
            .unwrap_or(0);
        self.destructive_actions
            .set_structural_node(StructuralNodeRemovalDialog {
                id,
                title: node.title,
                kind: node.kind,
                restoring,
                descendant_nodes,
                scene_count: scenes.len() as u32,
                scene_words: scenes
                    .iter()
                    .map(|scene| u64::from(scene.actual_words))
                    .sum(),
                included_scene_count,
                excluded_scene_count,
                content_unit_count: units.len() as u32,
                content_unit_words: units.iter().map(|unit| u64::from(unit.actual_words)).sum(),
                can_rehome_scenes,
                can_promote_children,
                can_rehome_section_prose,
                target_sections,
                target_section_index: 0,
                target_prose_sections,
                target_prose_section_index,
                target_chapters,
                target_index: 0,
                keep_chapter_prose,
                keep_section_prose,
                owned_content_unit_count: owned_units.iter().filter(|unit| !unit.archived).count()
                    as u32,
                owned_content_unit_words: owned_units
                    .iter()
                    .filter(|unit| !unit.archived)
                    .map(|unit| u64::from(unit.actual_words))
                    .sum(),
                choice: if can_rehome_scenes || can_promote_children || can_rehome_section_prose {
                    0
                } else {
                    2
                },
            });
        Ok(())
    }
    pub(super) fn finish_structural_node_removal(
        &mut self,
        dialog: StructuralNodeRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if dialog.restoring {
            self.app.restore_latest_structural_removal(dialog.id)?;
            self.removed_structural_nodes_list = false;
        } else if dialog.can_rehome_scenes && dialog.choice < 2 {
            let scene_destination = if dialog.scene_count > 0 && dialog.choice == 1 {
                let Some(target) = dialog.target_chapters.get(dialog.target_index).copied() else {
                    self.message = "Create another chapter before moving these scenes".into();
                    return Ok(());
                };
                Some(target)
            } else {
                None
            };
            let retain_prose_in_active_chapter = dialog.content_unit_count > 0
                && dialog.keep_chapter_prose
                && !(dialog.scene_count == 0 && dialog.choice == 1);
            let prose_destination = if retain_prose_in_active_chapter {
                let Some(target) = dialog.target_chapters.get(dialog.target_index).copied() else {
                    self.message = "Choose a destination chapter for the prose or move it to Removed Documents".into();
                    return Ok(());
                };
                Some(target)
            } else {
                None
            };
            self.app.remove_chapter_rehome_scenes_and_prose(
                dialog.id,
                scene_destination,
                prose_destination,
            )?;
        } else if dialog.can_promote_children && dialog.choice < 2 {
            let child_destination = if dialog.choice == 0 {
                self.app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == dialog.id)
                    .and_then(|node| node.parent_id)
            } else {
                let Some(target) = dialog
                    .target_sections
                    .get(dialog.target_section_index)
                    .copied()
                else {
                    self.message = "Create another section before moving these subsections".into();
                    return Ok(());
                };
                Some(target)
            };
            let prose_destination = if dialog.keep_section_prose {
                dialog
                    .target_prose_sections
                    .get(dialog.target_prose_section_index)
                    .copied()
            } else {
                None
            };
            self.app.promote_section_children_and_rehome_prose(
                dialog.id,
                child_destination,
                prose_destination,
            )?;
        } else if dialog.can_rehome_section_prose
            && !dialog.can_promote_children
            && dialog.choice == 0
        {
            let Some(destination) = dialog
                .target_prose_sections
                .get(dialog.target_prose_section_index)
                .copied()
            else {
                self.message = "Create another section before moving this prose".into();
                return Ok(());
            };
            self.app.promote_section_children_and_rehome_prose(
                dialog.id,
                None,
                Some(destination),
            )?;
        } else {
            self.app.archive_structural_subtree(dialog.id)?;
        }
        self.destructive_actions.clear_structural_node();
        self.selected = if dialog.restoring {
            outline_rows(self).iter().position(|row| matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == dialog.id)).unwrap_or(0)
        } else {
            self.selected.saturating_sub(1)
        };
        let chapter_prose_summary = if dialog.content_unit_count == 0 {
            String::new()
        } else if dialog.keep_chapter_prose {
            let destination = dialog
                .target_chapters
                .get(dialog.target_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected chapter".into());
            format!(
                " · {} prose document(s) kept in ‘{}’",
                dialog.content_unit_count, destination
            )
        } else {
            format!(
                " · {} prose document(s) retained in Removed Documents",
                dialog.content_unit_count
            )
        };
        let section_prose_summary = if dialog.owned_content_unit_count == 0 {
            String::new()
        } else if dialog.keep_section_prose && dialog.choice < 2 {
            let destination = dialog
                .target_prose_sections
                .get(dialog.target_prose_section_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected section".into());
            format!(
                " · {} heading prose document(s) kept in ‘{}’",
                dialog.owned_content_unit_count, destination
            )
        } else {
            format!(
                " · {} heading prose document(s) retained in Removed Documents",
                dialog.owned_content_unit_count
            )
        };
        self.message = if dialog.restoring {
            format!(
                "Restored {} ‘{}’ to its original place",
                dialog.kind, dialog.title
            )
        } else if dialog.can_rehome_scenes && dialog.scene_count == 0 && dialog.choice == 0 {
            let destination = dialog
                .target_chapters
                .get(dialog.target_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected chapter".into());
            format!(
                "Removed chapter ‘{}’ · {} prose document(s) kept in ‘{}’ · recoverable",
                dialog.title, dialog.content_unit_count, destination
            )
        } else if dialog.can_rehome_scenes && dialog.scene_count == 0 && dialog.choice == 1 {
            format!(
                "Removed chapter ‘{}’ · {} prose document(s) retained in Removed Documents · recoverable",
                dialog.title, dialog.content_unit_count
            )
        } else if dialog.can_rehome_scenes && dialog.choice == 0 {
            format!(
                "Removed chapter ‘{}’ · {} scene(s) moved to Unplaced{} · recoverable",
                dialog.title, dialog.scene_count, chapter_prose_summary
            )
        } else if dialog.can_rehome_scenes && dialog.choice == 1 {
            let destination = dialog
                .target_chapters
                .get(dialog.target_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected chapter".into());
            format!(
                "Removed chapter ‘{}’ · {} scene(s) moved to ‘{}’{} · recoverable",
                dialog.title, dialog.scene_count, destination, chapter_prose_summary
            )
        } else if dialog.can_promote_children && dialog.choice == 0 {
            format!(
                "Removed section ‘{}’ · child sections promoted to parent{} · recoverable",
                dialog.title, section_prose_summary
            )
        } else if dialog.can_promote_children && dialog.choice == 1 {
            let destination = dialog
                .target_sections
                .get(dialog.target_section_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected section".into());
            format!(
                "Removed section ‘{}’ · child sections moved to ‘{}’{} · recoverable",
                dialog.title, destination, section_prose_summary
            )
        } else if dialog.can_rehome_section_prose && !dialog.can_promote_children {
            if dialog.choice == 0 {
                let destination = dialog
                    .target_prose_sections
                    .get(dialog.target_prose_section_index)
                    .and_then(|target| {
                        self.app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == *target)
                            .map(|node| node.title)
                    })
                    .unwrap_or_else(|| "selected section".into());
                format!(
                    "Removed section ‘{}’ · {} prose document(s) kept in ‘{}’ · recoverable",
                    dialog.title, dialog.owned_content_unit_count, destination
                )
            } else {
                format!(
                    "Removed section ‘{}’ · {} prose document(s) retained in Removed Documents · recoverable",
                    dialog.title, dialog.owned_content_unit_count
                )
            }
        } else {
            format!(
                "Moved {} ‘{}’ and its contents to Removed Documents · identity retained",
                dialog.kind, dialog.title
            )
        };
        Ok(())
    }
    pub(super) fn selected_content_unit_for_removal(&self) -> Option<story_core::ContentUnitId> {
        match outline_rows(self).get(self.selected)? {
            OutlineRow::ContentUnit(id) if !self.removed_content_units_list => Some(*id),
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }
                if !self.removed_content_units_list =>
            {
                let kind = self
                    .app
                    .list_structural_nodes()
                    .ok()?
                    .into_iter()
                    .find(|node| node.id == *id)
                    .and_then(|node| match node.kind.as_str() {
                        "chapter" => Some(story_core::ContentUnitKind::ChapterBody),
                        "section" => Some(story_core::ContentUnitKind::SectionBody),
                        _ => None,
                    })?;
                self.app
                    .list_content_units(false)
                    .ok()?
                    .into_iter()
                    .find(|unit| unit.parent_id == Some(*id) && unit.kind == kind)
                    .map(|unit| unit.id)
            }
            _ => None,
        }
    }

    pub(super) fn begin_content_unit_removal(
        &mut self,
        restoring: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            self.message = "Open Outline and select a prose document first".into();
            return Ok(());
        }
        if restoring != self.removed_content_units_list {
            self.message = if restoring {
                "Show Removed Prose Documents and select one to restore".into()
            } else {
                "Select chapter or section prose in Outline first".into()
            };
            return Ok(());
        }
        let Some(row) = outline_rows(self).get(self.selected).cloned() else {
            self.message = "Select a chapter or section prose document first".into();
            return Ok(());
        };
        let id = if restoring {
            match row {
                OutlineRow::ContentUnit(id) => id,
                _ => {
                    self.message = "Select a removed prose document first".into();
                    return Ok(());
                }
            }
        } else if let Some(id) = self.selected_content_unit_for_removal() {
            id
        } else {
            self.message = "Select a chapter or section with its own prose document first".into();
            return Ok(());
        };
        if !restoring && self.content_unit_buffer_is_dirty(id) {
            self.message = "Save or cancel this document's unsaved edits before removing it".into();
            return Ok(());
        }
        let unit = self.app.get_content_unit(id)?;
        self.destructive_actions
            .set_content_unit(ContentUnitRemovalDialog {
                id,
                title: unit.title,
                restoring,
            });
        Ok(())
    }
    pub(super) fn finish_content_unit_removal(
        &mut self,
        dialog: ContentUnitRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let unit_parent = self.app.get_content_unit(dialog.id)?.parent_id;
        if dialog.restoring {
            self.app.restore_archived_content_unit(dialog.id)?;
            self.removed_content_units_list = false;
        } else {
            if self.content_unit_buffer_is_dirty(dialog.id) {
                self.destructive_actions.clear_content_unit();
                self.message =
                    "Save or cancel this document's unsaved edits before removing it".into();
                return Ok(());
            }
            self.app.archive_content_unit(dialog.id)?;
            let buffer_key = format!("content-unit:{}", dialog.id);
            let affected_panes = self
                .pane_states
                .panes()
                .iter()
                .filter(|pane| pane.source_key == buffer_key)
                .map(|pane| pane.id())
                .collect::<Vec<_>>();
            for pane_id in affected_panes {
                let scratch_key = self.editor.create_scratch_buffer();
                if let Some(pane) = self.pane_states.get_mut(pane_id) {
                    pane.source_key = scratch_key.clone();
                    pane.scene_id = None;
                    pane.shared_scene = false;
                    pane.content.clear();
                    if pane.workspace == Workspace::Editor {
                        pane.title = "Scratch".into();
                        pane.cursor = (0, 0);
                        pane.scroll = 0;
                        pane.editor_selection = None;
                        pane.narrowed_passage = None;
                        pane.extra_cursors.clear();
                        pane.selection_anchor = None;
                        pane.text_selection_anchor = None;
                    }
                }
                if pane_id == self.focused_pane_id() {
                    self.editor.ensure_buffer(scratch_key.clone());
                    #[cfg(test)]
                    self.editor.activate(scratch_key);
                }
            }
        }
        self.destructive_actions.clear_content_unit();
        let rows = outline_rows(self);
        self.selected = unit_parent
            .and_then(|parent| {
                rows.iter().position(|row| match row {
                    OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                        *id == parent
                    }
                    _ => false,
                })
            })
            .or_else(|| {
                dialog
                    .restoring
                    .then(|| {
                        rows.iter()
                            .position(|row| *row == OutlineRow::ContentUnit(dialog.id))
                    })
                    .flatten()
            })
            .unwrap_or_else(|| self.selected.saturating_sub(usize::from(!dialog.restoring)));
        self.message = if dialog.restoring {
            format!(
                "Restored prose document ‘{}’ to its original location",
                dialog.title
            )
        } else {
            format!(
                "Moved ‘{}’ to Removed Prose Documents · text and identity preserved",
                dialog.title
            )
        };
        Ok(())
    }
}
