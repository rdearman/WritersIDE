//! Character dossier, scene association and relationship-matrix projections.
//!
//! This module renders and indexes existing character entities; persistence and
//! mutation continue through the existing application services.

use super::{
    AppState, CHARACTER_PROFILE_FIELD_LABELS, PaneState, WriterApp, custom_field_display_value,
    pane_frame,
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};
use std::collections::{BTreeMap, BTreeSet};
use story_core::SceneId;
use unicode_width::UnicodeWidthStr;

pub(super) fn format_character_reference(character: &story_core::Character) -> String {
    let mut lines = vec![format!("# {}", character.full_name)];
    if character.preferred_name != character.full_name {
        lines.push(format!("Preferred name: {}", character.preferred_name));
    }
    if !character.aliases.is_empty() {
        lines.push(format!("Aliases: {}", character.aliases.join(", ")));
    }
    for (label, value) in [
        ("Status", character.status.as_str()),
        ("Description", character.description.as_str()),
        ("Background", character.background.as_str()),
        ("Goals", character.goals.as_str()),
        ("Motivations", character.motivations.as_str()),
        ("Secrets", character.secrets.as_str()),
        ("Internal conflict", character.internal_conflict.as_str()),
        ("External conflict", character.external_conflict.as_str()),
    ] {
        if !value.trim().is_empty() {
            lines.push(format!("\n## {label}\n{value}"));
        }
    }
    lines.join("\n")
}

pub(super) fn character_matrix_rows(s: &AppState) -> Vec<String> {
    let characters = s.app.list_characters().unwrap_or_default();
    if characters.is_empty() {
        return vec!["No characters yet · Characters menu → New Character adds the cast".into()];
    }
    std::iter::once(format!(
        "Relationship Matrix · {} characters · source rows, target columns",
        characters.len()
    ))
    .chain(characters.into_iter().map(|character| character.name))
    .collect()
}

fn truncate_cell(value: &str, max: usize) -> String {
    let mut chars = value.chars();
    let clipped = chars.by_ref().take(max).collect::<String>();
    if chars.next().is_some() {
        format!(
            "{}…",
            clipped
                .chars()
                .take(max.saturating_sub(1))
                .collect::<String>()
        )
    } else {
        clipped
    }
}

pub(super) fn draw_character_relationship_matrix(
    f: &mut ratatui::Frame<'_>,
    area: Rect,
    s: &AppState,
) {
    let focused_id = s.pane_states.focused_id();
    let selected = s
        .focused_registered_pane()
        .filter(|pane| pane.source_key == "workspace:character-matrix")
        .map_or(s.selected, |pane| pane.selected);
    let number = s
        .pane_layout
        .as_ref()
        .and_then(|layout| layout.number(focused_id))
        .unwrap_or(1);
    draw_character_relationship_matrix_for_pane(f, area, s, selected, number, true);
}

