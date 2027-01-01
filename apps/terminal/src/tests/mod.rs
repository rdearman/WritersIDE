use super::*;

// Direct state-machine tests do not run the production backup worker.
// Project close/open paths that these tests exercise independently must
// opt out of the default close-backup prerequisite; dedicated PTY tests
// cover that prerequisite and its failure handling end to end.
fn disable_close_backup_for_unit_test(state: &mut AppState) {
    state.editor_preferences.backup_on_close = false;
}

fn wait_for_project_close(state: &mut AppState) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while (state.pending_project_close_check.is_some()
        || state.pending_close_start_screen.is_some())
        && std::time::Instant::now() < deadline
    {
        state.poll_pending_project_close_check();
        state.poll_pending_close_start_screen();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(
        state.pending_project_close_check.is_none() && state.pending_close_start_screen.is_none(),
        "project close checks did not complete"
    );
    assert!(state.temporary_project, "{}", state.message);
}

fn select_series_menu_action(
    state: &mut AppState,
    command_id: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let top = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .ok_or("File menu category is missing")?;
    state.menu = Some(MenuState { top, selected: 0 });
    command_by_id(command_id).ok_or("Series command is not registered")?;
    let direct = state
        .menu_visible_entries()
        .iter()
        .position(|spec| spec.id == command_id);
    if let Some(selected) = direct {
        state.menu.as_mut().unwrap().selected = selected;
        state.handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))?;
    } else {
        let search = state
            .menu_visible_entries()
            .iter()
            .position(|spec| spec.id == "command.palette-open")
            .ok_or("File menu has no Search All Commands action")?;
        state.menu.as_mut().unwrap().selected = search;
        state.handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))?;
        let palette = state
            .command_palette
            .as_mut()
            .ok_or("command search did not open")?;
        palette.query = command_id.into();
        let candidates =
            command_palette_candidates_with_history(&palette.query, &palette.recent_commands);
        palette.selected = candidates
            .iter()
            .position(|spec| spec.id == command_id)
            .ok_or("command is not discoverable through Search All Commands")?;
        handle_command_palette_key(state, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))?;
    }
    Ok(())
}

fn enter_series_form_values(
    state: &mut AppState,
    values: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    for value in values {
        for character in value.chars() {
            handle(
                state,
                KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
            )?;
        }
        handle(state, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))?;
    }
    Ok(())
}

#[cfg(unix)]
#[cfg(unix)]
#[cfg(unix)]
#[cfg(unix)]
#[cfg(unix)]
use crossterm::event::KeyModifiers;

#[cfg(unix)]
#[cfg(target_os = "linux")]
#[cfg(target_os = "linux")]
#[cfg(unix)]
#[cfg(unix)]
mod analytics;
mod interaction_and_commands;
mod manuscript_editing;
mod narrative_entities;
mod outline;
mod panes_buffers;
mod plugins;
mod project_lifecycle;
mod proofreading;
mod publication_import;
