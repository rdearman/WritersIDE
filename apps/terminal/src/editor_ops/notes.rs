//! Footnote and endnote insertion and manuscript-note management.

use crate::{
    AppState, HelpPanel, Workspace, editor_position_byte, editor_position_from_byte,
    footnote_body_offset_at, remove_note_and_references, semantic_note_definitions,
};
use crossterm::event::{KeyCode, KeyEvent};

impl AppState {
    pub(crate) fn insert_footnote_at_cursor(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Editor
            || !self
                .focused_registered_pane()
                .is_some_and(|pane| pane.workspace == Workspace::Editor)
        {
            self.message = "Footnotes can be inserted from a focused manuscript editor".into();
            return Ok(());
        }
        if self.narrowed_passage.is_some() {
            self.message = "Finish the narrowed passage before inserting a footnote".into();
            return Ok(());
        }
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("focused manuscript buffer is unavailable")?
            .to_owned();
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        let original = buffer.lines().join("\n");
        let cursor = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
        if !original.is_char_boundary(cursor) {
            return Err("editor cursor is not at a UTF-8 boundary".into());
        }

        if let Some(body_offset) = footnote_body_offset_at(&original, cursor)
            && let Some(position) = editor_position_from_byte(&original, body_offset)
        {
            self.cursor = position;
            self.editor_selection = None;
            if let Some(pane) = self.focused_registered_pane_mut() {
                pane.cursor = position;
                pane.editor_selection = None;
            }
            self.message =
                "Editing the existing footnote · Esc keeps the note and returns to prose".into();
            return Ok(());
        }

        let selection = self.editor_selection.map(|anchor| {
            let anchor = editor_position_byte(
                self.editor
                    .get_buffer(&buffer_id)
                    .expect("focused buffer remains loaded")
                    .lines(),
                anchor.0,
                anchor.1,
            );
            anchor.min(cursor)..anchor.max(cursor)
        });
        // A selected passage is the prose the note refers to, not text to
        // replace. Place the reference at the selection's trailing edge and
        // retain the complete source passage.
        let insertion_position = selection.as_ref().map_or(cursor, |range| range.end);
        if insertion_position > original.len() || !original.is_char_boundary(insertion_position) {
            return Err("selected manuscript range is no longer a UTF-8 boundary".into());
        }
        let mut number = 1u64;
        let label = loop {
            let candidate = format!("wide-note-{number}");
            if !original.contains(&format!("[^{candidate}]"))
                && !original.contains(&format!("[^{candidate}]:"))
            {
                break candidate;
            }
            number = number
                .checked_add(1)
                .ok_or("could not allocate a unique footnote label")?;
        };
        let reference = format!("[^{label}]");
        let mut updated =
            String::with_capacity(original.len() + reference.len() + label.len() + 16);
        updated.push_str(&original[..insertion_position]);
        updated.push_str(&reference);
        updated.push_str(&original[insertion_position..]);
        let separator = if updated.is_empty() || updated.ends_with("\n\n") {
            ""
        } else if updated.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        updated.push_str(separator);
        updated.push_str(&format!("[^{label}]: "));
        let body_offset = updated.len();

        self.push_undo_for_buffer(&buffer_id);
        let before = original;
        let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.remap_pane_views_after_shared_text_change(&buffer_id, &before, &updated);
        let position = editor_position_from_byte(&updated, body_offset)
            .ok_or("new footnote body is not at a UTF-8 boundary")?;
        self.cursor = position;
        self.editor_selection = None;
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.cursor = position;
            pane.editor_selection = None;
        }
        self.message = "Footnote inserted · type note text here · Undo available".into();
        Ok(())
    }

    pub(crate) fn open_manuscript_note_manager(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.narrowed_passage.is_some() {
            self.message = "Finish the narrowed passage before managing manuscript notes".into();
            return Ok(());
        }
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "Focus a manuscript document before managing notes".into();
            return Ok(());
        };
        self.open_manuscript_note_manager_for_buffer(&buffer_id)
    }

    fn open_manuscript_note_manager_for_buffer(
        &mut self,
        buffer_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(buffer) = self.editor.get_buffer(buffer_id) else {
            self.message = "The manuscript document for this note list is no longer open".into();
            return Ok(());
        };
        let source = buffer.lines().join("\n");
        let notes = semantic_note_definitions(&source);
        let lines = if notes.is_empty() {
            vec!["No footnotes or endnotes are defined in this document".into()]
        } else {
            notes
                .iter()
                .map(|(label, _, body)| {
                    let preview = if body.is_empty() {
                        "(empty note)".into()
                    } else {
                        body.chars().take(72).collect::<String>()
                    };
                    format!("{label} · {preview}")
                })
                .collect()
        };
        self.help_panel = Some(HelpPanel {
            title: format!("Manuscript Notes · {buffer_id}"),
            lines,
            scroll: 0,
        });
        self.message = "↑/↓ choose · Enter opens note text · Delete removes the note and its references · Esc closes".into();
        Ok(())
    }

    pub(crate) fn handle_manuscript_note_manager_key(
        &mut self,
        key: KeyEvent,
        title: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(buffer_id) = title.strip_prefix("Manuscript Notes · ") {
            let Some(panel) = self.help_panel.as_ref() else {
                return Ok(());
            };
            let selected = panel.scroll;
            let Some(buffer) = self.editor.get_buffer(buffer_id) else {
                self.help_panel = None;
                self.message =
                    "The manuscript document for this note list is no longer open".into();
                return Ok(());
            };
            let source = buffer.lines().join("\n");
            let notes = semantic_note_definitions(&source);
            match key.code {
                KeyCode::Esc => {
                    self.help_panel = None;
                    self.message = "Note list closed".into();
                }
                KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End => {
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.scroll = match key.code {
                            KeyCode::Up => panel.scroll.saturating_sub(1),
                            KeyCode::Down => panel
                                .scroll
                                .saturating_add(1)
                                .min(notes.len().saturating_sub(1)),
                            KeyCode::Home => 0,
                            KeyCode::End => notes.len().saturating_sub(1),
                            _ => unreachable!(),
                        };
                    }
                }
                KeyCode::Enter => {
                    let Some((_, byte, _)) = notes.get(selected) else {
                        return Ok(());
                    };
                    let position = editor_position_from_byte(&source, *byte).unwrap_or((0, 0));
                    self.help_panel = None;
                    self.cursor = position;
                    self.editor_selection = None;
                    if let Some(pane) = self.focused_registered_pane_mut() {
                        pane.cursor = position;
                        pane.editor_selection = None;
                    }
                    self.message = "Editing note text · Esc returns to manuscript prose".into();
                }
                KeyCode::Delete | KeyCode::Backspace => {
                    let Some((label, _, body)) = notes.get(selected) else {
                        return Ok(());
                    };
                    self.help_panel = Some(HelpPanel {
                        title: format!("Confirm Note Removal · {buffer_id} · {label}"),
                        lines: vec![
                            format!("Remove note “{label}” and every reference to it?"),
                            format!("Body: {}", body.chars().take(120).collect::<String>()),
                            "Cancel".into(),
                            "Remove note and references".into(),
                        ],
                        scroll: 2,
                    });
                    self.message =
                        "↑/↓ choose · Enter confirms · Esc cancels · Undo restores the whole edit"
                            .into();
                }
                _ => {}
            }
            return Ok(());
        }
        let Some(confirmation) = title.strip_prefix("Confirm Note Removal · ") else {
            return Ok(());
        };
        let Some((buffer_id, label)) = confirmation.split_once(" · ") else {
            self.help_panel = None;
            self.message = "The note removal confirmation is invalid".into();
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => self.open_manuscript_note_manager_for_buffer(buffer_id)?,
            KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End => {
                if let Some(panel) = self.help_panel.as_mut() {
                    panel.scroll = match key.code {
                        KeyCode::Up => panel.scroll.saturating_sub(1),
                        KeyCode::Down => panel.scroll.saturating_add(1).min(3),
                        KeyCode::Home => 0,
                        KeyCode::End => 3,
                        _ => unreachable!(),
                    };
                }
            }
            KeyCode::Enter => {
                if self
                    .help_panel
                    .as_ref()
                    .is_some_and(|panel| panel.scroll == 3)
                {
                    let Some(buffer) = self.editor.get_buffer(buffer_id) else {
                        self.help_panel = None;
                        self.message =
                            "The manuscript document for this note list is no longer open".into();
                        return Ok(());
                    };
                    let before = buffer.lines().join("\n");
                    let Some(updated) = remove_note_and_references(&before, label) else {
                        self.open_manuscript_note_manager_for_buffer(buffer_id)?;
                        self.message = "The note changed or no longer has a definition; no manuscript text was removed".into();
                        return Ok(());
                    };
                    self.push_undo_for_buffer(buffer_id);
                    if let Some(buffer) = self.editor.get_buffer_mut(buffer_id) {
                        buffer.replace_lines(updated.split('\n').map(str::to_owned).collect());
                        buffer.dirty = true;
                    }
                    self.update_narrowed_passage_with_text(&before, &updated);
                    self.remap_pane_views_after_shared_text_change(buffer_id, &before, &updated);
                    let position =
                        editor_position_from_byte(&updated, updated.len()).unwrap_or((0, 0));
                    self.cursor = position;
                    self.editor_selection = None;
                    if let Some(pane) = self.focused_registered_pane_mut() {
                        pane.cursor = position;
                        pane.editor_selection = None;
                    }
                    self.open_manuscript_note_manager_for_buffer(buffer_id)?;
                    self.message =
                        format!("Note “{label}” and its references removed · Undo restores them");
                } else {
                    self.open_manuscript_note_manager_for_buffer(buffer_id)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
