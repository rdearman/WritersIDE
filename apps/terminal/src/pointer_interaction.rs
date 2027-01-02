//! Pointer-to-document coordinate translation and authoring mouse actions.
//!
//! This module routes pointer input through the same focused pane and semantic
//! document projections used by keyboard editing.

use super::*;

pub(super) fn mouse_position_in_editor(
    state: &AppState,
    mouse: MouseEvent,
) -> Option<(usize, usize)> {
    if state.workspace != Workspace::Editor
        || state.find_replace_state.has_pending_targets()
        || (state.focused_scene_id().is_none()
            && state.focused_content_unit_id().is_none()
            && state.focused_assembly_draft_id().is_none()
            && !state.focused_pane_is_editable_manuscript_buffer())
    {
        return None;
    }
    let mut area = state.editor_screen_area;
    if let Some(layout) = state.pane_layout.as_ref() {
        let (_, rect) = layout
            .rectangles(
                state.pane_states.focused_id(),
                state.pane_layout_state.bounds(),
                18,
                6,
            )
            .into_iter()
            .find(|(id, _)| *id == state.pane_states.focused_id())?;
        area = Rect::new(rect.x, rect.y, rect.width, rect.height);
    }
    if mouse.column < area.x.saturating_add(3)
        || mouse.column >= area.x.saturating_add(area.width).saturating_sub(1)
        || mouse.row <= area.y
        || mouse.row >= area.y.saturating_add(area.height).saturating_sub(1)
    {
        return None;
    }
    let content_x = area.x.saturating_add(3); // border plus the two-cell cursor gutter
    let content_y = area.y.saturating_add(1);
    let content_width = area.width.saturating_sub(4) as usize;
    if content_width == 0 || mouse.column < content_x || mouse.row < content_y {
        return None;
    }
    let text = state.focused_registered_buffer()?.lines().join("\n");
    let projection = if state.renders_manuscript_markdown() {
        let projection =
            story_document::SemanticDocument::parse(text.clone()).editable_projection();
        (projection.mode == story_document::ProjectionMode::Rendered).then_some(projection)
    } else {
        None
    };
    let view_source = projection
        .as_ref()
        .map_or(text.as_str(), |projection| projection.text.as_str());
    let (view_start, view_end) = state
        .narrowed_passage
        .filter(|(start, end)| {
            start <= end
                && *end <= text.len()
                && text.is_char_boundary(*start)
                && text.is_char_boundary(*end)
        })
        .map(|(start, end)| {
            projection.as_ref().map_or((start, end), |projection| {
                (
                    projection
                        .source_to_display(start, story_document::ProjectionBias::Before)
                        .unwrap_or(0),
                    projection
                        .source_to_display(end, story_document::ProjectionBias::After)
                        .unwrap_or(projection.text.len()),
                )
            })
        })
        .unwrap_or((0, view_source.len()));
    let view_text = view_source.get(view_start..view_end)?;
    let visual_row = state
        .scroll
        .saturating_add(mouse.row.saturating_sub(content_y) as usize);
    let lines = view_text.split('\n').collect::<Vec<_>>();
    let line = *lines.get(visual_row)?;
    let tab_width = state.editor_preferences.indent_width.clamp(1, 8);
    let mut byte_in_line = 0usize;
    let mut display_column = 0usize;
    let target_column = mouse.column.saturating_sub(content_x) as usize;
    for grapheme in line.graphemes(true) {
        let cells = if grapheme == "\t" {
            tab_width - display_column % tab_width
        } else {
            UnicodeWidthStr::width(grapheme)
        };
        if target_column < display_column.saturating_add(cells) {
            break;
        }
        display_column += cells;
        byte_in_line += grapheme.len();
    }
    // Ratatui wraps long lines visually. Refuse to guess a source location if
    // an earlier line changes the screen-row mapping; ordinary clicks remain
    // safe for unwrapped text and tab/Unicode display columns.
    if lines.iter().take(visual_row).any(|line| {
        let mut column = 0usize;
        for grapheme in line.graphemes(true) {
            column += if grapheme == "\t" {
                tab_width - column % tab_width
            } else {
                UnicodeWidthStr::width(grapheme)
            };
        }
        column > content_width
    }) || display_column > content_width
    {
        return None;
    }
    let line_start = lines
        .iter()
        .take(visual_row)
        .map(|line| line.len().saturating_add(1))
        .sum::<usize>();
    let display_position = view_start
        .saturating_add(line_start)
        .saturating_add(byte_in_line);
    let source_position = projection
        .as_ref()
        .map_or(Some(display_position), |projection| {
            projection.display_to_source(display_position, story_document::ProjectionBias::Before)
        })?;
    let (row, column) = editor_position_from_byte(&text, source_position)?;
    Some((row, column))
}

