//! Shared Outline and Scene Metadata inspector projection and rendering.
//!
//! Field ordering, item details and their visible focus treatment stay together
//! so the linked inspector and Outliner present the same author-facing model.

use super::outline_projection::{outline_rows_for_pane, outline_workspace_items_for_pane};
use super::{
    AppState, OutlineRow, PaneState, WriterApp, calendar_story_time, custom_entity_display_name,
    custom_field_display_value, manuscript_status_label, scene_duration_label,
};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};

pub(super) fn outline_detail_field_count(state: &AppState, pane: &PaneState) -> usize {
    match outline_rows_for_pane(state, pane).get(pane.selected) {
        Some(OutlineRow::Scene(_)) => 13,
        Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => 4,
        Some(OutlineRow::Book(_)) => 6,
        _ => 0,
    }
}

pub(super) fn outline_detail_initial_field(state: &AppState, pane: &PaneState) -> usize {
    match outline_rows_for_pane(state, pane).get(pane.selected) {
        Some(OutlineRow::Scene(_)) => 5,
        Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => 2,
        Some(OutlineRow::Book(_)) => 0,
        _ => 0,
    }
}

pub(super) fn outline_detail_rendered_field(
    state: &AppState,
    pane: &PaneState,
    detail: &str,
) -> usize {
    let labels: &[&str] = match outline_rows_for_pane(state, pane).get(pane.selected) {
        Some(OutlineRow::Scene(_)) => &[
            "Scene:",
            "Status:",
            "Words:",
            "POV:",
            "Locations:",
            "Synopsis:",
            "Purpose:",
            "Goal:",
            "Outcome:",
            "Characters:",
            "Plots:",
            "Chronology:",
            "Custom metadata:",
        ],
        Some(OutlineRow::Section { .. }) => &[
            "Section:",
            "Planned words:",
            "Synopsis:",
            "Custom metadata:",
        ],
        Some(OutlineRow::Chapter { .. }) => &[
            "Chapter:",
            "Planned words:",
            "Synopsis:",
            "Custom metadata:",
        ],
        Some(OutlineRow::Book(_)) => &[
            "Title:",
            "Author:",
            "Genre:",
            "Planned words:",
            "Quick Compile format:",
            "Custom metadata:",
        ],
        _ => return pane.outline_detail_field,
    };
    let Some(label) = labels.get(pane.outline_detail_field) else {
        return pane.outline_detail_field;
    };
    detail
        .lines()
        .position(|line| line.starts_with(label))
        .unwrap_or(pane.outline_detail_field)
}

