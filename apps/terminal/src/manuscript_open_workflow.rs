//! Opening selected manuscript, outline, timeline and assembly items.

use super::*;

#[derive(Default)]
pub(super) struct OutlineReturnState {
    context: Option<OutlineReturnContext>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct OutlineReturnContext {
    pub(super) workspace: Workspace,
    pub(super) pane_id: u64,
    pub(super) selected: usize,
    pub(super) scroll: usize,
    pub(super) selected_card_chapter: Option<(NodeId, bool)>,
}

impl OutlineReturnState {
    pub(super) fn remember(&mut self, context: OutlineReturnContext) {
        self.context = Some(context);
    }

    pub(super) fn clear(&mut self) {
        self.context = None;
    }

    pub(super) fn take(&mut self) -> Option<OutlineReturnContext> {
        self.context.take()
    }
}

#[cfg(test)]
mod tests {
    use super::{OutlineReturnContext, OutlineReturnState, Workspace};

    #[test]
    fn outline_return_context_is_taken_once_and_can_be_cleared() {
        let context = OutlineReturnContext {
            workspace: Workspace::Outline,
            pane_id: 4,
            selected: 8,
            scroll: 6,
            selected_card_chapter: None,
        };
        let mut state = OutlineReturnState::default();
        state.remember(context);
        assert_eq!(state.take(), Some(context));
        assert!(state.take().is_none());

        state.remember(context);
        state.clear();
        assert!(state.take().is_none());
    }
}

impl AppState {
    pub(super) fn open_selected_from_outline(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let origin = self
            .focused_registered_pane()
            .filter(|pane| is_manuscript_outliner(pane.workspace))
            .map(|pane| OutlineReturnContext {
                workspace: pane.workspace,
                pane_id: pane.id(),
                selected: pane.selected,
                scroll: pane.scroll,
                selected_card_chapter: pane.selected_card_chapter,
            });
        self.outline_return.clear();
        self.open_selected()?;
        if self.workspace == Workspace::Editor {
            if let Some(origin) = origin {
                self.outline_return.remember(origin);
            }
        }
        Ok(())
    }

