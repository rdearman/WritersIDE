//! Stable-identity buffer selection and focused-pane view navigation.
//!
//! UI command dispatch remains in `main`; these workflows own choice building
//! and the state transitions for switching a pane between loaded documents.

use crate::pane_rendering::workspace_source_key;
use crate::{
    AppState, BufferChoice, EditorBookmark, OutlineRow, PaneOwnership, SceneId, TimelineItem,
    Workspace, character_workspace_rows_for_pane, editor_position_byte, editor_position_from_byte,
    is_editable_buffer_key, is_manuscript_outliner, outline_rows, selected_scene_for_workspace,
    timeline_item_selection_key, timeline_items, workspace_reference_text,
};
use std::path::Path;

impl AppState {
    pub(super) fn open_buffer_chooser(&mut self) {
        self.open_command_palette(false);
        let choices = self.loaded_buffer_choices();
        if let Some(palette) = self.command_palette_state.current_mut() {
            palette.buffer_only = true;
            palette.buffer_choices = choices;
        }
        self.message =
            "Loaded Buffers · type to filter · Enter switches this pane · Esc returns".into();
    }
    pub(super) fn loaded_buffer_choices(&self) -> Vec<BufferChoice> {
        self.editor
            .loaded_buffer_ids()
            .into_iter()
            .filter_map(|id| {
                let buffer = self.editor.get_buffer(&id)?;
                let kind = if buffer.named_path.is_some() {
                    "Document"
                } else if id.starts_with("scene:") {
                    "Scene"
                } else if id.starts_with("content-unit:") {
                    "Document"
                } else if id.starts_with("assembly-draft:") {
                    "Assembly draft"
                } else if id.starts_with("scratch-buffer:") {
                    "Scratch"
                } else if id.starts_with("challenge:") {
                    "Writing challenge"
                } else if id == "manuscript-editor" {
                    "Manuscript"
                } else if id.starts_with("external-text:") {
                    "Reference"
                } else if id.starts_with("compile-results:")
                    || id.starts_with("grammar-background:")
                {
                    "Activity"
                } else {
                    "Buffer"
                };
                let pane = self
                    .pane_states
                    .panes()
                    .iter()
                    .find(|pane| pane.source_key == id);
                let title = if let Some(path) = buffer.named_path.as_deref() {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .map_or_else(|| "Named document".into(), str::to_owned)
                } else if id.starts_with("scratch-buffer:recovered-manuscript:") {
                    let source = id
                        .strip_prefix("scratch-buffer:recovered-manuscript:")
                        .unwrap_or_default();
                    let title = if let Some(scene) = source
                        .strip_prefix("scene:")
                        .and_then(|value| value.split(':').next())
                        .and_then(|value| value.parse::<uuid::Uuid>().ok())
                        .map(SceneId)
                    {
                        self.app
                            .get_scene(scene)
                            .ok()
                            .map(|record| record.scene.title)
                    } else if let Some(unit) = source
                        .strip_prefix("content-unit:")
                        .and_then(|value| value.split(':').next())
                        .and_then(|value| value.parse::<uuid::Uuid>().ok())
                        .map(story_core::ContentUnitId)
                    {
                        self.app
                            .get_content_unit(unit)
                            .ok()
                            .map(|record| record.title)
                    } else {
                        None
                    };
                    title.map_or_else(
                        || "Recovered manuscript (original unavailable)".into(),
                        |title| format!("Recovered manuscript: {title}"),
                    )
                } else if let Some(pane) = pane {
                    pane.title.clone()
                } else if let Some(scene) = id
                    .strip_prefix("scene:")
                    .and_then(|value| value.parse::<uuid::Uuid>().ok())
                    .map(SceneId)
                {
                    self.app
                        .get_scene(scene)
                        .map(|record| record.scene.title)
                        .unwrap_or_else(|_| "Unavailable scene".into())
                } else if let Some(unit) = id
                    .strip_prefix("content-unit:")
                    .and_then(|value| value.parse::<uuid::Uuid>().ok())
                    .map(story_core::ContentUnitId)
                {
                    self.app
                        .get_content_unit(unit)
                        .map(|record| record.title)
                        .unwrap_or_else(|_| "Unavailable document".into())
                } else if let Some(draft) = id
                    .strip_prefix("assembly-draft:")
                    .and_then(|value| value.parse::<uuid::Uuid>().ok())
                    .map(story_core::AssemblyDraftId)
                {
                    self.app
                        .load_assembly_draft(draft)
                        .map(|draft| self.assembly_title(draft.assembly_id))
                        .unwrap_or_else(|_| "Unavailable assembly draft".into())
                } else if let Some(path) = id.strip_prefix("external-text:") {
                    Path::new(path)
                        .file_name()
                        .and_then(|name| name.to_str())
                        .map_or_else(|| "External text".into(), str::to_owned)
                } else if kind == "Manuscript" {
                    "Manuscript editor".into()
                } else if kind == "Writing challenge" {
                    "Writing challenge draft".into()
                } else if kind == "Activity" {
                    if id.starts_with("compile-results:") {
                        "Compile results".into()
                    } else {
                        "Grammar review".into()
                    }
                } else {
                    id.split(':')
                        .next()
                        .unwrap_or("Loaded buffer")
                        .replace('-', " ")
                };
                Some(BufferChoice {
                    focused: self
                        .pane_states
                        .get(self.pane_states.focused_id())
                        .is_some_and(|pane| pane.source_key == id),
                    visible_panes: self
                        .pane_states
                        .panes()
                        .iter()
                        .filter(|pane| pane.source_key == id)
                        .count(),
                    dirty: buffer.dirty,
                    id,
                    title,
                    kind,
                })
            })
            .collect()
    }
    pub(super) fn filtered_buffer_choices(
        choices: &[BufferChoice],
        query: &str,
    ) -> Vec<BufferChoice> {
        let query = query.trim().to_lowercase();
        choices
            .iter()
            .filter(|choice| {
                query.is_empty()
                    || choice.title.to_lowercase().contains(&query)
                    || choice.kind.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }
    pub(super) fn switch_to_buffer(
        &mut self,
        choice: &BufferChoice,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let id = choice.id.as_str();
        if self.writing_challenge.is_active() {
            self.message = "Finish the active writing challenge before switching buffers".into();
            return Ok(());
        }
        if self.editor.get_buffer(id).is_none() {
            return Err("the selected buffer is no longer loaded".into());
        }
        if self
            .pane_states
            .get(self.pane_states.focused_id())
            .is_some_and(|pane| pane.source_key == id && pane.workspace == Workspace::Editor)
        {
            self.message = "That buffer is already displayed in this pane".into();
            return Ok(());
        }
        if let Some(scene) = id
            .strip_prefix("scene:")
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(SceneId)
        {
            self.open_scene(scene)?;
        } else if let Some(unit) = id
            .strip_prefix("content-unit:")
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(story_core::ContentUnitId)
        {
            self.open_content_unit(unit)?;
        } else if let Some(draft) = id
            .strip_prefix("assembly-draft:")
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
            .map(story_core::AssemblyDraftId)
        {
            self.open_assembly_draft(draft)?;
        } else if id.starts_with("challenge:") {
            self.message = "Writing challenge buffers can only be opened by their challenge".into();
            return Ok(());
        } else {
            let pane_id = self.pane_states.focused_id();
            let title = if id == "manuscript-editor" {
                "Manuscript".to_owned()
            } else {
                choice.title.clone()
            };
            self.switch(Workspace::Editor);
            let pane = self
                .pane_states
                .get_mut(pane_id)
                .ok_or("the focused pane is no longer registered")?;
            pane.workspace = Workspace::Editor;
            pane.source_key = id.to_owned();
            pane.scene_id = None;
            pane.title = title.clone();
            pane.content.clear();
            pane.shared_scene = false;
            pane.ownership = PaneOwnership::Author;
            pane.cursor = (0, 0);
            pane.scroll = 0;
            pane.editor_selection = None;
            pane.narrowed_passage = None;
            pane.extra_cursors.clear();
            self.editor.ensure_buffer(id.to_owned());
            self.set_focused_assembly_draft_identity(None);
            self.cursor = (0, 0);
            self.scroll = 0;
            self.editor_selection = None;
            self.narrowed_passage = None;
            self.extra_cursors.clear();
            self.message = format!("{title} opened in the focused pane");
        }
        self.save_session()?;
        Ok(())
    }
    pub(super) fn cycle_loaded_buffer(
        &mut self,
        forward: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let buffers = self.loaded_buffer_choices();
        if buffers.len() < 2 {
            self.message = "No other loaded buffers are available".into();
            return Ok(());
        }
        let focused_source = self
            .pane_states
            .get(self.pane_states.focused_id())
            .map(|pane| pane.source_key.as_str());
        let current = focused_source
            .and_then(|source| buffers.iter().position(|buffer| buffer.id == source))
            .unwrap_or(0);
        let next = if forward {
            (current + 1) % buffers.len()
        } else {
            (current + buffers.len() - 1) % buffers.len()
        };
        let choice = buffers[next].clone();
        self.switch_to_buffer(&choice)
    }
    pub(super) fn switch_view_in_focused_window(
        &mut self,
        workspace: Workspace,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err("finish the active writing challenge before changing views".into());
        }
        let character_dossier_field_status = if workspace == Workspace::Characters {
            Some(self.app.ensure_standard_character_dossier_fields())
        } else {
            None
        };
        if self.pane_layout.is_none() && self.pane_states.panes().len() > 1 {
            self.ensure_manual_pane_layout()?;
        }
        if workspace == self.workspace
            && (workspace != Workspace::Editor
                || self
                    .pane_buffer_identity(self.focused_pane_id())
                    .is_some_and(|id| {
                        is_editable_buffer_key(id) && self.editor.get_buffer(id).is_some()
                    }))
        {
            self.message = format!("{} is already open in this pane", workspace.title());
            if let Some(Err(error)) = character_dossier_field_status.as_ref() {
                self.message
                    .push_str(&format!(" · Character dossier fields unavailable: {error}"));
            }
            return Ok(());
        }
        let previous_workspace = self.workspace;
        let focused_id = self.pane_states.focused_id();
        // The focused view's current selection is authoritative. `scene_id`
        // is retained as a return/context identity for views that do not
        // themselves select a manuscript scene, but it may be stale after
        // navigating Search → Cards → Outline. Prefer the selected item so a
        // view transition does not silently move the Outliner to an older
        // document identity.
        let scene = selected_scene_for_workspace(self)
            .or_else(|| {
                self.pane_states
                    .get(focused_id)
                    .and_then(|pane| pane.scene_id)
            })
            .or_else(|| {
                self.contextual_editor_pane_id(None)
                    .and_then(|pane_id| self.scene_id_for_pane(pane_id))
            });
        if workspace == Workspace::Editor {
            self.switch(Workspace::Editor);
            let focused_id = self.pane_states.focused_id();
            let Some(scene) = scene else {
                let existing_scratch = self
                    .pane_states
                    .get(focused_id)
                    .map(|pane| pane.source_key.clone())
                    .filter(|id| id.starts_with("scratch-buffer:"))
                    .filter(|id| self.editor.get_buffer(id).is_some());
                let already_scratch = existing_scratch.is_some();
                let scratch_key =
                    existing_scratch.unwrap_or_else(|| self.editor.create_scratch_buffer());
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.workspace = Workspace::Editor;
                    pane.source_key = scratch_key.clone();
                    pane.scene_id = None;
                    pane.title = "Scratch buffer".into();
                    pane.content.clear();
                    pane.shared_scene = false;
                    if !already_scratch {
                        pane.cursor = (0, 0);
                        pane.scroll = 0;
                        pane.editor_selection = None;
                        pane.narrowed_passage = None;
                        pane.extra_cursors.clear();
                    }
                }
                self.editor.ensure_buffer(scratch_key);
                self.cursor = self
                    .pane_states
                    .get(focused_id)
                    .map_or((0, 0), |pane| pane.cursor);
                self.scroll = self
                    .pane_states
                    .get(focused_id)
                    .map_or(0, |pane| pane.scroll);
                self.editor_selection = self
                    .pane_states
                    .get(focused_id)
                    .and_then(|pane| pane.editor_selection);
                self.narrowed_passage = self
                    .pane_states
                    .get(focused_id)
                    .and_then(|pane| pane.narrowed_passage);
                self.extra_cursors = self
                    .pane_states
                    .get(focused_id)
                    .map_or_else(Vec::new, |pane| pane.extra_cursors.clone());
                self.message =
                    "Scratch editor opened · choose a manuscript item to begin editing".into();
                self.save_session()?;
                return Ok(());
            };
            let row = self.app.get_scene(scene)?;
            let title = row.scene.title.clone();
            self.open_scene(scene)?;
            self.message = format!("{title} opened for editing in the focused pane");
            self.save_session()?;
            return Ok(());
        }
        self.switch(workspace);
        if workspace == Workspace::Outline
            && let Some(scene_id) = scene
        {
            // Opening the Outline from a manuscript document should reveal
            // its structural context rather than defaulting to the Book root.
            // Direct Book-level Scenes have no structural parent, so select
            // the Scene itself in that case.
            let rows = outline_rows(self);
            let contextual_row = if is_manuscript_outliner(previous_workspace) {
                rows.iter()
                    .position(|row| *row == OutlineRow::Scene(scene_id))
            } else {
                let parent = self
                    .app
                    .get_scene(scene_id)
                    .ok()
                    .and_then(|scene| scene.chapter_id);
                parent
                    .and_then(|parent| {
                        rows.iter().position(|row| {
                            matches!(row,
                                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }
                                    if *id == parent
                            )
                        })
                    })
                    .or_else(|| {
                        rows.iter()
                            .position(|row| *row == OutlineRow::Scene(scene_id))
                    })
            };
            if let Some(index) = contextual_row {
                self.selected = index;
            }
        }
        if workspace == Workspace::Timeline {
            let items = timeline_items(&self.app);
            self.selected = scene
                .and_then(|scene_id| {
                    items.iter().position(
                        |item| matches!(item, TimelineItem::Scene(row) if row.scene.id == scene_id),
                    )
                })
                .unwrap_or(0)
                .min(items.len().saturating_sub(1));
        }
        let focused_id = self.pane_states.focused_id();
        let title = workspace.title().to_owned();
        let content = workspace_reference_text(self, workspace);
        let selection_key = (workspace == Workspace::Timeline)
            .then(|| {
                timeline_items(&self.app)
                    .get(self.selected)
                    .map(timeline_item_selection_key)
            })
            .flatten();
        {
            let pane = self
                .pane_states
                .get_mut(focused_id)
                .ok_or("the focused pane is no longer available")?;
            pane.workspace = workspace;
            pane.scene_id = scene;
            // The view is the pane's persisted identity. Keep the selected
            // manuscript item in `scene_id`; overloading source_key with a
            // scene made a Timeline/Research pane restore as a scene editor.
            pane.source_key = workspace_source_key(workspace);
            pane.title = title;
            pane.content = content;
            pane.shared_scene = false;
            pane.scroll = 0;
            pane.selection_key = selection_key;
        }
        let selected = self.selected;
        if let Some(pane) = self.pane_states.get_mut(focused_id) {
            pane.selected = selected;
        }
        if workspace == Workspace::Characters {
            let first_character_row = self.focused_registered_pane().and_then(|pane| {
                character_workspace_rows_for_pane(self, pane)
                    .iter()
                    .position(|row| row.character.is_some())
            });
            if let Some(index) = first_character_row {
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.selected = index;
                }
                self.selected = index;
            }
        }
        self.message = format!("{} opened in the focused pane", workspace.title());
        match character_dossier_field_status {
            Some(Ok(created)) if !created.is_empty() => self.message.push_str(&format!(
                " · Added standard optional Character dossier fields: {}",
                created.join(", ")
            )),
            Some(Ok(_)) => self
                .message
                .push_str(" · Character dossier fields are ready in Custom metadata"),
            Some(Err(error)) => {
                self.message
                    .push_str(&format!(" · Character dossier fields unavailable: {error}"));
            }
            _ => {}
        }
        self.save_session()?;
        Ok(())
    }
}

