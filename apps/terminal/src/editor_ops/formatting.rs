//! AppState editor operations grouped by author-facing responsibility.

use crate::*;

pub(crate) fn inline_format_label(format: pane_registry::InlineFormatState) -> String {
    let mut labels = Vec::new();
    if format.bold {
        labels.push("B");
    }
    if format.italic {
        labels.push("I");
    }
    if format.underline {
        labels.push("U");
    }
    if format.strikethrough {
        labels.push("S");
    }
    if labels.is_empty() {
        "plain".into()
    } else {
        labels.join(" ")
    }
}

#[cfg(test)]
pub(crate) fn inline_format_state_for_range(
    source: &str,
    range: std::ops::Range<usize>,
) -> Result<pane_registry::InlineFormatState, Box<dyn std::error::Error>> {
    if range.start >= range.end
        || range.end > source.len()
        || !source.is_char_boundary(range.start)
        || !source.is_char_boundary(range.end)
    {
        return Err("select non-empty manuscript text to copy or apply formatting".into());
    }
    let document = story_document::SemanticDocument::parse(source);
    let mut state = pane_registry::InlineFormatState::default();
    for (format, kind) in [
        ("bold", story_document::SemanticKind::Strong),
        ("italic", story_document::SemanticKind::Emphasis),
        ("underline", story_document::SemanticKind::Underline),
        ("strikethrough", story_document::SemanticKind::Strikethrough),
    ] {
        let mut included = false;
        for node in document.nodes.iter().filter(|node| node.kind == kind) {
            let contains = node.source.start <= range.start && node.source.end >= range.end;
            let overlaps = node.source.start < range.end && range.start < node.source.end;
            if overlaps && !contains {
                return Err(format!(
                    "selection contains mixed {format} formatting; copy or apply formatting to a uniformly formatted selection"
                )
                .into());
            }
            included |= contains;
        }
        match format {
            "bold" => state.bold = included,
            "italic" => state.italic = included,
            "underline" => state.underline = included,
            "strikethrough" => state.strikethrough = included,
            _ => unreachable!("format list is exhaustive"),
        }
    }
    Ok(state)
}

/// Copy Formatting follows the normal paint-format convention for a mixed
/// selection: the first selected rendered grapheme is the representative
/// style. The full selection remains available for the destination operation.
pub(crate) fn inline_format_state_at_range_start(
    source: &str,
    range: std::ops::Range<usize>,
) -> Result<pane_registry::InlineFormatState, Box<dyn std::error::Error>> {
    if range.start >= range.end
        || range.end > source.len()
        || !source.is_char_boundary(range.start)
        || !source.is_char_boundary(range.end)
    {
        return Err("select non-empty manuscript text to copy formatting".into());
    }
    let document = story_document::SemanticDocument::parse(source);
    let projection = document.editable_projection();
    let Some(grapheme) = projection
        .graphemes
        .iter()
        .find(|grapheme| grapheme.source.start < range.end && range.start < grapheme.source.end)
    else {
        return Err("selection contains no rendered manuscript text".into());
    };
    Ok(pane_registry::InlineFormatState {
        armed: false,
        bold: grapheme.style.bold,
        italic: grapheme.style.italic,
        underline: grapheme.style.underline,
        strikethrough: grapheme.style.strikethrough,
    })
}

pub(crate) fn inline_format_ranges_needing_state(
    source: &str,
    range: std::ops::Range<usize>,
    format: &str,
    desired: bool,
) -> Vec<std::ops::Range<usize>> {
    let document = story_document::SemanticDocument::parse(source);
    let projection = document.editable_projection();
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    for grapheme in projection
        .graphemes
        .iter()
        .filter(|grapheme| grapheme.source.start < range.end && range.start < grapheme.source.end)
    {
        let current = match format {
            "bold" => grapheme.style.bold,
            "italic" => grapheme.style.italic,
            "underline" => grapheme.style.underline,
            "strikethrough" => grapheme.style.strikethrough,
            _ => return Vec::new(),
        };
        if current == desired {
            continue;
        }
        if let Some(previous) = ranges.last_mut()
            && previous.end == grapheme.source.start
        {
            previous.end = grapheme.source.end;
        } else {
            ranges.push(grapheme.source.start..grapheme.source.end);
        }
    }
    ranges
}

pub(crate) fn uniform_inline_format_state_for_range(
    source: &str,
    range: std::ops::Range<usize>,
    format: &str,
) -> Option<bool> {
    if range.start >= range.end
        || range.end > source.len()
        || !source.is_char_boundary(range.start)
        || !source.is_char_boundary(range.end)
    {
        return None;
    }
    let projection =
        story_document::SemanticDocument::parse(source.to_owned()).editable_projection();
    let selected = projection
        .graphemes
        .iter()
        .filter(|grapheme| grapheme.source.start < range.end && range.start < grapheme.source.end)
        .map(|grapheme| match format {
            "bold" => grapheme.style.bold,
            "italic" => grapheme.style.italic,
            "underline" => grapheme.style.underline,
            "strikethrough" => grapheme.style.strikethrough,
            _ => false,
        })
        .collect::<Vec<_>>();
    let first = *selected.first()?;
    selected
        .iter()
        .all(|style| *style == first)
        .then_some(first)
}

