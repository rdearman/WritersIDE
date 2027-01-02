use super::*;

pub(super) fn handle_picker_key(
    s: &mut AppState,
    k: KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if s.selection_picker_state.character_choice().is_some() {
        match k.code {
            KeyCode::Esc => {
                s.selection_picker_state.clear_character_choice();
                s.message = "Character details unchanged".into();
            }
            KeyCode::Up | KeyCode::Down => {
                if let Some(picker) = s.selection_picker_state.character_choice_mut()
                    && !picker.choices.is_empty()
                {
                    picker.selected = if k.code == KeyCode::Up {
                        picker.selected.saturating_sub(1)
                    } else {
                        (picker.selected + 1).min(picker.choices.len() - 1)
                    };
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => s.finish_character_choice_picker()?,
            _ => {}
        }
        return Ok(true);
    }
    if s.selection_picker_state.scene_status().is_some() {
        match k.code {
            KeyCode::Esc => {
                let saving_query = s
                    .selection_picker_state
                    .scene_status()
                    .is_some_and(|picker| {
                        matches!(picker.purpose, SceneStatusPickerPurpose::SaveQuery)
                    });
                s.selection_picker_state.clear_scene_status();
                if saving_query {
                    s.scene_query_builder.clear_name();
                    s.scene_query_builder.clear_custom_field();
                    s.scene_query_builder.clear_filters();
                    s.message = "Scene-query creation cancelled · no query was saved".into();
                } else {
                    s.message = "Scene status unchanged".into();
                }
            }
            KeyCode::Up | KeyCode::Down => {
                if let Some(picker) = s.selection_picker_state.scene_status_mut()
                    && !picker.choices.is_empty()
                {
                    picker.selected = if k.code == KeyCode::Up {
                        (picker.selected + picker.choices.len() - 1) % picker.choices.len()
                    } else {
                        (picker.selected + 1) % picker.choices.len()
                    };
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => s.finish_scene_status_picker()?,
            _ => {}
        }
        return Ok(true);
    }
    if s.unicode_dialog_state.scope_picker().is_some() {
        match k.code {
            KeyCode::Esc => {
                s.unicode_dialog_state.clear_scope_picker();
                s.message = "Unicode inspection cancelled · manuscript unchanged".into();
            }
            KeyCode::Up | KeyCode::Down => {
                if let Some(picker) = s.unicode_dialog_state.scope_picker_mut()
                    && !picker.choices.is_empty()
                {
                    picker.selected = if k.code == KeyCode::Up {
                        (picker.selected + picker.choices.len() - 1) % picker.choices.len()
                    } else {
                        (picker.selected + 1) % picker.choices.len()
                    };
                }
            }
            KeyCode::Enter => s.finish_unicode_scope_picker()?,
            _ => {}
        }
        return Ok(true);
    }
    if s.scene_open_picker_state.is_open() {
        match k.code {
            KeyCode::Esc => {
                s.scene_open_picker_state.close();
                s.message = "Scene selection cancelled · open document unchanged".into();
            }
            KeyCode::Up | KeyCode::Down => {
                if let Some(picker) = s.scene_open_picker_state.current_mut()
                    && !picker.scenes.is_empty()
                {
                    picker.selected = if k.code == KeyCode::Up {
                        picker.selected.saturating_sub(1)
                    } else {
                        (picker.selected + 1).min(picker.scenes.len().saturating_sub(1))
                    };
                }
            }
            KeyCode::Enter => s.finish_scene_open_picker()?,
            _ => {}
        }
        return Ok(true);
    }
    Ok(false)
}