pub(super) fn selected_outline_detail_for_pane(state: &AppState, pane: &PaneState) -> String {
    let selected = pane.selected;
    let rows = outline_rows_for_pane(state, pane);
    let Some(row) = rows.get(selected) else {
        return "No outline item selected".into();
    };
    let OutlineRow::Scene(id) = row else {
        let heading = match row {
            OutlineRow::Section { id, title, .. } | OutlineRow::Chapter { id, title, .. } => state
                .app
                .list_structural_nodes()
                .ok()
                .and_then(|nodes| nodes.into_iter().find(|node| node.id == *id))
                .map(|node| {
                    let synopsis = if node.synopsis.trim().is_empty() {
                        "—".to_owned()
                    } else {
                        node.synopsis.trim_end().to_owned()
                    };
                    let owner = if node.kind == "section" {
                        story_core::CustomFieldOwner::Section(node.id)
                    } else {
                        story_core::CustomFieldOwner::Chapter(node.id)
                    };
                    let custom_metadata = outline_item_custom_metadata_summary(state, owner);
                    format!(
                        "{}: {}\nPlanned words: {}\nSynopsis:\n{}\nCustom metadata: {} · Enter to edit\nLeft collapses · Right expands · Enter opens item",
                        if node.kind == "section" {
                            "Section"
                        } else {
                            "Chapter"
                        },
                        title,
                        word_budget_label(
                            &state.app,
                            if node.kind == "section" {
                                story_core::WordBudgetOwner::Section(node.id)
                            } else {
                                story_core::WordBudgetOwner::Chapter(node.id)
                            },
                        ),
                        synopsis,
                        custom_metadata
                    )
                }),
            OutlineRow::Book(id) => {
                let project = state.app.get_project().ok();
                let title = project.as_ref().map_or("Book", |project| project.title.as_str());
                let author = project.as_ref().map_or("", |project| project.author.as_str());
                let genre = project.as_ref().map_or("", |project| project.genre.as_str());
                let has_children = rows
                    .iter()
                    .any(|candidate| !matches!(candidate, OutlineRow::Book(_)));
                let guidance = if has_children {
                    "Outline menu · New Section/Chapter/Scene creates directly under Book.\nMove To… · relocate a selected item to Book root.\nLeft collapses Book · Right expands it.".to_owned()
                } else {
                    "No outline items yet.\nOutline menu · New Section/Chapter/Scene creates directly under Book.\nLeft collapses Book · Right expands it.".to_owned()
                };
                let planned_words =
                    word_budget_label(&state.app, story_core::WordBudgetOwner::Book(*id));
                let quick_compile_format = state
                    .app
                    .get_project_setting("quick_compile_format")
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| "epub".into());
                let custom_metadata = outline_item_custom_metadata_summary(
                    state,
                    story_core::CustomFieldOwner::Book(*id),
                );
                Some(format!(
                    "Title: {title} · Enter edits\nAuthor: {} · Enter edits\nGenre: {} · Enter edits\nPlanned words: {planned_words} · Enter to edit\nQuick Compile format: {quick_compile_format} · Enter to edit\nCustom metadata: {custom_metadata} · Enter to edit\n{guidance}",
                    if author.is_empty() { "Not set" } else { author },
                    if genre.is_empty() { "Not set" } else { genre }
                ))
            }
            _ => None,
        };
        return heading.unwrap_or_else(|| {
            format!(
                "{}\n\nEnter opens this item in the manuscript. Use the Outline menu to edit or organise it.",
                outline_workspace_items_for_pane(state, pane)
                    .get(selected)
                    .map(String::as_str)
                    .unwrap_or("Selected outline item")
            )
        });
    };
    let Ok(scene) = state.app.get_scene_metadata(*id) else {
        return "The selected scene is no longer available".into();
    };
    let words = state
        .scene_projection
        .scenes()
        .iter()
        .find(|(scene, _, _, _)| scene == id)
        .map(|(_, _, _, words)| state.displayed_scene_words(*id, *words))
        .unwrap_or_default();
    let included = state.app.scene_is_included(*id).unwrap_or(false);
    let statuses = state.app.list_manuscript_statuses().unwrap_or_default();
    let target_words = word_budget_label(&state.app, story_core::WordBudgetOwner::Scene(*id));
    let pov = scene
        .pov_character
        .map(|character| custom_entity_display_name(state, "character", &character.to_string()))
        .unwrap_or_else(|| "—".into());
    let start_location = scene
        .start_location
        .map(|location| custom_entity_display_name(state, "location", &location.to_string()))
        .unwrap_or_else(|| "—".into());
    let end_location = scene
        .end_location
        .map(|location| custom_entity_display_name(state, "location", &location.to_string()))
        .unwrap_or_else(|| "—".into());
    let custom_fields = state
        .app
        .scene_custom_field_values(*id)
        .map(|fields| {
            fields
                .into_iter()
                .map(|(definition, value)| {
                    format!(
                        "{}: {}",
                        definition.name,
                        custom_field_display_value(state, &definition, value)
                    )
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_else(|error| vec![format!("Custom metadata unavailable: {error}")]);
    let value = |text: &str| {
        if text.trim().is_empty() {
            "—".to_owned()
        } else {
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        }
    };
    let synopsis = if scene.synopsis.trim().is_empty() {
        "—".to_owned()
    } else {
        let mut lines = scene.synopsis.trim_end().split('\n');
        let first = lines.next().unwrap_or_default();
        let continuation = lines
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("          {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        if continuation.is_empty() {
            first.to_owned()
        } else {
            format!("{first}\n{continuation}")
        }
    };
    format!(
        "Scene: {}\nStatus: {} · {}\nWords: {} / {} planned\nPOV: {}\nLocations: {} → {}\nSynopsis: {}\nPurpose: {}\nGoal: {}\nOutcome: {}\nCharacters: {}\nPlots: {}\nChronology: {} → {} · duration {}\nCustom metadata: {}\nEnter opens prose · Tab focuses fields · Enter edits the selected field",
        scene.title,
        manuscript_status_label(scene.status, &statuses),
        if included { "Included" } else { "Excluded" },
        words,
        target_words,
        pov,
        start_location,
        end_location,
        synopsis,
        value(&scene.purpose),
        value(&scene.goal),
        value(&scene.outcome),
        state
            .app
            .scene_character_analytics(*id)
            .map(|items| {
                items
                    .into_iter()
                    .map(|(_, name, role)| format!("{name} ({role})"))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default(),
        state
            .app
            .scene_plotline_links(*id)
            .and_then(|items| {
                let plots = state.app.list_plotlines()?;
                Ok(items
                    .into_iter()
                    .filter_map(|link| {
                        plots
                            .iter()
                            .find(|plot| plot.id == link.plotline_id)
                            .map(|plot| plot.name.clone())
                    })
                    .collect::<Vec<_>>()
                    .join(", "))
            })
            .unwrap_or_default(),
        calendar_story_time(&state.app, scene.start_time),
        calendar_story_time(&state.app, scene.end_time),
        scene_duration_label(&scene),
        if custom_fields.is_empty() {
            "—".into()
        } else {
            custom_fields.join(" · ")
        },
    )
}

fn outline_item_custom_metadata_summary(
    state: &AppState,
    owner: story_core::CustomFieldOwner,
) -> String {
    let Ok(fields) = state.app.custom_field_values_for_owner(owner) else {
        return "unavailable".into();
    };
    if fields.is_empty() {
        return "none yet".into();
    }
    fields
        .into_iter()
        .map(|(definition, value)| {
            format!(
                "{}: {}",
                definition.name,
                custom_field_display_value(state, &definition, value)
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

fn word_budget_label(app: &WriterApp, owner: story_core::WordBudgetOwner) -> String {
    app.word_budget_allocation(owner)
        .map(
            |allocation| match (allocation.target_words, allocation.mode) {
                (Some(words), story_core::WordBudgetMode::Manual) => format!("{words} · manual"),
                (Some(words), story_core::WordBudgetMode::Calculated) => {
                    format!("{words} · calculated")
                }
                _ => "— · unallocated".into(),
            },
        )
        .unwrap_or_else(|_| "— · unallocated".into())
}

pub(super) fn draw_selected_outline_item_panel(
    frame: &mut ratatui::Frame<'_>,
    state: &AppState,
    pane: &PaneState,
    area: Rect,
) {
    let detail = selected_outline_detail_for_pane(state, pane);
    let rendered_field = outline_detail_rendered_field(state, pane, &detail);
    let detail_lines = detail
        .lines()
        .enumerate()
        .map(|(index, line)| {
            if pane.outline_detail_focused && index == rendered_field {
                Line::styled(
                    format!("› {line}"),
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Line::from(format!("  {line}"))
            }
        })
        .collect::<Vec<_>>();
    let detail_visible_lines = area.height.saturating_sub(2) as usize;
    let detail_scroll = if pane.outline_detail_focused && detail_visible_lines > 0 {
        rendered_field
            .saturating_add(1)
            .saturating_sub(detail_visible_lines)
    } else {
        0
    };
    frame.render_widget(
        Paragraph::new(Text::from(detail_lines))
            .wrap(Wrap { trim: false })
            .scroll((detail_scroll as u16, 0))
            .block(
                Block::default()
                    .title(if pane.outline_detail_focused {
                        if pane.source_key == "workspace:scene-metadata-linked" {
                            "Scene Metadata · ↑/↓ choose · Enter edit · Tab next field"
                        } else {
                            "Selected Outline Item · ↑/↓ choose · Enter edit · Tab outline"
                        }
                    } else {
                        if pane.source_key == "workspace:scene-metadata-linked" {
                            "Scene Metadata · Tab to focus fields"
                        } else {
                            "Selected Outline Item · Tab to focus fields"
                        }
                    })
                    .borders(Borders::TOP),
            ),
        area,
    );
}