impl AppState {
    pub(crate) fn apply_insertion_format_to_range(
        &mut self,
        format: pane_registry::InlineFormatState,
        start: (usize, usize),
        end: (usize, usize),
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            return Err("focused document buffer is unavailable".into());
        };
        let lines = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused document buffer is unavailable")?
            .lines()
            .to_vec();
        let source = lines.join("\n");
        let start_byte = editor_position_byte(&lines, start.0, start.1);
        let end_byte = editor_position_byte(&lines, end.0, end.1);
        if start_byte >= end_byte || end_byte > source.len() {
            return Err("inserted text range is invalid".into());
        }
        let (opening, closing) = format.delimiters();
        let mut updated = source.clone();
        updated.insert_str(end_byte, &closing);
        updated.insert_str(start_byte, &opening);
        let caret_byte = start_byte + opening.len() + (end_byte - start_byte);
        let updated_lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("focused document buffer is unavailable")?;
        buffer.replace_lines(updated_lines);
        buffer.dirty = true;
        self.update_narrowed_passage_with_text(&source, &updated);
        self.cursor = editor_position_from_byte(&updated, caret_byte).unwrap_or(end);
        self.editor_selection = None;
        Ok(())
    }
    pub(crate) fn toggle_inline_format(
        &mut self,
        marker: &str,
        label: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.toggle_inline_format_with_delimiters(marker, marker, label)
    }

    pub(crate) fn toggle_inline_format_with_delimiters(
        &mut self,
        opening: &str,
        closing: &str,
        label: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.toggle_inline_format_with_delimiters_and_undo(opening, closing, label, true)
    }

    pub(crate) fn toggle_inline_format_with_delimiters_and_undo(
        &mut self,
        opening: &str,
        closing: &str,
        label: &str,
        record_undo: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.toggle_continuous_inline_format(opening, closing, label, record_undo)? {
            return Ok(());
        }
        let Some((start_position, end_position)) = self.selection_bounds() else {
            if !self.focused_pane_is_editable_manuscript_buffer() {
                self.message =
                    "Focus an editable manuscript document to set insertion formatting".into();
                return Ok(());
            }
            let previous_format = if self
                .focused_registered_pane()
                .is_some_and(|pane| pane.insertion_format.armed)
            {
                self.focused_registered_pane()
                    .map(|pane| pane.insertion_format)
                    .unwrap_or_default()
            } else {
                self.inline_format_at_cursor()
            };
            let mut format = previous_format;
            let enabled = match label {
                "bold" => {
                    format.bold = !format.bold;
                    format.bold
                }
                "italic" => {
                    format.italic = !format.italic;
                    format.italic
                }
                "underline" => {
                    format.underline = !format.underline;
                    format.underline
                }
                "strikethrough" => {
                    format.strikethrough = !format.strikethrough;
                    format.strikethrough
                }
                _ => {
                    self.message = format!("Select prose to apply {label} formatting");
                    return Ok(());
                }
            };
            format.armed = true;
            let removed_any = (previous_format.bold && !format.bold)
                || (previous_format.italic && !format.italic)
                || (previous_format.underline && !format.underline)
                || (previous_format.strikethrough && !format.strikethrough);
            if removed_any {
                let closing = previous_format.delimiters().1;
                let buffer = self
                    .focused_registered_buffer()
                    .map(|buffer| buffer.lines().to_vec())
                    .unwrap_or_default();
                let source = buffer.join("\n");
                let at = editor_position_byte(&buffer, self.cursor.0, self.cursor.1);
                if source
                    .get(at..)
                    .is_some_and(|suffix| suffix.starts_with(&closing))
                    && let Some(position) = editor_position_from_byte(&source, at + closing.len())
                {
                    self.cursor = position;
                }
            }
            if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
                pane.insertion_format = format;
            }
            self.message = format!(
                "{} {} for subsequent typing",
                label,
                if enabled { "enabled" } else { "disabled" }
            );
            return Ok(());
        };
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return Ok(());
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return Ok(());
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        let selection_start = editor_position_byte(lines, start_position.0, start_position.1);
        let selection_end = editor_position_byte(lines, end_position.0, end_position.1);
        if selection_start >= selection_end || selection_end > source.len() {
            self.message = format!("Select prose to apply {label} formatting");
            return Ok(());
        }
        let selected = &source[selection_start..selection_end];
        let leading = selected.len() - selected.trim_start().len();
        let formatted_end = selected.trim_end().len();
        let mut start = selection_start + leading;
        let mut end = selection_start + formatted_end;
        if start >= end {
            self.message = format!("Select non-whitespace prose to apply {label} formatting");
            return Ok(());
        }

        let mut updated = source.clone();
        let selected_text = &source[start..end];
        let delimiter_char = opening.chars().next();
        let delimiter_run_matches = |before: usize, after: usize| {
            if opening == closing && opening == "*" {
                before % 2 == 1 && after % 2 == 1
            } else {
                before >= opening.len() && after >= closing.len()
            }
        };
        let selected_leading_run = selected_text
            .chars()
            .take_while(|ch| Some(*ch) == delimiter_char)
            .count();
        let selected_trailing_run = selected_text
            .chars()
            .rev()
            .take_while(|ch| Some(*ch) == delimiter_char)
            .count();
        let remove_selected_wrapper = if opening == closing {
            delimiter_run_matches(selected_leading_run, selected_trailing_run)
                && selected_leading_run >= opening.len()
                && selected_trailing_run >= closing.len()
        } else {
            selected_text.starts_with(opening) && selected_text.ends_with(closing)
        };
        let adjacent_leading_run = source[..start]
            .chars()
            .rev()
            .take_while(|ch| Some(*ch) == delimiter_char)
            .count();
        let adjacent_trailing_run = source[end..]
            .chars()
            .take_while(|ch| Some(*ch) == delimiter_char)
            .count();
        let remove_adjacent_wrapper = if opening == closing {
            delimiter_run_matches(adjacent_leading_run, adjacent_trailing_run)
                && adjacent_leading_run >= opening.len()
                && adjacent_trailing_run >= closing.len()
        } else {
            source[..start].ends_with(opening) && source[end..].starts_with(closing)
        };
        if remove_selected_wrapper {
            updated.replace_range(end - closing.len()..end, "");
            updated.replace_range(start..start + opening.len(), "");
            end -= opening.len() + closing.len();
        } else if remove_adjacent_wrapper {
            updated.replace_range(end..end + closing.len(), "");
            updated.replace_range(start - opening.len()..start, "");
            start -= opening.len();
            end -= opening.len();
        } else {
            updated.insert_str(end, closing);
            updated.insert_str(start, opening);
            start += opening.len();
            end += opening.len();
        }

        if record_undo {
            self.push_undo();
        }
        let mut updated_lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if updated_lines.is_empty() {
            updated_lines.push(String::new());
        }
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("focused document buffer is unavailable")?;
        buffer.replace_lines(updated_lines);
        buffer.dirty = true;
        let selection_start = editor_position_from_byte(&updated, start)
            .ok_or("formatted selection start is not a grapheme boundary")?;
        let selection_end = editor_position_from_byte(&updated, end)
            .ok_or("formatted selection end is not a grapheme boundary")?;
        self.editor_selection = Some(selection_start);
        self.cursor = selection_end;
        self.update_narrowed_passage_with_text(&source, &updated);
        self.message = format!("{label} formatting updated");
        Ok(())
    }

    /// Apply inline formatting to a selection spanning stable source buffers
    /// in a continuous manuscript view. Each source keeps its own formatting
    /// delimiters and history snapshot; the composite view is never flattened
    /// into a new authoritative document.
    pub(crate) fn toggle_continuous_inline_format(
        &mut self,
        opening: &str,
        closing: &str,
        label: &str,
        record_undo: bool,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        self.apply_continuous_inline_format_state(opening, closing, label, None, record_undo)
    }

    pub(crate) fn apply_continuous_inline_format_state(
        &mut self,
        opening: &str,
        closing: &str,
        label: &str,
        desired: Option<bool>,
        record_undo: bool,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let pane_id = self.focused_pane_id();
        let Some(pane) = self.pane_states.get(pane_id) else {
            return Ok(false);
        };
        let Some(context) = pane.continuous_edit.as_ref() else {
            return Ok(false);
        };
        let Some(anchor) = context.selection_anchor.clone() else {
            return Ok(false);
        };
        let Some(active_index) = context
            .sources
            .iter()
            .position(|source| source.key == pane.source_key)
        else {
            return Ok(false);
        };
        let Some(anchor_index) = context
            .sources
            .iter()
            .position(|source| source.key == anchor.source_key)
        else {
            return Ok(false);
        };
        let Some(active_buffer) = self.editor.get_buffer(&pane.source_key) else {
            return Ok(false);
        };
        let active_offset =
            editor_position_byte(active_buffer.lines(), pane.cursor.0, pane.cursor.1);
        let (first_index, first_offset, last_index, last_offset) =
            if (anchor_index, anchor.byte_offset) <= (active_index, active_offset) {
                (
                    anchor_index,
                    anchor.byte_offset,
                    active_index,
                    active_offset,
                )
            } else {
                (
                    active_index,
                    active_offset,
                    anchor_index,
                    anchor.byte_offset,
                )
            };
        if (first_index, first_offset) == (last_index, last_offset) {
            return Ok(false);
        }

        let mut fragments = Vec::new();
        for index in first_index..=last_index {
            let source = &context.sources[index];
            let Some(buffer) = self.editor.get_buffer(&source.key) else {
                return Err(format!("continuous source {} is unavailable", source.key).into());
            };
            let text = buffer.lines().join("\n");
            let start = if index == first_index {
                first_offset
            } else {
                0
            };
            let end = if index == last_index {
                last_offset
            } else {
                text.len()
            };
            if start > end
                || end > text.len()
                || !text.is_char_boundary(start)
                || !text.is_char_boundary(end)
            {
                return Err("continuous formatting selection is not a valid source range".into());
            }
            let selected = &text[start..end];
            let leading = selected.len() - selected.trim_start().len();
            let trimmed_end = selected.trim_end().len();
            let start = start + leading;
            let end = start + trimmed_end.saturating_sub(leading);
            if start >= end {
                continue;
            }
            let selected = &text[start..end];
            let leading_selected = selected.starts_with(opening) && selected.len() > opening.len();
            let trailing_selected = selected.ends_with(closing) && selected.len() > closing.len();
            let leading_adjacent = text[..start].ends_with(opening);
            let trailing_adjacent = text[end..].starts_with(closing);
            let fully_wrapped =
                (leading_selected || leading_adjacent) && (trailing_selected || trailing_adjacent);
            fragments.push((
                source.key.clone(),
                text,
                start,
                end,
                leading_selected,
                trailing_selected,
                leading_adjacent,
                trailing_adjacent,
                fully_wrapped,
            ));
        }
        if fragments.is_empty() {
            self.message = format!("Select non-whitespace prose to apply {label} formatting");
            return Ok(true);
        }

        let remove_all = desired.map_or_else(
            || fragments.iter().all(|fragment| fragment.8),
            |desired| !desired,
        );
        let mut changed = Vec::new();
        let mut selected_start = None;
        let mut selected_end = None;
        for (
            key,
            original,
            start,
            end,
            leading_selected,
            trailing_selected,
            leading_adjacent,
            trailing_adjacent,
            fully_wrapped,
        ) in fragments
        {
            let mut updated = original.clone();
            let (content_start, content_end) = if remove_all {
                let mut content_start = start;
                let mut content_end = end;
                if leading_selected {
                    updated.replace_range(content_start..content_start + opening.len(), "");
                    content_end -= opening.len();
                } else if leading_adjacent {
                    updated.replace_range(content_start - opening.len()..content_start, "");
                    content_start -= opening.len();
                    content_end -= opening.len();
                }
                if trailing_selected {
                    updated.replace_range(content_end - closing.len()..content_end, "");
                    content_end -= closing.len();
                } else if trailing_adjacent {
                    updated.replace_range(content_end..content_end + closing.len(), "");
                }
                (content_start, content_end)
            } else if fully_wrapped {
                (
                    start + usize::from(leading_selected) * opening.len(),
                    end - usize::from(trailing_selected) * closing.len(),
                )
            } else {
                let mut content_start = start;
                let mut content_end = end;
                if leading_selected {
                    updated.replace_range(content_start..content_start + opening.len(), "");
                    content_end -= opening.len();
                } else if leading_adjacent {
                    updated.replace_range(content_start - opening.len()..content_start, "");
                    content_start -= opening.len();
                    content_end -= opening.len();
                }
                if trailing_selected {
                    updated.replace_range(content_end - closing.len()..content_end, "");
                    content_end -= closing.len();
                } else if trailing_adjacent {
                    updated.replace_range(content_end..content_end + closing.len(), "");
                }
                updated.insert_str(content_end, closing);
                updated.insert_str(content_start, opening);
                (content_start + opening.len(), content_end + opening.len())
            };
            if selected_start.is_none() {
                selected_start = Some((key.clone(), content_start));
            }
            selected_end = Some((key.clone(), content_end));
            if original != updated {
                changed.push((key, original, updated));
            }
        }
        if changed.is_empty() {
            self.message = format!("{label} formatting is already in the requested state");
            return Ok(true);
        }

        let history_group = uuid::Uuid::new_v4();
        let group_size = changed.len();
        for (key, original, updated) in &changed {
            let buffer = self
                .editor
                .get_buffer_mut(key)
                .ok_or_else(|| format!("continuous source {key} is no longer loaded"))?;
            if record_undo {
                buffer.undo_stack.push(EditorSnapshot {
                    lines: buffer.lines().to_vec(),
                    group_id: Some(history_group),
                    group_size: Some(group_size),
                });
                if buffer.undo_stack.len() > 100 {
                    buffer.undo_stack.remove(0);
                }
            }
            buffer.redo_stack.clear();
            let mut lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
            if lines.is_empty() {
                lines.push(String::new());
            }
            buffer.replace_lines(lines);
            buffer.dirty = true;
            self.remap_pane_views_after_shared_text_change(key, original, updated);
        }
        let (start_key, start_byte) =
            selected_start.ok_or("continuous format lost selection start")?;
        let (end_key, end_byte) = selected_end.ok_or("continuous format lost selection end")?;
        let end_lines = self
            .editor
            .get_buffer(&end_key)
            .ok_or("formatted selection end source is unavailable")?
            .lines()
            .to_vec();
        let end_position = editor_position_from_byte(&end_lines.join("\n"), end_byte)
            .ok_or("formatted selection end is not a valid source position")?;
        let end_scene = end_key
            .strip_prefix("scene:")
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(SceneId);
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.source_key = end_key;
            pane.scene_id = end_scene;
            pane.shared_scene = pane.scene_id.is_some();
            pane.cursor = end_position;
            pane.editor_selection = None;
            if let Some(context) = pane.continuous_edit.as_mut() {
                context.selection_anchor = Some(pane_registry::ContinuousSelectionAnchor {
                    source_key: start_key,
                    byte_offset: start_byte,
                });
            }
        }
        self.cursor = end_position;
        self.editor_selection = None;
        self.ensure_editor_cursor_visible();
        self.message =
            format!("{label} formatting updated across {group_size} manuscript documents");
        Ok(true)
    }

    pub(crate) fn inline_format_at_cursor(&self) -> pane_registry::InlineFormatState {
        let Some(buffer) = self.focused_registered_buffer() else {
            return pane_registry::InlineFormatState::default();
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        let source_offset = editor_position_byte(lines, self.cursor.0, self.cursor.1);
        let projection = story_document::SemanticDocument::parse(source).editable_projection();
        let previous = projection
            .graphemes
            .iter()
            .rev()
            .find(|grapheme| grapheme.source.end <= source_offset);
        let next = projection
            .graphemes
            .iter()
            .find(|grapheme| grapheme.source.start >= source_offset);
        let style = previous
            .filter(|grapheme| grapheme.source.end == source_offset)
            .or(next.filter(|grapheme| grapheme.source.start == source_offset))
            .or_else(|| match (previous, next) {
                (Some(previous), Some(next)) => {
                    let before_gap = source_offset.saturating_sub(previous.source.end);
                    let after_gap = next.source.start.saturating_sub(source_offset);
                    Some(if before_gap <= after_gap {
                        previous
                    } else {
                        next
                    })
                }
                (Some(previous), None) => Some(previous),
                (None, Some(next)) => Some(next),
                (None, None) => None,
            })
            .map(|grapheme| grapheme.style)
            .unwrap_or_default();
        pane_registry::InlineFormatState {
            armed: false,
            bold: style.bold,
            italic: style.italic,
            underline: style.underline,
            strikethrough: style.strikethrough,
        }
    }

    pub(crate) fn toggle_block_quote_selection(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.toggle_continuous_block_quote_selection()? {
            return Ok(());
        }
        let Some((start_position, end_position)) = self.selection_bounds() else {
            self.message = "Select one or more paragraphs to apply block quote formatting".into();
            return Ok(());
        };
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return Ok(());
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return Ok(());
        };
        let source = buffer.lines().join("\n");
        let selection_start =
            editor_position_byte(buffer.lines(), start_position.0, start_position.1);
        let selection_end = editor_position_byte(buffer.lines(), end_position.0, end_position.1);
        if selection_start >= selection_end || selection_end > source.len() {
            self.message = "Select one or more paragraphs to apply block quote formatting".into();
            return Ok(());
        }
        let start = source[..selection_start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let end = source[selection_end..]
            .find('\n')
            .map_or(source.len(), |index| selection_end + index);
        let selected = &source[start..end];
        let lines = selected.split('\n').collect::<Vec<_>>();
        let remove = lines
            .iter()
            .filter(|line| !line.trim().is_empty())
            .all(|line| line.starts_with("> ") || *line == ">");
        let replacement = lines
            .iter()
            .map(|line| {
                if line.trim().is_empty() {
                    (*line).to_owned()
                } else if remove {
                    line.strip_prefix("> ")
                        .or_else(|| line.strip_prefix('>'))
                        .unwrap_or(line)
                        .to_owned()
                } else {
                    format!("> {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        if replacement == selected {
            self.message = "Select non-empty prose to apply block quote formatting".into();
            return Ok(());
        }
        let mut updated = source.clone();
        updated.replace_range(start..end, &replacement);
        self.push_undo();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("focused document buffer is unavailable")?;
        buffer.replace_lines(updated.split('\n').map(str::to_owned).collect());
        buffer.dirty = true;
        self.editor_selection = Some(
            editor_position_from_byte(&updated, start)
                .ok_or("quote selection start is not a grapheme boundary")?,
        );
        self.cursor = editor_position_from_byte(&updated, start + replacement.len())
            .ok_or("quote selection end is not a grapheme boundary")?;
        self.update_narrowed_passage_with_text(&source, &updated);
        self.message = "Block quote formatting updated".into();
        Ok(())
    }

    pub(crate) fn toggle_continuous_block_quote_selection(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let pane_id = self.focused_pane_id();
        let Some(pane) = self.pane_states.get(pane_id) else {
            return Ok(false);
        };
        let Some(context) = pane.continuous_edit.as_ref() else {
            return Ok(false);
        };
        let Some(anchor) = context.selection_anchor.clone() else {
            return Ok(false);
        };
        let Some(active_index) = context
            .sources
            .iter()
            .position(|source| source.key == pane.source_key)
        else {
            return Ok(false);
        };
        let Some(anchor_index) = context
            .sources
            .iter()
            .position(|source| source.key == anchor.source_key)
        else {
            return Ok(false);
        };
        let Some(active_buffer) = self.editor.get_buffer(&pane.source_key) else {
            return Ok(false);
        };
        let active_offset =
            editor_position_byte(active_buffer.lines(), pane.cursor.0, pane.cursor.1);
        let (first_index, first_offset, last_index, last_offset) =
            if (anchor_index, anchor.byte_offset) <= (active_index, active_offset) {
                (
                    anchor_index,
                    anchor.byte_offset,
                    active_index,
                    active_offset,
                )
            } else {
                (
                    active_index,
                    active_offset,
                    anchor_index,
                    anchor.byte_offset,
                )
            };
        if (first_index, first_offset) == (last_index, last_offset) {
            return Ok(false);
        }

        let mut updates = Vec::new();
        for index in first_index..=last_index {
            let source = &context.sources[index];
            let Some(buffer) = self.editor.get_buffer(&source.key) else {
                return Err(format!("continuous source {} is unavailable", source.key).into());
            };
            let original = buffer.lines().join("\n");
            let selection_start = if index == first_index {
                first_offset
            } else {
                0
            };
            let selection_end = if index == last_index {
                last_offset
            } else {
                original.len()
            };
            if selection_start > selection_end
                || selection_end > original.len()
                || !original.is_char_boundary(selection_start)
                || !original.is_char_boundary(selection_end)
            {
                return Err("continuous block quote selection is not a valid source range".into());
            }
            if selection_start == selection_end {
                continue;
            }
            let start = original[..selection_start]
                .rfind('\n')
                .map_or(0, |position| position + 1);
            let end = original[selection_end..]
                .find('\n')
                .map_or(original.len(), |position| selection_end + position);
            let selected = &original[start..end];
            let lines = selected.split('\n').collect::<Vec<_>>();
            let non_empty = lines.iter().any(|line| !line.trim().is_empty());
            if !non_empty {
                continue;
            }
            let remove = lines
                .iter()
                .filter(|line| !line.trim().is_empty())
                .all(|line| line.starts_with("> ") || *line == ">");
            let replacement = lines
                .iter()
                .map(|line| {
                    if line.trim().is_empty() {
                        (*line).to_owned()
                    } else if remove {
                        line.strip_prefix("> ")
                            .or_else(|| line.strip_prefix('>'))
                            .unwrap_or(line)
                            .to_owned()
                    } else {
                        format!("> {line}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let mut updated = original.clone();
            updated.replace_range(start..end, &replacement);
            if original != updated {
                updates.push((
                    source.key.clone(),
                    original,
                    updated,
                    start,
                    start + replacement.len(),
                ));
            }
        }
        if updates.is_empty() {
            self.message = "Select non-empty prose to apply block quote formatting".into();
            return Ok(true);
        }

        let history_group = uuid::Uuid::new_v4();
        let group_size = updates.len();
        let mut selected_start = None;
        let mut selected_end = None;
        for (key, original, updated, start, end) in &updates {
            let buffer = self
                .editor
                .get_buffer_mut(key)
                .ok_or_else(|| format!("continuous source {key} is no longer loaded"))?;
            buffer.undo_stack.push(EditorSnapshot {
                lines: buffer.lines().to_vec(),
                group_id: Some(history_group),
                group_size: Some(group_size),
            });
            if buffer.undo_stack.len() > 100 {
                buffer.undo_stack.remove(0);
            }
            buffer.redo_stack.clear();
            let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
            buffer.replace_lines(lines);
            buffer.dirty = true;
            self.remap_pane_views_after_shared_text_change(key, original, updated);
            if selected_start.is_none() {
                selected_start = Some((key.clone(), *start));
            }
            selected_end = Some((key.clone(), *end));
        }
        let (start_key, start_byte) =
            selected_start.ok_or("block quote selection start was lost")?;
        let (end_key, end_byte) = selected_end.ok_or("block quote selection end was lost")?;
        let end_lines = self
            .editor
            .get_buffer(&end_key)
            .ok_or("block quote selection end source is unavailable")?
            .lines()
            .to_vec();
        let end_position = editor_position_from_byte(&end_lines.join("\n"), end_byte)
            .ok_or("block quote selection end is not a valid source position")?;
        let end_scene = end_key
            .strip_prefix("scene:")
            .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
            .map(SceneId);
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.source_key = end_key;
            pane.scene_id = end_scene;
            pane.shared_scene = pane.scene_id.is_some();
            pane.cursor = end_position;
            pane.editor_selection = None;
            if let Some(context) = pane.continuous_edit.as_mut() {
                context.selection_anchor = Some(pane_registry::ContinuousSelectionAnchor {
                    source_key: start_key,
                    byte_offset: start_byte,
                });
            }
        }
        self.cursor = end_position;
        self.editor_selection = None;
        self.ensure_editor_cursor_visible();
        self.message =
            format!("Block quote formatting updated across {group_size} manuscript documents");
        Ok(true)
    }

    pub(crate) fn current_paragraph_byte_range(&self, source: &str) -> (usize, usize) {
        let lines = source.split('\n').collect::<Vec<_>>();
        let row = self.cursor.0.min(lines.len().saturating_sub(1));
        let mut starts = vec![0usize];
        starts.extend(source.match_indices('\n').map(|(index, _)| index + 1));
        let mut first = row;
        while first > 0 && !lines[first - 1].trim().is_empty() {
            first -= 1;
        }
        let mut last = row;
        while last + 1 < lines.len() && !lines[last + 1].trim().is_empty() {
            last += 1;
        }
        let end = starts.get(last + 1).map_or(source.len(), |start| start - 1);
        (starts[first], end)
    }
    pub(crate) fn editor_operation_range(&self, paragraph: bool) -> (usize, usize) {
        let Some(buffer) = self.focused_registered_buffer() else {
            return (0, 0);
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        if let Some((start, end)) = self.selection_bounds() {
            return (
                editor_position_byte(lines, start.0, start.1),
                editor_position_byte(lines, end.0, end.1),
            );
        }
        if paragraph {
            return self.current_paragraph_byte_range(&source);
        }
        let row = self.cursor.0.min(lines.len().saturating_sub(1));
        let start = lines.iter().take(row).map(|line| line.len() + 1).sum();
        (start, start + lines[row].len())
    }
    pub(crate) fn replace_editor_range(
        &mut self,
        start: usize,
        end: usize,
        replacement: &str,
        label: &str,
    ) {
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let source = buffer.lines().join("\n");
        if start > end
            || end > source.len()
            || !source.is_char_boundary(start)
            || !source.is_char_boundary(end)
        {
            self.message = "The selected text could not be transformed safely".into();
            return;
        }
        if source.get(start..end) == Some(replacement) {
            self.message = format!("{label}: no changes needed");
            return;
        }
        if self
            .narrowed_passage
            .is_some_and(|(low, high)| start < low || end > high)
        {
            self.message = "The selected text extends outside the narrowed passage".into();
            return;
        }
        let before = source.clone();
        let mut updated = source;
        updated.replace_range(start..end, replacement);
        self.push_undo();
        let mut lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor =
            editor_position_from_byte(&updated, start + replacement.len()).unwrap_or((0, 0));
        self.editor_selection = None;
        self.update_narrowed_passage_with_text(&before, &updated);
        self.message = format!("{label} · Undo available");
    }
    pub(crate) fn adjust_paragraph_indentation(&mut self, indent: bool) {
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        let (start, end) = self.editor_operation_range(false);
        if self
            .narrowed_passage
            .is_some_and(|(low, high)| start < low || end > high)
        {
            self.message = "The selected paragraphs extend outside the narrowed passage".into();
            return;
        }
        let mut starts = vec![0usize];
        starts.extend(source.match_indices('\n').map(|(index, _)| index + 1));
        let first_row = starts
            .partition_point(|line_start| *line_start <= start)
            .saturating_sub(1);
        let end_row = starts
            .partition_point(|line_start| *line_start <= end)
            .saturating_sub(1);
        let last_row = if end > start && starts.get(end_row) == Some(&end) {
            end_row.saturating_sub(1)
        } else {
            end_row
        };
        let width = self.editor_preferences.indent_width.max(1);
        // Leading tabs/four-space runs are parsed as Markdown indented code,
        // which changes styling but does not represent prose indentation.
        // Non-breaking spaces preserve visible displacement in source and
        // rendered prose without triggering code-block semantics.
        let indent_text = "\u{00a0}".repeat(width);
        let mut updated = source.clone();
        let mut delta_before_cursor = 0isize;
        let cursor_byte = editor_position_byte(lines, self.cursor.0, self.cursor.1);
        let anchor_byte = self
            .editor_selection
            .map(|anchor| editor_position_byte(lines, anchor.0, anchor.1));
        let mut delta_before_anchor = 0isize;
        for row in (first_row..=last_row.min(starts.len().saturating_sub(1))).rev() {
            let line_start = starts[row];
            let line_end = source[line_start..]
                .find('\n')
                .map_or(source.len(), |offset| line_start + offset);
            let line = &source[line_start..line_end];
            let change = if indent {
                Some((line_start, line_start, indent_text.as_str()))
            } else if line.starts_with('\u{00a0}') {
                let count = line
                    .chars()
                    .take_while(|character| *character == '\u{00a0}')
                    .count();
                let remove = count.min(width);
                let end = line_start + line.chars().take(remove).map(char::len_utf8).sum::<usize>();
                Some((line_start, end, ""))
            } else if line.starts_with('\t') {
                Some((line_start, line_start + 1, ""))
            } else {
                let spaces = line
                    .chars()
                    .take_while(|character| *character == ' ')
                    .count();
                let remove = spaces.min(width);
                (remove > 0).then_some((line_start, line_start + remove, ""))
            };
            if let Some((remove_start, remove_end, replacement)) = change {
                updated.replace_range(remove_start..remove_end, replacement);
                if cursor_byte >= remove_end {
                    delta_before_cursor +=
                        replacement.len() as isize - (remove_end - remove_start) as isize;
                }
                if anchor_byte.is_some_and(|byte| byte >= remove_end) {
                    delta_before_anchor +=
                        replacement.len() as isize - (remove_end - remove_start) as isize;
                }
            }
        }
        if updated == source {
            self.message = "Paragraph already has no indentation to remove".into();
            return;
        }
        let before = source;
        self.push_undo();
        let mut updated_lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if updated_lines.is_empty() {
            updated_lines.push(String::new());
        }
        let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        buffer.replace_lines(updated_lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(
            &updated,
            cursor_byte.saturating_add_signed(delta_before_cursor),
        )
        .unwrap_or((0, 0));
        if let Some(anchor_byte) = anchor_byte {
            self.editor_selection = editor_position_from_byte(
                &updated,
                anchor_byte.saturating_add_signed(delta_before_anchor),
            )
            .or(Some(self.cursor));
        }
        self.update_narrowed_passage_with_text(&before, &updated);
        self.message = if indent {
            "Paragraph indented · Undo available"
        } else {
            "Paragraph unindented · Undo available"
        }
        .into();
    }
    pub(crate) fn unwrap_selected_paragraphs(&mut self) {
        let Some(source) = self
            .focused_registered_buffer()
            .map(|buffer| buffer.lines().join("\n"))
        else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let (start, end) = self.editor_operation_range(true);
        let Some(selected) = source.get(start..end) else {
            self.message = "The selected paragraph could not be unwrapped safely".into();
            return;
        };
        let unwrapped = unwrap_hard_wrapped_prose(selected);
        self.replace_editor_range(start, end, &unwrapped, "Paragraph unwrapped");
    }
    pub(crate) fn transform_text_case(&mut self, mode: &str) {
        let Some(source) = self
            .focused_registered_buffer()
            .map(|buffer| buffer.lines().join("\n"))
        else {
            self.message = "Focused document buffer is unavailable".into();
            return;
        };
        let selection = self.selection_bounds();
        let (start, end) = if selection.is_some() {
            self.editor_operation_range(false)
        } else if let Some(range) = self.word_range_at_cursor() {
            (range.start, range.end)
        } else {
            self.message = "Place the cursor on a word or select text to change case".into();
            return;
        };
        let Some(selected) = source.get(start..end) else {
            self.message = "The current text could not be changed safely".into();
            return;
        };
        if self
            .narrowed_passage
            .is_some_and(|(low, high)| start < low || end > high)
        {
            self.message = "The selected text extends outside the narrowed passage".into();
            return;
        }
        let next_word = if selection.is_none() {
            source[end..]
                .split_word_bound_indices()
                .find(|(_, word)| word.chars().any(char::is_alphanumeric))
                .map(|(offset, _)| end + offset)
        } else {
            None
        };
        let transformed = match mode {
            "upper" => selected.to_uppercase(),
            "lower" => selected.to_lowercase(),
            "title" => selected
                .split_word_bounds()
                .map(|segment| {
                    let Some((offset, first)) =
                        segment.char_indices().find(|(_, ch)| ch.is_alphabetic())
                    else {
                        return segment.to_owned();
                    };
                    let mut result = String::with_capacity(segment.len());
                    result.push_str(&segment[..offset]);
                    result.extend(first.to_uppercase());
                    result.push_str(&segment[offset + first.len_utf8()..].to_lowercase());
                    result
                })
                .collect(),
            _ => return,
        };
        let label = match mode {
            "upper" => "Text changed to uppercase",
            "lower" => "Text changed to lowercase",
            _ => "Text changed to title case",
        };
        let mut expected = source.clone();
        expected.replace_range(start..end, &transformed);
        self.replace_editor_range(start, end, &transformed, label);
        if selection.is_none()
            && self.focused_registered_buffer_text().as_deref() == Some(expected.as_str())
        {
            let next_byte = next_word
                .map(|next| start + transformed.len() + (next - end))
                .unwrap_or(start + transformed.len());
            let next_byte = if let Some((_, high)) = self.narrowed_passage {
                next_byte.min(high)
            } else {
                next_byte
            };
            if let Some(position) = editor_position_from_byte(&expected, next_byte) {
                self.cursor = position;
                self.ensure_editor_cursor_visible();
            }
        }
    }
}
