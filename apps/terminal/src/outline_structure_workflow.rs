//! Outline structural creation, title editing, grouping and duplication flows.
//!
//! The UI coordinates selection and confirmation; hierarchy invariants and
//! persistent mutations remain delegated to shared outline/application services.

use super::*;

impl AppState {
    pub(super) fn start_scene_creation(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.mode = Some('N');
        self.prompt.clear();
        self.message = if self.workspace == Workspace::Outline
            && matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::Book(_))
            ) {
            "New Scene directly in the Book · enter a title or Esc to cancel".into()
        } else if self.workspace == Workspace::Outline
            && matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::Scene(_))
            )
        {
            "New Scene beneath the selected Scene · enter a title or Esc to cancel".into()
        } else if self.workspace == Workspace::Outline
            && matches!(
                outline_rows(self).get(self.selected),
                Some(OutlineRow::Scene(_))
            )
        {
            "New Scene after the selected Scene · enter a title or Esc to cancel".into()
        } else if self.selected_card_chapter.is_some()
            || (self.workspace == Workspace::Outline
                && matches!(
                    outline_rows(self).get(self.selected),
                    Some(
                        OutlineRow::Section { .. }
                            | OutlineRow::Chapter { .. }
                            | OutlineRow::Scene(_)
                    )
                ))
        {
            "New scene at the selected outline location · enter a title or Esc to cancel".into()
        } else {
            "New scene · enter a title · it will remain Unplaced until placed".into()
        };
        Ok(())
    }

    pub(super) fn start_scene_rename(&mut self) {
        let Some(scene) = selected_scene_for_workspace(self) else {
            self.message = "Select a scene in the Outline before renaming it".into();
            return;
        };
        let Ok(record) = self.app.get_scene(scene) else {
            self.message = "Selected scene could not be loaded · its title was not changed".into();
            return;
        };
        self.mode = Some('T');
        self.prompt = record.scene.title;
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message =
            "Rename title · arrows/Home/End edit · Ctrl+A select all · Enter saves · Esc cancels"
                .into();
    }

    pub(super) fn start_selected_outline_rename(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace == Workspace::Cards {
            if selected_scene_for_workspace(self).is_some() {
                self.start_scene_rename();
            } else if let Some((id, _)) = self.selected_card_chapter {
                let title = self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|candidate| candidate.id == id)
                    .map(|node| node.title)
                    .ok_or("selected chapter no longer exists")?;
                self.mode = Some('J');
                self.prompt = title;
                self.prompt_cursor = grapheme_count(&self.prompt);
                self.prompt_selection_anchor = None;
                self.message = "Rename chapter · arrows/Home/End edit · Ctrl+A select all · Enter saves · Esc cancels".into();
            } else {
                self.message = "Select a scene or chapter heading to rename".into();
            }
            return Ok(());
        }
        match outline_rows(self).get(self.selected).cloned() {
            Some(OutlineRow::Scene(id)) => {
                self.select_scene_in_current_outliner(id);
                self.start_scene_rename();
            }
            Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => {
                let title = self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|candidate| candidate.id == id)
                    .map(|node| node.title)
                    .ok_or("selected outline item no longer exists")?;
                self.mode = Some('J');
                self.prompt = title;
                self.prompt_cursor = grapheme_count(&self.prompt);
                self.prompt_selection_anchor = None;
                self.message = "Rename title · arrows/Home/End edit · Ctrl+A select all · Enter saves · Esc cancels".into();
            }
            Some(OutlineRow::ContentUnit(id)) => {
                let title = self
                    .app
                    .list_content_units(false)?
                    .into_iter()
                    .find(|unit| unit.id == id)
                    .map(|unit| unit.title)
                    .ok_or("selected document no longer exists")?;
                self.mode = Some('U');
                self.prompt = title;
                self.prompt_cursor = grapheme_count(&self.prompt);
                self.prompt_selection_anchor = None;
                self.message = "Rename title · arrows/Home/End edit · Ctrl+A select all · Enter saves · Esc cancels".into();
            }
            Some(OutlineRow::Book(_)) => {
                self.message = "Rename the Book title through Project Details".into();
            }
            None => self.message = "Select an outline item to rename".into(),
        }
        Ok(())
    }

    pub(super) fn handle_title_field_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        match key.code {
            KeyCode::Esc => {
                let heading = matches!(self.mode, Some('J' | 'U'));
                self.mode = None;
                self.prompt.clear();
                self.prompt_selection_anchor = None;
                self.message = if heading {
                    "Title unchanged".into()
                } else {
                    "Scene title unchanged".into()
                };
            }
            KeyCode::Enter => self.command()?,
            _ => match edit_single_line(
                &mut self.prompt,
                &mut self.prompt_cursor,
                &mut self.prompt_selection_anchor,
                key,
                self.clipboard_state.text_mut(),
            ) {
                SingleLineEditResult::Copied => {
                    self.message = "Selected title text copied to WIDE's clipboard".into()
                }
                SingleLineEditResult::Cut => {
                    self.message = "Selected title text cut to WIDE's clipboard".into()
                }
                SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
            },
        }
        Ok(())
    }

    pub(super) fn delete_selected_outline_item(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let workspace = focused_workspace(self);
        if !is_manuscript_outliner(workspace) {
            self.message = "Open Outline and select a manuscript item first".into();
            return Ok(());
        }
        if self.removed_structural_nodes_list
            || self.removed_content_units_list
            || self.removed_scenes_list
        {
            self.message = "Return to the active Outline before deleting an item".into();
            return Ok(());
        }
        if workspace == Workspace::Cards {
            if selected_scene_for_workspace(self).is_some() {
                return self.begin_scene_removal(false);
            }
            if let Some((id, _)) = self.selected_card_chapter {
                // Scene Cards selects chapter headers as well as scenes. Route
                // generic Delete to the same recoverable structural removal
                // flow used by tree Outline.
                self.switch_view_in_focused_window(Workspace::Outline)?;
                if let Some(index) = self
                    .focused_registered_pane()
                    .map(|pane| outline_rows_for_pane(self, pane))
                    .unwrap_or_default()
                    .iter()
                    .position(|row| {
                    matches!(row, OutlineRow::Section { id: row_id, .. } | OutlineRow::Chapter { id: row_id, .. } if *row_id == id)
                }) {
                    self.selected = index;
                    if let Some(pane) = self.focused_registered_pane_mut() {
                        pane.selected = index;
                    }
                    return self.begin_structural_node_removal(false);
                }
                self.message = "The selected outline item is no longer available".into();
                return Ok(());
            }
            self.message = "Select a scene or chapter heading to delete".into();
            return Ok(());
        }
        match focused_outline_row(self).as_ref() {
            Some(OutlineRow::Scene(_)) => self.begin_scene_removal(false),
            Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => {
                self.begin_structural_node_removal(false)
            }
            Some(OutlineRow::ContentUnit(_)) => self.begin_content_unit_removal(false),
            Some(OutlineRow::Book(_)) => {
                self.message = "The Book root cannot be deleted".into();
                Ok(())
            }
            None => {
                self.message = "Select a manuscript item to delete".into();
                Ok(())
            }
        }
    }

    pub(super) fn outline_items_for_clipboard_copy(
        &self,
    ) -> Result<Vec<OutlineClipboardItem>, String> {
        let selected_nodes = self
            .selected_structural_nodes
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let selected_scenes = self.selected_scenes.clone();
        if selected_nodes.is_empty() && selected_scenes.is_empty() {
            return Ok(match focused_outline_row(self) {
                Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => {
                    vec![OutlineClipboardItem::Structural(id)]
                }
                Some(OutlineRow::Scene(id)) => vec![OutlineClipboardItem::Scene(id)],
                _ => Vec::new(),
            });
        }

        let rows = outline_rows(self);
        let mut items = rows
            .iter()
            .filter_map(|row| match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }
                    if selected_nodes.contains(id) =>
                {
                    Some(OutlineClipboardItem::Structural(*id))
                }
                OutlineRow::Scene(id) if selected_scenes.contains(id) => {
                    Some(OutlineClipboardItem::Scene(*id))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if items.len() != selected_nodes.len() + selected_scenes.len() {
            return Err("all selected outline items must be visible before copying".into());
        }

        let nodes = self
            .app
            .list_structural_nodes()
            .map_err(|error| error.to_string())?;
        let node_parents = nodes
            .iter()
            .map(|node| (node.id, node.parent_id))
            .collect::<HashMap<_, _>>();
        let mut retained = Vec::with_capacity(items.len());
        for item in items.drain(..) {
            let mut parent = match item {
                OutlineClipboardItem::Structural(id) => node_parents.get(&id).copied().flatten(),
                OutlineClipboardItem::Scene(id) => {
                    self.app
                        .get_scene(id)
                        .map_err(|error| error.to_string())?
                        .chapter_id
                }
            };
            let mut nested_under_selected = false;
            while let Some(ancestor) = parent {
                if selected_nodes.contains(&ancestor) {
                    nested_under_selected = true;
                    break;
                }
                parent = node_parents.get(&ancestor).copied().flatten();
            }
            if !nested_under_selected {
                retained.push(item);
            }
        }
        Ok(retained)
    }

    pub(super) fn start_group_outline_items(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(reason) =
            command_by_id("outline.group").and_then(|spec| self.command_disabled_reason(spec))
        {
            self.message = reason.into();
            return Ok(());
        }
        self.mode = Some('G');
        self.prompt.clear();
        self.prompt_cursor = 0;
        self.prompt_selection_anchor = None;
        self.message =
            "Group title · Enter creates one Group around the selected siblings · Esc cancels"
                .into();
        Ok(())
    }

    pub(super) fn finish_group_outline_items(
        &mut self,
        title: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if title.trim().is_empty() {
            self.mode = Some('G');
            self.prompt.clear();
            self.prompt_cursor = 0;
            self.message = "Enter a Group title or press Esc to cancel".into();
            return Ok(());
        }
        let sources = self
            .outline_items_for_clipboard_copy()
            .map_err(|error| format!("selected Outline items could not be grouped: {error}"))?;
        let identities = sources
            .iter()
            .map(|source| match source {
                OutlineClipboardItem::Structural(id) => {
                    story_storage::OutlineItemIdentity::Structural(*id)
                }
                OutlineClipboardItem::Scene(id) => story_storage::OutlineItemIdentity::Scene(*id),
            })
            .collect::<Vec<_>>();
        match self.app.group_outline_items(title, &identities) {
            Ok((_, group)) => {
                self.refresh()?;
                if let Some(item) = outline_rows(self)
                    .iter()
                    .find(|row| matches!(row, OutlineRow::Section { id, .. } if *id == group))
                    .cloned()
                {
                    self.select_outline_item(item);
                }
                self.message = format!(
                    "Grouped {} sibling items · identities and order preserved · Undo available",
                    identities.len()
                );
            }
            Err(error) => {
                self.message = format!("Outline items were not grouped: {error}");
            }
        }
        Ok(())
    }

    pub(super) fn ungroup_selected_outline_group(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(reason) =
            command_by_id("outline.ungroup").and_then(|spec| self.command_disabled_reason(spec))
        {
            self.message = reason.into();
            return Ok(());
        }
        let Some(OutlineRow::Section { id: group, .. }) = focused_outline_row(self) else {
            self.message = "Select a Group in Outline first".into();
            return Ok(());
        };
        match self.app.ungroup_outline_group(group) {
            Ok(_) => {
                self.refresh()?;
                self.selected = self
                    .selected
                    .min(outline_rows(self).len().saturating_sub(1));
                self.message =
                    "Group removed · child order and identities preserved · Undo available".into();
            }
            Err(error) => self.message = format!("Group was not removed: {error}"),
        }
        Ok(())
    }

    pub(super) fn duplicate_selected_outline_item(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !is_manuscript_outliner(self.workspace)
            || self.removed_structural_nodes_list
            || self.removed_content_units_list
            || self.removed_scenes_list
        {
            self.message = "Return to the active manuscript Outline to duplicate an item".into();
            return Ok(());
        }
        if self.workspace == Workspace::Outline
            && (!self.selected_scenes.is_empty() || !self.selected_structural_nodes.is_empty())
        {
            let sources = self.outline_items_for_clipboard_copy().map_err(|error| {
                format!("selected Outline items could not be duplicated: {error}")
            })?;
            if sources.is_empty() {
                self.message = "Select a Scene, Chapter or Section to duplicate".into();
                return Ok(());
            }
            let nodes = self.app.list_structural_nodes()?;
            let mut titles = Vec::with_capacity(sources.len());
            for source in &sources {
                let title = match source {
                    OutlineClipboardItem::Structural(id) => nodes
                        .iter()
                        .find(|node| node.id == *id)
                        .map(|node| node.title.clone()),
                    OutlineClipboardItem::Scene(id) => {
                        self.app.get_scene(*id).ok().map(|scene| scene.scene.title)
                    }
                };
                let Some(title) = title else {
                    self.message =
                        "A selected Outline item changed · nothing was duplicated".into();
                    return Ok(());
                };
                titles.push(title);
            }
            let identities = sources
                .iter()
                .map(|source| match source {
                    OutlineClipboardItem::Structural(id) => {
                        story_storage::OutlineItemIdentity::Structural(*id)
                    }
                    OutlineClipboardItem::Scene(id) => {
                        story_storage::OutlineItemIdentity::Scene(*id)
                    }
                })
                .collect::<Vec<_>>();
            if let Err(error) = self.save_all_dirty_buffers() {
                self.message = format!(
                    "Outline duplication cancelled because pending manuscript edits could not be saved: {error}"
                );
                return Ok(());
            }
            let copied = match self.app.duplicate_outline_items(&identities) {
                Ok(copied) => copied,
                Err(error) => {
                    self.refresh()?;
                    self.message = format!("Outline duplication did not complete: {error}");
                    return Ok(());
                }
            };
            let copies = copied
                .into_iter()
                .zip(titles)
                .map(|(copy, title)| {
                    let copy = match copy {
                        story_storage::OutlineItemIdentity::Structural(id) => {
                            OutlineClipboardItem::Structural(id)
                        }
                        story_storage::OutlineItemIdentity::Scene(id) => {
                            OutlineClipboardItem::Scene(id)
                        }
                    };
                    (copy, title)
                })
                .collect::<Vec<_>>();
            self.refresh()?;
            let copied_ids = copies.iter().map(|(item, _)| *item).collect::<Vec<_>>();
            if let Some(index) = outline_rows(self).iter().position(|row| match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                    copied_ids.contains(&OutlineClipboardItem::Structural(*id))
                }
                OutlineRow::Scene(id) => copied_ids.contains(&OutlineClipboardItem::Scene(*id)),
                _ => false,
            }) {
                self.selected = index;
            }
            self.message = format!(
                "Duplicated {} selected top-level Outline item(s) with fresh identities · first copy selected",
                copies.len()
            );
            return Ok(());
        }
        if let Some(source) = selected_scene_for_workspace(self) {
            let source_title = self.app.get_scene(source)?.scene.title;
            let duplicate = self.app.duplicate_scene(source)?;
            self.refresh()?;
            if self.workspace == Workspace::Cards {
                self.selected = scene_card_ids(self)
                    .iter()
                    .position(|id| *id == duplicate)
                    .unwrap_or(self.selected);
            } else {
                self.selected = outline_rows(self)
                    .iter()
                    .position(|row| *row == OutlineRow::Scene(duplicate))
                    .unwrap_or(self.selected);
            }
            self.message = format!(
                "Duplicated ‘{source_title}’ · new scene selected · content and planning details retained"
            );
            return Ok(());
        }
        if self.workspace == Workspace::Cards
            && let Some((source, included)) = self.selected_card_chapter
        {
            let source_title = self
                .app
                .list_structural_nodes()?
                .into_iter()
                .find(|node| node.id == source)
                .map(|node| node.title)
                .ok_or_else(|| "selected outline heading no longer exists".to_owned())?;
            let duplicate = self.app.duplicate_structural_node(source)?;
            self.refresh()?;
            self.selected_card_chapter = Some((duplicate, included));
            self.message = format!("Duplicated ‘{source_title}’ and its contents · copy selected");
            return Ok(());
        }
        if self.workspace == Workspace::Outline
            && let Some(row @ (OutlineRow::Section { .. } | OutlineRow::Chapter { .. })) =
                outline_rows(self).get(self.selected).cloned()
        {
            let (source, title) = match row {
                OutlineRow::Section { id, title, .. } | OutlineRow::Chapter { id, title, .. } => {
                    (id, title)
                }
                _ => unreachable!(),
            };
            let duplicate = self.app.duplicate_structural_node(source)?;
            self.refresh()?;
            self.selected = outline_rows(self)
                .iter()
                .position(|row| matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == duplicate))
                .unwrap_or(self.selected);
            self.message = format!("Duplicated ‘{title}’ and its contents · copy selected");
            return Ok(());
        }
        let Some(OutlineRow::ContentUnit(source)) = (self.workspace == Workspace::Outline)
            .then(|| outline_rows(self).get(self.selected).cloned())
            .flatten()
        else {
            self.message = "Select a manuscript item to duplicate".into();
            return Ok(());
        };
        let source_title = self.app.get_content_unit(source)?.title;
        let duplicate = self.app.duplicate_content_unit(source)?;
        self.refresh()?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| *row == OutlineRow::ContentUnit(duplicate))
            .unwrap_or(self.selected);
        self.message = format!(
            "Duplicated ‘{source_title}’ · new prose document selected · text and inclusion retained"
        );
        Ok(())
    }
}

