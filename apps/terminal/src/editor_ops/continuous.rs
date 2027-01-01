//! Continuous-document selection projections and byte-range mapping.

use crate::{DocumentBuffers, PaneState, editor_position_byte};

pub(crate) fn continuous_selected_text(
    buffers: &DocumentBuffers,
    pane: &PaneState,
    cursor: (usize, usize),
) -> Option<String> {
    let context = pane.continuous_edit.as_ref()?;
    let anchor = context.selection_anchor.as_ref()?;
    let anchor_index = context
        .sources
        .iter()
        .position(|source| source.key == anchor.source_key)?;
    let current_index = context
        .sources
        .iter()
        .position(|source| source.key == pane.source_key)?;
    let current_buffer = buffers.get_buffer(&pane.source_key)?;
    let current_offset = editor_position_byte(current_buffer.lines(), cursor.0, cursor.1);
    let (start, end) = if (anchor_index, anchor.byte_offset) <= (current_index, current_offset) {
        (
            (anchor_index, anchor.byte_offset),
            (current_index, current_offset),
        )
    } else {
        (
            (current_index, current_offset),
            (anchor_index, anchor.byte_offset),
        )
    };
    if start == end {
        return None;
    }
    let mut selected_text = String::new();
    for source_index in start.0..=end.0 {
        let source = context.sources.get(source_index)?;
        let lines = buffers.get_buffer(&source.key)?.lines();
        let total_bytes = lines
            .iter()
            .map(String::len)
            .sum::<usize>()
            .saturating_add(lines.len().saturating_sub(1));
        let range = (if source_index == start.0 { start.1 } else { 0 })
            ..(if source_index == end.0 {
                end.1
            } else {
                total_bytes
            });
        let selected = joined_line_range(lines, range)?;
        if !selected.is_empty() {
            if !selected_text.is_empty() {
                selected_text.push_str("\n\n");
            }
            selected_text.push_str(&selected);
        }
    }
    Some(selected_text)
}

pub(crate) fn continuous_selection_source_ranges(
    buffers: &DocumentBuffers,
    pane: &PaneState,
    cursor: (usize, usize),
) -> Option<Vec<(String, std::ops::Range<usize>)>> {
    let context = pane.continuous_edit.as_ref()?;
    let anchor = context.selection_anchor.as_ref()?;
    let anchor_index = context
        .sources
        .iter()
        .position(|source| source.key == anchor.source_key)?;
    let current_index = context
        .sources
        .iter()
        .position(|source| source.key == pane.source_key)?;
    let current_buffer = buffers.get_buffer(&pane.source_key)?;
    let current_offset = editor_position_byte(current_buffer.lines(), cursor.0, cursor.1);
    let (start, end) = if (anchor_index, anchor.byte_offset) <= (current_index, current_offset) {
        (
            (anchor_index, anchor.byte_offset),
            (current_index, current_offset),
        )
    } else {
        (
            (current_index, current_offset),
            (anchor_index, anchor.byte_offset),
        )
    };
    if start == end {
        return None;
    }
    let mut ranges = Vec::new();
    for source_index in start.0..=end.0 {
        let source = context.sources.get(source_index)?;
        let lines = buffers.get_buffer(&source.key)?.lines();
        let text = lines.join("\n");
        let total_bytes = lines
            .iter()
            .map(String::len)
            .sum::<usize>()
            .saturating_add(lines.len().saturating_sub(1));
        let range = (if source_index == start.0 { start.1 } else { 0 })
            ..(if source_index == end.0 {
                end.1
            } else {
                total_bytes
            });
        if range.start > range.end
            || range.end > total_bytes
            || !text.is_char_boundary(range.start)
            || !text.is_char_boundary(range.end)
        {
            return None;
        }
        if !range.is_empty() {
            ranges.push((source.key.clone(), range));
        }
    }
    Some(ranges)
}

pub(crate) fn joined_line_range(lines: &[String], range: std::ops::Range<usize>) -> Option<String> {
    if range.start > range.end {
        return None;
    }
    let total_bytes = lines
        .iter()
        .map(String::len)
        .sum::<usize>()
        .saturating_add(lines.len().saturating_sub(1));
    if range.end > total_bytes {
        return None;
    }
    if range.is_empty() {
        return Some(String::new());
    }

    let mut selected = String::with_capacity(range.end - range.start);
    let mut line_start = 0usize;
    for (row, line) in lines.iter().enumerate() {
        let line_end = line_start.saturating_add(line.len());
        let selected_start = range.start.max(line_start);
        let selected_end = range.end.min(line_end);
        if selected_start < selected_end {
            selected
                .push_str(line.get((selected_start - line_start)..(selected_end - line_start))?);
        }
        if row + 1 < lines.len() {
            if range.start <= line_end && range.end > line_end {
                selected.push('\n');
            }
            line_start = line_end.saturating_add(1);
        }
    }
    Some(selected)
}