    pub(super) fn open_selected(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace == Workspace::Characters
            && let Some(character) = self
                .focused_registered_pane()
                .and_then(|pane| pane.source_key.strip_prefix("workspace:character-scenes:"))
                .and_then(|id| id.parse::<uuid::Uuid>().ok())
                .map(story_core::CharacterId)
        {
            let scene_ids = self
                .app
                .list_scenes(false)?
                .into_iter()
                .filter(|scene| {
                    self.app
                        .scene_character_analytics(scene.scene.id)
                        .unwrap_or_default()
                        .iter()
                        .any(|(id, _, _)| id == &character.to_string())
                })
                .map(|scene| scene.scene.id)
                .collect::<Vec<_>>();
            if let Some(scene) = scene_ids.get(self.selected).copied() {
                return self.open_scene(scene);
            }
            self.message = "This character has no associated manuscript scenes".into();
            return Ok(());
        }
        if self.workspace == Workspace::Characters {
            // Selecting a cast member inspects its dossier. Never fall through
            // to opening whichever manuscript Scene happened to remain active.
            return Ok(());
        }
        if self.workspace == Workspace::Outline {
            match outline_rows(self).get(self.selected).cloned() {
                Some(OutlineRow::Section { id, .. }) => return self.open_outline_container(id),
                Some(OutlineRow::Chapter { id, .. }) => return self.open_outline_container(id),
                Some(OutlineRow::Scene(id)) => return self.open_scene(id),
                Some(OutlineRow::ContentUnit(id)) => return self.open_content_unit(id),
                Some(OutlineRow::Book(_)) => return Ok(()),
                None => return Ok(()),
            }
        }
        if self.workspace == Workspace::Search && !self.search_hits.is_empty() {
            let hit = self
                .search_hits
                .get(self.selected)
                .cloned()
                .ok_or("search selection is out of range")?;
            self.remember_editor_location();
            self.search_hits.clear();
            match hit.entity_kind.as_str() {
                "scene" => {
                    let id = SceneId(hit.entity_id.parse()?);
                    self.selected = self
                        .scene_projection
                        .scenes()
                        .iter()
                        .position(|scene| scene.0 == id)
                        .ok_or("search scene no longer exists")?;
                    return self.open_scene(id);
                }
                "chapter" | "section" => {
                    let id = story_core::NodeId(hit.entity_id.parse()?);
                    let row = outline_rows(self)
                        .iter()
                        .position(|row| matches!(row, OutlineRow::Chapter { id: row_id, .. } | OutlineRow::Section { id: row_id, .. } if *row_id == id))
                        .ok_or("symbol chapter no longer exists in the current outline")?;
                    self.selected = row;
                    self.switch(Workspace::Outline);
                    return Ok(());
                }
                "reading" => {
                    let id = story_core::ReadingId(hit.entity_id.parse()?);
                    let docs = self.app.list_reading_documents()?;
                    self.selected = docs
                        .iter()
                        .position(|doc| doc.id == id)
                        .ok_or("search reference no longer exists")?;
                    self.switch(Workspace::Reading);
                    return self.open_reading_selected();
                }
                "character" => {
                    let id = story_core::CharacterId(hit.entity_id.parse()?);
                    self.selected = self
                        .app
                        .list_characters()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("search character no longer exists")?;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "plotline" => {
                    let id = story_core::PlotlineId(hit.entity_id.parse()?);
                    let plotline_index = self
                        .app
                        .list_plotlines()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("search plotline no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + plotline_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "location" => {
                    let id = story_core::LocationId(hit.entity_id.parse()?);
                    let location_index = self
                        .app
                        .list_locations()?
                        .iter()
                        .position(|location| location.id == id)
                        .ok_or("search location no longer exists")?;
                    self.selected = self.app.list_characters()?.len() + location_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "object" => {
                    let id = story_core::StoryObjectId(hit.entity_id.parse()?);
                    let objects = self.app.list_story_objects()?;
                    let object_index = objects
                        .iter()
                        .position(|object| object.id == id)
                        .ok_or("search object no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + self.app.list_events()?.len()
                        + self.app.list_approved_knowledge_claims()?.len()
                        + object_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "research" => {
                    let id = story_core::ResearchId(hit.entity_id.parse()?);
                    self.selected = self
                        .app
                        .list_research_items()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("search research item no longer exists")?;
                    self.switch(Workspace::Research);
                    return Ok(());
                }
                "event" => {
                    let id = story_core::EventId(hit.entity_id.parse()?);
                    let event_index = self
                        .app
                        .list_events()?
                        .iter()
                        .position(|event| event.id == id)
                        .ok_or("search event no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + event_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "knowledge_claim" => {
                    let id = story_core::KnowledgeClaimId(hit.entity_id.parse()?);
                    let knowledge_index = self
                        .app
                        .list_approved_knowledge_claims()?
                        .iter()
                        .position(|claim| claim.id == id)
                        .ok_or("approved knowledge claim no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + self.app.list_events()?.len()
                        + knowledge_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "issue" => {
                    let id = story_core::IssueId(hit.entity_id.parse()?);
                    self.selected = self
                        .app
                        .list_issues()?
                        .iter()
                        .position(|issue| issue.id == id)
                        .ok_or("search issue no longer exists")?;
                    self.switch(Workspace::Issues);
                    return Ok(());
                }
                kind => return Err(format!("unsupported search entity kind: {kind}").into()),
            }
        }
        if self.workspace == Workspace::Search {
            let matches = search_scene_rows_for_pane(self, self)?;
            if matches.is_empty() {
                self.selected = 0;
                self.message = if self.query_view.is_some() {
                    "Saved query has no matching scenes"
                } else {
                    "Search has no matching scenes"
                }
                .into();
                return Ok(());
            }
            let id = matches[self.selected.min(matches.len() - 1)].0;
            self.selected = self
                .scene_projection
                .scenes()
                .iter()
                .position(|scene| scene.0 == id)
                .ok_or("query scene no longer exists")?;
            return self.open_scene(id);
        }
        if self.workspace == Workspace::PlanningBoards {
            if self.planning_board_id.is_none() {
                let boards = self.app.list_planning_boards()?;
                let board = boards
                    .get(self.selected)
                    .ok_or("planning board selection is out of range")?;
                self.planning_board_id = Some(board.id);
                self.planning_connector_source = None;
                self.planning_board_view = None;
                self.selected = 0;
                self.message = format!(
                    "{} · Ctrl+arrows move cards · Esc returns to boards",
                    board.title
                );
            } else {
                let board = self.planning_board_id.unwrap();
                let items = self.app.list_planning_board_items(board)?;
                let item = items
                    .get(self.selected)
                    .ok_or("planning board card selection is out of range")?;
                if item.entity_kind == "scene" {
                    let id = SceneId(item.entity_id.parse()?);
                    self.selected = self
                        .scene_projection
                        .scenes()
                        .iter()
                        .position(|scene| scene.0 == id)
                        .ok_or("board scene no longer exists")?;
                    return self.open_scene(id);
                }
                self.message = format!("{} {} · {}", item.entity_kind, item.entity_id, item.note);
            }
            return Ok(());
        }
        if matches!(
            self.workspace,
            Workspace::StoryBible | Workspace::Issues | Workspace::Research
        ) {
            if let Some(row) = workspace_items(self).get(self.selected) {
                self.message = row.clone();
            }
            return Ok(());
        }
        if let Some(id) = self.active_scene() {
            self.open_scene(id)?;
        }
        Ok(())
    }
    /// Open a chapter or section as a transient projection over its existing
    /// shared document buffers. The source buffers remain independently
    /// editable and saveable; no assembly draft or flattened manuscript is
    /// created.
    pub(super) fn open_scene(&mut self, id: SceneId) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err("finish the active writing challenge before opening another scene".into());
        }
        let buffer_key = format!("scene:{id}");
        self.ensure_manual_pane_layout()?;
        let focused_pane_id = self.pane_states.focused_id();
        let pane_keeps_view_state = self
            .pane_states
            .get(self.pane_states.focused_id())
            .is_some_and(|pane| pane.source_key == buffer_key);
        if !pane_keeps_view_state {
            self.narrowed_passage = None;
            self.extra_cursors.clear();
        }
        let cached = self.editor.get_buffer(&buffer_key).is_some();
        let same_live_document = pane_keeps_view_state && cached;
        let already_shown_in_pane = self
            .pane_states
            .get(self.pane_states.focused_id())
            .is_some_and(|pane| pane.source_key == buffer_key);
        self.editor.ensure_buffer(buffer_key.clone());
        if !same_live_document && !pane_keeps_view_state {
            self.narrowed_passage = None;
        }
        if !cached {
            let (text, hash) = self.app.load_scene_text(id)?;
            self.app.reindex_scene_mentions(id, &text, &hash)?;
            // Preserve the final empty editor row when prose ends in a newline
            // so restored end-of-document cursors remain after the last paragraph.
            self.editor
                .seed_loaded_buffer(buffer_key.clone(), manuscript_editor_lines(&text));
            self.cursor = (0, 0);
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_key)
                .expect("loaded scene buffer must remain registered");
            buffer.saved_hash = hash.clone();
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
            buffer.dirty = false;
            self.editor_selection = None;
            self.kill_ring_state.clear_last_yank();
        } else if !same_live_document && !already_shown_in_pane {
            self.cursor = (0, 0);
            self.scroll = 0;
            self.editor_selection = None;
        }
        // Apply the workspace transition while the old pane view is still
        // authoritative so its selection/history can be captured. The pane
        // record is updated below after the transition.
        self.switch(Workspace::Editor);
        let scene_title = self.app.get_scene(id)?.scene.title;
        let view_cursor = self.cursor;
        let view_scroll = self.scroll;
        let view_selection = self.editor_selection;
        let view_narrowing = self.narrowed_passage;
        let view_extra_cursors = self.extra_cursors.clone();
        if let Some(pane) = self.pane_states.get_mut(focused_pane_id) {
            // Every pane adopts the opened document through the same state
            // update. Pane ID 1 has no separate editor ownership path.
            pane.workspace = Workspace::Editor;
            pane.scene_id = Some(id);
            pane.source_key = format!("scene:{id}");
            pane.continuous_edit = None;
            pane.title = scene_title;
            pane.content.clear();
            pane.shared_scene = true;
            pane.selection_anchor = None;
            pane.text_selection_anchor = None;
            pane.cursor = view_cursor;
            pane.scroll = view_scroll;
            // A linked Scene Metadata view becomes an authoring buffer when
            // the author opens its scene. It must stop following as a
            // reference pane before the follow-refresh runs below.
            pane.follow_context = false;
            pane.editor_selection = view_selection;
            pane.narrowed_passage = view_narrowing;
            pane.extra_cursors = view_extra_cursors;
        }
        self.pane_states.focus(focused_pane_id)?;
        #[cfg(test)]
        self.editor.activate(buffer_key.clone());
        self.set_focused_assembly_draft_identity(None);
        self.record_tutorial_action("scene");
        for pane in self.pane_states.panes_mut() {
            let is_scene_document = pane.source_key.starts_with("scene:");
            pane.shared_scene = is_scene_document && pane.scene_id == Some(id);
            if is_scene_document {
                pane.content.clear();
            }
        }
        self.refresh_following_scene_cards()?;
        let mentions = self.app.list_scene_mentions(id)?;
        let detected = mentions
            .iter()
            .filter(|mention| matches!(mention.state.as_str(), "detected" | "ambiguous"))
            .count();
        if detected > 0 {
            self.message =
                format!("{detected} possible story-bible mention(s) · use :mentions to review");
        }
        Ok(())
    }
    pub(super) fn open_scene_from_timeline(
        &mut self,
        id: SceneId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let timeline_pane = self.pane_states.focused_id();
        let is_authoring_editor = |pane: &PaneState| {
            pane.id() != timeline_pane
                && pane.workspace == Workspace::Editor
                && pane_is_authoring_view(pane)
        };
        let editor_pane = self
            .pane_states
            .preferred_other_pane_id
            .and_then(|pane_id| self.pane_states.get(pane_id))
            .filter(|pane| is_authoring_editor(pane))
            .map(|pane| pane.id())
            .or_else(|| {
                self.pane_states
                    .panes()
                    .iter()
                    .find(|pane| is_authoring_editor(pane))
                    .map(|pane| pane.id())
            });
        if let Some(editor_pane) = editor_pane {
            if !self.focus_manual_pane(editor_pane) {
                return Err("the manuscript pane is no longer available".into());
            }
            self.open_scene(id)?;
            self.message = format!(
                "Opened {} in the manuscript pane · Timeline remains open",
                self.app.get_scene(id)?.scene.title
            );
            return Ok(());
        }
        self.open_scene(id)
    }
    pub(super) fn start_scene_open_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = self
            .app
            .list_scenes(false)?
            .into_iter()
            .map(|row| (row.scene.id, row.scene.title))
            .collect::<Vec<_>>();
        if scenes.is_empty() {
            self.message = "There are no manuscript scenes to open".into();
            return Ok(());
        }
        let selected = self
            .focused_scene_id()
            .and_then(|id| scenes.iter().position(|scene| scene.0 == id))
            .unwrap_or(0);
        self.scene_open_picker = Some(SceneOpenPicker { scenes, selected });
        self.message = "Open Scene in Focused Pane · ↑/↓ choose · Enter opens · Esc cancels".into();
        Ok(())
    }
    pub(super) fn finish_scene_open_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene) = self
            .scene_open_picker
            .as_ref()
            .and_then(|picker| picker.scenes.get(picker.selected))
            .map(|(scene, _)| *scene)
        else {
            self.message = "Choose a manuscript scene, or Esc to cancel".into();
            return Ok(());
        };
        self.scene_open_picker = None;
        self.open_scene(scene)?;
        self.message = format!("Opened in the focused pane: {}", self.selected_scene());
        Ok(())
    }
    pub(super) fn start_writing(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.refresh()?;
        if self.app.get_project()?.book_type == story_core::BookType::Nonfiction {
            if let Some(unit) = self
                .app
                .list_content_units(false)?
                .into_iter()
                .find(|unit| unit.kind == story_core::ContentUnitKind::ChapterBody)
            {
                self.open_content_unit(unit.id)?;
                return Ok(());
            }
            let nodes = self.app.list_structural_nodes()?;
            let chapter = if let Some(chapter) = nodes.iter().find(|node| node.kind == "chapter") {
                chapter.id
            } else {
                let position = nodes.iter().filter(|node| node.parent_id.is_none()).count() as u32;
                self.app.create_chapter(None, "Chapter 1", position)?
            };
            let unit = self.app.create_content_unit(
                story_core::ContentUnitKind::ChapterBody,
                "Chapter 1 prose",
                Some(chapter),
                0,
                None,
            )?;
            self.refresh()?;
            self.open_content_unit(unit)?;
            self.message = "Your first chapter document is ready. Type to draft.".into();
            return Ok(());
        }
        if let Some((scene, _, _, _)) = self.scene_projection.scenes().first().cloned() {
            return self.open_scene(scene);
        }
        let nodes = self.app.list_structural_nodes()?;
        let chapter = if let Some(chapter) = nodes.iter().find(|node| node.kind == "chapter") {
            chapter.id
        } else {
            let position = nodes.iter().filter(|node| node.parent_id.is_none()).count() as u32;
            self.app.create_chapter(None, "Chapter 1", position)?
        };
        let scene = self.app.create_scene(chapter, "Scene 1", 0)?;
        self.refresh()?;
        self.open_scene(scene)?;
        self.message =
            "Your first scene is ready. Type to draft; rename it later from the command palette."
                .into();
        Ok(())
    }
    pub(super) fn write_selected_chapter(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let selected = outline_rows(self).get(self.selected).cloned();
        let Some(OutlineRow::Chapter {
            id: chapter, title, ..
        }) = selected
        else {
            self.message = "Select a chapter in Outline to write its prose".into();
            return Ok(());
        };
        let existing = self
            .app
            .list_content_units(false)?
            .into_iter()
            .find(|unit| {
                unit.kind == story_core::ContentUnitKind::ChapterBody
                    && unit.parent_id == Some(chapter)
            });
        let unit = if let Some(unit) = existing {
            unit.id
        } else {
            let unit = self.app.create_content_unit(
                story_core::ContentUnitKind::ChapterBody,
                &format!("{title} prose"),
                Some(chapter),
                0,
                None,
            )?;
            self.refresh()?;
            unit
        };
        self.open_content_unit(unit)?;
        Ok(())
    }
    pub(super) fn open_content_unit(
        &mut self,
        id: story_core::ContentUnitId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err(
                "finish the active writing challenge before opening other manuscript content"
                    .into(),
            );
        }
        let buffer_key = format!("content-unit:{id}");
        self.ensure_manual_pane_layout()?;
        let focused_identity = self.pane_states.focused_id();
        let pane_keeps_view_state = self
            .pane_states
            .get(focused_identity)
            .is_some_and(|pane| pane.source_key == buffer_key);
        if !pane_keeps_view_state {
            self.narrowed_passage = None;
            self.extra_cursors.clear();
        }
        let cached = self.editor.get_buffer(&buffer_key).is_some();
        let same_live_document = pane_keeps_view_state && cached;
        let already_shown_in_pane = self
            .pane_states
            .get(focused_identity)
            .is_some_and(|pane| pane.source_key == buffer_key);
        self.editor.ensure_buffer(buffer_key.clone());
        let source = if cached {
            None
        } else {
            Some(self.app.load_content_unit_text(id)?)
        };
        let title = self.app.get_content_unit(id)?.title;
        if let Some((text, hash)) = source {
            self.editor
                .seed_loaded_buffer(buffer_key.clone(), manuscript_editor_lines(&text));
            self.cursor = (0, 0);
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_key)
                .expect("loaded content-unit buffer must remain registered");
            buffer.saved_hash = hash;
            buffer.dirty = false;
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
            self.set_focused_assembly_draft_identity(None);
            self.narrowed_passage = None;
            self.editor_selection = None;
            self.scroll = 0;
        } else if !same_live_document && !already_shown_in_pane {
            self.cursor = (0, 0);
            self.scroll = 0;
            self.editor_selection = None;
        }
        self.switch(Workspace::Editor);
        let view_cursor = self.cursor;
        let view_scroll = self.scroll;
        let view_selection = self.editor_selection;
        let view_narrowing = self.narrowed_passage;
        let view_extra_cursors = self.extra_cursors.clone();
        if let Some(pane) = self.pane_states.get_mut(focused_identity) {
            pane.workspace = Workspace::Editor;
            pane.source_key = format!("content-unit:{id}");
            pane.continuous_edit = None;
            pane.scene_id = None;
            pane.title = title.clone();
            pane.content.clear();
            pane.shared_scene = false;
            pane.follow_context = false;
            pane.editor_selection = view_selection;
            pane.cursor = view_cursor;
            pane.scroll = view_scroll;
            pane.narrowed_passage = view_narrowing;
            pane.extra_cursors = view_extra_cursors;
        }
        self.pane_states.focus(focused_identity)?;
        #[cfg(test)]
        self.editor.activate(buffer_key);
        self.message = format!("{title} · direct prose");
        Ok(())
    }

