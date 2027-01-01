//! Geometry and dispatch for stable-identity, non-focused workspace panes.
//!
//! This module keeps layout traversal and inactive-pane workspace projections
//! together. The active pane continues through its ordinary workspace handler.

use super::pane_layout;
use super::{
    AppState, Workspace, analytics_workspace_items, book_type_label, character_reference_text,
    continuous_editor_view, draw_analytics_browser, draw_character_relationship_matrix_for_pane,
    draw_character_scenes_pane, draw_character_workspace_pane, draw_inactive_revision_pane,
    draw_outline_preview, draw_reading_pane, draw_registered_list_pane, draw_scene_cards_pane,
    draw_scene_metadata_pane, draw_search_pane, editor_pane_title, external_reference_render_lines,
    inactive_editor_render_lines, is_character_workspace_pane, is_scene_metadata_pane, pane_frame,
    pane_text_buffer, plot_grid_rows, revision_items, series_books_at,
    timeline_workspace_rows_for_state, workspace_reference_text,
};
use ratatui::{
    layout::Rect,
    text::Line,
    widgets::{Block, Borders, Paragraph, Wrap},
};
use story_core::SceneStatus;

pub(super) fn draw_manual_pane_layout(
    f: &mut ratatui::Frame<'_>,
    state: &mut AppState,
    area: Rect,
    layout: pane_layout::PaneLayout,
    editor: Paragraph<'static>,
) {
    let bounds = pane_layout::PaneRect {
        x: area.x,
        y: area.y,
        width: area.width,
        height: area.height,
    };
    for (pane_id, rect) in layout.rectangles(state.pane_states.focused_id(), bounds, 18, 6) {
        let area = Rect::new(rect.x, rect.y, rect.width, rect.height);
        if state.pane_states.get(pane_id).is_none() {
            f.render_widget(
                Paragraph::new("This view is no longer available")
                    .block(Block::default().title("Window").borders(Borders::ALL)),
                area,
            );
            continue;
        };
        if pane_id == state.pane_states.focused_id() {
            f.render_widget(editor.clone(), area);
            continue;
        }
        draw_registered_inactive_pane(f, state, pane_id, area, &layout);
    }
}

/// Render the inactive panes while a non-editor workspace owns the focused
/// pane. The focused workspace itself is rendered by `draw`, using its normal
/// interactive renderer and key handler; these panes are visual projections
/// until focused, at which point `focus_manual_pane` restores their workspace
/// and selection and the same full workspace implementation is used.
pub(super) fn draw_inactive_workspace_panes(
    f: &mut ratatui::Frame<'_>,
    state: &mut AppState,
    area: Rect,
    layout: pane_layout::PaneLayout,
) {
    let bounds = pane_layout::PaneRect {
        x: area.x,
        y: area.y,
        width: area.width,
        height: area.height,
    };
    for (pane_id, rect) in layout.rectangles(state.pane_states.focused_id(), bounds, 18, 6) {
        if pane_id == state.pane_states.focused_id() {
            continue;
        }
        let pane_area = Rect::new(rect.x, rect.y, rect.width, rect.height);
        draw_registered_inactive_pane(f, state, pane_id, pane_area, &layout);
    }
}

