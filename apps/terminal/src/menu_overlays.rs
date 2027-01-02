//! Rendering for the main menu and searchable command palette.
//!
//! Command availability, shortcuts and invocation stay in the central
//! registry and application dispatch services; this module presents them.

use crate::command_registry::menu_category;
use crate::{
    AppState, CommandAction, CommandSpec, MenuState, effective_command_shortcuts, menu_bar_items,
    menu_category_label, scoped_palette_candidates,
};
use crate::{diagnostics, onboarding};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub(super) fn draw_menu_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let area = diagnostics::workspace_area(f.area());
    let menu = s.menu_state.current().unwrap_or(MenuState {
        top: 0,
        selected: 0,
    });
    let entries = s.menu_visible_entries();
    let popup =
        crate::menu_render::dropdown_rect(area, &menu_bar_items(s), menu.top, entries.len());
    if popup.width == 0 || popup.height == 0 {
        return;
    }
    f.render_widget(Clear, popup);
    let title = format!(" {} · {} ", menu_category_label(s, menu.top), "actions");
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let row_width = inner.width.saturating_sub(2) as usize;
    let items = if entries.is_empty() {
        vec![ListItem::new("No commands available yet").style(Style::default().fg(Color::DarkGray))]
    } else {
        entries
            .iter()
            .map(|command| {
                let disabled = s.command_disabled_reason(*command);
                let label = menu_command_row(s, *command, row_width);
                ListItem::new(label).style(if disabled.is_some() {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default()
                })
            })
            .collect()
    };
    let selected = if entries.is_empty() {
        None
    } else {
        Some(menu.selected.min(entries.len() - 1))
    };
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue))
            .block(
                Block::default()
                    .title(if s.editor_preferences.contextual_help {
                        "↑/↓ choose · Enter run · Left/Right menu · Esc close"
                    } else {
                        ""
                    })
                    .borders(Borders::NONE),
            ),
        inner,
        &mut ListState::default().with_selected(selected),
    );
}

pub(super) fn menu_command_row(state: &AppState, command: CommandSpec, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let mnemonic = command
        .mnemonic
        .map(|key| format!(" [{key}]"))
        .unwrap_or_default();
    let arguments = if command.takes_arguments { " …" } else { "" };
    let label = format!(
        "{}{}{}",
        displayed_command_label(state, command),
        mnemonic,
        arguments
    );
    let mut shortcuts = if let CommandAction::PluginCommandAt(index) = command.action {
        state
            .available_plugin_command_choices("")
            .get(index)
            .map(|choice| choice.shortcuts.clone())
            .unwrap_or_default()
    } else {
        effective_command_shortcuts(state, command)
    };
    if command.id == "scene.toggle-inclusion" && shortcuts.is_empty() {
        shortcuts.push("Space".into());
    }
    let shortcut = match shortcuts.as_slice() {
        [] => String::new(),
        [single] => format!(" ({single})"),
        [first, rest @ ..] => format!(" ({first} +{})", rest.len()),
    };

    let shortcut_width = UnicodeWidthStr::width(shortcut.as_str());
    let (label, shortcut) = if shortcut_width < width {
        let label_width = width - shortcut_width;
        (truncate_display_cells(&label, label_width), shortcut)
    } else {
        (truncate_display_cells(&label, width), String::new())
    };
    format!("{label}{shortcut}")
}