pub(super) fn mouse_position_in_external_reference(
    pane: &PaneState,
    text: &str,
    area: Rect,
    mouse: MouseEvent,
    tab_width: usize,
) -> Option<(usize, usize)> {
    if mouse.column < area.x.saturating_add(3)
        || mouse.column >= area.x.saturating_add(area.width).saturating_sub(1)
        || mouse.row <= area.y
        || mouse.row >= area.y.saturating_add(area.height).saturating_sub(1)
    {
        return None;
    }
    let content_width = area.width.saturating_sub(4) as usize;
    if content_width == 0 {
        return None;
    }
    let row = pane
        .scroll
        .saturating_add(mouse.row.saturating_sub(area.y).saturating_sub(1) as usize);
    let lines = text.split('\n').collect::<Vec<_>>();
    let line = *lines.get(row)?;
    let target_column = mouse.column.saturating_sub(area.x.saturating_add(3)) as usize;
    let mut byte_column = 0usize;
    let mut display_column = 0usize;
    for grapheme in line.graphemes(true) {
        let cells = if grapheme == "\t" {
            tab_width - display_column % tab_width
        } else {
            UnicodeWidthStr::width(grapheme).max(1)
        };
        if target_column < display_column.saturating_add(cells) {
            break;
        }
        display_column = display_column.saturating_add(cells);
        byte_column = byte_column.saturating_add(grapheme.len());
    }
    let display_width = |line: &str| {
        line.graphemes(true).fold(0usize, |column, grapheme| {
            column.saturating_add(if grapheme == "\t" {
                tab_width - column % tab_width
            } else {
                UnicodeWidthStr::width(grapheme).max(1)
            })
        })
    };
    if display_width(line) > content_width
        || lines
            .iter()
            .take(row)
            .any(|line| display_width(line) > content_width)
    {
        return None;
    }
    let line_start = lines
        .iter()
        .take(row)
        .map(|line| line.len().saturating_add(1))
        .sum::<usize>();
    editor_position_from_byte(text, line_start.saturating_add(byte_column))
}