pub(super) fn draw_character_relationship_matrix_for_pane(
    f: &mut ratatui::Frame<'_>,
    area: Rect,
    s: &AppState,
    selected: usize,
    pane_number: u8,
    focused: bool,
) {
    let characters = s.app.list_characters().unwrap_or_default();
    let block = pane_frame(
        pane_number,
        "Relationship Matrix · ↑/↓ source · ←/→ target · Enter details · Esc profiles",
        focused,
    );
    let inner = block.inner(area);
    f.render_widget(block, area);
    if characters.is_empty() {
        f.render_widget(
            Paragraph::new("No characters yet · choose New Character from the Characters menu."),
            inner,
        );
        return;
    }
    let n = characters.len();
    let selected = selected.min(n.saturating_mul(n).saturating_sub(1));
    let selected_source = selected / n;
    let selected_target = selected % n;
    let label_width = 15usize;
    let cell_width = 8usize;
    let visible = ((inner.width as usize).saturating_sub(label_width + 1) / cell_width).max(1);
    let start = selected_target
        .saturating_sub(visible / 2)
        .min(n.saturating_sub(visible));
    let end = (start + visible).min(n);
    let mut header_spans = vec![Span::styled(
        format!("{:>label_width$} │", "Source / target"),
        Style::default().add_modifier(Modifier::BOLD),
    )];
    for target in &characters[start..end] {
        header_spans.push(Span::styled(
            format!(
                "{:^cell_width$}",
                truncate_cell(&target.name, cell_width - 1)
            ),
            Style::default().add_modifier(Modifier::BOLD),
        ));
    }
    let header = Rect { height: 1, ..inner };
    f.render_widget(Paragraph::new(Line::from(header_spans)), header);
    let rows_area = Rect {
        y: inner.y.saturating_add(1),
        height: inner.height.saturating_sub(1),
        ..inner
    };
    let first_visible_source =
        selected_source.saturating_sub(rows_area.height.saturating_sub(1) as usize);
    let last_visible_source = first_visible_source
        .saturating_add(rows_area.height as usize)
        .min(n);
    let mut lines = Vec::with_capacity(last_visible_source.saturating_sub(first_visible_source));
    for (source_index, source) in characters
        .iter()
        .enumerate()
        .take(last_visible_source)
        .skip(first_visible_source)
    {
        let mut spans = vec![Span::styled(
            format!(
                "{:>label_width$} │",
                truncate_cell(&source.name, label_width)
            ),
            if source_index == selected_source {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            },
        )];
        let related_targets = s
            .app
            .character_relationships(source.id)
            .unwrap_or_default()
            .into_iter()
            .map(|item| item.target_character_id)
            .collect::<BTreeSet<_>>();
        for (target_index, target) in characters.iter().enumerate().take(end).skip(start) {
            let value = if source.id == target.id {
                "N/A"
            } else if related_targets.contains(&target.id) {
                "●"
            } else {
                "·"
            };
            let style = if source_index == selected_source && target_index == selected_target {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if source.id == target.id {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default()
            };
            spans.push(Span::styled(format!("{:^cell_width$}", value), style));
        }
        lines.push(Line::from(spans));
    }
    f.render_widget(Paragraph::new(lines), rows_area);
}

pub(super) fn character_relationship_pair_at(
    app: &WriterApp,
    selected: usize,
) -> Result<Option<(story_core::CharacterId, story_core::CharacterId)>, Box<dyn std::error::Error>>
{
    let characters = app.list_characters()?;
    let Some((source, target)) = relationship_matrix_pair_indices(characters.len(), selected)
    else {
        return Ok(None);
    };
    Ok(Some((characters[source].id, characters[target].id)))
}

pub(super) fn relationship_matrix_pair_indices(
    character_count: usize,
    selected: usize,
) -> Option<(usize, usize)> {
    if character_count == 0 || selected >= character_count.checked_mul(character_count)? {
        return None;
    }
    Some((selected / character_count, selected % character_count))
}

pub(super) fn character_workspace_profile_selection(s: &AppState) -> usize {
    let characters = s.app.list_characters().unwrap_or_default();
    let Some(pane) = s.focused_registered_pane() else {
        return 0;
    };
    let selected_id = if pane.source_key == "workspace:character-matrix" {
        let source_index = s.selected / characters.len().max(1);
        characters.get(source_index).map(|character| character.id)
    } else if let Some(id) = pane
        .source_key
        .strip_prefix("workspace:character-scenes:")
        .and_then(|value| value.parse::<uuid::Uuid>().ok())
    {
        Some(story_core::CharacterId(id))
    } else {
        character_workspace_selected_id(s, pane, s.selected)
    };
    selected_id
        .and_then(|id| character_workspace_row_for_id(s, pane, id))
        .unwrap_or(0)
}

pub(super) fn empty_character_relationship(
    source: story_core::CharacterId,
    target: story_core::CharacterId,
) -> story_core::CharacterRelationship {
    story_core::CharacterRelationship {
        source_character_id: source,
        target_character_id: target,
        public_relationship: String::new(),
        private_attitude: String::new(),
        hidden_agenda: String::new(),
        leverage: String::new(),
        trust: None,
        notes: String::new(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct CharacterWorkspaceRow {
    pub(super) character: Option<story_core::CharacterId>,
    pub(super) group_key: Option<String>,
    pub(super) text: String,
}

pub(super) fn character_workspace_rows_for_pane(
    s: &AppState,
    pane: &PaneState,
) -> Vec<CharacterWorkspaceRow> {
    let characters = s.app.list_characters().unwrap_or_default();
    if characters.is_empty() {
        return vec![CharacterWorkspaceRow {
            character: None,
            group_key: None,
            text: "No characters yet · Characters menu → New Character adds a cast member".into(),
        }];
    }
    let query = pane.character_search_query.trim().to_lowercase();
    let matching_ids = if query.is_empty() {
        None
    } else {
        s.app
            .search_character_ids(&query)
            .ok()
            .map(|ids| ids.into_iter().collect::<BTreeSet<_>>())
    };
    let characters = characters
        .into_iter()
        .filter(|summary| {
            matching_ids
                .as_ref()
                .is_none_or(|ids| ids.contains(&summary.id))
        })
        .collect::<Vec<_>>();
    let grouping = pane.character_group_by.as_str();
    if grouping == "alphabetical" {
        return characters
            .into_iter()
            .map(|character| CharacterWorkspaceRow {
                character: Some(character.id),
                group_key: None,
                text: format!(
                    "{} · {} · {} associated scene(s)",
                    character.name,
                    character_role_name(&character.role),
                    character.scene_count
                ),
            })
            .collect();
    }

    let custom_field = grouping
        .strip_prefix("field:")
        .and_then(|id| id.parse::<uuid::Uuid>().ok())
        .map(story_core::FieldId);
    let custom_values = custom_field
        .and_then(|field| s.app.character_categorical_values_for_field(field).ok())
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    let plotlines = s
        .app
        .list_plotlines()
        .unwrap_or_default()
        .into_iter()
        .map(|plotline| (plotline.id, plotline.name))
        .collect::<BTreeMap<_, _>>();
    let mut groups = BTreeMap::<String, Vec<story_storage::CharacterSummary>>::new();
    for summary in characters {
        let key = if custom_field.is_some() {
            custom_values
                .get(&summary.id)
                .filter(|value| !value.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| "Unassigned".into())
        } else if grouping == "plotline" {
            summary
                .primary_plotline_id
                .and_then(|plotline| plotlines.get(&plotline).cloned())
                .unwrap_or_else(|| "Unassigned".into())
        } else {
            match summary.role.as_str() {
                "major" => "Major".into(),
                "walk_on" => "Walk-on".into(),
                "supporting" => "Supporting".into(),
                role if !role.trim().is_empty() => role.to_owned(),
                _ => "Unassigned".into(),
            }
        };
        groups.entry(key).or_default().push(summary);
    }
    let mut entries = Vec::new();
    let mut keys = groups.keys().cloned().collect::<Vec<_>>();
    if grouping == "role" {
        let order = ["Major", "Supporting", "Walk-on", "Unassigned"];
        keys.sort_by_key(|key| {
            order
                .iter()
                .position(|value| *value == key)
                .unwrap_or(order.len())
        });
    }
    for key in keys {
        let Some(mut members) = groups.remove(&key) else {
            continue;
        };
        members.sort_by_key(|character| character.name.to_lowercase());
        let collapsed = pane.character_collapsed_groups.contains(&key);
        entries.push(CharacterWorkspaceRow {
            character: None,
            group_key: Some(key.clone()),
            text: format!(
                "{} {} ({})",
                if collapsed { "▸" } else { "▾" },
                key,
                members.len()
            ),
        });
        if !collapsed {
            entries.extend(members.into_iter().map(|character| CharacterWorkspaceRow {
                text: format!(
                    "  {} · {} associated scene(s)",
                    character.name, character.scene_count
                ),
                character: Some(character.id),
                group_key: None,
            }));
        }
    }
    if entries.is_empty() {
        entries.push(CharacterWorkspaceRow {
            character: None,
            group_key: None,
            text: "No characters match · clear Find Characters to show the cast".into(),
        });
    }
    entries
}

pub(super) fn character_workspace_rows(s: &AppState) -> Vec<String> {
    let pane = s.focused_registered_pane();
    pane.map(|pane| character_workspace_rows_for_pane(s, pane))
        .unwrap_or_default()
        .into_iter()
        .map(|row| row.text)
        .collect()
}

pub(super) fn character_workspace_selected_id(
    s: &AppState,
    pane: &PaneState,
    row_index: usize,
) -> Option<story_core::CharacterId> {
    character_workspace_rows_for_pane(s, pane)
        .get(row_index)
        .and_then(|row| row.character)
}

pub(super) fn character_workspace_row_for_id(
    s: &AppState,
    pane: &PaneState,
    id: story_core::CharacterId,
) -> Option<usize> {
    character_workspace_rows_for_pane(s, pane)
        .iter()
        .position(|row| row.character == Some(id))
}

pub(super) fn character_scene_rows(s: &AppState) -> Vec<String> {
    s.focused_registered_pane()
        .map(|pane| character_scene_rows_for_pane(s, pane))
        .unwrap_or_else(|| vec!["Character identity is unavailable".into()])
}

pub(super) fn character_scene_rows_for_pane(s: &AppState, pane: &PaneState) -> Vec<String> {
    let id = pane
        .source_key
        .strip_prefix("workspace:character-scenes:")
        .and_then(|value| value.parse::<uuid::Uuid>().ok())
        .map(story_core::CharacterId);
    let Some(character) = id else {
        return vec!["Character identity is unavailable".into()];
    };
    let rows = s
        .app
        .list_scenes(false)
        .unwrap_or_default()
        .into_iter()
        .filter(|scene| {
            s.app
                .scene_character_analytics(scene.scene.id)
                .unwrap_or_default()
                .iter()
                .any(|(id, _, _)| id == &character.to_string())
        })
        .map(|scene| {
            format!(
                "{} · {} words · {}",
                scene.scene.title,
                scene.actual_words,
                scene.scene.status.as_str()
            )
        })
        .collect::<Vec<_>>();
    if rows.is_empty() {
        vec!["No associated scenes · use Outline to associate this character with a scene".into()]
    } else {
        rows
    }
}

fn character_role_label(id: &story_core::CharacterId, app: &WriterApp) -> String {
    app.get_character(*id)
        .map(|character| character_role_name(&character.role).to_owned())
        .unwrap_or_else(|_| "Supporting".into())
}

pub(super) fn character_role_name(role: &str) -> &'static str {
    match role {
        "major" => "Major",
        "walk_on" => "Walk-on",
        "supporting" => "Supporting",
        _ => "Unassigned",
    }
}

pub(super) fn character_workspace_detail(s: &AppState, selected: usize) -> String {
    let pane = s.focused_registered_pane();
    pane.map(|pane| {
        character_workspace_detail_for_pane(
            s,
            pane,
            selected,
            pane.outline_detail_focused,
            pane.outline_detail_field,
            true,
        )
    })
    .unwrap_or_else(|| "Characters workspace is unavailable".into())
}

pub(super) fn character_workspace_detail_for_pane(
    s: &AppState,
    pane: &PaneState,
    selected: usize,
    focused: bool,
    selected_field: usize,
    show_custom_values: bool,
) -> String {
    let character_id = character_workspace_selected_id(s, pane, selected);
    let Some(character_id) = character_id else {
        return "Characters\n\nOpen the Characters menu and choose New Character to add a cast member. Select a name, then press Tab to edit the profile.".into();
    };
    let Ok(character) = s.app.get_character(character_id) else {
        return "The selected character is no longer available.".into();
    };
    let plotline = character
        .primary_plotline_id
        .and_then(|id| {
            s.app
                .list_plotlines()
                .ok()?
                .into_iter()
                .find(|item| item.id == id)
                .map(|item| item.name)
        })
        .unwrap_or_else(|| "None".into());
    let relations = s
        .app
        .character_relationships(character.id)
        .unwrap_or_default();
    let scenes = s
        .app
        .list_scenes(false)
        .unwrap_or_default()
        .into_iter()
        .filter(|scene| {
            s.app
                .scene_character_analytics(scene.scene.id)
                .unwrap_or_default()
                .iter()
                .any(|(id, _, _)| id == &character.id.to_string())
        })
        .map(|scene| scene.scene.title)
        .collect::<Vec<_>>();
    let gender = s
        .app
        .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character.id))
        .ok()
        .and_then(|fields| {
            fields
                .into_iter()
                .find(|(definition, _)| definition.name.eq_ignore_ascii_case("Gender"))
                .and_then(|(_, value)| match value {
                    Some(story_core::FieldValue::Enum(value)) => {
                        let canonical = match value.to_ascii_lowercase().as_str() {
                            "male" | "man" => "Male",
                            "female" | "woman" => "Female",
                            "other" => "Other",
                            // `Unspecified` was the former default for this
                            // optional field. Treat it as blank in the
                            // author-facing dossier without rewriting data.
                            _ => "",
                        };
                        Some(canonical.to_owned())
                    }
                    _ => None,
                })
        })
        .unwrap_or_default();
    let field = |index: usize, label: &str, value: &str| {
        format!(
            "{}{}: {}",
            if focused && index == selected_field {
                "› "
            } else {
                "  "
            },
            label,
            value
        )
    };
    let custom_fields = s
        .app
        .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character.id))
        .map(|fields| {
            fields
                .iter()
                .filter_map(|(definition, value)| {
                    // Gender already has its own dossier row. Keeping unset
                    // shared fields in this one-line summary made project
                    // metadata unreadable in narrow, multi-pane layouts.
                    if definition.name.eq_ignore_ascii_case("gender") {
                        return None;
                    }
                    let display = custom_field_display_value(s, definition, value.clone());
                    if matches!(display.as_str(), "(not set)" | "(empty)") {
                        return None;
                    }
                    Some(format!("{}={display}", definition.name))
                })
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .unwrap_or_else(|_| "Unavailable".to_owned());
    let associated_scenes = if scenes.is_empty() {
        "None".into()
    } else {
        scenes.join(", ")
    };
    [
        format!(
            "{} · {}",
            character.preferred_name,
            character_role_label(&character.id, &s.app)
        ),
        String::new(),
        "Profile · Tab to focus fields · ↑/↓ select · Enter edit · Esc return".into(),
        field(0, "Full name", &character.full_name),
        field(1, "Preferred name", &character.preferred_name),
        field(2, "Gender", if gender.is_empty() { "—" } else { &gender }),
        field(
            3,
            "Role",
            character_role_label(&character.id, &s.app).as_str()
        ),
        field(
            4,
            "Custom metadata",
            if show_custom_values {
                &custom_fields
            } else {
                "Enter to view or edit"
            },
        ),
        field(
            5,
            "Aliases / nicknames",
            if character.aliases.is_empty() {
                "—".into()
            } else {
                character.aliases.join(" · ")
            }
            .as_str(),
        ),
        field(6, "Public mask", empty_as_dash(&character.public_mask)),
        field(7, "Goals", empty_as_dash(&character.goals)),
        field(8, "Motivations", empty_as_dash(&character.motivations)),
        field(
            9,
            "Vulnerability / leverage",
            empty_as_dash(&character.vulnerability)
        ),
        field(
            10,
            "Moral boundary",
            empty_as_dash(&character.moral_boundary)
        ),
        field(11, "Primary plotline", &plotline),
        field(
            12,
            "Physical description",
            empty_as_dash(&character.description)
        ),
        field(13, "Background", empty_as_dash(&character.background)),
        field(14, "Secrets", empty_as_dash(&character.secrets)),
        field(
            15,
            "Internal conflict",
            empty_as_dash(&character.internal_conflict)
        ),
        field(
            16,
            "External conflict",
            empty_as_dash(&character.external_conflict)
        ),
        field(17, "Notes", empty_as_dash(&character.notes)),
        format!("{} directional relationship(s)", relations.len()),
        format!("Associated scenes: {associated_scenes}"),
        "Characters menu: New Character · Edit Selected Character · Character Relationship Matrix · Browse Scenes".into(),
    ]
    .join("\n")
}

fn empty_as_dash(value: &str) -> &str {
    if value.trim().is_empty() {
        "—"
    } else {
        value
    }
}

pub(super) fn character_relationship_detail(s: &AppState, selected: usize) -> String {
    let Some((source, target)) = character_relationship_pair_at(&s.app, selected)
        .ok()
        .flatten()
    else {
        return "Select a matrix cell to inspect or create a directional relationship.".into();
    };
    let characters = s.app.list_characters().unwrap_or_default();
    let name = |id| {
        characters
            .iter()
            .find(|item| item.id == id)
            .map_or("Unknown", |item| item.name.as_str())
    };
    if source == target {
        return format!(
            "{} → {}\n\nNot applicable · the matrix diagonal does not represent a relationship.",
            name(source),
            name(target)
        );
    }
    let relation = s
        .app
        .character_relationships(source)
        .unwrap_or_default()
        .into_iter()
        .find(|item| item.target_character_id == target);
    let reciprocal = s
        .app
        .character_relationships(target)
        .unwrap_or_default()
        .into_iter()
        .find(|item| item.target_character_id == source);
    let relation = relation.unwrap_or_else(|| empty_character_relationship(source, target));
    let pane = s.focused_registered_pane();
    let focused = pane.is_some_and(|pane| pane.outline_detail_focused);
    let selected_field = pane.map_or(0, |pane| pane.outline_detail_field);
    let field = |index: usize, label: &str, value: &str| {
        format!(
            "{}{}: {}",
            if focused && index == selected_field {
                "› "
            } else {
                "  "
            },
            label,
            value
        )
    };
    let detail = format!(
        "{}\n{}\n{}\n{}\n{}\n{}\n\nDirection: source → target. Public relationship is how they appear to others; attitude and agenda belong to the source; leverage is influence the source holds over the target. Trust is the source's perceived trust in the target (blank = unrated, 0 = no trust, 5 = complete trust). The reverse direction is independent.\n\nTab focuses fields · ↑/↓ select · Enter edits · Esc returns to matrix",
        field(
            0,
            "Public relationship",
            empty_as_dash(&relation.public_relationship)
        ),
        field(
            1,
            "Private attitude",
            empty_as_dash(&relation.private_attitude)
        ),
        field(2, "Hidden agenda", empty_as_dash(&relation.hidden_agenda)),
        field(3, "Leverage", empty_as_dash(&relation.leverage)),
        field(
            4,
            "Trust (0–5)",
            &relation.trust.map_or("—".into(), |value| value.to_string())
        ),
        field(5, "Notes", empty_as_dash(&relation.notes)),
    );
    format!(
        "{} → {}\n\n{}\n\nReciprocal perspective ({} → {})\n{}\n\nCharacters menu → Edit Selected Relationship. Delete removes only this direction.",
        name(source),
        name(target),
        detail,
        name(target),
        name(source),
        reciprocal.map_or("No reverse relationship recorded".into(), |item| format!(
            "Public: {} · Attitude: {} · Agenda: {} · Trust: {}",
            empty_as_dash(&item.public_relationship),
            empty_as_dash(&item.private_attitude),
            empty_as_dash(&item.hidden_agenda),
            item.trust.map_or("—".into(), |value| value.to_string())
        ))
    )
}

pub(super) fn character_reference_text(app: &WriterApp, scene: Option<SceneId>) -> String {
    let Some(scene) = scene else {
        return "Character Reference\n\nOpen or select a manuscript scene. This linked pane follows the active scene; Pin Reference keeps the current cast context.".into();
    };
    let scene_title = app
        .get_scene(scene)
        .map(|row| row.scene.title)
        .unwrap_or_else(|_| "Unavailable scene".into());
    let associations = app.scene_character_analytics(scene).unwrap_or_default();
    if associations.is_empty() {
        return format!(
            "Characters in {scene_title}\n\nNo character associations recorded for this scene."
        );
    }
    let mut lines = vec![format!("Characters in {scene_title}")];
    let mut ids = Vec::new();
    for (id, name, role) in associations {
        let Ok(id) = id.parse::<uuid::Uuid>() else {
            continue;
        };
        let id = story_core::CharacterId(id);
        ids.push(id);
        if let Ok(character) = app.get_character(id) {
            lines.push(format!(
                "\n{} · {} · {}\nObjective: {}\nMotivations: {}\nVulnerability: {}",
                name,
                role,
                character_role_label(&id, app),
                empty_as_dash(&character.goals),
                empty_as_dash(&character.motivations),
                empty_as_dash(&character.vulnerability)
            ));
        }
    }
    for source in &ids {
        for relation in app
            .character_relationships(*source)
            .unwrap_or_default()
            .into_iter()
            // The storage query intentionally returns both incoming and
            // outgoing relationships for a character. This pane walks
            // each scene participant as a source, so keep only that
            // participant's outgoing direction here; otherwise every
            // reciprocal pair is rendered twice.
            .filter(|relation| {
                relation.source_character_id == *source
                    && ids.contains(&relation.target_character_id)
            })
        {
            let source_name = app
                .get_character(relation.source_character_id)
                .map(|item| item.preferred_name)
                .unwrap_or_default();
            let target_name = app
                .get_character(relation.target_character_id)
                .map(|item| item.preferred_name)
                .unwrap_or_default();
            lines.push(format!("\nRelationship · {source_name} → {target_name}\n{} · {} · agenda: {} · leverage: {} · trust: {}", empty_as_dash(&relation.public_relationship), empty_as_dash(&relation.private_attitude), empty_as_dash(&relation.hidden_agenda), empty_as_dash(&relation.leverage), relation.trust.map_or("—".into(), |value| value.to_string())));
        }
    }
    lines.join("\n")
}

pub(super) fn draw_character_workspace_pane(
    frame: &mut ratatui::Frame<'_>,
    state: &AppState,
    pane: &PaneState,
    area: Rect,
    number: u8,
    focused: bool,
) {
    let outer = pane_frame(number, "Characters", focused);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(inner);
    let rows = character_workspace_rows_for_pane(state, pane);
    let items = rows
        .iter()
        .map(|row| ListItem::new(row.text.as_str()))
        .collect::<Vec<_>>();
    let mut selection = ListState::default().with_offset(pane.scroll);
    if !items.is_empty() {
        selection.select(Some(pane.selected.min(items.len() - 1)));
    }
    frame.render_stateful_widget(
        List::new(items)
            .highlight_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("› ")
            .block(Block::default().title("Cast").borders(Borders::ALL)),
        columns[0],
        &mut selection,
    );
    let detail = character_workspace_detail_for_pane(
        state,
        pane,
        pane.selected,
        pane.outline_detail_focused,
        pane.outline_detail_field,
        true,
    );
    let detail_block = Block::default()
        .title("Character profile")
        .borders(Borders::ALL);
    let detail_inner = detail_block.inner(columns[1]);
    let detail_scroll = character_profile_scroll_offset(
        &detail,
        pane.outline_detail_field,
        detail_inner.height as usize,
        detail_inner.width,
    );
    frame.render_widget(
        Paragraph::new(detail)
            .wrap(Wrap { trim: false })
            .scroll((detail_scroll, 0))
            .block(detail_block),
        columns[1],
    );
}

pub(super) fn character_profile_scroll_offset(
    detail: &str,
    selected_field: usize,
    visible_lines: usize,
    width: u16,
) -> u16 {
    let Some(label) = CHARACTER_PROFILE_FIELD_LABELS.get(selected_field) else {
        return 0;
    };
    let lines = detail.lines().collect::<Vec<_>>();
    let Some(target) = lines
        .iter()
        .rposition(|line| line.trim_start_matches(['›', ' ']).starts_with(label))
    else {
        return 0;
    };
    let line_width = usize::from(width.max(1));
    let preceding_rows = lines[..target]
        .iter()
        .map(|line| UnicodeWidthStr::width(*line).max(1).div_ceil(line_width))
        .sum::<usize>();
    let selected_rows = UnicodeWidthStr::width(lines[target])
        .max(1)
        .div_ceil(line_width);
    preceding_rows
        .saturating_add(selected_rows)
        .saturating_sub(visible_lines)
        .min(u16::MAX as usize) as u16
}

pub(super) fn draw_character_scenes_pane(
    frame: &mut ratatui::Frame<'_>,
    state: &AppState,
    pane: &PaneState,
    area: Rect,
    number: u8,
) {
    let rows = character_scene_rows_for_pane(state, pane);
    let items = rows.iter().map(|row| ListItem::new(row.as_str()));
    let mut selection = ListState::default().with_offset(pane.scroll);
    if !rows.is_empty() {
        selection.select(Some(pane.selected.min(rows.len() - 1)));
    }
    let outer = pane_frame(number, &pane.title, false);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);
    frame.render_stateful_widget(
        List::new(items)
            .highlight_symbol("› ")
            .highlight_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .title("Associated Scenes")
                    .borders(Borders::ALL),
            ),
        inner,
        &mut selection,
    );
}
