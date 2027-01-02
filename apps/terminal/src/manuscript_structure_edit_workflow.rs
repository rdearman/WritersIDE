//! Selection-aware scene split and merge operations.

use super::*;

#[derive(Clone, Debug)]
pub(super) struct PendingSceneSplit {
    pub(super) scene_id: SceneId,
    pub(super) expected_hash: String,
    pub(super) split_byte: usize,
    pub(super) prefix: String,
    pub(super) suffix: String,
}

#[derive(Default)]
pub(super) struct SceneSplitState {
    pending: Option<PendingSceneSplit>,
}

impl SceneSplitState {
    pub(super) fn start(&mut self, pending: PendingSceneSplit) {
        self.pending = Some(pending);
    }

    pub(super) fn take(&mut self) -> Option<PendingSceneSplit> {
        self.pending.take()
    }

    pub(super) fn clear(&mut self) {
        self.pending = None;
    }
}

impl AppState {
    pub(super) fn start_split_current_document(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene_id) = self.focused_scene_id() else {
            return Err("focus a Scene manuscript buffer before splitting it".into());
        };
        let buffer_id = format!("scene:{scene_id}");
        if self.focused_registered_buffer_identity() != Some(buffer_id.as_str())
            || self
                .focused_registered_pane()
                .is_some_and(|pane| pane.continuous_edit.is_some())
        {
            return Err("split a Scene from its own manuscript pane; continuous manuscript views must be split from a Scene editor".into());
        }
        if self.focused_pane_is_dirty_for_buffer(&buffer_id) {
            self.persist_manuscript_buffer(&buffer_id)?;
        }
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("the focused Scene buffer is no longer loaded")?;
        let source = buffer.lines().join("\n");
        let (split_byte, prefix, suffix, selected_title) =
            if let Some(((start_row, start_col), (end_row, end_col))) = self.selection_bounds() {
                let start = editor_position_byte(buffer.lines(), start_row, start_col);
                let end = editor_position_byte(buffer.lines(), end_row, end_col);
                let selected = source
                    .get(start..end)
                    .ok_or("the selected passage is no longer valid in this Scene")?;
                let title = selected.split_whitespace().collect::<Vec<_>>().join(" ");
                (
                    end,
                    source[..start].to_owned(),
                    source[end..].to_owned(),
                    title,
                )
            } else {
                let split = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
                (
                    split,
                    source[..split].to_owned(),
                    source[split..].to_owned(),
                    String::new(),
                )
            };
        let default_title = format!(
            "{} (continued)",
            self.app.get_scene_metadata(scene_id)?.title
        );
        let suggested_title = if selected_title.trim().is_empty() {
            default_title
        } else {
            selected_title
        };
        self.scene_split.start(PendingSceneSplit {
            scene_id,
            expected_hash: buffer.saved_hash.clone(),
            split_byte,
            prefix,
            suffix,
        });
        self.mode = Some('S');
        self.prompt = suggested_title;
        self.prompt_cursor = self.prompt.len();
        self.prompt_selection_anchor = None;
        self.message = "Split Scene · selected text becomes the new Scene title and is removed from prose; otherwise split at the caret · Enter confirms · Esc cancels".into();
        Ok(())
    }

    pub(super) fn focused_pane_is_dirty_for_buffer(&self, buffer_id: &str) -> bool {
        self.editor
            .get_buffer(buffer_id)
            .is_some_and(|buffer| buffer.dirty)
    }

    pub(super) fn selected_scene_ids_in_outline_order(
        &self,
    ) -> Result<Vec<SceneId>, Box<dyn std::error::Error>> {
        let selected = self.selected_scenes.clone();
        let ordered = outline_rows(self)
            .into_iter()
            .filter_map(|row| match row {
                OutlineRow::Scene(id) if selected.contains(&id) => Some(id),
                _ => None,
            })
            .collect::<Vec<_>>();
        if ordered.len() != selected.len() {
            return Err("selected Scenes must be visible in the current Outline".into());
        }
        if ordered.len() < 2 {
            return Err("select at least two Scenes with Ctrl+Space".into());
        }
        Ok(ordered)
    }

    pub(super) fn start_merge_selected_scenes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            return Err("open Outline and select at least two adjacent Scenes".into());
        }
        let scenes = self.selected_scene_ids_in_outline_order()?;
        for scene in &scenes {
            let buffer_id = format!("scene:{scene}");
            if self.focused_pane_is_dirty_for_buffer(&buffer_id) {
                self.persist_manuscript_buffer(&buffer_id)?;
            }
        }
        let conflicts = self.app.scene_merge_conflicts(&scenes)?;
        // 'M' is already the Outline's structural Move mode. Keep this
        // confirmation prompt distinct so the move handler cannot consume it.
        self.mode = Some('#');
        self.prompt = if conflicts.is_empty() {
            "MERGE".into()
        } else {
            "KEEP FIRST".into()
        };
        self.prompt_cursor = self.prompt.len();
        self.prompt_selection_anchor = None;
        self.message = if conflicts.is_empty() {
            "Merge adjacent selected Scenes · type MERGE and press Enter · Esc cancels".into()
        } else {
            format!(
                "Conflicting values: {} · type KEEP FIRST to retain the first Scene's values and merge associations · Esc cancels",
                conflicts.join(", ")
            )
        };
        Ok(())
    }

    pub(super) fn confirm_merge_selected_scenes(
        &mut self,
        keep_first_conflicts: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = self.selected_scene_ids_in_outline_order()?;
        let hashes = scenes
            .iter()
            .map(|scene| self.app.load_scene_text(*scene).map(|(_, hash)| hash))
            .collect::<Result<Vec<_>, _>>()?;
        let primary = self
            .app
            .merge_scene_documents(&scenes, &hashes, keep_first_conflicts)?;
        let primary_buffer = format!("scene:{primary}");
        self.open_scene(primary)?;
        let (text, hash) = self.app.load_scene_text(primary)?;
        if let Some(buffer) = self.editor.get_buffer_mut(&primary_buffer) {
            buffer.replace_lines(manuscript_editor_lines(&text));
            buffer.saved_hash = hash;
            buffer.dirty = false;
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
        }
        let primary_title = self.app.get_scene_metadata(primary)?.title;
        for scene in scenes.iter().copied().skip(1) {
            let old_buffer = format!("scene:{scene}");
            for pane in self.pane_states.panes_mut() {
                if pane.source_key == old_buffer {
                    pane.source_key = primary_buffer.clone();
                    pane.scene_id = Some(primary);
                    pane.title = primary_title.clone();
                    pane.editor_selection = None;
                    pane.selection_anchor = None;
                    pane.text_selection_anchor = None;
                    pane.continuous_edit = None;
                }
            }
            self.editor.remove_buffer(&old_buffer);
        }
        self.selected_scenes.clear();
        self.refresh()?;
        self.message = format!(
            "Merged {} adjacent Scenes into the first Scene; archived source records and pre-merge snapshots are available for recovery",
            scenes.len()
        );
        Ok(())
    }
}
