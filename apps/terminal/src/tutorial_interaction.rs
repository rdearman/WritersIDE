//! Tutorial runtime state queries and key-flow validation.

use super::{
    AppState, FileBrowserPurpose, MENU_CATEGORIES, Workspace, command_by_id,
    effective_command_shortcuts, effective_shortcut_label, onboarding, parse_effective_shortcut,
    same_keycode, tutorial_required_actions,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn tutorial_footer_status(state: &AppState) -> Option<String> {
    onboarding::load(state.tutorial_session.preferences_path())
        .ok()?
        .active_tutorial?;
    let label = state
        .tutorial_session
        .progress_label()
        .unwrap_or("Tutorial in progress");
    Some(format!("{label} · Resume: Help > Resume Tutorial"))
}

pub(super) fn tutorial_key_matches_command(
    state: &AppState,
    command_id: &str,
    key: KeyEvent,
) -> bool {
    command_by_id(command_id).is_some_and(|command| {
        effective_command_shortcuts(state, command)
            .iter()
            .any(|shortcut| {
                parse_effective_shortcut(shortcut).is_ok_and(|event| {
                    same_keycode(event.code, key.code) && event.modifiers == key.modifiers
                })
            })
    })
}

pub(super) fn tutorial_next_action(state: &AppState) -> Option<&'static str> {
    let progress = onboarding::load(state.tutorial_session.preferences_path())
        .ok()?
        .active_tutorial?;
    tutorial_next_action_for_progress(&progress)
}

pub(super) fn tutorial_lesson_complete(state: &AppState) -> bool {
    onboarding::load(state.tutorial_session.preferences_path())
        .ok()
        .and_then(|preferences| preferences.active_tutorial)
        .is_some_and(|progress| tutorial_next_action_for_progress(&progress).is_none())
}

pub(super) fn tutorial_next_action_for_progress(
    progress: &onboarding::TutorialProgress,
) -> Option<&'static str> {
    tutorial_required_actions(progress.track, progress.step)
        .iter()
        .find(|(required, _)| !progress.verified_actions.contains(*required))
        .map(|(action, _)| *action)
}

pub(super) fn tutorial_expected_action_hint(state: &AppState) -> String {
    match tutorial_next_action(state) {
        Some("menu") => format!(
            "Press {} to open the menu",
            effective_shortcut_label(state, "menu.main", "F10")
        ),
        Some("navigate-menu") => "Press Right until Navigate is highlighted".into(),
        Some("outline-select") => "Press Down until Outline is highlighted".into(),
        Some("outline") => "Press Enter to open Outline".into(),
        Some("scene") => "Select the sample scene and press Enter".into(),
        Some("write") => "Write a few words in the sample scene".into(),
        Some("save") => format!(
            "Choose File > Save (or press {})",
            effective_shortcut_label(state, "file.save", "Ctrl+S")
        ),
        Some("show-outline") => "Use View to switch to the Outline".into(),
        Some("resume") => "Press Esc to pause, then choose Help > Resume Tutorial".into(),
        Some("cards") => "Choose View > Show Scene Cards".into(),
        Some("reference-open") => "Open View > Open Outline Reference".into(),
        Some("reference-focus") => {
            r"Press Ctrl+\, then Tab to cycle panes or a number to focus that pane; click a pane to focus it".into()
        }
        Some("search") => "Search for a word in the sample manuscript".into(),
        Some("compile") => "Open Publish > Compile, choose EPUB with Alt+F and save it".into(),
        _ => "Continue the current tutorial lesson".into(),
    }
}

pub(super) fn tutorial_editor_input_key(state: &AppState, key: KeyEvent) -> bool {
    state.workspace == Workspace::Editor
        && (matches!(
            key.code,
            KeyCode::Enter
                | KeyCode::Backspace
                | KeyCode::Delete
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Up
                | KeyCode::Down
                | KeyCode::Home
                | KeyCode::End
        ) || (matches!(key.code, KeyCode::Char(_))
            && (key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT)))
}

