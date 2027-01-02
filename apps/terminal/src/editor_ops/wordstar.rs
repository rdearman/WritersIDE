use crate::key_sequence::KEY_SEQUENCE_TIMEOUT;
use crate::{AppState, CursorMotion, PendingCommandSequence, grapheme_count};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Instant;

pub(crate) fn handle_wordstar_editor_key(
    state: &mut AppState,
    key: KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    let control = KeyModifiers::CONTROL;
    if state
        .keybinding_interaction
        .pending_sequence()
        .is_some_and(|pending| pending.context == "wordstar")
    {
        let pending = state
            .keybinding_interaction
            .take_pending_sequence()
            .unwrap();
        if pending.started.elapsed() < KEY_SEQUENCE_TIMEOUT && key.code == KeyCode::Esc {
            state.message = "WordStar command cancelled".into();
            return Ok(true);
        }
        if pending.started.elapsed() < KEY_SEQUENCE_TIMEOUT {
            match (pending.sequence.first().map(|event| event.code), key.code) {
                (Some(KeyCode::Char('q')), KeyCode::Char('s')) if key.modifiers == control => {
                    state.move_editor_cursors(CursorMotion::Home, false);
                    return Ok(true);
                }
                (Some(KeyCode::Char('q')), KeyCode::Char('d')) if key.modifiers == control => {
                    state.move_editor_cursors(CursorMotion::End, false);
                    return Ok(true);
                }
                (Some(KeyCode::Char('q')), KeyCode::Char('r')) if key.modifiers == control => {
                    state.move_cursor(0, 0, false);
                    return Ok(true);
                }
                (Some(KeyCode::Char('q')), KeyCode::Char('c')) if key.modifiers == control => {
                    let row = state
                        .focused_registered_buffer()
                        .map_or(0, |buffer| buffer.lines().len().saturating_sub(1));
                    let column = state
                        .focused_registered_buffer()
                        .and_then(|buffer| buffer.lines().get(row))
                        .map_or(0, |line| grapheme_count(line));
                    state.move_cursor(row, column, false);
                    return Ok(true);
                }
                (Some(KeyCode::Char('k')), KeyCode::Char('b')) if key.modifiers == control => {
                    state.editor_selection = Some(state.cursor);
                    state.message = "WordStar block start marked".into();
                    return Ok(true);
                }
                (Some(KeyCode::Char('k')), KeyCode::Char('k')) if key.modifiers == control => {
                    if state.editor_selection.is_none() {
                        state.editor_selection = Some(state.cursor);
                    }
                    state.message = "WordStar block end marked".into();
                    return Ok(true);
                }
                (Some(KeyCode::Char('k')), KeyCode::Char('c')) if key.modifiers == control => {
                    state.copy_selected_text()?;
                    state.message = "WordStar block copied to WIDE's internal clipboard".into();
                    return Ok(true);
                }
                (Some(KeyCode::Char('k')), KeyCode::Char('y')) if key.modifiers == control => {
                    state.delete_selected_text();
                    return Ok(true);
                }
                _ => {
                    state.message = "WordStar sequence not recognised · no action taken".into();
                    return Ok(true);
                }
            }
        }
    }
    if key.modifiers == control {
        match key.code {
            KeyCode::Char('e') => state.move_editor_cursors(CursorMotion::Up, false),
            // These chords are reserved by the application-wide standard:
            // Ctrl+S saves and Ctrl+X cuts. Keep the familiar arrow keys for
            // left/down movement rather than letting a profile steal them.
            KeyCode::Char('s' | 'x') => return Ok(false),
            KeyCode::Char('d') => state.move_editor_cursors(CursorMotion::Right, false),
            KeyCode::Char('r') => {
                state.scroll = state
                    .scroll
                    .saturating_sub(state.editor_viewport_height.max(1));
            }
            KeyCode::Char('c') => {
                state.scroll = state
                    .scroll
                    .saturating_add(state.editor_viewport_height.max(1));
            }
            KeyCode::Char('q' | 'k') => {
                state
                    .keybinding_interaction
                    .set_pending_sequence(PendingCommandSequence {
                        context: "wordstar".into(),
                        sequence: vec![key],
                        started: Instant::now(),
                    });
                state.message = if key.code == KeyCode::Char('q') {
                    r"WordStar prefix Ctrl+Q · use Ctrl+Q then S/D for line ends or R/C for document ends · Esc cancels".into()
                } else {
                    r"WordStar prefix Ctrl+K · use Ctrl+K then B/K to mark a block, C to copy, or Y to delete · Esc cancels".into()
                };
            }
            _ => return Ok(false),
        }
        return Ok(true);
    }
    Ok(false)
}