impl AppState {
    /// Dispatches manuscript bookmark, temporary mark, and kill-ring commands.
    pub(super) fn handle_editor_navigation_legacy_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let state = self;
        if let Some(name) = cmd.strip_prefix("manuscript-bookmark-save ") {
            let name = name.trim();
            if name.is_empty() {
                return Err("bookmark name cannot be empty".into());
            }
            let buffer_id = state
                .focused_registered_buffer_identity()
                .ok_or("open a registered manuscript scene first")?
                .to_owned();
            let scene_id = state
                .focused_scene_id()
                .ok_or("open a manuscript scene first")?;
            let buffer = state
                .editor
                .get_buffer(&buffer_id)
                .ok_or("focused manuscript buffer is unavailable")?;
            let text = buffer.lines().join("\n");
            let (offset, quote) = if let Some((start, end)) = state.selection_bounds() {
                let start = editor_position_byte(buffer.lines(), start.0, start.1);
                let end = editor_position_byte(buffer.lines(), end.0, end.1);
                let quote = text.get(start..end).ok_or("selection is not valid UTF-8")?;
                (start, quote.to_owned())
            } else {
                let offset = editor_position_byte(buffer.lines(), state.cursor.0, 0);
                (offset, buffer.lines()[state.cursor.0].clone())
            };
            if quote.is_empty() {
                return Err("bookmark a non-empty selection or current line".into());
            }
            state.passage_marks.insert_saved(
                name.to_owned(),
                EditorBookmark {
                    scene_id,
                    offset,
                    quote,
                },
            );
            state.persist_editor_tools()?;
            state.message = format!("Saved manuscript bookmark {name}");
        } else if cmd == "manuscript-bookmark-list" {
            state.message = state
                .passage_marks
                .saved()
                .iter()
                .map(|(name, bookmark)| {
                    format!(
                        "{name} · {} · {}",
                        bookmark.scene_id,
                        bookmark.quote.replace('\n', " ↵ ")
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(name) = cmd.strip_prefix("manuscript-bookmark-jump ") {
            let bookmark = state
                .passage_marks
                .saved_mark(name.trim())
                .ok_or("unknown manuscript bookmark")?
                .clone();
            let buffer_id = format!("scene:{}", bookmark.scene_id);
            let text = if let Some(buffer) = state.editor.get_buffer(&buffer_id) {
                buffer.lines().join("\n")
            } else {
                state
                    .app
                    .load_scene_text(bookmark.scene_id)?
                    .0
                    .replace("\r\n", "\n")
            };
            let offset = text
                .get(bookmark.offset..bookmark.offset.saturating_add(bookmark.quote.len()))
                .filter(|candidate| *candidate == bookmark.quote)
                .map(|_| bookmark.offset)
                .or_else(|| {
                    let mut matches = text.match_indices(&bookmark.quote);
                    let first = matches.next().map(|(offset, _)| offset)?;
                    matches.next().is_none().then_some(first)
                })
                .ok_or("bookmark passage is missing or ambiguous; source was left unchanged")?;
            if !state.focus_document_buffer_pane(&buffer_id) {
                state.focus_editor_pane();
            }
            if state.focused_scene_id() != Some(bookmark.scene_id) {
                state.open_scene(bookmark.scene_id)?;
            }
            state.cursor = editor_position_from_byte(&text, offset)
                .ok_or("bookmark offset is not a valid UTF-8 position")?;
            state.message = format!("Jumped to manuscript bookmark {}", name.trim());
        } else if let Some(name) = cmd.strip_prefix("mark-set ") {
            let name = name.trim();
            if name.is_empty() {
                return Err("mark name cannot be empty".into());
            }
            let scene_id = state
                .focused_scene_id()
                .ok_or("open a manuscript scene first")?;
            let buffer_id = state
                .focused_registered_buffer_identity()
                .ok_or("open a registered manuscript scene first")?
                .to_owned();
            let buffer = state
                .editor
                .get_buffer(&buffer_id)
                .ok_or("focused manuscript buffer is unavailable")?;
            let text = buffer.lines().join("\n");
            let (offset, quote) = if let Some((start, end)) = state.selection_bounds() {
                let start = editor_position_byte(buffer.lines(), start.0, start.1);
                let end = editor_position_byte(buffer.lines(), end.0, end.1);
                (
                    start,
                    text.get(start..end)
                        .ok_or("selection is not valid UTF-8")?
                        .to_owned(),
                )
            } else {
                let offset = editor_position_byte(buffer.lines(), state.cursor.0, 0);
                (offset, buffer.lines()[state.cursor.0].clone())
            };
            state.passage_marks.insert_temporary(
                name.to_owned(),
                EditorBookmark {
                    scene_id,
                    offset,
                    quote,
                },
            );
            state.message =
                format!("Set temporary mark {name}; it lasts for this terminal session");
        } else if cmd == "mark-list" {
            let marks = state
                .passage_marks
                .temporary()
                .iter()
                .map(|(name, mark)| {
                    format!(
                        "{name} · {} · {}",
                        mark.scene_id,
                        if mark.quote.is_empty() {
                            "(insertion point)".to_owned()
                        } else {
                            mark.quote.replace('\n', " ↵ ")
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            state.message = if marks.is_empty() {
                "No temporary marks in this terminal session".into()
            } else {
                marks
            };
        } else if let Some(name) = cmd.strip_prefix("mark-jump ") {
            let name = name.trim();
            let mark = state
                .passage_marks
                .temporary_mark(name)
                .ok_or("unknown temporary mark in this terminal session")?
                .clone();
            let buffer_id = format!("scene:{}", mark.scene_id);
            let text = if let Some(buffer) = state.editor.get_buffer(&buffer_id) {
                buffer.lines().join("\n")
            } else {
                state
                    .app
                    .load_scene_text(mark.scene_id)?
                    .0
                    .replace("\r\n", "\n")
            };
            let offset = if mark.quote.is_empty() {
                mark.offset.min(text.len())
            } else {
                text.get(mark.offset..mark.offset.saturating_add(mark.quote.len()))
                    .filter(|candidate| *candidate == mark.quote)
                    .map(|_| mark.offset)
                    .or_else(|| {
                        let mut matches = text.match_indices(&mark.quote);
                        let first = matches.next().map(|(offset, _)| offset)?;
                        matches.next().is_none().then_some(first)
                    })
                    .ok_or("temporary mark passage is missing or ambiguous")?
            };
            if !state.focus_document_buffer_pane(&buffer_id) {
                state.focus_editor_pane();
            }
            if state.focused_scene_id() != Some(mark.scene_id) {
                state.open_scene(mark.scene_id)?;
            }
            state.cursor = editor_position_from_byte(&text, offset)
                .ok_or("temporary mark offset is not a valid UTF-8 position")?;
            state.message = format!("Jumped to temporary mark {name}");
        } else if let Some(name) = cmd.strip_prefix("mark-clear ") {
            let name = name.trim();
            if state.passage_marks.remove_temporary(name).is_none() {
                return Err("unknown temporary mark in this terminal session".into());
            }
            state.message = format!("Cleared temporary mark {name}");
        } else if cmd == "kill-ring-list" {
            state.message = state
                .kill_ring_state
                .entries()
                .iter()
                .enumerate()
                .map(|(index, text)| format!("{}: {}", index + 1, text.replace('\n', " ↵ ")))
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(value) = cmd.strip_prefix("kill-ring-insert ") {
            let index = value
                .trim()
                .parse::<usize>()?
                .checked_sub(1)
                .ok_or("kill-ring entries are numbered from 1")?;
            state.insert_kill_ring_entry(index)?;
            state.message = format!("Inserted kill-ring entry {}", index + 1);
        } else if cmd == "yank-pop" {
            state.yank_pop()?;
            state.message =
                "Replaced the last yank with the next kill-ring entry (undo available)".into();
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