impl AppState {
    /// Dispatches legacy commands that create or reorganise outline structure.
    pub(super) fn handle_outline_legacy_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let state = self;
        if let Some(title) = cmd.strip_prefix("section ") {
            let title = title.trim();
            if title.is_empty() {
                state.message = "Section not created · enter a title or press Esc to cancel".into();
                return Ok(true);
            }
            state.create_section_at_selection(title)?;
        } else if let Some(title) = cmd.strip_prefix("chapter ") {
            let title = title.trim();
            if title.is_empty() {
                state.message = "Chapter not created · enter a title or press Esc to cancel".into();
                return Ok(true);
            }
            if is_manuscript_outliner(state.workspace) {
                state.create_empty_chapter_at_selection(title)?;
                return Ok(true);
            }
            let position = state.app.next_structural_node_position(None)?;
            let id = state.app.create_chapter(None, title, position)?;
            state.refresh()?;
            state.workspace = Workspace::Outline;
            state.selected = outline_rows(state)
                .iter()
                .position(
                    |row| matches!(row, OutlineRow::Chapter { id: row_id, .. } if *row_id == id),
                )
                .unwrap_or(0);
            state.message = format!("Created chapter “{title}”");
        } else if let Some(rest) = cmd.strip_prefix("subchapter ") {
            let (parent, title) = rest
                .split_once(' ')
                .ok_or("use subchapter <section-uuid> <title>")?;
            let parent = story_core::NodeId(parent.parse()?);
            let position = state.app.next_structural_node_position(Some(parent))?;
            let id = state
                .app
                .create_chapter(Some(parent), title.trim(), position)?;
            state.message = format!("Created chapter {id}");
        } else if let Some(rest) = cmd.strip_prefix("scene ") {
            let (chapter, title) = rest
                .split_once(' ')
                .ok_or("use scene <chapter-uuid> <title>")?;
            let chapter = story_core::NodeId(chapter.parse()?);
            let position = state
                .app
                .list_scenes(false)?
                .iter()
                .filter(|scene| scene.chapter_id == Some(chapter))
                .count() as u32;
            let id = state.app.create_scene(chapter, title.trim(), position)?;
            state.refresh()?;
            state.message = format!("Created scene {id}");
        } else if let Some(rest) = cmd.strip_prefix("move ") {
            let mut parts = rest.split_whitespace();
            let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
            let chapter = story_core::NodeId(parts.next().ok_or("missing chapter UUID")?.parse()?);
            let position = parts
                .next()
                .ok_or("missing destination position")?
                .parse()?;
            state.app.move_scene(scene, chapter, position)?;
            state.refresh()?;
            state.message = format!("Moved scene {scene}");
        } else if let Some(rest) = cmd.strip_prefix("rename ") {
            let (id, title) = rest
                .split_once(' ')
                .ok_or("use rename <scene-uuid> <title>")?;
            let mut scene = state.app.get_scene(SceneId(id.parse()?))?.scene;
            scene.title = title.trim().into();
            state.app.update_scene_metadata(&scene)?;
            state.refresh()?;
            state.message = format!("Renamed scene {}", scene.id);
        } else if let Some(rest) = cmd.strip_prefix("scene-status ") {
            let (id, status) = rest
                .split_once(' ')
                .ok_or("use scene-status <scene-uuid> <status>")?;
            let mut scene = state.app.get_scene(SceneId(id.parse()?))?.scene;
            scene.status = parse_terminal_status(status.trim())?;
            state.app.update_scene_metadata(&scene)?;
            state.refresh()?;
            state.message = format!("Updated status for {}", scene.id);
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