pub(super) fn handle_author_mouse(
    state: &mut AppState,
    mouse: MouseEvent,
) -> Result<(), Box<dyn std::error::Error>> {
    let mouse_editor_event = matches!(
        mouse.kind,
        MouseEventKind::Down(MouseButton::Left)
            | MouseEventKind::Drag(MouseButton::Left)
            | MouseEventKind::Up(MouseButton::Left)
    );
    if !mouse_editor_event {
        return Ok(());
    }
    if state.mode.is_some() || state.scrivener_import_state.is_open() {
        return Ok(());
    }

    if mouse.kind == MouseEventKind::Down(MouseButton::Left)
        && let Some(layout) = state.pane_layout.clone()
    {
        let bounds = state.pane_layout_state.bounds();
        if let Some((pane_id, _)) = layout
            .rectangles(state.pane_states.focused_id(), bounds, 18, 6)
            .into_iter()
            .find(|(_, rect)| {
                mouse.column >= rect.x
                    && mouse.column < rect.x.saturating_add(rect.width)
                    && mouse.row >= rect.y
                    && mouse.row < rect.y.saturating_add(rect.height)
            })
            && pane_id != state.pane_states.focused_id()
            && !state.focus_manual_pane(pane_id)
        {
            return Ok(());
        }
    }

    if state.workspace == Workspace::Editor && state.focused_external_text_pane().is_some() {
        let Some(pane) = state.focused_external_text_pane() else {
            return Ok(());
        };
        let Some(area) = focused_external_reference_area(state) else {
            return Ok(());
        };
        let text = pane_text_buffer(&state.editor, pane);
        let Some(position) = mouse_position_in_external_reference(
            pane,
            &text,
            area,
            mouse,
            state.editor_preferences.indent_width.clamp(1, 8),
        ) else {
            return Ok(());
        };
        if let Some(pane) = state.focused_registered_pane_mut() {
            match mouse.kind {
                MouseEventKind::Down(MouseButton::Left) => {
                    pane.cursor = position;
                    pane.text_selection_anchor = Some(position);
                    pane.selection_anchor = None;
                }
                MouseEventKind::Drag(MouseButton::Left) if pane.text_selection_anchor.is_some() => {
                    pane.cursor = position;
                }
                MouseEventKind::Up(MouseButton::Left) => {
                    pane.cursor = position;
                    if pane.text_selection_anchor == Some(position) {
                        pane.text_selection_anchor = None;
                    }
                }
                _ => {}
            }
        }
        return Ok(());
    }

    if state.workspace == Workspace::Editor {
        let Some(position) = mouse_position_in_editor(state, mouse) else {
            return Ok(());
        };
        match mouse.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                state.cursor = position;
                state.editor_selection = Some(position);
                state.ensure_editor_cursor_visible();
            }
            MouseEventKind::Drag(MouseButton::Left) if state.editor_selection.is_some() => {
                state.cursor = position;
                state.ensure_editor_cursor_visible();
            }
            MouseEventKind::Up(MouseButton::Left) => {
                state.cursor = position;
                if state.editor_selection == Some(position) {
                    state.editor_selection = None;
                }
            }
            _ => {}
        }
        return Ok(());
    }

    if state.workspace != Workspace::Outline {
        return Ok(());
    }

    let pane_bounds = state.pane_layout_state.bounds();
    let active_area = if let Some(layout) = state.pane_layout.as_ref() {
        let Some((_, rect)) = layout
            .rectangles(state.pane_states.focused_id(), pane_bounds, 18, 6)
            .into_iter()
            .find(|(id, _)| *id == state.pane_states.focused_id())
        else {
            return Ok(());
        };
        Rect::new(
            rect.x.saturating_add(1),
            rect.y.saturating_add(1),
            rect.width.saturating_sub(2),
            rect.height.saturating_sub(2),
        )
    } else {
        Rect::new(
            pane_bounds.x,
            pane_bounds.y,
            pane_bounds.width,
            pane_bounds.height,
        )
    };
    let direction = pane_direction(active_area.width as usize);
    let ratio = if direction == Direction::Horizontal {
        state
            .pane_layout_state
            .ratio_for(pane_layout::Orientation::Horizontal)
    } else {
        state
            .pane_layout_state
            .ratio_for(pane_layout::Orientation::Vertical)
    };
    let list_area = Layout::default()
        .direction(direction)
        .constraints([
            Constraint::Percentage(ratio),
            Constraint::Percentage(100 - ratio),
        ])
        .split(active_area)[0];
    if mouse.column < list_area.x
        || mouse.column >= list_area.x.saturating_add(list_area.width)
        || mouse.row <= list_area.y
        || mouse.row
            >= list_area
                .y
                .saturating_add(list_area.height)
                .saturating_sub(1)
    {
        return Ok(());
    }

    let visible_rows = list_area.height.saturating_sub(2) as usize;
    if visible_rows == 0 {
        return Ok(());
    }
    let row = mouse.row.saturating_sub(list_area.y).saturating_sub(1) as usize;
    if row >= visible_rows {
        return Ok(());
    }
    let offset = state
        .selected
        .saturating_sub(visible_rows.saturating_sub(1));
    let selected = offset.saturating_add(row);
    let item_count = outline_rows(state).len();
    if selected < item_count {
        state.selected = selected;
        state.message = "Selected outline item".into();
    }
    Ok(())
}
