//! Rendering and discovery projections for the keybinding manager.
//!
//! Shortcut mutation and conflict validation live in `keybinding_dialog`; this
//! module renders the same command/keymap data used by the application.

#[cfg(test)]
use crate::command_registry::command_registry;
use crate::command_registry::{
    MENU_CATEGORIES, MENU_CATEGORY_COMMAND_IDS, MENU_COMMON_COMMANDS, command_by_id,
};
use crate::diagnostics;
use crate::key_sequence::{format_key_event, format_key_sequence};
use crate::keybinding_dialog::{keybinding_manager_commands, keybinding_manager_group};
use crate::keymap::{KEYBINDING_CONTEXTS, effective_editor_keymap_profile};
use crate::{
    AppState, CommandSpec, KeybindingManagerState, effective_command_shortcuts,
    truncate_display_cells,
};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
};

#[cfg(test)]
pub(super) fn command_menu_route(state: &AppState, command: CommandSpec) -> Option<String> {
    let registry = command_registry();
    command_menu_route_with_registry(state, command, &registry)
}

fn command_menu_route_with_registry(
    state: &AppState,
    command: CommandSpec,
    registry: &[CommandSpec],
) -> Option<String> {
    let routes = MENU_COMMON_COMMANDS
        .iter()
        .enumerate()
        .filter(|(_, ids)| ids.contains(&command.id))
        .map(|(menu_index, ids)| {
            let menu_shortcut = registry
                .iter()
                .find(|candidate| candidate.id == MENU_CATEGORY_COMMAND_IDS[menu_index])
                .copied()
                .and_then(|menu| effective_command_shortcuts(state, menu).into_iter().next())
                .map(|shortcut| format!("{shortcut}, "))
                .unwrap_or_default();
            let unique_mnemonic = command.mnemonic.filter(|mnemonic| {
                ids.iter()
                    .filter_map(|id| {
                        registry
                            .iter()
                            .find(|candidate| candidate.id == *id)
                            .copied()
                    })
                    .filter(|sibling| {
                        sibling
                            .mnemonic
                            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(mnemonic))
                    })
                    .count()
                    == 1
            });
            let suffix = unique_mnemonic.map_or_else(
                || "select with arrows, then Enter".to_owned(),
                |mnemonic| mnemonic.to_ascii_lowercase().to_string(),
            );
            format!(
                "{} · {}{}",
                MENU_CATEGORIES[menu_index], menu_shortcut, suffix
            )
        })
        .collect::<Vec<_>>();
    match routes.as_slice() {
        [] => None,
        [route] => Some(format!("Menu route: {route}")),
        _ => Some(format!("Menu routes: {}", routes.join(" / "))),
    }
}

pub(super) fn draw_keybinding_manager_overlay(f: &mut Frame<'_>, s: &AppState) {
    let Some(manager) = s.keybinding_interaction.manager() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.min(100);
    let height = area.height.min(28);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let context = KEYBINDING_CONTEXTS[manager.context_index];
    let scope = if manager.user_scope {
        "User"
    } else {
        "Project"
    };
    let profile = effective_editor_keymap_profile(s.app.project_root());
    let block = Block::default()
        .title(format!(
            " Keybinding Manager · {scope} · {context} · {profile:?} · / filter · Esc close "
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let commands = keybinding_manager_commands(manager);
    let mut items = Vec::new();
    let mut selected_row = None;
    let mut previous_group = None;
    if commands.is_empty() {
        items.push(ListItem::new("No commands match the filter"));
    } else {
        for (command_index, command) in commands.iter().enumerate() {
            let group = keybinding_manager_group(command);
            if previous_group != Some(group) {
                items.push(
                    ListItem::new(format!("── {group} ──")).style(Style::default().fg(Color::Gray)),
                );
                previous_group = Some(group);
            }
            if command_index == manager.selected {
                selected_row = Some(items.len());
            }
            let binding = if context == "global" {
                effective_command_shortcuts(s, *command).join(", ")
            } else {
                s.context_command_bindings
                    .iter()
                    .filter(|binding| {
                        binding.context == context && binding.command_id == command.id
                    })
                    .map(|binding| format_key_sequence(&binding.sequence))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let binding = if binding.is_empty() {
                "no direct shortcut".to_owned()
            } else {
                binding
            };
            let route = command_menu_route_with_registry(s, *command, &commands)
                .map(|route| format!("  ·  {route}"))
                .unwrap_or_default();
            items.push(ListItem::new(format!(
                "{}  [{binding}]{route}",
                command.label
            )));
        }
    }
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White))
            .block(Block::default().title(if manager.filtering {
                format!("Search commands: {}_", manager.filter)
            } else {
                "Commands · Enter/Right assign · / search · u scope · p profile · r remove · Shift-R reset · Tab context".into()
            })),
        inner,
        &mut ListState::default().with_selected(
            selected_row,
        ),
    );
    if let Some(command_id) = manager.capture_command_id.as_deref() {
        draw_keybinding_capture_dialog(f, area, manager, command_id, &s.message);
    } else if let Some((chord, command_id)) = manager.pending_capture.as_ref() {
        let message =
            format!("{chord} conflicts with an existing shortcut. Enter replaces it; Esc cancels.");
        draw_keybinding_capture_dialog(f, area, manager, command_id, &message);
    }
}

fn draw_keybinding_capture_dialog(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    manager: &KeybindingManagerState,
    command_id: &str,
    message: &str,
) {
    let Some(command) = command_by_id(command_id) else {
        return;
    };
    if area.width < 32 || area.height < 8 {
        return;
    }
    let width = area.width.saturating_sub(4).clamp(32, 72);
    let height = 8;
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Block::default()
            .title(format!(" Assign Shortcut · {} ", command.label))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)),
        popup,
    );
    let inner = Rect {
        x: popup.x + 1,
        y: popup.y + 1,
        width: popup.width.saturating_sub(2),
        height: popup.height.saturating_sub(2),
    };
    let sequence = manager
        .capture_sequence
        .iter()
        .map(|event| format_key_event(*event))
        .collect::<Vec<_>>()
        .join(", ");
    let captured = if sequence.is_empty() {
        "Press a key chord…".to_owned()
    } else {
        sequence
    };
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);
    frame.render_widget(
        Paragraph::new(format!(
            "Context: {}",
            KEYBINDING_CONTEXTS[manager.context_index]
        )),
        rows[0],
    );
    frame.render_widget(
        Paragraph::new(captured).style(Style::default().fg(Color::Yellow)),
        rows[1],
    );
    let instructions = if KEYBINDING_CONTEXTS[manager.context_index] == "global" {
        "Enter saves · Esc cancels"
    } else {
        "Press another chord for a sequence · Enter saves · Esc cancels"
    };
    frame.render_widget(Paragraph::new(instructions), rows[2]);
    frame.render_widget(
        Paragraph::new(truncate_display_cells(message, inner.width as usize)),
        rows[3],
    );
}
