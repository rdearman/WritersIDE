//! AppState editor operations grouped by author-facing responsibility.

use crate::*;

impl AppState {
    pub(crate) fn update_narrowed_passage_with_text(&mut self, old_text: &str, new_text: &str) {
        let Some((start, end)) = self.narrowed_passage else {
            return;
        };
        let mut prefix = old_text
            .bytes()
            .zip(new_text.bytes())
            .take_while(|(old, new)| old == new)
            .count();
        while prefix > 0
            && (!old_text.is_char_boundary(prefix) || !new_text.is_char_boundary(prefix))
        {
            prefix -= 1;
        }
        let mut suffix = old_text[prefix..]
            .bytes()
            .rev()
            .zip(new_text[prefix.min(new_text.len())..].bytes().rev())
            .take_while(|(old, new)| old == new)
            .count();
        while suffix > 0
            && (!old_text.is_char_boundary(old_text.len() - suffix)
                || !new_text.is_char_boundary(new_text.len() - suffix))
        {
            suffix -= 1;
        }
        let old_end = old_text.len().saturating_sub(suffix);
        let new_end = new_text.len().saturating_sub(suffix);
        if prefix >= start && old_end <= end {
            let new_range_end = end as i128 + new_end as i128 - old_end as i128;
            if new_range_end >= start as i128 && new_range_end <= new_text.len() as i128 {
                self.narrowed_passage = Some((start, new_range_end as usize));
            } else {
                self.narrowed_passage = None;
            }
        } else if old_end <= start {
            let shift = new_end as i128 - old_end as i128;
            let shifted_start = start as i128 + shift;
            let shifted_end = end as i128 + shift;
            if shifted_start >= 0 && shifted_end <= new_text.len() as i128 {
                self.narrowed_passage = Some((shifted_start as usize, shifted_end as usize));
            } else {
                self.narrowed_passage = None;
            }
        } else if prefix < end {
            self.narrowed_passage = None;
            self.message =
                "Passage changed outside its narrowed boundary; full scene view restored".into();
        }
    }
    pub(crate) fn insert_text_char(&mut self, ch: char) {
        let continuous_selection = self
            .focused_registered_pane()
            .and_then(|pane| pane.continuous_edit.as_ref())
            .is_some_and(|context| context.selection_anchor.is_some());
        if continuous_selection {
            match self.replace_continuous_selection(&ch.to_string()) {
                Ok(true) => return,
                Ok(false) => {}
                Err(error) => {
                    self.message = format!("Could not replace the continuous selection: {error}");
                    return;
                }
            }
        }
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        if let Some(challenge) = &mut self.active_challenge {
            challenge.last_activity = Instant::now();
        }
        if self.editor_selection.is_none() && !self.extra_cursors.is_empty() {
            let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
                self.message = "Focused document buffer is unavailable".into();
                return;
            };
            let original = buffer.lines().join("\n");
            if self.narrowed_passage.is_some() {
                self.message =
                    "Multi-cursor insertion is unavailable while passage narrowing is active"
                        .into();
                return;
            }
            let mut cursors = vec![self.cursor];
            cursors.extend(self.extra_cursors.iter().copied());
            let anchors = cursors
                .iter()
                .map(|(row, column)| editor_position_byte(buffer.lines(), *row, *column))
                .collect::<Vec<_>>();
            let insertion = ch.to_string();
            let unique = anchors.iter().copied().collect::<BTreeSet<_>>();
            let Ok(updated) = story_core::insert_at_anchors(&original, &anchors, &insertion) else {
                return;
            };
            let mapped = cursors
                .iter()
                .zip(anchors.iter())
                .map(|(_, anchor)| {
                    let shift = unique
                        .range(..*anchor)
                        .count()
                        .saturating_mul(insertion.len());
                    editor_position_from_byte(&updated, anchor + shift + insertion.len())
                        .unwrap_or((0, 0))
                })
                .collect::<Vec<_>>();
            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
                buffer.replace_lines(lines);
                buffer.dirty = true;
            }
            self.cursor = mapped[0];
            self.extra_cursors = mapped.into_iter().skip(1).collect();
            return;
        }
        let insertion_at = self
            .editor
            .get_buffer(&buffer_id)
            .map(|buffer| editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1));
        let Some(insertion_at) = insertion_at else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        if self
            .narrowed_passage
            .is_some_and(|(start, end)| insertion_at < start || insertion_at > end)
        {
            return;
        }
        if self.selection_bounds().is_some() && !self.delete_selection() {
            return;
        }
        let active_format = self
            .focused_registered_pane()
            .filter(|pane| pane.insertion_format.armed)
            .map(|pane| pane.insertion_format)
            .filter(|format| !format.is_empty());
        let inherited_format = active_format.map(|_| self.inline_format_at_cursor());
        let formats_to_add = active_format
            .zip(inherited_format)
            .map(|(active, inherited)| pane_registry::InlineFormatState {
                armed: false,
                bold: active.bold && !inherited.bold,
                italic: active.italic && !inherited.italic,
                underline: active.underline && !inherited.underline,
                strikethrough: active.strikethrough && !inherited.strikethrough,
            });
        let insertion_start = self.cursor;
        // Normal typing does not need the whole document joined as a String.
        // Keeping this allocation conditional avoids quadratic copying while
        // editing an ordinary, non-narrowed manuscript.
        let original = self.narrowed_passage.is_some().then(|| {
            self.editor
                .get_buffer(&buffer_id)
                .expect("focused document buffer must remain loaded")
                .lines()
                .join("\n")
        });
        let (row, col) = self.cursor;
        let (next_cursor_column, updated_text) =
            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                let next_cursor_column = buffer.edit_lines(
                    ch.is_ascii() && pane_registry::rendered_markdown_trigger(ch as u8),
                    |lines| {
                        let line = lines
                            .get_mut(row)
                            .expect("focused editor cursor row must be in range");
                        let byte = grapheme_byte(line, col);
                        line.insert(byte, ch);
                        grapheme_count(&line[..byte + ch.len_utf8()])
                    },
                );
                buffer.dirty = true;
                let updated_text = original.as_ref().map(|_| buffer.lines().join("\n"));
                (next_cursor_column, updated_text)
            } else {
                self.message = "Focused document buffer is unavailable".into();
                return;
            };
        self.cursor.1 = next_cursor_column;
        if let Some(original) = original.as_deref()
            && let Some(updated_text) = updated_text
        {
            self.update_narrowed_passage_with_text(original, &updated_text);
        }
        if let Some(format) = formats_to_add.filter(|format| !format.is_empty())
            && let Err(error) =
                self.apply_insertion_format_to_range(format, insertion_start, self.cursor)
        {
            self.message = format!(
                "Text was inserted, but its active formatting could not be applied: {error}"
            );
        }
    }
    pub(crate) fn backspace(&mut self) {
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        self.last_yank = None;
        self.record_macro_op(story_core::EditMacroOp::Backspace);
        if let Some(challenge) = &mut self.active_challenge {
            challenge.last_activity = Instant::now();
        }
        if self.delete_at_all_cursors(true) {
            return;
        }
        if self.selection_bounds().is_some() {
            if self.delete_selection() {
                return;
            }
            return;
        }
        let (row, col) = self.cursor;
        if col > 0 {
            let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
                self.message = "Focused document buffer is unavailable".into();
                return;
            };
            let original = self
                .narrowed_passage
                .is_some()
                .then(|| buffer.lines().join("\n"));
            let maintain_narrowed = original.is_some();
            let at = editor_position_byte(buffer.lines(), row, col);
            if self.narrowed_passage.is_some_and(|(start, _)| at <= start) {
                return;
            }
            let new_text = {
                let buffer = self
                    .editor
                    .get_buffer_mut(&buffer_id)
                    .expect("focused document buffer must remain loaded");
                buffer.edit_lines(false, |lines| {
                    let line = &mut lines[row];
                    let end = grapheme_byte(line, col);
                    let start = grapheme_byte(line, col - 1);
                    line.replace_range(start..end, "");
                });
                buffer.dirty = true;
                maintain_narrowed.then(|| buffer.lines().join("\n"))
            };
            self.cursor.1 -= 1;
            if let (Some(original), Some(new_text)) = (original.as_deref(), new_text) {
                self.update_narrowed_passage_with_text(original, &new_text);
            }
        } else if row > 0 {
            let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
                self.message = "Focused document buffer is unavailable".into();
                return;
            };
            let original = self
                .narrowed_passage
                .is_some()
                .then(|| buffer.lines().join("\n"));
            let maintain_narrowed = original.is_some();
            let at = editor_position_byte(buffer.lines(), row, col);
            if self.narrowed_passage.is_some_and(|(start, _)| at <= start) {
                return;
            }
            let (destination_row, destination_column, new_text) = {
                let buffer = self
                    .editor
                    .get_buffer_mut(&buffer_id)
                    .expect("focused document buffer must remain loaded");
                let (destination_row, destination_column) = buffer.edit_lines(false, |lines| {
                    let tail = lines.remove(row);
                    let destination_row = row - 1;
                    lines[destination_row].push_str(&tail);
                    (destination_row, grapheme_count(&lines[destination_row]))
                });
                buffer.dirty = true;
                (
                    destination_row,
                    destination_column,
                    maintain_narrowed.then(|| buffer.lines().join("\n")),
                )
            };
            self.cursor = (destination_row, destination_column);
            if let (Some(original), Some(new_text)) = (original.as_deref(), new_text) {
                self.update_narrowed_passage_with_text(original, &new_text);
            }
        }
    }
    pub(crate) fn delete_forward(&mut self) {
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        self.last_yank = None;
        self.record_macro_op(story_core::EditMacroOp::DeleteForward);
        if let Some(challenge) = &mut self.active_challenge {
            challenge.last_activity = Instant::now();
        }
        if self.delete_at_all_cursors(false) {
            return;
        }
        if self.selection_bounds().is_some() {
            if self.delete_selection() {
                return;
            }
            return;
        }
        let (row, col) = self.cursor;
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let count = grapheme_count(&buffer.lines()[row]);
        if col < count {
            let original = self
                .narrowed_passage
                .is_some()
                .then(|| buffer.lines().join("\n"));
            let maintain_narrowed = original.is_some();
            let at = editor_position_byte(buffer.lines(), row, col);
            if self.narrowed_passage.is_some_and(|(_, end)| at >= end) {
                return;
            }
            let new_text = {
                let buffer = self
                    .editor
                    .get_buffer_mut(&buffer_id)
                    .expect("focused document buffer must remain loaded");
                buffer.edit_lines(false, |lines| {
                    let line = &mut lines[row];
                    let start = grapheme_byte(line, col);
                    let end = grapheme_byte(line, col + 1);
                    line.replace_range(start..end, "");
                });
                buffer.dirty = true;
                maintain_narrowed.then(|| buffer.lines().join("\n"))
            };
            if let (Some(original), Some(new_text)) = (original.as_deref(), new_text) {
                self.update_narrowed_passage_with_text(original, &new_text);
            }
        } else if row + 1 < buffer.lines().len() {
            let original = self
                .narrowed_passage
                .is_some()
                .then(|| buffer.lines().join("\n"));
            let maintain_narrowed = original.is_some();
            let at = editor_position_byte(buffer.lines(), row, col);
            if self.narrowed_passage.is_some_and(|(_, end)| at >= end) {
                return;
            }
            let new_text = {
                let buffer = self
                    .editor
                    .get_buffer_mut(&buffer_id)
                    .expect("focused document buffer must remain loaded");
                buffer.edit_lines(false, |lines| {
                    let tail = lines.remove(row + 1);
                    lines[row].push_str(&tail);
                });
                buffer.dirty = true;
                maintain_narrowed.then(|| buffer.lines().join("\n"))
            };
            if let (Some(original), Some(new_text)) = (original.as_deref(), new_text) {
                self.update_narrowed_passage_with_text(original, &new_text);
            }
        }
    }
    pub(crate) fn paste_text(&mut self, text: &str) {
        let continuous_selection = self
            .focused_registered_pane()
            .and_then(|pane| pane.continuous_edit.as_ref())
            .is_some_and(|context| context.selection_anchor.is_some());
        if continuous_selection {
            match self.replace_continuous_selection(text) {
                Ok(true) => return,
                Ok(false) => {}
                Err(error) => {
                    self.message = format!("Could not replace the continuous selection: {error}");
                    return;
                }
            }
        }
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let range_start = self
            .selection_bounds()
            .map(|((row, column), _)| editor_position_byte(buffer.lines(), row, column))
            .unwrap_or_else(|| editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1));
        if self
            .narrowed_passage
            .is_some_and(|(start, end)| range_start < start || range_start > end)
        {
            return;
        }
        if self.selection_bounds().is_some() && !self.delete_selection() {
            return;
        }
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        if self.writing_stats_enabled {
            self.pasted_characters = self
                .pasted_characters
                .saturating_add(normalized.chars().count() as u64);
        }
        for ch in normalized.chars() {
            if ch == '\n' {
                self.split_line()
            } else {
                self.insert_text_char(ch)
            }
        }
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let range_end = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
        self.last_yank = Some(LastYank {
            buffer_id,
            range: range_start..range_end,
            text: normalized,
        });
        self.kill_ring_index = self
            .kill_ring
            .iter()
            .position(|entry| {
                self.last_yank
                    .as_ref()
                    .is_some_and(|last| entry == &last.text)
            })
            .unwrap_or(0);
    }
    pub(crate) fn enter(&mut self) {
        self.last_yank = None;
        self.record_macro_op(story_core::EditMacroOp::Insert("\n".into()));
        if let Some(challenge) = &mut self.active_challenge {
            challenge.last_activity = Instant::now();
        }
        self.split_line();
        self.expand_text_before_cursor("enter", "\n", false);
        if let Some(challenge) = &mut self.active_challenge {
            challenge.last_activity = Instant::now();
        }
    }
    pub(crate) fn split_line(&mut self) {
        if self.selection_bounds().is_some() && !self.delete_selection() {
            return;
        }
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let original = self
            .narrowed_passage
            .is_some()
            .then(|| buffer.lines().join("\n"));
        let maintain_narrowed = original.is_some();
        let (row, col) = self.cursor;
        let at = editor_position_byte(buffer.lines(), row, col);
        if self
            .narrowed_passage
            .is_some_and(|(start, end)| at < start || at > end)
        {
            return;
        }
        let updated_text = {
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_id)
                .expect("focused document buffer must remain loaded");
            buffer.edit_lines(false, |lines| {
                let byte = grapheme_byte(&lines[row], col);
                let tail = lines[row].split_off(byte);
                lines.insert(row + 1, tail);
            });
            buffer.dirty = true;
            maintain_narrowed.then(|| buffer.lines().join("\n"))
        };
        self.cursor = (row + 1, 0);
        if let (Some(original), Some(updated_text)) = (original.as_deref(), updated_text) {
            self.update_narrowed_passage_with_text(original, &updated_text);
        }
    }
    pub(crate) fn selection_bounds(&self) -> Option<((usize, usize), (usize, usize))> {
        let anchor = self.editor_selection?;
        if anchor == self.cursor {
            return None;
        }
        Some(if anchor < self.cursor {
            (anchor, self.cursor)
        } else {
            (self.cursor, anchor)
        })
    }
    pub(crate) fn selected_text(&self) -> Option<String> {
        if let Some(pane) = self.focused_registered_pane()
            && pane
                .continuous_edit
                .as_ref()
                .is_some_and(|context| context.selection_anchor.is_some())
        {
            return continuous_selected_text(&self.editor, pane, self.cursor);
        }
        let ((start_row, start_col), (end_row, end_col)) = self.selection_bounds()?;
        let buffer = self.focused_registered_buffer()?;
        if start_row == end_row {
            return Some(
                buffer.lines()[start_row]
                    .graphemes(true)
                    .skip(start_col)
                    .take(end_col - start_col)
                    .collect(),
            );
        }
        let mut lines = Vec::new();
        lines.push(
            buffer.lines()[start_row]
                .graphemes(true)
                .skip(start_col)
                .collect::<String>(),
        );
        lines.extend(buffer.lines()[start_row + 1..end_row].iter().cloned());
        lines.push(
            buffer.lines()[end_row]
                .graphemes(true)
                .take(end_col)
                .collect(),
        );
        Some(lines.join("\n"))
    }
    pub(crate) fn analytics_selection_snapshot(&self) -> Option<AnalyticsSelectionSnapshot> {
        let pane = self.focused_registered_pane()?;
        if pane.workspace != Workspace::Editor {
            return None;
        }
        let text = self.selected_text()?.trim().to_owned();
        if text.is_empty() {
            return None;
        }
        let current_key = self.pane_buffer_identity(pane.pane_id)?.to_owned();
        let source_span = if let Some(context) = pane.continuous_edit.as_ref() {
            context.selection_anchor.as_ref().and_then(|anchor| {
                if anchor.source_key != current_key {
                    return None;
                }
                let buffer = self.editor.get_buffer(&current_key)?;
                let cursor_byte =
                    editor_position_byte(buffer.lines(), pane.cursor.0, pane.cursor.1);
                let (start_byte, end_byte) = if anchor.byte_offset <= cursor_byte {
                    (anchor.byte_offset, cursor_byte)
                } else {
                    (cursor_byte, anchor.byte_offset)
                };
                (buffer
                    .lines()
                    .join("\n")
                    .get(start_byte..end_byte)
                    .is_some_and(|selected| selected.trim() == text))
                .then(|| AnalyticsSelectionSourceSpan {
                    source_key: current_key.clone(),
                    start_byte,
                    end_byte,
                    buffer_revision: buffer.revision,
                })
            })
        } else {
            self.selection_bounds().and_then(|(start, end)| {
                let buffer = self.editor.get_buffer(&current_key)?;
                let source = buffer.lines().join("\n");
                let start_byte = editor_position_byte(buffer.lines(), start.0, start.1);
                let end_byte = editor_position_byte(buffer.lines(), end.0, end.1);
                source
                    .get(start_byte..end_byte)
                    .filter(|selected| selected.trim() == text)
                    .map(|_| AnalyticsSelectionSourceSpan {
                        source_key: current_key.clone(),
                        start_byte,
                        end_byte,
                        buffer_revision: buffer.revision,
                    })
            })
        };
        let source_keys = if let Some(context) = pane.continuous_edit.as_ref() {
            let anchor = context.selection_anchor.as_ref()?;
            let start = context
                .sources
                .iter()
                .position(|source| source.key == anchor.source_key)?;
            let end = context
                .sources
                .iter()
                .position(|source| source.key == current_key)?;
            let (start, end) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            context.sources[start..=end]
                .iter()
                .map(|source| source.key.clone())
                .collect::<Vec<_>>()
        } else {
            vec![current_key]
        };
        let project = self.app.get_project().ok()?;
        let mut sources = Vec::new();
        let mut languages = BTreeSet::new();
        for key in source_keys {
            if let Some(raw_id) = key.strip_prefix("scene:") {
                let id = SceneId(uuid::Uuid::parse_str(raw_id).ok()?);
                let record = self.app.get_scene(id).ok()?;
                languages.insert(record.scene.effective_language_code(&project).to_owned());
                sources.push(format!("Scene · {}", record.scene.title));
            } else {
                // Scratch and external-text selections are not manuscript
                // readability samples and must not be misreported as such.
                let raw_id = key.strip_prefix("content-unit:")?;
                let id = story_core::ContentUnitId(uuid::Uuid::parse_str(raw_id).ok()?);
                let unit = self.app.get_content_unit(id).ok()?;
                languages.insert(unit.effective_language_code(&project).to_owned());
                sources.push(format!("Prose document · {}", unit.title));
            }
        }
        let language = if languages.len() == 1 {
            languages.into_iter().next()?
        } else {
            "mixed".into()
        };
        let source_label = if sources.len() == 1 {
            sources.pop()?
        } else {
            format!("Continuous selection · {} documents", sources.len())
        };
        Some(AnalyticsSelectionSnapshot {
            source_label,
            language,
            text,
            source_span,
        })
    }
    pub(crate) fn return_to_analytics_selection_source(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let snapshot = self
            .focused_registered_pane()
            .and_then(|pane| pane.analytics_selection_snapshot.clone());
        let Some(snapshot) = snapshot else {
            self.message = "The selected-passage snapshot is no longer available".into();
            return Ok(false);
        };
        let Some(span) = snapshot.source_span else {
            self.message =
                "This selection spans multiple sources or cannot be mapped safely".into();
            return Ok(false);
        };
        let Some(buffer) = self.editor.get_buffer(&span.source_key) else {
            self.message = "The selected-passage source buffer is no longer loaded".into();
            return Ok(false);
        };
        if buffer.revision != span.buffer_revision {
            self.message = "The manuscript changed after this analysis snapshot · source selection not restored".into();
            return Ok(false);
        }
        let source = buffer.lines().join("\n");
        if !source
            .get(span.start_byte..span.end_byte)
            .is_some_and(|selected| selected.trim() == snapshot.text)
        {
            self.message = "The captured manuscript span no longer matches its source · selection not restored".into();
            return Ok(false);
        }
        let start = editor_position_from_byte(&source, span.start_byte)
            .ok_or("captured selection start is not a valid editor position")?;
        let end = editor_position_from_byte(&source, span.end_byte)
            .ok_or("captured selection end is not a valid editor position")?;
        if let Some(raw_id) = span.source_key.strip_prefix("scene:") {
            self.open_scene(SceneId(uuid::Uuid::parse_str(raw_id)?))?;
        } else if let Some(raw_id) = span.source_key.strip_prefix("content-unit:") {
            self.open_content_unit(story_core::ContentUnitId(uuid::Uuid::parse_str(raw_id)?))?;
        } else {
            self.message = "The captured source is not a manuscript document".into();
            return Ok(false);
        }
        self.editor_selection = Some(start);
        self.cursor = end;
        let pane_id = self.pane_states.focused_id();
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.editor_selection = Some(start);
            pane.cursor = end;
            pane.selection_anchor = None;
        }
        self.ensure_editor_cursor_visible_for_buffer(&span.source_key);
        self.message = "Returned to the captured manuscript passage".into();
        Ok(true)
    }
    pub(crate) fn cut_selected_text(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(text) = self.selected_text() else {
            self.message = "Select manuscript text before cutting".into();
            return Ok(());
        };
        self.remember_kill(text.clone())?;
        self.clipboard = text.clone();
        self.pending_terminal_clipboard = Some(text);
        if self.delete_selection() {
            self.message = "Selection cut · Undo restores it".into();
        } else {
            self.message = "Selection is outside the active editing range".into();
        }
        Ok(())
    }
    pub(crate) fn copy_selected_text(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(text) = self.focused_selection_text() else {
            self.message = if self.focused_external_text_pane().is_some() {
                "Select text in the read-only reference before copying".into()
            } else {
                "Select manuscript text before copying".into()
            };
            return Ok(());
        };
        self.remember_kill(text.clone())?;
        self.clipboard = text.clone();
        self.pending_terminal_clipboard = Some(text);
        self.message = if self.focused_external_text_pane().is_some() {
            format!(
                "Copied {} characters to WIDE's clipboard · desktop paste uses the terminal command (often Shift+Insert)",
                self.clipboard.chars().count()
            )
        } else {
            "Selection copied to WIDE's clipboard · desktop paste uses the terminal command (often Shift+Insert)".into()
        };
        Ok(())
    }
    pub(crate) fn paste_clipboard(&mut self) {
        if self.clipboard.is_empty() {
            self.message = "WIDE's clipboard is empty · desktop clipboard paste uses the terminal command (often Shift+Insert)".into();
            return;
        }
        let text = self.clipboard.clone();
        self.insert_text_undoably(&text, "Pasted clipboard text");
    }
}
