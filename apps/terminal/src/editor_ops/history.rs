//! AppState editor operations grouped by author-facing responsibility.

use crate::*;

/// Maps grapheme boundaries through a document revision without storing pane
/// view state in the document's undo history. The pane that invokes undo/redo
/// can rebase its current selection against changed text; peer panes retain
/// their own view state and are never restored from the document history.
pub(crate) fn map_text_offset_between_revisions(
    old: &str,
    new: &str,
    offset: usize,
    follow_insertions_before_retained_text: bool,
) -> usize {
    let old_boundaries = old
        .grapheme_indices(true)
        .map(|(byte, _)| byte)
        .chain(std::iter::once(old.len()))
        .collect::<Vec<_>>();
    let new_boundaries = new
        .grapheme_indices(true)
        .map(|(byte, _)| byte)
        .chain(std::iter::once(new.len()))
        .collect::<Vec<_>>();
    let old_graphemes = old.graphemes(true).collect::<Vec<_>>();
    let new_graphemes = new.graphemes(true).collect::<Vec<_>>();
    let old_count = old_graphemes.len();
    let new_count = new_graphemes.len();

    let mut prefix = 0;
    while prefix < old_count && prefix < new_count && old_graphemes[prefix] == new_graphemes[prefix]
    {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old_count.saturating_sub(prefix)
        && suffix < new_count.saturating_sub(prefix)
        && old_graphemes[old_count - suffix - 1] == new_graphemes[new_count - suffix - 1]
    {
        suffix += 1;
    }

    let old_middle_end = old_count - suffix;
    let new_middle_end = new_count - suffix;
    let mut left_boundaries = vec![None; old_count + 1];
    let mut right_boundaries = vec![None; old_count + 1];
    for index in 0..=prefix {
        left_boundaries[index] = Some(index);
        right_boundaries[index] = Some(index);
    }

    // Match retained graphemes in order inside the changed region. This
    // handles formatting edits that add/remove delimiters around selected
    // prose, as well as ordinary insertions and deletions, without a
    // document-sized quadratic diff table.
    let mut new_positions = HashMap::<&str, Vec<usize>>::new();
    for (index, grapheme) in new_graphemes
        .iter()
        .enumerate()
        .take(new_middle_end)
        .skip(prefix)
    {
        new_positions.entry(*grapheme).or_default().push(index);
    }
    let mut new_index = prefix;
    let mut matched_any = false;
    for old_index in prefix..old_middle_end {
        let matched = new_positions
            .get(old_graphemes[old_index])
            .and_then(|positions| positions.get(positions.partition_point(|i| *i < new_index)))
            .copied();
        if let Some(matched) = matched {
            matched_any = true;
            right_boundaries[old_index] = Some(matched);
            left_boundaries[old_index + 1] = Some(matched + 1);
            new_index = matched + 1;
        } else {
            right_boundaries[old_index] = Some(new_index);
            left_boundaries[old_index + 1] = Some(new_index);
        }
    }
    if old_middle_end > prefix {
        // If the changed region has no corresponding grapheme, its far edge
        // remains anchored immediately before the retained suffix.
        if !matched_any {
            left_boundaries[old_middle_end] = Some(new_middle_end);
        }
        right_boundaries[old_middle_end] = Some(new_middle_end);
    }
    for suffix_offset in 0..suffix {
        let old_index = old_middle_end + suffix_offset;
        let new_index = new_middle_end + suffix_offset;
        right_boundaries[old_index] = Some(new_index);
        left_boundaries[old_index + 1] = Some(new_index + 1);
    }

    let old_offset = offset.min(old.len());
    let old_boundary = old_boundaries
        .partition_point(|boundary| *boundary < old_offset)
        .min(old_boundaries.len() - 1);
    let boundary_index = if old_boundaries.get(old_boundary) == Some(&old_offset) {
        old_boundary
    } else {
        old_boundary.saturating_sub(1)
    };
    let boundary = if follow_insertions_before_retained_text {
        right_boundaries[boundary_index]
    } else {
        left_boundaries[boundary_index]
    }
    .unwrap_or(prefix)
    .min(new_count);
    new_boundaries[boundary]
}

fn remap_editor_position_between_texts(
    old_text: &str,
    new_text: &str,
    old_lines: &[String],
    new_lines: &[String],
    position: (usize, usize),
    follow_insertions_before_retained_text: bool,
) -> (usize, usize) {
    let byte = editor_position_byte(old_lines, position.0, position.1);
    let mapped = map_text_offset_between_revisions(
        old_text,
        new_text,
        byte,
        follow_insertions_before_retained_text,
    );
    editor_position_from_byte(new_text, mapped).unwrap_or_else(|| {
        let row = position.0.min(new_lines.len().saturating_sub(1));
        (row, position.1.min(grapheme_count(&new_lines[row])))
    })
}

impl AppState {
    pub(crate) fn push_undo(&mut self) {
        if let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) {
            self.push_undo_for_buffer(&buffer_id);
        }
    }
    pub(crate) fn push_undo_for_buffer(&mut self, buffer_id: &str) {
        const MAX_UNDO_STEPS: usize = 100;
        let buffer = self
            .editor
            .get_buffer(buffer_id)
            .expect("undo requires a loaded document buffer");
        let snapshot = EditorSnapshot {
            lines: buffer.lines().to_vec(),
            group_id: None,
            group_size: None,
        };
        let buffer = self
            .editor
            .get_buffer_mut(buffer_id)
            .expect("undo buffer must remain loaded");
        buffer.undo_stack.push(snapshot);
        if buffer.undo_stack.len() > MAX_UNDO_STEPS {
            buffer.undo_stack.remove(0);
        }
        buffer.redo_stack.clear();
    }
    pub(crate) fn remap_pane_views_after_shared_text_change(
        &mut self,
        buffer_id: &str,
        previous_text: &str,
        current_text: &str,
    ) {
        let previous_lines = previous_text
            .split('\n')
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let current_lines = current_text
            .split('\n')
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let focused_pane_id = self.pane_states.focused_id();
        if let Some(pane) = self.pane_states.get_mut(focused_pane_id)
            && pane.source_key == buffer_id
            && let Some(anchor) = pane
                .editor_selection
                .filter(|anchor| *anchor != pane.cursor)
        {
            // A range selection represents text, rather than a historical
            // cursor snapshot. Rebase only this focused pane's active range
            // so it continues to select the same prose through undo/redo.
            // Unselected cursor positions, extra cursors, narrowing and every
            // peer pane remain untouched.
            let cursor_is_selection_start = pane.cursor < anchor;
            pane.cursor = remap_editor_position_between_texts(
                previous_text,
                current_text,
                &previous_lines,
                &current_lines,
                pane.cursor,
                cursor_is_selection_start,
            );
            pane.editor_selection = Some(remap_editor_position_between_texts(
                previous_text,
                current_text,
                &previous_lines,
                &current_lines,
                anchor,
                !cursor_is_selection_start,
            ));
        }
    }
    /// Apply one undo/redo step across every source buffer changed by a single
    /// continuous-selection replacement. The operation is accepted only when
    /// the group is at the top of every participating document history.
    pub(crate) fn apply_buffer_history_group(&mut self, buffer_id: &str, redo: bool) -> bool {
        pub(super) fn history(buffer: &DocumentBuffer, redo: bool) -> &[EditorSnapshot] {
            if redo {
                &buffer.redo_stack
            } else {
                &buffer.undo_stack
            }
        }
        let Some(top) = self
            .editor
            .get_buffer(buffer_id)
            .and_then(|buffer| history(buffer, redo).last())
        else {
            return false;
        };
        let (Some(group_id), Some(expected)) = (top.group_id, top.group_size) else {
            return false;
        };
        let ids = self
            .editor
            .loaded_buffer_ids()
            .into_iter()
            .filter(|id| {
                self.editor
                    .get_buffer(id)
                    .and_then(|buffer| history(buffer, redo).last())
                    .is_some_and(|snapshot| snapshot.group_id == Some(group_id))
            })
            .collect::<Vec<_>>();
        if ids.len() != expected {
            self.message = format!(
                "Cannot {} this multi-document edit yet: participating documents have later edits",
                if redo { "redo" } else { "undo" }
            );
            return true;
        }

        for id in ids {
            let (previous_text, restored_text) = {
                let buffer = self
                    .editor
                    .get_buffer_mut(&id)
                    .expect("grouped history buffer remains registered");
                let history = if redo {
                    &mut buffer.redo_stack
                } else {
                    &mut buffer.undo_stack
                };
                let snapshot = history
                    .pop()
                    .expect("grouped history was checked before applying");
                let previous_text = buffer.lines().join("\n");
                let restored_text = snapshot.lines.join("\n");
                let counterpart = EditorSnapshot {
                    lines: buffer.lines().to_vec(),
                    group_id: Some(group_id),
                    group_size: Some(expected),
                };
                if redo {
                    buffer.undo_stack.push(counterpart);
                } else {
                    buffer.redo_stack.push(counterpart);
                }
                buffer.replace_lines(snapshot.lines);
                buffer.dirty = true;
                (previous_text, restored_text)
            };
            if id == buffer_id {
                self.remap_pane_views_after_shared_text_change(&id, &previous_text, &restored_text);
                self.clamp_focused_editor_view_after_text_change(&id);
            }
        }
        self.message = if redo {
            "Multi-document edit redone".into()
        } else {
            "Multi-document edit undone".into()
        };
        true
    }
    /// Keep the focused pane's presentation coordinates valid after a shared
    /// document edit changes shape. Undo/redo never restores view state from a
    /// document snapshot; it only clamps the currently owned pane state.
    pub(crate) fn clamp_focused_editor_view_after_text_change(&mut self, buffer_id: &str) {
        let pane_id = self.pane_states.focused_id();
        let Some(lines) = self
            .editor
            .get_buffer(buffer_id)
            .map(|buffer| buffer.lines().to_vec())
        else {
            return;
        };
        let text = lines.join("\n");
        let Some(pane) = self
            .pane_states
            .get_mut(pane_id)
            .filter(|pane| pane.workspace == Workspace::Editor && pane.source_key == buffer_id)
        else {
            return;
        };
        fn clamp_position(position: (usize, usize), lines: &[String]) -> (usize, usize) {
            let row = position.0.min(lines.len().saturating_sub(1));
            (row, position.1.min(grapheme_count(&lines[row])))
        }
        pane.cursor = clamp_position(pane.cursor, &lines);
        pane.editor_selection = pane
            .editor_selection
            .map(|position| clamp_position(position, &lines));
        let cursor = pane.cursor;
        pane.extra_cursors = std::mem::take(&mut pane.extra_cursors)
            .into_iter()
            .map(|position| clamp_position(position, &lines))
            .filter(|position| *position != cursor)
            .collect();
        pane.narrowed_passage = pane.narrowed_passage.and_then(|(start, end)| {
            let safe_boundary = |mut offset: usize| {
                offset = offset.min(text.len());
                while !text.is_char_boundary(offset) {
                    offset = offset.saturating_sub(1);
                }
                offset
            };
            let start = safe_boundary(start);
            let end = safe_boundary(end);
            (start <= end).then_some((start, end))
        });
        self.ensure_editor_cursor_visible_for_buffer(buffer_id);
    }
    pub(crate) fn replace_continuous_selection(
        &mut self,
        replacement: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let pane_id = self.pane_states.focused_id();
        let Some(pane) = self.pane_states.get(pane_id) else {
            return Ok(false);
        };
        let Some(context) = pane.continuous_edit.as_ref() else {
            return Ok(false);
        };
        let Some(anchor) = context.selection_anchor.clone() else {
            return Ok(false);
        };
        let sources = context.sources.clone();
        let active_key = pane.source_key.clone();
        let active_buffer = self
            .editor
            .get_buffer(&active_key)
            .ok_or("continuous editor source buffer is unavailable")?;
        let active_offset =
            editor_position_byte(active_buffer.lines(), self.cursor.0, self.cursor.1);
        let anchor_index = sources
            .iter()
            .position(|source| source.key == anchor.source_key)
            .ok_or("continuous selection anchor is no longer in the manuscript view")?;
        let active_index = sources
            .iter()
            .position(|source| source.key == active_key)
            .ok_or("continuous editor cursor is no longer in the manuscript view")?;
        let (start, end) = if (anchor_index, anchor.byte_offset) <= (active_index, active_offset) {
            (
                story_document::continuous_edit::DocumentPosition {
                    document_id: anchor.source_key.as_str(),
                    byte_offset: anchor.byte_offset,
                },
                story_document::continuous_edit::DocumentPosition {
                    document_id: active_key.as_str(),
                    byte_offset: active_offset,
                },
            )
        } else {
            (
                story_document::continuous_edit::DocumentPosition {
                    document_id: active_key.as_str(),
                    byte_offset: active_offset,
                },
                story_document::continuous_edit::DocumentPosition {
                    document_id: anchor.source_key.as_str(),
                    byte_offset: anchor.byte_offset,
                },
            )
        };
        if start == end {
            return Ok(false);
        }
        // Only documents crossed by this range participate in the edit. A
        // short selection near the start of a long chapter must not clone
        // every later source buffer just to resolve its two endpoints.
        let first_source = anchor_index.min(active_index);
        let last_source = anchor_index.max(active_index);
        let mut documents = sources[first_source..=last_source]
            .iter()
            .map(|source| {
                let buffer = self
                    .editor
                    .get_buffer(&source.key)
                    .ok_or_else(|| format!("continuous source {} is not loaded", source.key))?;
                Ok(story_document::continuous_edit::EditableDocument {
                    id: source.key.clone(),
                    title: source.title.clone(),
                    text: buffer.lines().join("\n"),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let original = documents
            .iter()
            .map(|document| (document.id.clone(), document.text.clone()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let changed_ids = story_document::continuous_edit::replace_selection(
            &mut documents,
            start,
            end,
            replacement,
        )
        .map_err(|error| {
            std::io::Error::other(format!("invalid continuous selection: {error:?}"))
        })?;
        let changed = documents
            .into_iter()
            .filter(|document| {
                changed_ids.contains(&document.id)
                    && original.get(&document.id) != Some(&document.text)
            })
            .collect::<Vec<_>>();
        if changed.is_empty() {
            if let Some(context) = self
                .pane_states
                .get_mut(pane_id)
                .and_then(|pane| pane.continuous_edit.as_mut())
            {
                context.selection_anchor = None;
            }
            self.editor_selection = None;
            return Ok(true);
        }
        let history_group = uuid::Uuid::new_v4();
        let group_size = changed.len();
        for document in &changed {
            let buffer = self
                .editor
                .get_buffer_mut(&document.id)
                .ok_or_else(|| format!("continuous source {} is no longer loaded", document.id))?;
            buffer.undo_stack.push(EditorSnapshot {
                lines: buffer.lines().to_vec(),
                group_id: Some(history_group),
                group_size: Some(group_size),
            });
            if buffer.undo_stack.len() > 100 {
                buffer.undo_stack.remove(0);
            }
            buffer.redo_stack.clear();
            let mut lines = document
                .text
                .split('\n')
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if lines.is_empty() {
                lines.push(String::new());
            }
            buffer.replace_lines(lines);
            buffer.dirty = true;
        }
        let cursor_text = changed
            .iter()
            .find(|document| document.id == start.document_id)
            .map(|document| document.text.as_str())
            .or_else(|| original.get(start.document_id).map(String::as_str))
            .ok_or("continuous selection start document is unavailable")?;
        let cursor_byte = start.byte_offset.saturating_add(replacement.len());
        let cursor = editor_position_from_byte(cursor_text, cursor_byte)
            .ok_or("replacement cursor is not a valid document position")?;
        let scene_id = start
            .document_id
            .strip_prefix("scene:")
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(SceneId);
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.source_key = start.document_id.to_owned();
            pane.scene_id = scene_id;
            pane.shared_scene = scene_id.is_some();
            pane.cursor = cursor;
            pane.editor_selection = None;
            if let Some(context) = pane.continuous_edit.as_mut() {
                context.selection_anchor = None;
            }
        }
        self.cursor = cursor;
        self.editor_selection = None;
        self.narrowed_passage = None;
        self.message =
            format!("Updated {group_size} manuscript documents · Undo restores them together");
        Ok(true)
    }
    pub(crate) fn undo_edit(&mut self) {
        let buffer_id = self
            .focused_proofreading_source_buffer_identity()
            .or_else(|| {
                self.focused_registered_pane()
                    .filter(|pane| pane.workspace == Workspace::Editor)
                    .and_then(|pane| {
                        self.editor
                            .get_buffer(&pane.source_key)
                            .map(|_| pane.source_key.clone())
                    })
            });
        if let Some(buffer_id) = buffer_id.as_deref()
            && self.apply_buffer_history_group(buffer_id, false)
        {
            self.refresh_proofreading_after_history(buffer_id);
            return;
        }
        let previous = buffer_id.as_ref().and_then(|buffer_id| {
            self.editor
                .get_buffer_mut(buffer_id)
                .and_then(|buffer| buffer.undo_stack.pop())
        });
        if let (Some(buffer_id), Some(previous)) = (buffer_id, previous) {
            let buffer = self
                .editor
                .get_buffer(&buffer_id)
                .expect("undo buffer must remain loaded");
            let previous_text = buffer.lines().join("\n");
            let restored_text = previous.lines.join("\n");
            let snapshot = EditorSnapshot {
                lines: buffer.lines().to_vec(),
                group_id: previous.group_id,
                group_size: previous.group_size,
            };
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_id)
                .expect("undo buffer must remain loaded");
            buffer.redo_stack.push(snapshot);
            buffer.replace_lines(previous.lines);
            buffer.dirty = true;
            self.remap_pane_views_after_shared_text_change(
                &buffer_id,
                &previous_text,
                &restored_text,
            );
            self.clamp_focused_editor_view_after_text_change(&buffer_id);
            self.message = "Edit undone".into();
            self.refresh_proofreading_after_history(&buffer_id);
        } else if self.app.has_scene_merge_undo() {
            match self.app.undo_last_scene_merge() {
                Ok(Some(primary)) => {
                    let buffer_id = format!("scene:{primary}");
                    match self.app.load_scene_text(primary) {
                        Ok((text, hash)) => {
                            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                                buffer.replace_lines(manuscript_editor_lines(&text));
                                buffer.saved_hash = hash;
                                buffer.dirty = false;
                                buffer.undo_stack.clear();
                                buffer.redo_stack.clear();
                            }
                            let _ = self.refresh();
                            let _ = self.switch_view_in_focused_window(Workspace::Outline);
                            self.message =
                                "Scene merge undone · original identities and content restored"
                                    .into();
                        }
                        Err(error) => {
                            self.message = format!(
                                "Scene merge was undone, but its editor view could not refresh: {error}"
                            )
                        }
                    }
                }
                Ok(None) => self.message = "No Scene merge is available to undo".into(),
                Err(error) => {
                    self.message = format!("Scene merge could not be undone safely: {error}")
                }
            }
        } else if let Ok(Some((group_operation, group_id))) = self.app.latest_outline_group(false) {
            match self.app.undo_outline_group(group_operation) {
                Ok(restored) if restored == group_id => {
                    let _ = self.refresh();
                    self.message = "Outline grouping undone atomically · Redo available".into();
                }
                Ok(_) => self.message = "Outline group undo restored an unexpected item".into(),
                Err(error) => {
                    self.message = format!("Outline group could not be undone safely: {error}")
                }
            }
        } else if let Err(error) = self.app.latest_outline_group(false) {
            self.message = format!("Outline group history could not be read: {error}");
        } else if let Ok(Some((conversion_id, root_id))) =
            self.app.latest_structural_conversion(false)
        {
            match self.app.undo_structural_conversion(conversion_id) {
                Ok(restored) if restored == root_id => {
                    let _ = self.refresh();
                    self.message = "Outline type conversion undone atomically".into();
                }
                Ok(_) => {
                    self.message = "Structural conversion undo restored an unexpected item".into()
                }
                Err(error) => {
                    self.message = format!("Outline conversion could not be undone safely: {error}")
                }
            }
        } else if let Err(error) = self.app.latest_structural_conversion(false) {
            self.message = format!("Structural conversion history could not be read: {error}");
        } else if let Ok(Some(reorder_id)) = self.app.latest_structural_reorder(false) {
            match self.app.undo_structural_reorder(reorder_id) {
                Ok(()) => {
                    let _ = self.refresh();
                    self.message = "Selected outline movement undone atomically".into();
                }
                Err(error) => {
                    self.message = format!("Outline movement could not be undone safely: {error}")
                }
            }
        } else if let Ok(Some((batch_id, root_id))) =
            self.app.latest_structural_batch_creation(false)
        {
            match self.app.undo_structural_batch_creation(batch_id) {
                Ok(restored) if restored == root_id => {
                    self.removed_structural_nodes_list = false;
                    self.workspace = Workspace::Outline;
                    let _ = self.refresh();
                    self.message = "Structural creation undone atomically".into();
                }
                Ok(_) => self.message = "Structural batch undo restored an unexpected item".into(),
                Err(error) => {
                    self.message = format!("Structural batch undo needs attention: {error}")
                }
            }
        } else if let Ok(Some((removal_id, root_id))) = self.app.latest_structural_removal(false) {
            match self.app.restore_structural_subtree(removal_id) {
                Ok(restored) if restored == root_id => {
                    self.removed_structural_nodes_list = false;
                    self.workspace = Workspace::Outline;
                    self.message = "Removed structure restored (Undo)".into();
                }
                Ok(_) => self.message = "Structural undo restored an unexpected item".into(),
                Err(error) => self.message = format!("Structural undo needs attention: {error}"),
            }
        } else {
            self.message = "No editor or structural changes to undo".into();
        }
    }
    pub(crate) fn redo_edit(&mut self) {
        let buffer_id = self
            .focused_proofreading_source_buffer_identity()
            .or_else(|| {
                self.focused_registered_pane()
                    .filter(|pane| pane.workspace == Workspace::Editor)
                    .and_then(|pane| {
                        self.editor
                            .get_buffer(&pane.source_key)
                            .map(|_| pane.source_key.clone())
                    })
            });
        if let Some(buffer_id) = buffer_id.as_deref()
            && self.apply_buffer_history_group(buffer_id, true)
        {
            self.refresh_proofreading_after_history(buffer_id);
            return;
        }
        let next = buffer_id.as_ref().and_then(|buffer_id| {
            self.editor
                .get_buffer_mut(buffer_id)
                .and_then(|buffer| buffer.redo_stack.pop())
        });
        if let (Some(buffer_id), Some(next)) = (buffer_id, next) {
            let buffer = self
                .editor
                .get_buffer(&buffer_id)
                .expect("redo buffer must remain loaded");
            let previous_text = buffer.lines().join("\n");
            let restored_text = next.lines.join("\n");
            let snapshot = EditorSnapshot {
                lines: buffer.lines().to_vec(),
                group_id: next.group_id,
                group_size: next.group_size,
            };
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_id)
                .expect("redo buffer must remain loaded");
            buffer.undo_stack.push(snapshot);
            buffer.replace_lines(next.lines);
            buffer.dirty = true;
            self.remap_pane_views_after_shared_text_change(
                &buffer_id,
                &previous_text,
                &restored_text,
            );
            self.clamp_focused_editor_view_after_text_change(&buffer_id);
            self.message = "Edit redone".into();
            self.refresh_proofreading_after_history(&buffer_id);
        } else if self.app.has_scene_merge_redo() {
            match self.app.redo_last_scene_merge() {
                Ok(Some(primary)) => {
                    let buffer_id = format!("scene:{primary}");
                    match self.app.load_scene_text(primary) {
                        Ok((text, hash)) => {
                            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                                buffer.replace_lines(manuscript_editor_lines(&text));
                                buffer.saved_hash = hash;
                                buffer.dirty = false;
                                buffer.undo_stack.clear();
                                buffer.redo_stack.clear();
                            }
                            let _ = self.refresh();
                            let _ = self.switch_view_in_focused_window(Workspace::Outline);
                            self.message =
                                "Scene merge redone · archived source Scenes are recoverable"
                                    .into();
                        }
                        Err(error) => {
                            self.message = format!(
                                "Scene merge was redone, but its editor view could not refresh: {error}"
                            )
                        }
                    }
                }
                Ok(None) => self.message = "No Scene merge is available to redo".into(),
                Err(error) => {
                    self.message = format!("Scene merge could not be redone safely: {error}")
                }
            }
        } else if let Ok(Some((group_operation, group_id))) = self.app.latest_outline_group(true) {
            match self.app.redo_outline_group(group_operation) {
                Ok(restored) if restored == group_id => {
                    let _ = self.refresh();
                    if let Some(item) = outline_rows(self)
                        .iter()
                        .find(
                            |row| matches!(row, OutlineRow::Section { id, .. } if *id == group_id),
                        )
                        .cloned()
                    {
                        self.select_outline_item(item);
                    }
                    self.message = "Outline grouping redone atomically".into();
                }
                Ok(_) => self.message = "Outline group redo restored an unexpected item".into(),
                Err(error) => {
                    self.message = format!("Outline group could not be redone safely: {error}")
                }
            }
        } else if let Err(error) = self.app.latest_outline_group(true) {
            self.message = format!("Outline group history could not be read: {error}");
        } else if let Ok(Some((conversion_id, root_id))) =
            self.app.latest_structural_conversion(true)
        {
            match self.app.redo_structural_conversion(conversion_id) {
                Ok(restored) if restored == root_id => {
                    let _ = self.refresh();
                    self.message = "Outline type conversion redone atomically".into();
                }
                Ok(_) => {
                    self.message = "Structural conversion redo restored an unexpected item".into()
                }
                Err(error) => {
                    self.message = format!("Outline conversion could not be redone safely: {error}")
                }
            }
        } else if let Ok(Some(reorder_id)) = self.app.latest_structural_reorder(true) {
            match self.app.redo_structural_reorder(reorder_id) {
                Ok(()) => {
                    let _ = self.refresh();
                    self.message = "Selected outline movement redone atomically".into();
                }
                Err(error) => {
                    self.message = format!("Outline movement could not be redone safely: {error}")
                }
            }
        } else if let Ok(Some((batch_id, root_id))) =
            self.app.latest_structural_batch_creation(true)
        {
            match self.app.redo_structural_batch_creation(batch_id) {
                Ok(restored) if restored == root_id => {
                    self.removed_structural_nodes_list = false;
                    self.workspace = Workspace::Outline;
                    let _ = self.refresh();
                    self.message = "Structural creation redone atomically".into();
                }
                Ok(_) => self.message = "Structural batch redo restored an unexpected item".into(),
                Err(error) => {
                    self.message = format!("Structural batch redo needs attention: {error}")
                }
            }
        } else if let Ok(Some((removal_id, _root_id))) = self.app.latest_structural_removal(true) {
            match self.app.redo_structural_removal(removal_id) {
                Ok(_) => {
                    self.removed_structural_nodes_list = true;
                    self.workspace = Workspace::Outline;
                    self.message = "Removed structure redone (Redo)".into();
                }
                Err(error) => self.message = format!("Structural redo needs attention: {error}"),
            }
        } else {
            self.message = "No editor or structural changes to redo".into();
        }
    }
}