pub(super) fn displayed_command_label(state: &AppState, command: CommandSpec) -> String {
    if let CommandAction::PluginCommandAt(index) = command.action {
        return state
            .available_plugin_command_choices("")
            .get(index)
            .map(|choice| choice.label.clone())
            .unwrap_or_else(|| "Plugin command unavailable".into());
    }
    if let Some(pane) = state.focused_registered_pane()
        && pane.insertion_format.armed
        && let Some((label, enabled)) = match command.id {
            "edit.bold-selection" => Some(("Bold", pane.insertion_format.bold)),
            "edit.italic-selection" => Some(("Italic", pane.insertion_format.italic)),
            "edit.underline-selection" => Some(("Underline", pane.insertion_format.underline)),
            "edit.strikethrough-selection" => {
                Some(("Strikethrough", pane.insertion_format.strikethrough))
            }
            _ => None,
        }
    {
        return format!("{label} [{}]", if enabled { "Typing" } else { "Off" });
    }
    if command.id == "view.formatting-marks" {
        return if state.editor_display().show_formatting_marks {
            "Hide Formatting Marks".into()
        } else {
            "Show Formatting Marks".into()
        };
    }
    if command.id == "command.palette-open" {
        return "Search All Commands…".into();
    }
    if command.id == "view.rendered-markdown" {
        return if state.editor_display().rendered_markdown {
            "Show Source".into()
        } else {
            "Hide Source".into()
        };
    }
    if command.id == "window.maximize"
        && (state.editor_focus.is_enabled() || state.restore_pane_layout.is_some())
    {
        return "Restore Windows".into();
    }
    if command.id != "help.resume-tutorial" {
        return command.label.to_owned();
    }
    match onboarding::load(state.tutorial_session.preferences_path()) {
        Ok(preferences) if preferences.active_tutorial.is_some() => "Resume Tutorial".into(),
        Ok(preferences) if preferences.tutorial_completed => "Restart Tutorial".into(),
        _ => "Start Tutorial".into(),
    }
}

pub(super) fn truncate_display_cells(text: &str, max_width: usize) -> String {
    if UnicodeWidthStr::width(text) <= max_width {
        return text.to_owned();
    }
    if max_width == 0 {
        return String::new();
    }
    let ellipsis = "…";
    let content_width = max_width.saturating_sub(UnicodeWidthStr::width(ellipsis));
    let mut width = 0;
    let mut result = String::new();
    for grapheme in text.graphemes(true) {
        let grapheme_width = UnicodeWidthStr::width(grapheme);
        if width + grapheme_width > content_width {
            break;
        }
        result.push_str(grapheme);
        width += grapheme_width;
    }
    if UnicodeWidthStr::width(ellipsis) <= max_width {
        result.push_str(ellipsis);
    } else {
        for character in text.chars() {
            let character_width = character.width().unwrap_or(0);
            if UnicodeWidthStr::width(result.as_str()) + character_width > max_width {
                break;
            }
            result.push(character);
        }
    }
    result
}

