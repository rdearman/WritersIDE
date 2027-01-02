//! Contextual help content and overlay presentation.
//!
//! This module keeps help-panel projection and terminal drawing outside the
//! application composition root while retaining the existing command and
//! shortcut sources of truth.

use super::*;

pub(super) fn context_help_panel(state: &AppState) -> HelpPanel {
    let context = if state.mode.is_some() {
        "Active dialogue".to_owned()
    } else if state.file_browser.is_some() {
        "File Browser".to_owned()
    } else if state.command_palette_state.is_open() {
        "Command Palette".to_owned()
    } else if state.snippet_state.has_chooser() {
        "Insert Snippet".to_owned()
    } else if state.unicode_dialog_state.paste_review().is_some() {
        "Review pasted text".to_owned()
    } else if state.special_character_picker_state.is_open() {
        "Special Character Picker".to_owned()
    } else if state.recent_project_picker_state.is_open() {
        "Recent Projects".to_owned()
    } else if let Some(menu) = state.menu_state.current() {
        format!("{} menu", MENU_CATEGORIES[menu.top])
    } else if state.find_replace_state.is_open() {
        "Search dialogue".to_owned()
    } else if state.project_action_dialogs.has_series_form()
        || state.file_browser.is_some()
        || state.keybinding_interaction.manager_is_open()
    {
        "Dialogue".to_owned()
    } else {
        state.workspace.title().to_owned()
    };
    let mut lines = vec![
        format!("Context: {context}"),
        format!(
                "Menu: hold Ctrl and press / when available; plain / remains available while writing; fallback shortcut {}",
                display_shortcut_label(effective_shortcut_label(state, "menu.main", "F10"))
            ),
        format!(
            "Command Palette: {} · ':' opens it outside manuscript editing",
            effective_shortcut_label(state, "command.palette-open", "Ctrl+P")
        ),
        format!(
            "Help: {} opens or closes this panel; Esc returns to the previous focus",
            effective_shortcut_label(state, "help.context", "Help menu / command palette")
        ),
        r"Writing: Ctrl+\ then Tab cycles panes; 1–4 focuses a pane; click a pane to focus it. Esc cancels a pending action; idle Esc leaves the view unchanged.".to_owned(),
        "Navigation: outside manuscript editing, Tab cycles Manuscript → Outline → Reference and Shift+Tab goes back. In the editor, Tab inserts indentation; use View > Show Outline Tree to switch to the outline.".to_owned(),
        format!(
            "Save: {} · current buffer is {}",
            effective_shortcut_label(state, "file.save", "Ctrl+S"),
            if state.focused_pane_buffer_is_dirty() {
                "unsaved"
            } else {
                "saved"
            }
        ),
        format!(
        "Quit: {} · in the manuscript editor, q is text; use File > Quit. Esc does not change views when idle",
            effective_shortcut_label(state, "file.quit", "Ctrl+Q")
        ),
    ];
    if state.file_browser.is_some() {
        lines.push("File browser: Tab/Shift+Tab moves between controls; Enter opens or confirms; Alt+F changes compile format; Alt+N opens a folder-name dialogue; Enter creates that folder and Esc cancels without changes; Backspace goes to the parent; Home opens your home folder; / opens filesystem root; Esc cancels.".into());
    }
    if state.special_character_picker_state.is_open() {
        lines.push(
            "Special characters: type to filter names, symbols, or enter a code such as U+2014 · Enter inserts · Esc cancels".into(),
        );
    }
    if state.workspace == Workspace::Editor {
        lines.push(
        "Editing: letters, /, ? and q are ordinary manuscript text; Tab inserts indentation. Esc cancels a pending action; idle Esc leaves this view unchanged"
                .to_owned(),
        );
        lines.push(
            "Quit safely: Save and Quit, Keep Work, Quit Without Saving, or Esc back to editing"
                .to_owned(),
        );
    }
    if state.mode == Some('q') {
        lines.push(
            "Quit choices: Save and Quit, Keep Work, Quit Without Saving, or Esc to continue editing"
                .to_owned(),
        );
    } else if matches!(state.mode, Some('B' | 'C')) {
        lines.push(
            "Buffer close choices: save an attached manuscript buffer, explicitly discard, or Esc to keep the current buffer and all its views"
                .to_owned(),
        );
    } else if matches!(state.mode, Some('R' | 'K')) {
        lines.push("Conflict choices: review both versions, save a recovery copy, use the saved copy, or explicitly keep your changes".to_owned());
    }
    if state.menu_state.is_open() {
        lines.push(
            "Menu controls: ←/→ choose a menu · ↑/↓ choose an action · Enter runs · Esc closes · Search All Commands is available from each menu"
                .to_owned(),
        );
        for command in state.menu_commands() {
            let shortcuts = if let CommandAction::PluginCommandAt(index) = command.action {
                state
                    .available_plugin_command_choices("")
                    .get(index)
                    .map(|choice| choice.shortcuts.join(", "))
                    .unwrap_or_default()
            } else {
                effective_command_shortcuts(state, command).join(", ")
            };
            let label = displayed_command_label(state, command);
            lines.push(if shortcuts.is_empty() {
                format!("{} — {}", label, command.description)
            } else {
                format!("{} ({shortcuts}) — {}", label, command.description)
            });
        }
    } else {
        lines.push(
            "Available actions are listed in the current workspace and Help menus".to_owned(),
        );
    }
    if state.command_palette_state.is_open() {
        lines.push(
            "Command Palette: type to search actions and descriptions · ↑/↓ select · Enter run · Tab prepare arguments · Esc close".to_owned(),
        );
    }
    lines.push(
        "Scroll: ↑/↓ or Page Up/Page Down · Ctrl+/ opens the menu (F10 also works)".to_owned(),
    );
    HelpPanel {
        title: format!("Help · {context}"),
        lines,
        scroll: 0,
    }
}