    pub(super) fn open_selected_outline_item(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace == Workspace::Editor {
            return self.start_scene_open_picker();
        }
        if self.workspace == Workspace::Cards {
            return match selected_scene_for_workspace(self) {
                Some(scene) => self.open_scene(scene),
                None => {
                    self.message = "Select a scene to open".into();
                    Ok(())
                }
            };
        }
        self.open_selected()
    }
    pub(super) fn open_assembly_draft(
        &mut self,
        id: story_core::AssemblyDraftId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err("finish the active writing challenge before opening an assembly".into());
        }
        let draft = self.app.load_assembly_draft(id)?;
        let buffer_key = format!("assembly-draft:{id}");
        if !self
            .editor
            .get_buffer(&buffer_key)
            .is_some_and(|buffer| buffer.dirty)
        {
            let mut lines = format_assembly_draft(&draft)
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if lines.is_empty() {
                lines.push(String::new());
            }
            self.editor.seed_loaded_buffer(buffer_key.clone(), lines);
        }
        self.editor.ensure_buffer(buffer_key);
        self.cursor = (0, 0);
        self.scroll = 0;
        self.set_focused_assembly_draft_identity(Some(id));
        self.set_focused_pane_source_key(format!("assembly-draft:{id}"));
        let title = self.assembly_title(draft.assembly_id);
        if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
            pane.title = title.clone();
        }
        self.workspace = Workspace::Editor;
        self.message = format!("Editing {title} · save to update its included scenes");
        Ok(())
    }
}
