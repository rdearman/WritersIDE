//! Focused manuscript workspace rendering.
//!
//! The composition root owns pane geometry and workspace selection. This
//! module renders the active editor buffer, selection, diagnostics and caret.

use super::pane_rendering::draw_manual_pane_layout;
use super::{
    AppState, ContinuousEditorView, DocumentBuffers, EditorPreferences, EditorRenderOptions,
    PaneState, SPELLING_REVIEW_ACTIVE_ERROR_LINE, UNAVAILABLE_DOCUMENT_BUFFER, Workspace,
    challenge_warning_background, editor_pane_title, editor_position_byte,
    editor_position_from_byte, editor_position_from_lines, external_reference_render_lines,
    grapheme_count, highlighted_review_lines, is_editable_buffer_key, ordered_editor_positions,
    pane_frame, pane_text_buffer, push_coalesced_editor_span, render_editor_lines,
    replace_preview_match_ranges, replace_preview_proposed_range,
};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
};
use std::time::Instant;
use unicode_segmentation::UnicodeSegmentation;

/// Builds only a presentation projection. Every text row is copied from its
/// stable shared source buffer; rendered rows are never registered, edited,
/// or persisted as a manuscript buffer.
pub(crate) fn continuous_editor_view(
    buffers: &mut DocumentBuffers,
    pane: &PaneState,
    preferences: &EditorPreferences,
    focused: bool,
    requested_scroll: usize,
    viewport_rows: usize,
) -> Option<ContinuousEditorView> {
    let context = pane.continuous_edit.as_ref()?;
    if context.sources.is_empty() {
        return None;
    }
    let source_projections = context
        .sources
        .iter()
        .map(|source| {
            let render_markdown = pane.display.rendered_markdown
                && buffers.may_contain_rendered_markdown(&source.key)?;
            if render_markdown {
                buffers
                    .render_data(&source.key, true)
                    .map(|(_, projection)| projection)
            } else {
                Some(None)
            }
        })
        .collect::<Option<Vec<_>>>()?;
    let source_buffers = context
        .sources
        .iter()
        .map(|source| buffers.get_buffer(&source.key))
        .collect::<Option<Vec<_>>>()?;
    let source_byte_lengths = source_buffers
        .iter()
        .map(|buffer| {
            buffer.lines().iter().map(String::len).sum::<usize>()
                + buffer.lines().len().saturating_sub(1)
        })
        .collect::<Vec<_>>();
    let line_counts = source_buffers
        .iter()
        .map(|buffer| buffer.lines().len().max(1))
        .collect::<Vec<_>>();
    // Editable projections preserve authored line breaks. If a renderer ever
    // violates that contract, fall back to source for this buffer so visual
    // row and source cursor identities cannot diverge.
    let projections = source_projections
        .iter()
        .zip(&line_counts)
        .map(|(projection, line_count)| {
            projection
                .clone()
                .filter(|projection| projection.text.split('\n').count() == *line_count)
        })
        .collect::<Vec<_>>();
    let display_line_starts = projections
        .iter()
        .map(|projection| {
            projection.as_ref().map(|projection| {
                let mut starts = vec![0];
                starts.extend(
                    projection
                        .text
                        .match_indices('\n')
                        .map(|(offset, _)| offset + 1),
                );
                starts
            })
        })
        .collect::<Vec<_>>();
    let source_lines = source_buffers
        .iter()
        .map(|buffer| buffer.lines())
        .collect::<Vec<_>>();
    let mut source_starts = Vec::with_capacity(context.sources.len());
    let mut projected_row_count = 0usize;
    for (index, count) in line_counts.iter().copied().enumerate() {
        source_starts.push(projected_row_count);
        projected_row_count = projected_row_count.saturating_add(count);
        if index + 1 < line_counts.len() {
            projected_row_count = projected_row_count.saturating_add(1);
        }
    }
    let cursor_source = context
        .sources
        .iter()
        .position(|source| source.key == pane.source_key)?;
    let cursor_lines = source_lines[cursor_source];
    let cursor = (
        pane.cursor.0.min(cursor_lines.len().saturating_sub(1)),
        pane.cursor.1.min(grapheme_count(
            cursor_lines
                .get(pane.cursor.0.min(cursor_lines.len().saturating_sub(1)))
                .map(String::as_str)
                .unwrap_or(""),
        )),
    );
    let cursor_display = projections[cursor_source]
        .as_ref()
        .map(|projection| {
            let cursor_source_byte = editor_position_byte(cursor_lines, cursor.0, cursor.1);
            let cursor_display_byte = projection
                .source_to_display(cursor_source_byte, story_document::ProjectionBias::After)
                .unwrap_or(projection.text.len());
            editor_position_from_byte(&projection.text, cursor_display_byte).unwrap_or((0, 0))
        })
        .unwrap_or(cursor);
    let cursor_row = source_starts[cursor_source].saturating_add(cursor_display.0);
    let continuous_selection = context.selection_anchor.as_ref().and_then(|anchor| {
        let anchor_source = context
            .sources
            .iter()
            .position(|source| source.key == anchor.source_key)?;
        let anchor_position =
            editor_position_from_lines(source_buffers[anchor_source].lines(), anchor.byte_offset)?;
        let anchor = (anchor_source, anchor_position.0, anchor_position.1);
        let current = (cursor_source, cursor.0, cursor.1);
        (anchor != current).then_some(if anchor < current {
            (anchor, current)
        } else {
            (current, anchor)
        })
    });
    let local_selection = context
        .selection_anchor
        .is_none()
        .then(|| {
            pane.editor_selection
                .map(|anchor| ordered_editor_positions(cursor, anchor))
        })
        .flatten()
        .filter(|(start, end)| start != end)
        .map(|(start, end)| {
            (
                (cursor_source, start.0, start.1),
                (cursor_source, end.0, end.1),
            )
        });
    let selection = continuous_selection.or(local_selection);
    let viewport_rows = viewport_rows.max(1);
    let scroll = if cursor_row < requested_scroll {
        cursor_row
    } else if cursor_row >= requested_scroll.saturating_add(viewport_rows) {
        cursor_row.saturating_add(1).saturating_sub(viewport_rows)
    } else {
        requested_scroll
    };
    let visible_end = scroll
        .saturating_add(viewport_rows)
        .min(projected_row_count);
    let mut lines = Vec::with_capacity(visible_end.saturating_sub(scroll));
    for projected_row in scroll..visible_end {
        let source_index = source_starts
            .partition_point(|start| *start <= projected_row)
            .saturating_sub(1);
        let source_row = projected_row.saturating_sub(source_starts[source_index]);
        if source_row >= line_counts[source_index] {
            let Some(next) = context.sources.get(source_index + 1) else {
                continue;
            };
            lines.push(Line::from(Span::styled(
                format!(
                    "── {} · {} ──",
                    context.sources[source_index].title, next.title
                ),
                Style::default().add_modifier(Modifier::DIM),
            )));
            continue;
        }
        let (text, line_start) = projections[source_index]
            .as_ref()
            .and_then(|projection| {
                let start = *display_line_starts[source_index]
                    .as_ref()?
                    .get(source_row)?;
                let end = display_line_starts[source_index]
                    .as_ref()?
                    .get(source_row + 1)
                    .copied()
                    .map_or(projection.text.len(), |next| next.saturating_sub(1));
                projection.text.get(start..end).map(|text| (text, start))
            })
            .or_else(|| {
                source_lines[source_index]
                    .get(source_row)
                    .map(|line| (line.as_str(), 0))
            })
            .unwrap_or(("", 0));
        let cursor_here = source_index == cursor_source && source_row == cursor_display.0;
        let line_selection = selection.and_then(|(start, end)| {
            if source_index < start.0 || source_index > end.0 {
                return None;
            }
            let source_start = if source_index == start.0 {
                (start.1, start.2)
            } else {
                (0, 0)
            };
            let source_end = if source_index == end.0 {
                (end.1, end.2)
            } else {
                (
                    source_lines[source_index].len().saturating_sub(1),
                    source_lines[source_index]
                        .last()
                        .map_or(0, |line| grapheme_count(line)),
                )
            };
            let source_start_byte =
                editor_position_byte(source_lines[source_index], source_start.0, source_start.1);
            let source_end_byte =
                editor_position_byte(source_lines[source_index], source_end.0, source_end.1);
            let (display_start, display_end) = if let Some(projection) =
                projections[source_index].as_ref()
            {
                let display_start_byte = projection
                    .source_to_display(source_start_byte, story_document::ProjectionBias::Before)
                    .unwrap_or(0);
                let display_end_byte = projection
                    .source_to_display(source_end_byte, story_document::ProjectionBias::After)
                    .unwrap_or(projection.text.len());
                (
                    editor_position_from_byte(&projection.text, display_start_byte)?,
                    editor_position_from_byte(&projection.text, display_end_byte)?,
                )
            } else {
                (source_start, source_end)
            };
            if source_row < display_start.0 || source_row > display_end.0 {
                return None;
            }
            let start_column = if source_row == display_start.0 {
                display_start.1
            } else {
                0
            };
            let end_column = if source_row == display_end.0 {
                display_end.1
            } else {
                grapheme_count(text)
            };
            (start_column < end_column).then_some(((0, start_column), (0, end_column)))
        });
        let diagnostic_highlight = pane
            .proofreading_highlight
            .filter(|highlight| {
                context.sources[source_index].key == pane.source_key
                    && source_buffers[source_index].revision == highlight.buffer_revision
                    && highlight.start_byte <= highlight.end_byte
                    && highlight.end_byte <= source_byte_lengths[source_index]
            })
            .and_then(|highlight| {
                let map = |offset, bias| {
                    projections[source_index]
                        .as_ref()
                        .map_or(Some(offset), |projection| {
                            projection.source_to_display(offset, bias)
                        })
                };
                let range_start =
                    map(highlight.start_byte, story_document::ProjectionBias::Before)?;
                let range_end = map(highlight.end_byte, story_document::ProjectionBias::After)?;
                let absolute_line_start = if projections[source_index].is_some() {
                    line_start
                } else {
                    source_lines[source_index]
                        .iter()
                        .take(source_row)
                        .map(|previous| previous.len().saturating_add(1))
                        .sum()
                };
                let line_end = absolute_line_start.saturating_add(text.len());
                let visible_start = range_start.max(absolute_line_start);
                let visible_end = range_end.min(line_end);
                (visible_start < visible_end).then(|| {
                    (
                        editor_position_from_byte(text, visible_start - absolute_line_start)
                            .unwrap_or((0, 0)),
                        editor_position_from_byte(text, visible_end - absolute_line_start)
                            .unwrap_or((0, grapheme_count(text))),
                    )
                })
            });
        lines.extend(render_editor_lines(EditorRenderOptions {
            text,
            start: line_start,
            projection: projections[source_index].as_deref(),
            cursor: if cursor_here {
                (0, cursor_display.1)
            } else {
                (0, 0)
            },
            selection: line_selection,
            diagnostic_highlight,
            spelling: None,
            mentions: &[],
            preferences,
            display: pane.display,
            focused: focused && cursor_here,
            line_marker: cursor_here,
            scroll: 0,
        }));
    }
    Some(ContinuousEditorView { lines })
}

