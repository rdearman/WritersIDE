//! AppState editor operations grouped by author-facing responsibility.

use crate::editor_workspace::{
    EditorRenderOptions, editor_wrapped_line_metrics, render_editor_lines,
};
use crate::*;

impl AppState {
    pub(crate) fn delete_selected_text(&mut self) {
        if self.selected_text().is_none() {
            self.message = "Select manuscript text before deleting".into();
            return;
        }
        if self.delete_selection() {
            self.message = "Selection deleted · Undo restores it".into();
        } else {
            self.message = "Selection is outside the active editing range".into();
        }
    }
    pub(crate) fn delete_current_selection_with_spacing(&mut self, paragraph: bool) {
        let Some((selection_start, selection_end)) = self.selection_bounds() else {
            return;
        };
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        let mut start = editor_position_byte(lines, selection_start.0, selection_start.1);
        let mut end = editor_position_byte(lines, selection_end.0, selection_end.1);
        if paragraph {
            if source
                .get(end..)
                .is_some_and(|tail| tail.starts_with("\n\n"))
            {
                end += 2;
            } else if source.get(end..).is_some_and(|tail| tail.starts_with('\n')) {
                end += 1;
            } else if source
                .get(..start)
                .is_some_and(|head| head.ends_with("\n\n"))
            {
                start -= 2;
            } else if source.get(..start).is_some_and(|head| head.ends_with('\n')) {
                start -= 1;
            }
        } else if let Some(next) = source.get(end..).and_then(|tail| tail.chars().next())
            && next.is_whitespace()
            && next != '\n'
        {
            end += next.len_utf8();
        } else if let Some(previous) = source
            .get(..start)
            .and_then(|head| head.chars().next_back())
            && previous.is_whitespace()
            && previous != '\n'
        {
            start -= previous.len_utf8();
        }
        self.editor_selection = editor_position_from_byte(&source, start);
        self.cursor = editor_position_from_byte(&source, end).unwrap_or(self.cursor);
        self.delete_selected_text();
    }
    pub(crate) fn select_all_text(&mut self) {
        if self.focused_external_text_pane().is_some() {
            let viewport_height = self.editor_viewport_height;
            let text = self
                .focused_external_text_pane()
                .and_then(|pane| self.editor.get_buffer(&pane.source_key))
                .map(|buffer| buffer.join("\n"))
                .unwrap_or_default();
            if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
                let lines = text.split('\n').collect::<Vec<_>>();
                pane.text_selection_anchor = Some((0, 0));
                pane.cursor = (
                    lines.len().saturating_sub(1),
                    grapheme_count(lines.last().copied().unwrap_or_default()),
                );
                pane.selection_anchor = None;
                pane.scroll = pane
                    .cursor
                    .0
                    .saturating_sub(viewport_height.saturating_sub(1));
            }
            self.message = "Selected all text in the read-only reference".into();
            return;
        }
        let continuous_sources = self
            .focused_registered_pane()
            .and_then(|pane| pane.continuous_edit.as_ref())
            .map(|context| {
                context
                    .sources
                    .iter()
                    .map(|source| (source.key.clone(), source.title.clone()))
                    .collect::<Vec<_>>()
            });
        if let Some(sources) = continuous_sources.filter(|sources| !sources.is_empty()) {
            let Some((first_key, _)) = sources.first() else {
                return;
            };
            let Some((last_key, _)) = sources.last() else {
                return;
            };
            let Some(buffer) = self.editor.get_buffer(last_key) else {
                self.message =
                    "The last document in the continuous manuscript view is unavailable".into();
                return;
            };
            let last_line = buffer.lines().len().saturating_sub(1);
            let cursor = (
                last_line,
                buffer
                    .lines()
                    .get(last_line)
                    .map_or(0, |line| grapheme_count(line)),
            );
            let first_buffer = self.editor.get_buffer(first_key);
            if first_buffer.is_none() {
                self.message =
                    "The first document in the continuous manuscript view is unavailable".into();
                return;
            }
            let last_scene = last_key
                .strip_prefix("scene:")
                .and_then(|id| uuid::Uuid::parse_str(id).ok())
                .map(SceneId);
            let pane_id = self.focused_pane_id();
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.source_key = last_key.clone();
                pane.scene_id = last_scene;
                pane.shared_scene = last_scene.is_some();
                pane.cursor = cursor;
                pane.editor_selection = None;
                pane.selection_anchor = None;
                if let Some(context) = pane.continuous_edit.as_mut() {
                    context.selection_anchor = Some(pane_registry::ContinuousSelectionAnchor {
                        source_key: first_key.clone(),
                        byte_offset: 0,
                    });
                }
            }
            self.cursor = cursor;
            self.editor_selection = None;
            self.extra_cursors.clear();
            self.ensure_editor_cursor_visible_for_buffer(last_key);
            self.message = format!(
                "Selected all text across {} documents in the continuous manuscript view",
                sources.len()
            );
            return;
        }
        let Some(text) = self
            .focused_registered_buffer()
            .map(|buffer| buffer.lines().join("\n"))
        else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let (start, end) = self
            .narrowed_passage
            .filter(|(start, end)| {
                start <= end
                    && *end <= text.len()
                    && text.is_char_boundary(*start)
                    && text.is_char_boundary(*end)
            })
            .unwrap_or((0, text.len()));
        self.extra_cursors.clear();
        self.editor_selection = editor_position_from_byte(&text, start);
        self.cursor = editor_position_from_byte(&text, end).unwrap_or(self.cursor);
        self.message = if self.editor_selection.is_some() && start != end {
            "Selected all text in the current manuscript document".into()
        } else {
            self.editor_selection = None;
            "The current manuscript document is empty".into()
        };
    }
    pub(crate) fn delete_word_at_cursor(&mut self) {
        self.select_word_at_cursor();
        if self.selected_text().is_some() {
            self.delete_current_selection_with_spacing(false);
        }
    }
    pub(crate) fn delete_sentence_at_cursor(&mut self) {
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines().to_vec();
        let source = lines.join("\n");
        let cursor = editor_position_byte(&lines, self.cursor.0, self.cursor.1);
        let ranges = editor_sentence_ranges(&source);
        let Some(range) = ranges
            .iter()
            .find(|range| range.start <= cursor && cursor <= range.end)
            .or_else(|| ranges.iter().find(|range| range.start >= cursor))
            .or_else(|| ranges.last())
        else {
            self.editor_selection = None;
            self.message = "There is no sentence at or near the editor cursor".into();
            return;
        };

        // An unpunctuated multi-line paragraph is ambiguous: deleting its one
        // inferred sentence would erase every physical line. Use the current
        // line as the conservative fallback so neighboring prose survives.
        let selected = &source[range.clone()];
        if selected.contains('\n')
            && !selected
                .chars()
                .any(|character| matches!(character, '.' | '!' | '?' | '…'))
        {
            let row = self.cursor.0.min(lines.len().saturating_sub(1));
            let line_start = lines
                .iter()
                .take(row)
                .map(|line| line.len() + 1)
                .sum::<usize>();
            let line_end = line_start + lines[row].len();
            let (start, end) = if line_end < source.len() {
                (line_start, line_end + 1)
            } else if line_start > 0 {
                (line_start - 1, line_end)
            } else {
                (line_start, line_end)
            };
            self.replace_editor_range(start, end, "", "Unpunctuated line deleted as sentence");
            return;
        }

        let row = self.cursor.0.min(lines.len().saturating_sub(1));
        let line_start = lines
            .iter()
            .take(row)
            .map(|line| line.len() + 1)
            .sum::<usize>();
        let line_end = line_start + lines[row].len();
        let only_line_content = source[line_start..range.start].trim().is_empty()
            && source[range.end..line_end].trim().is_empty();
        if only_line_content {
            let start = line_start;
            let mut end = line_end;
            if end < source.len() && source.as_bytes().get(end) == Some(&b'\n') {
                end += 1;
            } else if start > 0 && source.as_bytes().get(start - 1) == Some(&b'\n') {
                self.replace_editor_range(start - 1, end, "", "Sentence deleted");
                return;
            }
            self.replace_editor_range(start, end, "", "Sentence deleted");
        } else {
            self.select_editor_byte_range(range.start, range.end, "Selected sentence");
            if self.selected_text().is_some() {
                self.delete_current_selection_with_spacing(false);
            }
        }
    }
    pub(crate) fn delete_paragraph_at_cursor(&mut self) {
        self.select_paragraph_at_cursor();
        if self.selected_text().is_some() {
            self.delete_current_selection_with_spacing(true);
        }
    }
    pub(crate) fn join_adjacent_paragraphs(&mut self) {
        let Some(source) = self
            .focused_registered_buffer()
            .map(|buffer| buffer.lines().join("\n"))
        else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let (paragraph_start, paragraph_end) = self.current_paragraph_byte_range(&source);
        if paragraph_start == paragraph_end
            || source[paragraph_start..paragraph_end].trim().is_empty()
        {
            self.message = "Place the cursor in a non-empty paragraph before joining".into();
            return;
        }

        let mut next_paragraph_start = paragraph_end;
        while source.as_bytes().get(next_paragraph_start) == Some(&b'\n') {
            next_paragraph_start += 1;
        }
        if next_paragraph_start < source.len() {
            self.replace_editor_range(
                paragraph_end,
                next_paragraph_start,
                " ",
                "Paragraphs joined",
            );
            return;
        }

        let mut previous_separator_start = paragraph_start;
        while previous_separator_start > 0
            && source.as_bytes().get(previous_separator_start - 1) == Some(&b'\n')
        {
            previous_separator_start -= 1;
        }
        if previous_separator_start < paragraph_start {
            self.replace_editor_range(
                previous_separator_start,
                paragraph_start,
                " ",
                "Paragraphs joined",
            );
        } else {
            self.message = "There is no adjacent paragraph to join".into();
        }
    }

    pub(crate) fn duplicate_selection_or_paragraph(&mut self) {
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        let is_selection = self.selection_bounds().is_some();
        let (start, end) = if let Some((start, end)) = self.selection_bounds() {
            (
                editor_position_byte(lines, start.0, start.1),
                editor_position_byte(lines, end.0, end.1),
            )
        } else {
            self.current_paragraph_byte_range(&source)
        };
        if start >= end {
            self.message = if is_selection {
                "Select manuscript text before duplicating".into()
            } else {
                "Place the cursor in a non-empty paragraph before duplicating".into()
            };
            return;
        }
        if self
            .narrowed_passage
            .is_some_and(|(low, high)| start < low || end > high)
        {
            self.message = "The text to duplicate extends outside the narrowed passage".into();
            return;
        }
        let Some(selected) = source.get(start..end) else {
            self.message = "The selected text could not be duplicated safely".into();
            return;
        };
        let (insertion, label) = if is_selection {
            (selected.to_owned(), "Duplicated selection")
        } else {
            (format!("\n{selected}"), "Duplicated paragraph")
        };
        self.replace_editor_range(end, end, &insertion, label);
    }
    pub(crate) fn select_word_at_cursor(&mut self) {
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines();
        let text = lines.join("\n");
        let cursor = editor_position_byte(lines, self.cursor.0, self.cursor.1);
        let graphemes = text.grapheme_indices(true).collect::<Vec<_>>();
        let is_word = graphemes
            .iter()
            .enumerate()
            .map(|(index, (_, grapheme))| {
                grapheme.chars().any(char::is_alphanumeric)
                    || *grapheme == "_"
                    || ((*grapheme == "'" || *grapheme == "’")
                        && index > 0
                        && index + 1 < graphemes.len()
                        && graphemes[index - 1].1.chars().any(char::is_alphanumeric)
                        && graphemes[index + 1].1.chars().any(char::is_alphanumeric))
            })
            .collect::<Vec<_>>();
        let at = graphemes.partition_point(|(start, _)| *start < cursor);
        let current = (at < graphemes.len() && graphemes[at].0 <= cursor && is_word[at])
            .then_some(at)
            .or_else(|| (at..graphemes.len()).find(|index| is_word[*index]))
            .or_else(|| (0..at).rev().find(|index| is_word[*index]));
        let Some(current) = current else {
            self.editor_selection = None;
            self.message = "There is no word at or near the editor cursor".into();
            return;
        };
        let mut first = current;
        let mut last = current + 1;
        while first > 0 && is_word[first - 1] {
            first -= 1;
        }
        while last < is_word.len() && is_word[last] {
            last += 1;
        }
        let start = graphemes[first].0;
        let end = graphemes.get(last).map_or(text.len(), |(byte, _)| *byte);
        self.select_editor_byte_range(start, end, "Selected word");
    }
    pub(crate) fn word_range_at_cursor(&self) -> Option<std::ops::Range<usize>> {
        if !self.focused_pane_is_editable_manuscript_buffer() {
            return None;
        }
        let buffer = self.focused_registered_buffer()?;
        let text = buffer.lines().join("\n");
        let cursor = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
        text.split_word_bound_indices()
            .find(|(start, word)| {
                *start <= cursor
                    && cursor < start + word.len()
                    && word.chars().any(char::is_alphanumeric)
            })
            .map(|(start, word)| start..start + word.len())
    }

    pub(crate) fn word_at_cursor(&self) -> Option<String> {
        let range = self.word_range_at_cursor()?;
        self.focused_registered_buffer_text()?
            .get(range)
            .map(str::to_owned)
    }
    pub(crate) fn select_sentence_at_cursor(&mut self) {
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines();
        let text = lines.join("\n");
        let cursor = editor_position_byte(lines, self.cursor.0, self.cursor.1);
        let ranges = editor_sentence_ranges(&text);
        let selected = ranges
            .iter()
            .find(|range| range.start <= cursor && cursor <= range.end)
            .or_else(|| ranges.iter().find(|range| range.start >= cursor))
            .or_else(|| ranges.last());
        let Some(range) = selected else {
            self.editor_selection = None;
            self.message = "There is no sentence at or near the editor cursor".into();
            return;
        };
        self.select_editor_byte_range(range.start, range.end, "Selected sentence");
    }
    pub(crate) fn select_paragraph_at_cursor(&mut self) {
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines();
        if lines.is_empty() {
            self.editor_selection = None;
            self.message = "The current manuscript document is empty".into();
            return;
        }
        let row = self.cursor.0.min(lines.len() - 1);
        if lines[row].trim().is_empty() {
            self.editor_selection = None;
            self.message = "Place the cursor in a non-empty paragraph first".into();
            return;
        }
        let mut first = row;
        while first > 0 && !lines[first - 1].trim().is_empty() {
            first -= 1;
        }
        let mut last = row;
        while last + 1 < lines.len() && !lines[last + 1].trim().is_empty() {
            last += 1;
        }
        let start = editor_position_byte(lines, first, 0);
        let end = editor_position_byte(lines, last, grapheme_count(&lines[last]));
        self.select_editor_byte_range(start, end, "Selected paragraph");
    }
    pub(crate) fn select_editor_byte_range(&mut self, start: usize, end: usize, label: &str) {
        let Some(text) = self
            .focused_registered_buffer()
            .map(|buffer| buffer.lines().join("\n"))
        else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        if start >= end
            || end > text.len()
            || !text.is_char_boundary(start)
            || !text.is_char_boundary(end)
        {
            self.editor_selection = None;
            self.message = "No selectable text at the current position".into();
            return;
        }
        if self
            .narrowed_passage
            .is_some_and(|(start_limit, end_limit)| start < start_limit || end > end_limit)
        {
            self.editor_selection = None;
            self.message = "Selection would extend outside the narrowed passage".into();
            return;
        }
        let Some(start_position) = editor_position_from_byte(&text, start) else {
            self.editor_selection = None;
            self.message = "Selection start is not a valid editor boundary".into();
            return;
        };
        let Some(end_position) = editor_position_from_byte(&text, end) else {
            self.editor_selection = None;
            self.message = "Selection end is not a valid editor boundary".into();
            return;
        };
        self.extra_cursors.clear();
        self.editor_selection = Some(start_position);
        self.cursor = end_position;
        self.message = format!(
            "{label} · {} words",
            text[start..end].split_whitespace().count()
        );
    }
    pub(crate) fn visible_editor_line_count(&self) -> usize {
        let Some(buffer) = self.focused_registered_buffer() else {
            return 0;
        };
        let lines = buffer.lines();
        let text = lines.join("\n");
        self.narrowed_passage
            .filter(|(start, end)| {
                start <= end
                    && *end <= text.len()
                    && text.is_char_boundary(*start)
                    && text.is_char_boundary(*end)
            })
            .map_or(lines.len(), |(start, end)| {
                text[start..end].split('\n').count()
            })
    }
    pub(crate) fn ensure_editor_cursor_visible(&mut self) {
        if let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) {
            self.ensure_editor_cursor_visible_for_buffer(&buffer_id);
        }
    }
    pub(crate) fn ensure_editor_cursor_visible_for_buffer(&mut self, buffer_id: &str) {
        if self.workspace != Workspace::Editor
            || self
                .editor
                .get_buffer(buffer_id)
                .is_none_or(|buffer| buffer.lines().is_empty())
        {
            return;
        }
        self.update_editor_scroll_to_cursor_for_buffer(buffer_id);
    }
    pub(crate) fn update_editor_scroll_to_cursor_for_buffer(&mut self, buffer_id: &str) {
        self.update_editor_scroll_to_cursor_for_buffer_with_context(buffer_id, false);
    }
    pub(crate) fn update_editor_scroll_to_cursor_for_buffer_with_context(
        &mut self,
        buffer_id: &str,
        preserve_context: bool,
    ) {
        let pane_id = self.pane_states.focused_id();
        let Some((width, visible_height, current_scroll, cursor_position, narrowed_passage)) = self
            .pane_states
            .get(pane_id)
            .filter(|pane| pane.workspace == Workspace::Editor && pane.source_key == buffer_id)
            .map(|pane| {
                (
                    pane.editor_viewport_width.max(1),
                    pane.editor_viewport_height.max(1),
                    pane.scroll,
                    pane.cursor,
                    pane.narrowed_passage,
                )
            })
        else {
            return;
        };
        let render_markdown = self.renders_manuscript_markdown();
        let scroll = {
            let (source, projection) = self
                .editor
                .render_data(buffer_id, render_markdown)
                .expect("cursor visibility requires a loaded document buffer");
            let buffer = self
                .editor
                .get_buffer(buffer_id)
                .expect("cursor visibility requires a loaded document buffer");
            let display = projection
                .as_ref()
                .map_or(source.as_ref(), |p| p.text.as_str());
            let map = |offset, bias| {
                projection.as_ref().map_or(offset, |p| {
                    p.source_to_display(offset, bias).unwrap_or(p.text.len())
                })
            };
            let (start, end) = narrowed_passage
                .filter(|(start, end)| {
                    start <= end
                        && *end <= source.len()
                        && source.is_char_boundary(*start)
                        && source.is_char_boundary(*end)
                })
                .map(|(start, end)| {
                    (
                        map(start, story_document::ProjectionBias::Before),
                        map(end, story_document::ProjectionBias::After),
                    )
                })
                .unwrap_or((0, display.len()));
            let start = start.min(display.len());
            let end = end.min(display.len()).max(start);
            let text = &display[start..end];
            let cursor_byte = map(
                editor_position_byte(buffer.lines(), cursor_position.0, cursor_position.1),
                story_document::ProjectionBias::After,
            )
            .saturating_sub(start)
            .min(text.len());
            let cursor = editor_position_from_byte(text, cursor_byte).unwrap_or((0, 0));
            let mut display_row = 0usize;
            let mut rows = text.split('\n').peekable();
            for row in 0..=cursor.0 {
                let Some(line) = rows.next() else {
                    break;
                };
                let mut cells = 2usize;
                let mut column = 0usize;
                for grapheme in line.graphemes(true) {
                    let count = if grapheme == "\t" {
                        let tab = self.editor_preferences.indent_width.clamp(1, 8);
                        tab - column % tab
                    } else {
                        UnicodeWidthStr::width(grapheme)
                    };
                    column += count;
                    cells += count;
                }
                if self.editor_display().show_formatting_marks
                    && formatting_line_marker(line, rows.peek().copied()).is_some()
                {
                    cells += 1;
                }
                if row == cursor.0 && cursor.1 >= grapheme_count(line) {
                    cells += 1;
                }
                if cells < width {
                    if row < cursor.0 {
                        display_row += 1;
                    }
                    continue;
                }
                let with_next = rows
                    .peek()
                    .map(|next| format!("{line}\n{}", if next.is_empty() { "" } else { "x" }));
                let measured = render_editor_lines(EditorRenderOptions {
                    text: with_next.as_deref().unwrap_or(line),
                    start: 0,
                    projection: None,
                    cursor: (0, cursor.1),
                    selection: None,
                    diagnostic_highlight: None,
                    spelling: None,
                    mentions: &[],
                    preferences: &self.editor_preferences,
                    display: self.editor_display(),
                    focused: row == cursor.0,
                    line_marker: row == cursor.0,
                    scroll: 0,
                });
                let (height, caret_row) =
                    editor_wrapped_line_metrics(&measured[0], width, row == cursor.0);
                if row == cursor.0 {
                    display_row = display_row.saturating_add(caret_row);
                } else {
                    display_row = display_row.saturating_add(height);
                }
            }
            if display_row < current_scroll {
                if preserve_context {
                    display_row.saturating_sub(visible_height.saturating_div(2))
                } else {
                    display_row
                }
            } else if display_row >= current_scroll.saturating_add(visible_height) {
                display_row.saturating_add(1).saturating_sub(visible_height)
            } else {
                current_scroll
            }
        };
        if let Some(pane) = self
            .pane_states
            .get_mut(pane_id)
            .filter(|pane| pane.source_key == buffer_id)
        {
            pane.scroll = scroll;
        }
    }
    pub(crate) fn delete_selection(&mut self) -> bool {
        let continuous_selection = self
            .focused_registered_pane()
            .and_then(|pane| pane.continuous_edit.as_ref())
            .is_some_and(|context| context.selection_anchor.is_some());
        if continuous_selection {
            return match self.replace_continuous_selection("") {
                Ok(changed) => changed,
                Err(error) => {
                    self.message = format!("Could not delete the continuous selection: {error}");
                    false
                }
            };
        }
        let Some(((start_row, start_col), (end_row, end_col))) = self.selection_bounds() else {
            return false;
        };
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return false;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return false;
        };
        let range_start = editor_position_byte(buffer.lines(), start_row, start_col);
        let range_end = editor_position_byte(buffer.lines(), end_row, end_col);
        if self
            .narrowed_passage
            .is_some_and(|(start, end)| range_start < start || range_end > end)
        {
            return false;
        }
        let original = buffer.lines().join("\n");
        let selected_note_label = original
            .get(range_start..range_end)
            .and_then(selected_note_reference_label)
            .map(str::to_owned);
        let prefix: String = buffer.lines()[start_row]
            .graphemes(true)
            .take(start_col)
            .collect();
        let suffix: String = buffer.lines()[end_row]
            .graphemes(true)
            .skip(end_col)
            .collect();
        // Selection deletion is a single authoring operation even when the
        // selection spans several lines. Record the buffer snapshot before
        // mutating it so Ctrl+Z restores the exact selection, and keep every
        // pane showing this shared buffer mapped to the new text.
        self.push_undo_for_buffer(&buffer_id);
        let mut new_text = if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
            let lines = buffer.lines_mut();
            lines[start_row] = format!("{prefix}{suffix}");
            if end_row > start_row {
                lines.drain(start_row + 1..=end_row);
            }
            buffer.dirty = true;
            buffer.lines().join("\n")
        } else {
            self.message = "Focused document buffer is unavailable".into();
            return false;
        };
        if let Some(label) = selected_note_label
            && let Some(cleaned) = remove_unreferenced_note_definition(&new_text, &label)
        {
            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                let lines = cleaned.split('\n').map(str::to_owned).collect::<Vec<_>>();
                buffer.replace_lines(lines);
                buffer.dirty = true;
                new_text = cleaned;
            }
        }
        self.cursor = (start_row, start_col);
        self.editor_selection = None;
        self.update_narrowed_passage_with_text(&original, &new_text);
        self.remap_pane_views_after_shared_text_change(&buffer_id, &original, &new_text);
        true
    }
    pub(crate) fn move_cursor(&mut self, row: usize, col: usize, selecting: bool) {
        let Some(buffer) = self.focused_registered_buffer() else {
            return;
        };
        let lines = buffer.lines().to_vec();
        if lines.is_empty() {
            return;
        }
        if selecting {
            let cursor = self.cursor;
            self.editor_selection.get_or_insert(cursor);
        } else {
            self.editor_selection = None;
        }
        let row = row.min(lines.len().saturating_sub(1));
        let mut target = (row, col.min(grapheme_count(&lines[row])));
        if let Some((start, end)) = self.narrowed_passage {
            let text = lines.join("\n");
            let byte = editor_position_byte(&lines, target.0, target.1).clamp(start, end);
            target = editor_position_from_byte(&text, byte).unwrap_or(self.cursor);
        }
        if target != self.cursor
            && let Some(pane) = self.pane_states.get_mut(self.focused_pane_id())
        {
            pane.insertion_format.armed = false;
        }
        self.cursor = target;
    }
    pub(crate) fn move_to_document_edge(&mut self, end: bool, selecting: bool) {
        if self.workspace != Workspace::Editor || !self.focused_pane_is_editable_manuscript_buffer()
        {
            self.message =
                "Focus an editable manuscript document to use document navigation".into();
            return;
        }
        let Some(lines) = self
            .focused_registered_buffer()
            .map(|buffer| buffer.lines().to_vec())
        else {
            self.message = "The focused document buffer is unavailable".into();
            return;
        };
        let position = if end {
            let row = lines.len().saturating_sub(1);
            (row, lines.get(row).map_or(0, |line| grapheme_count(line)))
        } else {
            (0, 0)
        };
        self.move_cursor(position.0, position.1, selecting);
        self.ensure_editor_cursor_visible();
    }
    pub(crate) fn move_editor_cursors(&mut self, motion: CursorMotion, selecting: bool) {
        self.kill_ring_state.clear_last_yank();
        if !selecting
            && let Some(context) = self
                .pane_states
                .get_mut(self.pane_states.focused_id())
                .and_then(|pane| pane.continuous_edit.as_mut())
        {
            context.selection_anchor = None;
        }
        if self.move_continuous_document_boundary(motion, selecting) {
            return;
        }
        let Some(buffer) = self.focused_registered_buffer() else {
            return;
        };
        let lines = buffer.lines();
        let move_position = |(row, column): (usize, usize)| -> (usize, usize) {
            match motion {
                CursorMotion::Left if column > 0 => (row, column - 1),
                CursorMotion::Left if row > 0 => (row - 1, grapheme_count(&lines[row - 1])),
                CursorMotion::Right if column < grapheme_count(&lines[row]) => (row, column + 1),
                CursorMotion::Right if row + 1 < lines.len() => (row + 1, 0),
                CursorMotion::Up => (row.saturating_sub(1), column),
                CursorMotion::Down => ((row + 1).min(lines.len() - 1), column),
                CursorMotion::Home => (row, 0),
                CursorMotion::End => (row, grapheme_count(&lines[row])),
                _ => (row, column),
            }
        };
        let new_primary = move_position(self.cursor);
        let new_extras = self
            .extra_cursors
            .iter()
            .copied()
            .map(move_position)
            .collect();
        self.move_cursor(new_primary.0, new_primary.1, selecting);
        self.extra_cursors = new_extras;
        let primary = self.cursor;
        self.extra_cursors.retain(|position| *position != primary);
        self.extra_cursors.sort_unstable();
        self.extra_cursors.dedup();
    }

    /// Crossing a source boundary changes the focused shared-buffer identity;
    /// it never joins, copies or transfers text between documents. Cross-source
    /// selection needs a two-document anchor and is handled separately.
    pub(crate) fn move_continuous_document_boundary(
        &mut self,
        motion: CursorMotion,
        selecting: bool,
    ) -> bool {
        let focused_id = self.pane_states.focused_id();
        let Some(pane) = self.pane_states.get(focused_id) else {
            return false;
        };
        let Some(context) = pane.continuous_edit.as_ref() else {
            return false;
        };
        let Some(current_index) = context
            .sources
            .iter()
            .position(|source| source.key == pane.source_key)
        else {
            return false;
        };
        let Some(current_buffer) = self.editor.get_buffer(&pane.source_key) else {
            return false;
        };
        let current_lines = current_buffer.lines().to_vec();
        if current_lines.is_empty() {
            return false;
        }
        let last_row = current_lines.len() - 1;
        let previous = current_index.checked_sub(1);
        let next = (current_index + 1 < context.sources.len()).then_some(current_index + 1);
        let target = match motion {
            CursorMotion::Up if self.cursor.0 == 0 => previous.map(|index| (index, None)),
            CursorMotion::Down if self.cursor.0 >= last_row => next.map(|index| (index, Some(0))),
            CursorMotion::Left if self.cursor == (0, 0) => previous.map(|index| (index, None)),
            CursorMotion::Right
                if self.cursor.0 == last_row
                    && self.cursor.1 >= grapheme_count(&current_lines[last_row]) =>
            {
                next.map(|index| (index, Some(0)))
            }
            _ => None,
        };
        let Some((target_index, requested_row)) = target else {
            return false;
        };
        let sources = context.sources.clone();
        let source_key = pane.source_key.clone();
        let needs_selection_anchor = pane
            .continuous_edit
            .as_ref()
            .is_some_and(|context| context.selection_anchor.is_none());
        if selecting {
            if needs_selection_anchor {
                let anchor = self.editor_selection.unwrap_or(self.cursor);
                let byte_offset = editor_position_byte(&current_lines, anchor.0, anchor.1);
                if let Some(context) = self
                    .pane_states
                    .get_mut(focused_id)
                    .and_then(|pane| pane.continuous_edit.as_mut())
                {
                    context.selection_anchor = Some(pane_registry::ContinuousSelectionAnchor {
                        source_key: source_key.clone(),
                        byte_offset,
                    });
                }
            }
        } else if let Some(context) = self
            .pane_states
            .get_mut(focused_id)
            .and_then(|pane| pane.continuous_edit.as_mut())
        {
            context.selection_anchor = None;
        }
        let Some(target_source) = sources.get(target_index).cloned() else {
            return false;
        };
        let Some(target_buffer) = self.editor.get_buffer(&target_source.key) else {
            return false;
        };
        let target_lines = target_buffer.lines();
        if target_lines.is_empty() {
            return false;
        }
        let row = requested_row.unwrap_or(target_lines.len() - 1);
        let column = match motion {
            CursorMotion::Up | CursorMotion::Down => self.cursor.1,
            CursorMotion::Left => grapheme_count(&target_lines[row]),
            CursorMotion::Right => 0,
            CursorMotion::Home | CursorMotion::End => return false,
        }
        .min(grapheme_count(&target_lines[row]));
        let scene_id = target_source
            .key
            .strip_prefix("scene:")
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(SceneId);
        if let Some(pane) = self.pane_states.get_mut(focused_id) {
            pane.source_key = target_source.key.clone();
            pane.scene_id = scene_id;
            pane.shared_scene = scene_id.is_some();
            pane.editor_selection = None;
        }
        self.cursor = (row, column);
        self.editor_selection = None;
        #[cfg(test)]
        self.editor.activate(target_source.key);
        true
    }

    pub(crate) fn editor_display(&self) -> EditorDisplay {
        self.focused_registered_pane().map_or_else(
            || EditorDisplay::from(&self.editor_preferences),
            |pane| pane.display,
        )
    }

    pub(crate) fn renders_manuscript_markdown(&self) -> bool {
        // A live Write or Die draft is an editable manuscript buffer even
        // though it has no Scene or Content Unit identity. Its canonical
        // semantic formatting still needs the same rendered projection.
        let challenge_buffer_is_focused = self.writing_challenge.is_active();
        self.focused_registered_pane()
            .is_none_or(|pane| pane.continuous_edit.is_none())
            && self.editor_display().rendered_markdown
            && (self.focused_scene_id().is_some()
                || self.focused_content_unit_id().is_some()
                || self.focused_assembly_draft_id().is_some()
                || challenge_buffer_is_focused)
    }

    pub(crate) fn rendered_source_offset_for_cursor(
        &self,
        projection: &story_document::RenderedProjection,
        cursor: (usize, usize),
    ) -> Option<usize> {
        let buffer = self.focused_registered_buffer()?;
        let source_offset = editor_position_byte(buffer.lines(), cursor.0, cursor.1);
        let display_offset =
            projection.source_to_display(source_offset, story_document::ProjectionBias::After)?;
        projection.display_to_source(display_offset, story_document::ProjectionBias::Before)
    }

    pub(crate) fn normalize_rendered_cursor(&mut self) {
        if !self.renders_manuscript_markdown()
            || self.editor_selection.is_some()
            || !self.extra_cursors.is_empty()
        {
            return;
        }
        let Some(buffer) = self.focused_registered_buffer() else {
            return;
        };
        if buffer
            .lines()
            .get(self.cursor.0)
            .is_none_or(String::is_empty)
        {
            return;
        }
        // Most prose has no Markdown delimiters on the current line, so its
        // source and rendered cursor columns are identical. Avoid reparsing
        // the entire manuscript on every ordinary character; only build the
        // projection when this line can actually hide or transform syntax.
        let line = &buffer.lines()[self.cursor.0];
        let trimmed = line.trim_start();
        let structural_marker = trimmed.starts_with('#')
            || trimmed.starts_with('>')
            || trimmed.starts_with("- ")
            || trimmed.starts_with("+ ")
            || trimmed.starts_with("* ")
            || trimmed.split_once(". ").is_some_and(|(number, _)| {
                !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
            });
        if !structural_marker
            && !line.chars().any(|character| {
                matches!(
                    character,
                    '*' | '_' | '`' | '[' | ']' | '!' | '<' | '~' | '^'
                )
            })
        {
            return;
        }
        let source = buffer.lines().join("\n");
        let document = story_document::SemanticDocument::parse(source);
        let projection = document.editable_projection();
        if projection.mode != story_document::ProjectionMode::Rendered {
            return;
        }
        if let Some(source_offset) =
            self.rendered_source_offset_for_cursor(&projection, self.cursor)
            && let Some(cursor) =
                editor_position_from_byte(&buffer.lines().join("\n"), source_offset)
        {
            self.cursor = cursor;
        }
    }

    pub(crate) fn delete_rendered_grapheme(&mut self, backward: bool) -> bool {
        if !self.renders_manuscript_markdown()
            || self.editor_selection.is_some()
            || !self.extra_cursors.is_empty()
        {
            return false;
        }
        let Some(buffer) = self.focused_registered_buffer() else {
            return false;
        };
        let source = buffer.lines().join("\n");
        let document = story_document::SemanticDocument::parse(source);
        let projection = document.editable_projection();
        if projection.mode != story_document::ProjectionMode::Rendered {
            return false;
        }
        let Some(source_offset) = self.rendered_source_offset_for_cursor(&projection, self.cursor)
        else {
            return false;
        };
        let Some(display_offset) =
            projection.source_to_display(source_offset, story_document::ProjectionBias::After)
        else {
            return false;
        };
        let target = if backward {
            projection
                .graphemes
                .iter()
                .rev()
                .find(|grapheme| grapheme.display.end <= display_offset)
        } else {
            projection
                .graphemes
                .iter()
                .find(|grapheme| grapheme.display.start >= display_offset)
        };
        if let Some(target) = target {
            // Generated image-placeholder characters can map to zero-width
            // source anchors. Resolve any selected rendered grapheme inside
            // the placeholder to the complete semantic image node so Delete
            // and Backspace remove the Markdown object, not an empty range or
            // a single source delimiter.
            let image_range = document.nodes.iter().find_map(|node| {
                if !matches!(node.kind, story_document::SemanticKind::Image { .. }) {
                    return None;
                }
                let image_display_start = projection
                    .source_to_display(node.source.start, story_document::ProjectionBias::Before)?;
                let image_display_end = projection
                    .source_to_display(node.source.end, story_document::ProjectionBias::After)?;
                (target.display.start < image_display_end
                    && target.display.end > image_display_start)
                    .then_some(node.source.start..node.source.end)
            });
            let range = image_range.unwrap_or(target.source.start..target.source.end);
            let label = if backward { "Backspace" } else { "Delete" };
            self.replace_editor_range(range.start, range.end, "", label);
        } else {
            self.message = if backward {
                "Start of rendered passage · no visible text to remove".into()
            } else {
                "End of rendered passage · no visible text to remove".into()
            };
        }
        true
    }

    pub(crate) fn move_editor_cursors_in_view(&mut self, motion: CursorMotion, selecting: bool) {
        // Rendered-Markdown cursor movement bypasses `move_editor_cursors`,
        // whose plain-motion path clears a cross-document selection anchor.
        // Keep that selection lifecycle consistent here: once the author moves
        // without Shift, subsequent typing or paste must act at the new caret
        // instead of replacing the stale cross-document range.
        if !selecting
            && let Some(context) = self
                .pane_states
                .get_mut(self.pane_states.focused_id())
                .and_then(|pane| pane.continuous_edit.as_mut())
        {
            context.selection_anchor = None;
        }
        if !self.renders_manuscript_markdown() || !self.extra_cursors.is_empty() {
            self.move_editor_cursors(motion, selecting);
            return;
        }
        let Some(buffer) = self.focused_registered_buffer() else {
            return;
        };
        let source = buffer.lines().join("\n");
        let projection = story_document::SemanticDocument::parse(&source).editable_projection();
        if projection.mode != story_document::ProjectionMode::Rendered {
            self.move_editor_cursors(motion, selecting);
            return;
        }
        let Some(source_offset) = self.rendered_source_offset_for_cursor(&projection, self.cursor)
        else {
            self.move_editor_cursors(motion, selecting);
            return;
        };
        let Some(display_cursor) = editor_position_from_byte(
            &projection.text,
            projection
                .source_to_display(source_offset, story_document::ProjectionBias::After)
                .unwrap_or(0),
        ) else {
            self.move_editor_cursors(motion, selecting);
            return;
        };
        let lines = projection
            .text
            .split('\n')
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let (row, column) = display_cursor;
        let target = match motion {
            CursorMotion::Left if column > 0 => (row, column - 1),
            CursorMotion::Left if row > 0 => (row - 1, grapheme_count(&lines[row - 1])),
            CursorMotion::Right if column < grapheme_count(&lines[row]) => (row, column + 1),
            CursorMotion::Right if row + 1 < lines.len() => (row + 1, 0),
            CursorMotion::Up => (row.saturating_sub(1), column),
            CursorMotion::Down => ((row + 1).min(lines.len().saturating_sub(1)), column),
            CursorMotion::Home => (row, 0),
            CursorMotion::End => (row, grapheme_count(&lines[row])),
            _ => (row, column),
        };
        let target_display = editor_position_byte(&lines, target.0, target.1);
        let target_source = projection
            .display_to_source(target_display, story_document::ProjectionBias::Before)
            .unwrap_or(source_offset);
        if let Some(target) = editor_position_from_byte(&source, target_source) {
            self.kill_ring_state.clear_last_yank();
            self.move_cursor(target.0, target.1, selecting);
        }
    }

    pub(crate) fn delete_at_all_cursors(&mut self, backward: bool) -> bool {
        if self.extra_cursors.is_empty()
            || self.editor_selection.is_some()
            || self.narrowed_passage.is_some()
        {
            return false;
        }
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return true;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return true;
        };
        let lines = buffer.lines().to_vec();
        let lines = lines.as_slice();
        let cursors = std::iter::once(self.cursor)
            .chain(self.extra_cursors.iter().copied())
            .collect::<Vec<_>>();
        let mut ranges = Vec::new();
        for (row, column) in &cursors {
            let base = editor_position_byte(lines, *row, 0);
            let count = grapheme_count(&lines[*row]);
            if backward && *column > 0 {
                let line = &lines[*row];
                ranges.push((
                    base + grapheme_byte(line, column - 1),
                    base + grapheme_byte(line, *column),
                ));
            } else if backward && *row > 0 {
                ranges.push((base - 1, base));
            } else if !backward && *column < count {
                let line = &lines[*row];
                ranges.push((
                    base + grapheme_byte(line, *column),
                    base + grapheme_byte(line, column + 1),
                ));
            } else if !backward && *row + 1 < lines.len() {
                let end = base + lines[*row].len();
                ranges.push((end, end + 1));
            }
        }
        ranges.sort_unstable();
        ranges.dedup();
        if ranges.is_empty() {
            return false;
        }
        self.push_undo();
        let source = lines.join("\n");
        let original_anchors = cursors
            .iter()
            .map(|(row, column)| editor_position_byte(lines, *row, *column))
            .collect::<Vec<_>>();
        let mut updated = source;
        for (start, end) in ranges.iter().rev() {
            updated.replace_range(*start..*end, "");
        }
        let mapped = original_anchors
            .into_iter()
            .map(|anchor| {
                let removed = ranges
                    .iter()
                    .filter(|(_, end)| *end <= anchor)
                    .map(|(start, end)| end - start)
                    .sum::<usize>();
                editor_position_from_byte(&updated, anchor.saturating_sub(removed))
                    .unwrap_or((0, 0))
            })
            .collect::<Vec<_>>();
        let updated_lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
            buffer.replace_lines(updated_lines);
            buffer.dirty = true;
        } else {
            self.message = "Focused document buffer is unavailable".into();
            return true;
        }
        self.cursor = mapped[0];
        self.extra_cursors = mapped
            .into_iter()
            .skip(1)
            .filter(|position| *position != self.cursor)
            .collect();
        self.extra_cursors.sort_unstable();
        self.extra_cursors.dedup();
        true
    }
}