pub(super) fn draw_help_overlay(f: &mut ratatui::Frame<'_>, state: &AppState) {
    let Some(panel) = &state.help_panel else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let tutorial = panel.title.starts_with("Tutorial ·");
    let scrivener_layout_chooser = panel.title == "Choose Scrivener Layout";
    let compile_configuration_chooser = matches!(
        panel.title.as_str(),
        "Compile Configurations" | "Choose Compile Preset"
    );
    let publication_presentation_dialog = panel.title == "Publication Profiles"
        || panel.title.starts_with("Publication Profiles · Item ")
        || panel.title.starts_with("Edit Publication Profile · ")
        || panel.title.starts_with("Edit Item Publication · ")
        || panel.title.starts_with("Publication Replacement Rules · ")
        || panel
            .title
            .starts_with("Confirm Publication Replacement Removal · ");
    let scene_planning_field_chooser = panel.title == "Edit Scene Metadata";
    let scene_plotline_chooser = panel.title == "Edit Scene Plotlines";
    let scene_character_chooser = panel.title == "Edit Scene Characters";
    let outliner_column_chooser = panel.title == "Outliner Columns";
    let scene_sort_chooser = panel.title == "Sort Scene Rows";
    let character_group_chooser = panel.title == "Group Characters By";
    let plugin_manager = panel.title == "Plugin Manager";
    let plugin_permission_review = panel.title.starts_with("Review Plugin Permissions · ");
    let plugin_parameters = panel.title.starts_with("Plugin Parameters · ");
    let plugin_configuration = panel.title.starts_with("Plugin Configuration · ");
    let saved_query_chooser = panel.title == "Filter Outline"
        || panel.title == "Save Scene Query Filter"
        || panel.title.starts_with("Query by ");
    let width = if tutorial {
        area.width.saturating_sub(2).clamp(1, 78)
    } else {
        area.width.saturating_sub(4).clamp(1, 88)
    };
    let height = if tutorial {
        area.height.min(5)
    } else {
        area.height.saturating_sub(3).clamp(1, 22)
    };
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        if tutorial {
            area.y + area.height - height
        } else {
            area.y + (area.height - height) / 2
        },
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let text = if panel.title == "Welcome to Writer's IDE" {
        let choices = panel
            .lines
            .iter()
            .filter(|line| is_welcome_choice(line))
            .count();
        panel
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                if (1..=choices).contains(&index) {
                    format!(
                        "{} {line}",
                        if index - 1 == panel.scroll {
                            "›"
                        } else {
                            " "
                        }
                    )
                } else {
                    line.clone()
                }
            })
            .map(Line::from)
            .collect::<Text>()
    } else if panel.title.starts_with("Tutorial ·") {
        panel
            .lines
            .iter()
            .skip(panel.scroll)
            .map(|line| {
                if line.starts_with("▶ Continue to Lesson") {
                    Line::styled(
                        line.clone(),
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Line::from(line.clone())
                }
            })
            .collect::<Text>()
    } else if plugin_manager
        || plugin_permission_review
        || plugin_parameters
        || plugin_configuration
    {
        panel
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let selected = index == panel.scroll
                    && (!plugin_manager
                        || index
                            < state
                                .plugin_host
                                .as_ref()
                                .map_or(0, |host| host.plugins().count()));
                Line::styled(
                    format!("{} {line}", if selected { "›" } else { " " }),
                    if selected {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    },
                )
            })
            .collect::<Text>()
    } else if compile_configuration_chooser
        || publication_presentation_dialog
        || outliner_column_chooser
        || scene_sort_chooser
    {
        let visible = usize::from(rect.height.saturating_sub(2)).max(1);
        let start = panel.scroll.saturating_sub(visible - 1);
        panel
            .lines
            .iter()
            .enumerate()
            .skip(start)
            .take(visible)
            .map(|(index, line)| {
                let selected = index == panel.scroll;
                Line::styled(
                    format!("{} {line}", if selected { "›" } else { " " }),
                    if selected {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    },
                )
            })
            .collect::<Text>()
    } else if scrivener_layout_chooser
        || character_group_chooser
        || scene_planning_field_chooser
        || scene_plotline_chooser
        || scene_character_chooser
        || saved_query_chooser
    {
        panel
            .lines
            .iter()
            .enumerate()
            .map(|(index, line)| {
                let selected = index == panel.scroll;
                Line::styled(
                    format!("{} {line}", if selected { "›" } else { " " }),
                    if selected {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    },
                )
            })
            .collect::<Text>()
    } else {
        panel
            .lines
            .iter()
            .skip(panel.scroll)
            .cloned()
            .map(Line::from)
            .collect::<Text>()
    };
    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(if tutorial {
                    format!(" {} ", panel.title)
                } else if scrivener_layout_chooser {
                    " Choose Scrivener Layout · ↑/↓ select · Enter continue · Esc cancel ".into()
                } else if compile_configuration_chooser {
                    format!(" {} · ↑/↓ select · Enter choose · Esc cancel ", panel.title)
                } else if publication_presentation_dialog {
                    format!(" {} · ↑/↓ select · Enter change/save · Esc back ", panel.title)
                } else if outliner_column_chooser {
                    " Outliner Columns · ↑/↓ select · Space toggles · ←/→ reorder · [/] width · Backspace auto · Esc close ".into()
                } else if scene_sort_chooser {
                    " Sort Scene Rows · ↑/↓ select · Enter apply · Esc cancel ".into()
                } else if character_group_chooser {
                    " Group Characters By · ↑/↓ select · Enter apply · Esc cancel ".into()
                } else if plugin_manager {
                    " Plugin Manager · ↑/↓ · Enter enable/review · U remove · V revoke · Esc close ".into()
                } else if plugin_permission_review {
                    " Review Plugin Permissions · ↑/↓ select · Space toggle · Enter enables · Esc cancel ".into()
                } else if plugin_parameters {
                    " Plugin Parameters · ↑/↓ select · Enter edit/run · Esc cancel ".into()
                } else if plugin_configuration {
                    " Plugin Configuration · ↑/↓ select · Enter edit/save · Esc cancel ".into()
                } else if scene_planning_field_chooser {
                    " Edit Metadata · ↑/↓ select · Enter edit · Esc cancel ".into()
                } else if scene_plotline_chooser {
                    " Edit Plotlines · ↑/↓ move · Space toggle · Enter save · Esc cancel ".into()
                } else if scene_character_chooser {
                    " Edit Characters · ↑/↓ move · Space add/remove · R role · Enter save · Esc cancel "
                        .into()
                } else if saved_query_chooser {
                    format!(" {} · ↑/↓ select · Enter choose · Esc cancel ", panel.title)
                } else {
                    format!(" {} · Esc closes ", panel.title)
                })
                .borders(Borders::ALL),
        ),
        rect,
    );
}