pub(super) fn draw_editor_workspace(f: &mut ratatui::Frame<'_>, s: &mut AppState, area: Rect) {
    let main_cursor = s
        .focused_registered_pane()
        .filter(|pane| pane.workspace == Workspace::Editor)
        .map_or(s.cursor, |pane| pane.cursor);
    let mention_ranges = match s.editor_mention_ranges() {
        Ok(ranges) => ranges,
        Err(error) => {
            s.message = format!("Mention highlighting unavailable: {error}");
            Vec::new()
        }
    };
    let has_open_document = s.focused_scene_id().is_some()
        || s.focused_content_unit_id().is_some()
        || s.focused_assembly_draft_id().is_some()
        || s.active_challenge.is_some();
    let active_editor_view = s
        .pane_states
        .get(s.pane_states.focused_id())
        .filter(|pane| {
            pane.workspace == Workspace::Editor
                && pane.source_key != "manuscript-editor"
                && !pane.source_key.starts_with("scene:")
                && !pane.source_key.starts_with("content-unit:")
                && !pane.source_key.starts_with("assembly-draft:")
                && !pane.source_key.starts_with("challenge:")
        });
    let focused_editor_scroll = s
        .focused_registered_pane()
        .filter(|pane| pane.workspace == Workspace::Editor)
        .map_or(s.scroll, |pane| pane.scroll);
    let continuous_render_scroll = focused_editor_scroll;
    let continuous_render_rows = s.editor_viewport_height;
    let (mut content, editor_title) = if let Some(pane) = active_editor_view {
        let title = pane.title.clone();
        if pane.source_key.starts_with("external-text:") {
            let text = pane_text_buffer(&s.editor, pane);
            (
                external_reference_render_lines(
                    pane,
                    &text,
                    true,
                    0,
                    s.editor_preferences.indent_width.clamp(1, 8),
                ),
                title,
            )
        } else {
            let text = pane_text_buffer(&s.editor, pane);
            let editable = is_editable_buffer_key(&pane.source_key);
            (
                text.split('\n')
                    .enumerate()
                    .map(|(row, line)| {
                        if pane.spelling.as_ref().is_some_and(|review| {
                            review.occurrences.get(review.selected).is_some()
                                && row == SPELLING_REVIEW_ACTIVE_ERROR_LINE
                        }) {
                            return Line::from(Span::styled(
                                format!("▸ {line}"),
                                Style::default().fg(Color::Black).bg(Color::Yellow),
                            ));
                        }
                        let prefix = if row == main_cursor.0 { "> " } else { "  " };
                        let mut spans = vec![Span::raw(prefix)];
                        for (column, grapheme) in line.graphemes(true).enumerate() {
                            let style = if editable && (row, column) == main_cursor {
                                Style::default().add_modifier(Modifier::REVERSED)
                            } else {
                                Style::default()
                            };
                            push_coalesced_editor_span(&mut spans, grapheme, style);
                        }
                        if editable && row == main_cursor.0 && main_cursor.1 >= grapheme_count(line)
                        {
                            push_coalesced_editor_span(
                                &mut spans,
                                " ",
                                Style::default().add_modifier(Modifier::REVERSED),
                            );
                        }
                        Line::from(spans)
                    })
                    .collect::<Vec<_>>(),
                title,
            )
        }
    } else if !has_open_document {
        (
            vec![
                Line::from("No manuscript document is open."),
                Line::from("Use the Outline menu to create chapters, or choose File → Import."),
            ],
            "Start Writing".into(),
        )
    } else if let Some(pane) = s.pane_states.get(s.pane_states.focused_id())
        && let Some(view) = continuous_editor_view(
            &mut s.editor,
            pane,
            &s.editor_preferences,
            true,
            continuous_render_scroll,
            continuous_render_rows,
        )
    {
        let title = format!("Editor — {} · continuous", pane.title);
        (view.lines, title)
    } else if s.focused_registered_buffer_identity().is_none() {
        (
            vec![Line::from(UNAVAILABLE_DOCUMENT_BUFFER)],
            "Unavailable document".into(),
        )
    } else if let Some(targets) = &s.pending_replace {
        let target = targets
            .get(s.replace_preview_target)
            .or_else(|| targets.first());
        if let Some(target) = target {
            let (proposed, _) = story_core::replace_selected_matches_with_locale(
                &target.original,
                &target.pattern,
                &target.replacement,
                target.options,
                &target.selected_matches,
                &target.language_tag,
                target.accent_sensitive,
            )
            .unwrap_or_else(|_| (target.proposed.clone(), target.replacements));
            let match_selected = target
                .selected_matches
                .get(s.replace_preview_match)
                .copied()
                .unwrap_or(false);
            let ranges = replace_preview_match_ranges(target);
            let original_match = ranges.get(s.replace_preview_match).cloned();
            let proposed_match = replace_preview_proposed_range(
                &ranges,
                &target.selected_matches,
                s.replace_preview_match,
                target.replacement.len(),
            );
            let mut lines = vec![
                Line::from(format!(
                    "Match {}/{} · {} · Alt+I include/exclude match · Alt+P include/exclude scene",
                    s.replace_preview_match + 1,
                    target.replacements,
                    if match_selected {
                        "selected"
                    } else {
                        "skipped"
                    }
                )),
                Line::from(
                    "Use Alt+N to move between occurrences; Enter applies selected replacements; Esc returns to the fields.",
                ),
                Line::from(""),
                Line::from("--- Original · current occurrence highlighted ---"),
            ];
            lines.extend(highlighted_review_lines(&target.original, original_match));
            lines.push(Line::from(""));
            lines.push(Line::from(
                "--- Proposed changes · current replacement highlighted ---",
            ));
            lines.extend(highlighted_review_lines(&proposed, proposed_match));
            (lines, format!("Review Changes — {}", target.title))
        } else {
            (Vec::new(), "Review Changes".into())
        }
    } else {
        let render_markdown = s.renders_manuscript_markdown();
        let buffer_id = s
            .focused_registered_buffer_identity()
            .expect("editor renderer requires a focused loaded document buffer")
            .to_owned();
        let (full_text, projection) = s
            .editor
            .render_data(&buffer_id, render_markdown)
            .expect("focused document buffer must remain loaded");
        let view_source = projection
            .as_ref()
            .map_or(full_text.as_ref(), |projection| projection.text.as_str());
        let (view_start, view_end) = s
            .narrowed_passage
            .filter(|(start, end)| {
                start <= end
                    && *end <= full_text.len()
                    && full_text.is_char_boundary(*start)
                    && full_text.is_char_boundary(*end)
            })
            .map(|(start, end)| {
                if let Some(projection) = &projection {
                    (
                        projection
                            .source_to_display(start, story_document::ProjectionBias::Before)
                            .unwrap_or(0),
                        projection
                            .source_to_display(end, story_document::ProjectionBias::After)
                            .unwrap_or(projection.text.len()),
                    )
                } else {
                    (start, end)
                }
            })
            .unwrap_or((0, view_source.len()));
        let view_text = &view_source[view_start.min(view_source.len())
            ..view_end
                .min(view_source.len())
                .max(view_start.min(view_source.len()))];
        let editor_lines = s
            .editor
            .get_buffer(&buffer_id)
            .expect("focused document buffer must remain loaded")
            .lines();
        let source_cursor_byte = editor_position_byte(editor_lines, main_cursor.0, main_cursor.1);
        let cursor_byte = projection
            .as_ref()
            .map_or(source_cursor_byte, |projection| {
                projection
                    .source_to_display(source_cursor_byte, story_document::ProjectionBias::After)
                    .unwrap_or(projection.text.len())
            });
        let view_cursor = editor_position_from_byte(
            view_text,
            cursor_byte.saturating_sub(view_start).min(view_text.len()),
        )
        .unwrap_or((0, 0));
        let selection = s.selection_bounds().and_then(|(start, end)| {
            let source_a = editor_position_byte(editor_lines, start.0, start.1);
            let source_b = editor_position_byte(editor_lines, end.0, end.1);
            let a = projection
                .as_ref()
                .map_or(source_a, |projection| {
                    projection
                        .source_to_display(source_a, story_document::ProjectionBias::Before)
                        .unwrap_or(0)
                })
                .max(view_start);
            let b = projection
                .as_ref()
                .map_or(source_b, |projection| {
                    projection
                        .source_to_display(source_b, story_document::ProjectionBias::After)
                        .unwrap_or(projection.text.len())
                })
                .min(view_end);
            (a < b).then(|| {
                (
                    editor_position_from_byte(view_text, a - view_start).unwrap_or((0, 0)),
                    editor_position_from_byte(view_text, b - view_start).unwrap_or(view_cursor),
                )
            })
        });
        let diagnostic_highlight = s.focused_registered_pane().and_then(|pane| {
            let highlight = pane.proofreading_highlight?;
            let buffer = s.editor.get_buffer(&pane.source_key)?;
            if buffer.revision != highlight.buffer_revision
                || highlight.start_byte > highlight.end_byte
                || highlight.end_byte > full_text.len()
                || !full_text.is_char_boundary(highlight.start_byte)
                || !full_text.is_char_boundary(highlight.end_byte)
            {
                return None;
            }
            let start = projection
                .as_ref()
                .map_or(highlight.start_byte, |projection| {
                    projection
                        .source_to_display(
                            highlight.start_byte,
                            story_document::ProjectionBias::Before,
                        )
                        .unwrap_or(0)
                });
            let end = projection
                .as_ref()
                .map_or(highlight.end_byte, |projection| {
                    projection
                        .source_to_display(
                            highlight.end_byte,
                            story_document::ProjectionBias::After,
                        )
                        .unwrap_or(projection.text.len())
                });
            let start = start.max(view_start);
            let end = end.min(view_end);
            (start < end).then(|| {
                (
                    editor_position_from_byte(view_text, start - view_start).unwrap_or((0, 0)),
                    editor_position_from_byte(view_text, end - view_start).unwrap_or(view_cursor),
                )
            })
        });
        let spelling_highlight = s
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .filter(|review| {
                review.jumped_to_source
                    && review.scene_id == s.focused_scene_id()
                    && review.content_unit_id == s.focused_content_unit_id()
                    && review.source_text == full_text.as_ref()
            })
            .and_then(|review| review.occurrences.get(review.selected))
            .map(|occurrence| {
                (
                    occurrence.line.saturating_sub(1),
                    occurrence.column.saturating_sub(1),
                    occurrence.column.saturating_sub(1) + occurrence.word.graphemes(true).count(),
                )
            });
        let content = render_editor_lines(EditorRenderOptions {
            text: view_text,
            start: view_start,
            projection: projection.as_deref(),
            cursor: view_cursor,
            selection,
            diagnostic_highlight,
            spelling: spelling_highlight,
            mentions: &mention_ranges,
            preferences: &s.editor_preferences,
            display: s.editor_display(),
            focused: true,
            line_marker: s.focused_pane_is_editable_manuscript_buffer(),
            scroll: 0,
        });
        let title = if s.focused_pane_is_scratch_buffer() {
            "Editor — Scratch buffer".to_owned()
        } else {
            s.focused_assembly_draft_id().map_or_else(
                || {
                    let presentation = if s.renders_manuscript_markdown() {
                        if projection.is_some() {
                            " · rendered"
                        } else {
                            " · source fallback"
                        }
                    } else {
                        ""
                    };
                    if s.narrowed_passage.is_some() {
                        format!(
                            "Editor — {} · narrowed passage{presentation}",
                            s.selected_scene()
                        )
                    } else {
                        format!("Editor — {}{presentation}", s.selected_scene())
                    }
                },
                |id| {
                    let title = s
                        .app
                        .load_assembly_draft(id)
                        .ok()
                        .map(|draft| s.assembly_title(draft.assembly_id))
                        .unwrap_or_else(|| "Manuscript assembly".into());
                    format!("Editor — {title}")
                },
            )
        };
        (content, title)
    };
    let focused_title = s
        .focused_registered_pane()
        .map(editor_pane_title)
        .unwrap_or(editor_title);
    let pane_number = s
        .pane_layout
        .as_ref()
        .and_then(|layout| layout.number(s.pane_states.focused_id()))
        .unwrap_or(1);
    let challenge_background = s
        .active_challenge
        .as_ref()
        .filter(|challenge| {
            s.pane_states.focused_id() == challenge.previous_pane_id && challenge.mode == "kamikaze"
        })
        .map(|challenge| challenge_warning_background(challenge, Instant::now()));
    if let Some(background) = challenge_background {
        for line in &mut content {
            for span in &mut line.spans {
                if span.style.bg.is_none() || span.style.bg == Some(Color::Reset) {
                    span.style = span.style.bg(background);
                }
            }
        }
    }
    let mut editor_block = pane_frame(pane_number, &focused_title, true);
    if let Some(background) = challenge_background {
        editor_block = editor_block.style(Style::default().bg(background));
    }
    let editor = Paragraph::new(content)
        .scroll((
            if s.focused_registered_pane()
                .is_some_and(|pane| pane.continuous_edit.is_some())
            {
                0
            } else {
                focused_editor_scroll.min(u16::MAX as usize) as u16
            },
            0,
        ))
        .wrap(Wrap { trim: false })
        .block(editor_block);
    if let Some(layout) = s.pane_layout.clone() {
        let mut visible_layout = layout;
        if s.editor_focus_mode {
            let _ = visible_layout.only_focused(s.pane_states.focused_id());
        }
        draw_manual_pane_layout(f, s, area, visible_layout, editor);
    } else {
        f.render_widget(
            Paragraph::new("Workspace pane layout is unavailable")
                .block(Block::default().title("Workspace").borders(Borders::ALL)),
            area,
        );
    }
}