/// Render a registered, non-focused pane using its stable pane identity and
/// workspace source key. Both pane-layout paths share this dispatcher so an
/// activity cannot be visible in one layout and silently fall back to a
/// generic workspace projection in another.
pub(super) fn draw_registered_inactive_pane(
    f: &mut ratatui::Frame<'_>,
    state: &mut AppState,
    pane_id: u64,
    pane_area: Rect,
    layout: &pane_layout::PaneLayout,
) {
    let Some(pane) = state.pane_states.get(pane_id) else {
        f.render_widget(
            Paragraph::new("This view is no longer available")
                .block(Block::default().title("Window").borders(Borders::ALL)),
            pane_area,
        );
        return;
    };
    let number = layout.number(pane_id).unwrap_or(0);
    if is_scene_metadata_pane(pane) {
        draw_scene_metadata_pane(f, state, pane, pane_area, number, false);
        return;
    }
    if pane.workspace == Workspace::Outline {
        draw_outline_preview(f, state, pane, pane_area, number);
        return;
    }
    if pane.workspace == Workspace::Cards {
        draw_scene_cards_pane(f, state, pane, pane_area, number);
        return;
    }
    if pane.workspace == Workspace::Search {
        draw_search_pane(f, state, pane, pane_area, number);
        return;
    }
    if pane.workspace == Workspace::Reading {
        draw_reading_pane(f, state, pane, pane_area, number);
        return;
    }
    if pane.workspace == Workspace::Research {
        let rows = state
            .app
            .list_research_items()
            .map(|items| {
                items
                    .into_iter()
                    .map(|item| {
                        format!(
                            "{}   {}   {}",
                            item.title,
                            item.media_type,
                            item.source_path.unwrap_or_default()
                        )
                    })
                    .collect()
            })
            .unwrap_or_else(|error| vec![format!("Research unavailable: {error}")]);
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::Research.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::Issues {
        let rows = state
            .app
            .list_issues()
            .map(|items| {
                items
                    .into_iter()
                    .map(|item| {
                        format!(
                            "[{}] {}   ({} scenes)",
                            item.status, item.title, item.scene_count
                        )
                    })
                    .collect()
            })
            .unwrap_or_else(|error| vec![format!("Issues unavailable: {error}")]);
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::Issues.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::StoryBible {
        let mut rows = Vec::new();
        rows.extend(
            state
                .app
                .list_characters()
                .unwrap_or_default()
                .into_iter()
                .map(|item| format!("Character · {}", item.name)),
        );
        rows.extend(
            state
                .app
                .list_locations()
                .unwrap_or_default()
                .into_iter()
                .map(|item| format!("Location · {}", item.name)),
        );
        rows.extend(
            state
                .app
                .list_plotlines()
                .unwrap_or_default()
                .into_iter()
                .map(|item| format!("Plotline · {}", item.name)),
        );
        rows.extend(
            state
                .app
                .list_events()
                .unwrap_or_default()
                .into_iter()
                .map(|item| format!("Event · {} · {}", item.title, item.source_time)),
        );
        rows.extend(
            state
                .app
                .list_approved_knowledge_claims()
                .unwrap_or_default()
                .into_iter()
                .map(|claim| {
                    format!(
                        "Approved knowledge · {} · {}: {} · evidence [{}:{} · {}]",
                        claim.kind,
                        claim.name,
                        claim.claim,
                        claim.source_kind,
                        claim.source_id,
                        claim.evidence_quote
                    )
                }),
        );
        rows.extend(
            state
                .app
                .list_story_objects()
                .unwrap_or_default()
                .into_iter()
                .map(|item| format!("Object · {}", item.name)),
        );
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::StoryBible.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::Analytics {
        let outer = pane_frame(number, Workspace::Analytics.pane_title(), false);
        let inner = outer.inner(pane_area);
        f.render_widget(outer, pane_area);
        let rows = analytics_workspace_items(state, Some(pane));
        draw_analytics_browser(
            f,
            inner,
            &rows,
            pane.selected,
            pane.analytics_selected_result.as_deref(),
            &pane.analytics_expanded_categories,
            (pane.scroll, pane.analytics_results_focused),
        );
        return;
    }
    if pane.workspace == Workspace::Dashboard {
        let project = state.app.get_project().ok();
        let mut rows = vec![format!(
            "{} book · {}",
            project
                .as_ref()
                .map_or("Fiction", |project| book_type_label(project.book_type)),
            project
                .as_ref()
                .map_or("Project unavailable", |project| project.title.as_str())
        )];
        rows.push(format!("{} scenes", state.scenes.len()));
        rows.push(format!(
            "{} drafted",
            state
                .scenes
                .iter()
                .filter(|scene| matches!(
                    scene.2,
                    SceneStatus::DraftComplete | SceneStatus::Complete
                ))
                .count()
        ));
        rows.push(format!(
            "{} words",
            state.scenes.iter().map(|scene| scene.3).sum::<u32>()
        ));
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::Dashboard.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::PlotGrid {
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::PlotGrid.pane_title(),
            plot_grid_rows(state),
        );
        return;
    }
    if pane.workspace == Workspace::Timeline {
        let rows = if !state
            .app
            .chronology_preferences()
            .map(|preferences| preferences.enabled)
            .unwrap_or(false)
        {
            vec!["Chronology is disabled for this book · use `chronology on` to enable".into()]
        } else {
            timeline_workspace_rows_for_state(state, pane.selected)
        };
        let mut timeline_pane = pane.clone();
        if rows
            .first()
            .is_some_and(|row| row.starts_with("Story clock"))
        {
            timeline_pane.selected = pane.selected.saturating_add(1);
        }
        draw_registered_list_pane(
            f,
            &timeline_pane,
            pane_area,
            number,
            Workspace::Timeline.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::Revisions {
        let rows = revision_items(state)
            .into_iter()
            .map(|(scene, snapshot)| {
                let title = state
                    .scenes
                    .iter()
                    .find(|row| row.0 == scene)
                    .map(|row| row.1.as_str())
                    .unwrap_or("Unknown scene");
                format!("{title} · {}", snapshot.label)
            })
            .collect::<Vec<_>>();
        draw_inactive_revision_pane(f, state, pane, pane_area, number, &rows);
        return;
    }
    if pane.workspace == Workspace::Assemblies {
        let rows = state
            .app
            .list_assemblies()
            .unwrap_or_default()
            .into_iter()
            .map(|assembly| {
                let count = state
                    .app
                    .list_assembly_items(assembly.id)
                    .map_or(0, |items| items.len());
                format!("{} · {} content items", assembly.title, count)
            })
            .collect();
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::Assemblies.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::PlanningBoards {
        let rows = if let Some(board) = pane.planning_board_id {
            state
                .app
                .list_planning_board_items(board)
                .unwrap_or_default()
                .into_iter()
                .map(|item| {
                    format!(
                        "{} · {} · ({:.1}, {:.1}) · {}",
                        item.entity_kind, item.entity_id, item.x, item.y, item.note
                    )
                })
                .collect()
        } else {
            state
                .app
                .list_planning_boards()
                .unwrap_or_default()
                .into_iter()
                .map(|board| board.title)
                .collect()
        };
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::PlanningBoards.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::Series {
        let rows = if pane.series_reference_view {
            pane.series_references
                .iter()
                .map(|reference| {
                    format!(
                        "{} · {} · {} characters · read-only",
                        reference.book_title,
                        reference.document_title,
                        reference.content.chars().count()
                    )
                })
                .collect()
        } else if pane.series_removed_books_view {
            pane.selected_series_root
                .as_ref()
                .and_then(|root| story_series::SeriesStore::open(root).ok())
                .and_then(|series| series.list_removed_books().ok())
                .unwrap_or_default()
                .into_iter()
                .map(|book| {
                    format!(
                        "{} · removed from series · project retained · original position {}",
                        book.title,
                        book.position + 1
                    )
                })
                .collect()
        } else if let Some(root) = pane.selected_series_root.as_ref() {
            series_books_at(root)
                .unwrap_or_default()
                .into_iter()
                .map(|(book, path)| format!("{} · {}", book.title, path.display()))
                .collect()
        } else {
            vec!["No series selected · use the Series menu to select or create one".into()]
        };
        draw_registered_list_pane(
            f,
            pane,
            pane_area,
            number,
            Workspace::Series.pane_title(),
            rows,
        );
        return;
    }
    if pane.workspace == Workspace::Characters && pane.source_key == "workspace:character-matrix" {
        draw_character_relationship_matrix_for_pane(
            f,
            pane_area,
            state,
            pane.selected,
            number,
            false,
        );
        return;
    }
    if pane.workspace == Workspace::Characters
        && pane.source_key.starts_with("workspace:character-scenes:")
    {
        draw_character_scenes_pane(f, state, pane, pane_area, number);
        return;
    }
    if is_character_workspace_pane(pane) {
        draw_character_workspace_pane(f, state, pane, pane_area, number, false);
        return;
    }

    let workspace = pane.workspace;
    let content = if workspace == Workspace::CharacterReference {
        character_reference_text(&state.app, pane.scene_id)
    } else if workspace != Workspace::Editor {
        workspace_reference_text(state, workspace)
    } else {
        pane_text_buffer(&state.editor, pane)
    };
    let title = if workspace == Workspace::Editor {
        editor_pane_title(pane)
    } else {
        pane.title.clone()
    };
    let lines = if pane.source_key.starts_with("external-text:") {
        external_reference_render_lines(
            pane,
            &content,
            false,
            pane.scroll,
            state.editor_preferences.indent_width.clamp(1, 8),
        )
    } else if workspace == Workspace::Editor {
        continuous_editor_view(
            &mut state.editor,
            pane,
            &state.editor_preferences,
            false,
            pane.scroll,
            pane_area.height.saturating_sub(2) as usize,
        )
        .map(|view| view.lines)
        .or_else(|| {
            inactive_editor_render_lines(&mut state.editor, &state.editor_preferences, pane)
        })
        .unwrap_or_else(|| {
            content
                .split('\n')
                .skip(pane.scroll)
                .map(Line::from)
                .collect()
        })
    } else {
        content.lines().skip(pane.scroll).map(Line::from).collect()
    };
    let visual_scroll = if workspace == Workspace::Editor
        && pane.continuous_edit.is_none()
        && !pane.source_key.starts_with("external-text:")
        && state.editor.get_buffer(&pane.source_key).is_some()
    {
        pane.scroll.min(u16::MAX as usize) as u16
    } else {
        0
    };
    f.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((visual_scroll, 0))
            .block(pane_frame(
                number,
                &if workspace == Workspace::Editor {
                    title
                } else {
                    format!("{} · {title}", workspace.pane_title())
                },
                false,
            )),
        pane_area,
    );
}