pub(super) fn draw_command_palette_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(palette) = s.command_palette_state.current() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    if area.width == 0 || area.height == 0 {
        return;
    }
    let width = area.width.clamp(1, 88);
    let height = area.height.clamp(1, 18);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 3,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(if palette.buffer_only {
            " Switch Buffer · all loaded buffers · Esc returns "
        } else if palette.view_only && palette.query.trim().is_empty() {
            " Switch View · recent views first · Esc returns "
        } else if palette.view_only {
            " Switch View · search available views · Esc returns "
        } else if palette.query.trim().is_empty() && !palette.recent_commands.is_empty() {
            " Command Palette · recent actions first · Esc closes "
        } else {
            " Command Palette · search actions · Esc closes "
        })
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(format!(
            "{} > {}",
            if palette.buffer_only {
                "Buffers"
            } else if palette.view_only {
                "Switch View"
            } else {
                "Search"
            },
            palette.query
        ))
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        rows[0],
    );
    if palette.buffer_only {
        let choices = AppState::filtered_buffer_choices(&palette.buffer_choices, &palette.query);
        let items = if choices.is_empty() {
            vec![ListItem::new("No loaded buffer matches this search")]
        } else {
            choices
                .iter()
                .map(|choice| {
                    let state = if choice.dirty { "Unsaved" } else { "Saved" };
                    let display = if choice.visible_panes == 0 {
                        "not displayed".to_owned()
                    } else {
                        format!(
                            "shown in {} pane{}",
                            choice.visible_panes,
                            if choice.visible_panes == 1 { "" } else { "s" }
                        )
                    };
                    ListItem::new(format!(
                        "{} · {} · {state} · {display}",
                        choice.kind, choice.title
                    ))
                })
                .collect()
        };
        let selected =
            (!choices.is_empty()).then_some(palette.selected.min(choices.len().saturating_sub(1)));
        f.render_stateful_widget(
            List::new(items)
                .highlight_symbol("▸ ")
                .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
            rows[1],
            &mut ListState::default().with_selected(selected),
        );
        let description = choices
            .get(palette.selected.min(choices.len().saturating_sub(1)))
            .map_or_else(
                || "Type to filter loaded buffers · Enter switches this pane".to_owned(),
                |choice| {
                    format!(
                        "Enter displays this buffer in the focused pane · document text, dirty state, and undo history remain with the buffer{}",
                        if choice.focused { " · already focused" } else { "" }
                    )
                },
            );
        f.render_widget(
            Paragraph::new(description).wrap(Wrap { trim: true }),
            rows[2],
        );
        return;
    }
    let candidates = scoped_palette_candidates(palette);
    let plugin_candidates = if palette.view_only {
        Vec::new()
    } else {
        s.available_plugin_command_choices(&palette.query)
    };
    let candidate_count = candidates.len() + plugin_candidates.len();
    let items = if candidate_count == 0 {
        vec![ListItem::new("No registered command matches this search")]
    } else {
        candidates
            .iter()
            .map(|command| {
                let disabled = s.command_disabled_reason(*command);
                let shortcut = effective_command_shortcuts(s, *command);
                let shortcut = if shortcut.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", shortcut.join(", "))
                };
                ListItem::new(format!(
                    "{} · {}{}",
                    command.label,
                    menu_category(command),
                    shortcut
                ))
                .style(if disabled.is_some() {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default()
                })
            })
            .chain(plugin_candidates.iter().map(|choice| {
                let location = plugin_menu_location_label(choice.menu.as_deref());
                let shortcuts = if choice.shortcuts.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", choice.shortcuts.join(", "))
                };
                ListItem::new(format!("Plugin · {} · {location}{shortcuts}", choice.label))
            }))
            .collect()
    };
    let selected =
        (candidate_count > 0).then_some(palette.selected.min(candidate_count.saturating_sub(1)));
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        rows[1],
        &mut ListState::default().with_selected(selected),
    );
    let description = if palette.selected < candidates.len() {
        candidates
            .get(palette.selected)
            .map_or_else(String::new, |command| {
                match s.command_disabled_reason(*command) {
                    Some(reason) => format!(
                        "Unavailable: {reason}{}",
                        if s.editor_preferences.contextual_help {
                            format!(" · {}", command.description)
                        } else {
                            String::new()
                        }
                    ),
                    None if s.editor_preferences.contextual_help => command.description.to_owned(),
                    None => String::new(),
                }
            })
    } else if let Some(choice) = plugin_candidates.get(palette.selected - candidates.len()) {
        format!(
            "External plugin command · {} · {}{} · Enter runs",
            choice.plugin_id,
            plugin_menu_location_label(choice.menu.as_deref()),
            if choice.shortcuts.is_empty() {
                String::new()
            } else {
                format!(" · {}", choice.shortcuts.join(", "))
            }
        )
    } else {
        "Type to search registered commands · Enter runs · Tab prepares arguments".to_owned()
    };
    f.render_widget(
        Paragraph::new(description).wrap(Wrap { trim: true }),
        rows[2],
    );
}

fn plugin_menu_location_label(menu: Option<&str>) -> &'static str {
    match menu.unwrap_or("plugins") {
        "file" => "File",
        "edit" => "Edit",
        "insert" => "Insert",
        "format" => "Format",
        "navigate" => "Navigate",
        "view" => "View",
        "review" => "Review",
        "publish" => "Publish",
        "tools" => "Tools",
        "help" => "Help",
        "outline" => "Outline",
        "characters" => "Characters",
        "research" => "Research",
        "buffer" => "Buffer",
        "analysis" => "Analysis",
        "table" => "Table",
        _ => "Plugins",
    }
}