pub(super) fn tutorial_key_is_expected(state: &AppState, key: KeyEvent) -> bool {
    if tutorial_key_matches_command(state, "menu.main", key) {
        return true;
    }
    if state.menu_state.is_open() {
        return match tutorial_next_action(state) {
            Some("cards" | "reference-open" | "compile") => {
                if matches!(
                    key.code,
                    KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Esc
                ) {
                    return true;
                }
                if key.code != KeyCode::Enter {
                    return false;
                }
                let entries = state.menu_visible_entries();
                let selected =
                    entries.get(state.menu_state.current().map_or(0, |menu| menu.selected));
                let command_id = selected.map(|command| command.id).unwrap_or_default();
                match tutorial_next_action(state) {
                    Some("cards") => command_id == "view.cards",
                    Some("reference-open") => command_id == "view.reference-outline",
                    Some("compile") => command_id == "compile.format",
                    _ => false,
                }
            }
            Some("navigate-menu") => {
                matches!(key.code, KeyCode::Left | KeyCode::Right | KeyCode::Esc)
            }
            Some("outline-select") => {
                state
                    .menu_state
                    .current()
                    .is_some_and(|menu| MENU_CATEGORIES[menu.top] == "Navigate")
                    && matches!(key.code, KeyCode::Up | KeyCode::Down | KeyCode::Esc)
            }
            Some("outline") => {
                state.menu_state.current().is_some_and(|menu| {
                    MENU_CATEGORIES[menu.top] == "Navigate"
                        && state
                            .menu_visible_entries()
                            .get(menu.selected)
                            .is_some_and(|command| command.id == "view.outline")
                }) && matches!(key.code, KeyCode::Enter | KeyCode::Esc)
            }
            Some("show-outline") => {
                if matches!(
                    key.code,
                    KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Esc
                ) {
                    return true;
                }
                key.code == KeyCode::Enter
                    && state.menu_state.current().is_some_and(|menu| {
                        MENU_CATEGORIES[menu.top] == "View"
                            && state.menu_visible_entries().get(menu.selected).is_some_and(
                                |command| matches!(command.id, "view.outline" | "view.cards"),
                            )
                    })
            }
            Some("scene") => matches!(
                key.code,
                KeyCode::Up | KeyCode::Down | KeyCode::Enter | KeyCode::Esc
            ),
            Some("write") => matches!(key.code, KeyCode::Esc),
            Some("save") => {
                tutorial_editor_input_key(state, key)
                    || matches!(key.code, KeyCode::Left | KeyCode::Right | KeyCode::Esc)
                    || (state.menu_state.current().is_some_and(|menu| {
                        let selected_is_save = state
                            .menu_visible_entries()
                            .get(menu.selected)
                            .is_some_and(|command| command.id == "file.save");
                        MENU_CATEGORIES[menu.top] == "File"
                            && (matches!(key.code, KeyCode::Up | KeyCode::Down)
                                || (key.code == KeyCode::Enter && selected_is_save))
                    }))
                    || (state.menu_state.is_closed()
                        && tutorial_key_matches_command(state, "file.save", key))
            }
            Some("resume") => {
                matches!(key.code, KeyCode::Left | KeyCode::Right | KeyCode::Esc)
                    || (state
                        .menu_state
                        .current()
                        .is_some_and(|menu| MENU_CATEGORIES[menu.top] == "Help")
                        && matches!(key.code, KeyCode::Up | KeyCode::Down))
                    || (state.menu_state.current().is_some_and(|menu| {
                        MENU_CATEGORIES[menu.top] == "Help"
                            && state
                                .menu_visible_entries()
                                .get(menu.selected)
                                .is_some_and(|command| command.id == "help.resume-tutorial")
                    }) && key.code == KeyCode::Enter)
            }
            Some("menu") | None => key.code == KeyCode::Esc,
            Some("search") => {
                matches!(
                    key.code,
                    KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Esc
                ) || (key.code == KeyCode::Enter
                    && state
                        .menu_visible_entries()
                        .get(state.menu_state.current().map_or(0, |menu| menu.selected))
                        .is_some_and(|command| command.id == "search.find-panel"))
                    || state.find_replace_state.panel().is_some_and(|_| {
                        matches!(
                            key.code,
                            KeyCode::Char(_)
                                | KeyCode::Backspace
                                | KeyCode::Delete
                                | KeyCode::Enter
                                | KeyCode::Esc
                                | KeyCode::Left
                                | KeyCode::Right
                                | KeyCode::Tab
                        )
                    })
            }
            _ => key.code == KeyCode::Esc,
        };
    }
    match tutorial_next_action(state) {
        Some("menu") | Some("resume") => false,
        Some("navigate-menu") => false,
        Some("outline-select") => false,
        Some("outline" | "show-outline") => false,
        Some("scene") => {
            state.workspace == Workspace::Outline
                && matches!(key.code, KeyCode::Up | KeyCode::Down | KeyCode::Enter)
        }
        Some("write") => tutorial_editor_input_key(state, key),
        Some("save") => {
            tutorial_editor_input_key(state, key)
                || tutorial_key_matches_command(state, "file.save", key)
        }
        Some("cards") => tutorial_key_matches_command(state, "view.cards", key),
        Some("reference-open") => {
            tutorial_key_matches_command(state, "view.reference-outline", key)
        }
        Some("reference-focus") => {
            key.code == KeyCode::Tab && key.modifiers == KeyModifiers::CONTROL
        }
        Some("search") => {
            tutorial_key_matches_command(state, "search.find-panel", key)
                || tutorial_key_matches_command(state, "command.palette-open", key)
                || state.find_replace_state.is_open()
                    && matches!(
                        key.code,
                        KeyCode::Char(_)
                            | KeyCode::Backspace
                            | KeyCode::Delete
                            | KeyCode::Enter
                            | KeyCode::Esc
                            | KeyCode::Left
                            | KeyCode::Right
                            | KeyCode::Tab
                    )
        }
        Some("compile") => {
            tutorial_key_matches_command(state, "compile.format", key)
                || state.file_browser.as_ref().is_some_and(|browser| {
                    matches!(browser.purpose, FileBrowserPurpose::Compile(_))
                        && matches!(
                            key.code,
                            KeyCode::Char(_)
                                | KeyCode::Backspace
                                | KeyCode::Delete
                                | KeyCode::Enter
                                | KeyCode::Esc
                                | KeyCode::Left
                                | KeyCode::Right
                                | KeyCode::Up
                                | KeyCode::Down
                                | KeyCode::Tab
                                | KeyCode::F(2 | 5)
                        )
                })
        }
        _ => true,
    }
}
