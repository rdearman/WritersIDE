//! Semantic index marking and safe management workflows.

use crate::{
    AppState, HelpPanel, PendingSemanticIndexEntry, Workspace, editor_position_byte, grapheme_count,
};
use crossterm::event::{KeyCode, KeyEvent};
use unicode_segmentation::UnicodeSegmentation;

impl AppState {
    pub(crate) fn begin_semantic_index_entry(&mut self) {
        if self.workspace != Workspace::Editor
            || !self
                .focused_registered_pane()
                .is_some_and(|pane| pane.workspace == Workspace::Editor)
        {
            self.message = "Mark Index Entry is available from a focused manuscript editor".into();
            return;
        }
        let Some(scene_id) = self.focused_scene_id() else {
            self.message = "Select manuscript text in a Scene before marking an index entry".into();
            return;
        };
        let Some(((start_row, start_col), (end_row, end_col))) = self.selection_bounds() else {
            self.message =
                "Select the passage to index, then choose Insert → Mark Index Entry".into();
            return;
        };
        let Some(buffer_id) = self.focused_registered_buffer_identity().map(str::to_owned) else {
            self.message = "The focused manuscript buffer is unavailable".into();
            return;
        };
        let Some(buffer) = self.editor.get_buffer(&buffer_id) else {
            self.message = "The focused manuscript buffer is unavailable".into();
            return;
        };
        let source = buffer.lines().join("\n");
        let start = editor_position_byte(buffer.lines(), start_row, start_col);
        let end = editor_position_byte(buffer.lines(), end_row, end_col);
        let Some(quote) = source
            .get(start..end)
            .filter(|quote| !quote.trim().is_empty())
        else {
            self.message = "Select non-empty manuscript text to mark for the index".into();
            return;
        };
        let prefix = source[..start]
            .graphemes(true)
            .rev()
            .take(3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>();
        let suffix = source[end..].graphemes(true).take(3).collect::<String>();
        self.document_insertion_state
            .set_semantic_index_entry(PendingSemanticIndexEntry {
                entry_id: None,
                scene_id,
                buffer_id,
                buffer_revision: buffer.revision,
                start_byte: start as u64,
                end_byte: end as u64,
                quote: quote.to_owned(),
                prefix,
                suffix,
                stage: 0,
                term: String::new(),
                subentry: None,
                sort_as: None,
                see: None,
                see_also: None,
            });
        self.mode = Some('E');
        self.prompt = quote.split_whitespace().collect::<Vec<_>>().join(" ");
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = "Index term · selected text is prefilled · edit the subject label and press Enter · Esc cancels".into();
    }

    pub(crate) fn open_semantic_index_entry_manager(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let entries = self.app.list_semantic_index_entries()?;
        let lines = if entries.is_empty() {
            vec!["No semantic index entries have been marked yet".into()]
        } else {
            entries
                .iter()
                .map(|record| {
                    let subentry = record
                        .entry
                        .subentry
                        .as_deref()
                        .map(|value| format!(" → {value}"))
                        .unwrap_or_default();
                    let stale = if record.anchor_state == "current" {
                        ""
                    } else {
                        " · passage needs review"
                    };
                    format!(
                        "{}{} · “{}”{}",
                        record.entry.term, subentry, record.quote, stale
                    )
                })
                .collect()
        };
        self.help_panel = Some(HelpPanel {
            title: "Semantic Index Entries".into(),
            lines,
            scroll: 0,
        });
        self.message = "↑/↓ choose · Enter edits the subject and cross-references · Delete opens safe removal confirmation · Esc closes".into();
        Ok(())
    }

    pub(crate) fn handle_semantic_index_manager_key(
        &mut self,
        key: KeyEvent,
        title: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if title == "Semantic Index Entries" {
            let Some(panel) = self.help_panel.as_ref() else {
                return Ok(true);
            };
            let selected = panel.scroll;
            let entries = self.app.list_semantic_index_entries()?;
            match key.code {
                KeyCode::Esc => {
                    self.help_panel = None;
                    self.message = "Semantic index entry manager closed".into();
                }
                KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End => {
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.scroll = match key.code {
                            KeyCode::Up => panel.scroll.saturating_sub(1),
                            KeyCode::Down => panel
                                .scroll
                                .saturating_add(1)
                                .min(entries.len().saturating_sub(1)),
                            KeyCode::Home => 0,
                            KeyCode::End => entries.len().saturating_sub(1),
                            _ => unreachable!(),
                        };
                    }
                }
                KeyCode::Enter => {
                    let Some(record) = entries.get(selected) else {
                        return Ok(true);
                    };
                    let entry = &record.entry;
                    self.help_panel = None;
                    self.document_insertion_state.set_semantic_index_entry(
                        PendingSemanticIndexEntry {
                            entry_id: Some(entry.id),
                            scene_id: record.scene_id,
                            buffer_id: String::new(),
                            buffer_revision: 0,
                            start_byte: record.start_byte,
                            end_byte: record.end_byte,
                            quote: record.quote.clone(),
                            prefix: String::new(),
                            suffix: String::new(),
                            stage: 0,
                            term: entry.term.clone(),
                            subentry: entry.subentry.clone(),
                            sort_as: entry.sort_as.clone(),
                            see: entry.see.clone(),
                            see_also: entry.see_also.clone(),
                        },
                    );
                    self.mode = Some('E');
                    self.prompt = entry.term.clone();
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.message = "Edit index term · Enter moves through the existing optional fields · Esc cancels without changes".into();
                }
                KeyCode::Delete | KeyCode::Backspace => {
                    let Some(record) = entries.get(selected) else {
                        return Ok(true);
                    };
                    self.help_panel = Some(HelpPanel {
                        title: format!("Confirm Index Entry Removal · {}", record.entry.id),
                        lines: vec![
                            format!("Remove “{}” from generated indexes?", record.entry.term),
                            "Cancel".into(),
                            "Remove index entry".into(),
                        ],
                        scroll: 1,
                    });
                    self.message =
                        "↑/↓ choose · Enter confirms · Esc cancels · manuscript text is unchanged"
                            .into();
                }
                _ => {}
            }
            return Ok(true);
        }
        let Some(id_text) = title.strip_prefix("Confirm Index Entry Removal · ") else {
            return Ok(false);
        };
        match key.code {
            KeyCode::Esc => self.open_semantic_index_entry_manager()?,
            KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End => {
                if let Some(panel) = self.help_panel.as_mut() {
                    panel.scroll = match key.code {
                        KeyCode::Up => panel.scroll.saturating_sub(1),
                        KeyCode::Down => panel.scroll.saturating_add(1).min(2),
                        KeyCode::Home => 0,
                        KeyCode::End => 2,
                        _ => unreachable!(),
                    };
                }
            }
            KeyCode::Enter => {
                if self
                    .help_panel
                    .as_ref()
                    .is_some_and(|panel| panel.scroll == 2)
                {
                    let id = story_core::IndexEntryId(
                        uuid::Uuid::parse_str(id_text)
                            .map_err(|error| format!("invalid index entry identity: {error}"))?,
                    );
                    self.app.delete_semantic_index_entry(id)?;
                    self.open_semantic_index_entry_manager()?;
                    self.message = "Index entry removed · source manuscript is unchanged".into();
                } else {
                    self.open_semantic_index_entry_manager()?;
                }
            }
            _ => {}
        }
        Ok(true)
    }

    pub(crate) fn save_semantic_index_entry(
        &mut self,
        term: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut pending) = self.document_insertion_state.take_semantic_index_entry() else {
            self.message = "Index entry form expired · no index mark was created".into();
            return Ok(());
        };
        if pending.stage == 0 && term.trim().is_empty() {
            self.document_insertion_state
                .set_semantic_index_entry(pending);
            self.mode = Some('E');
            self.message = "Index term cannot be empty · enter a subject or press Esc".into();
            return Ok(());
        }
        if pending.stage == 0 {
            pending.term = term.trim().to_owned();
            pending.stage = 1;
        } else {
            let value = (!term.trim().is_empty()).then(|| term.trim().to_owned());
            match pending.stage {
                1 => pending.subentry = value,
                2 => pending.sort_as = value,
                3 => pending.see = value,
                4 => pending.see_also = value,
                _ => unreachable!("index form stage is bounded"),
            }
            pending.stage += 1;
        }
        if pending.stage <= 4 {
            let (label, hint) = match pending.stage {
                1 => ("Subentry", "optional; use this for a nested subject"),
                2 => ("Sort as", "optional; leave blank for the visible term"),
                3 => ("See", "optional; enter a replacement term"),
                4 => ("See also", "optional; enter a related term"),
                _ => unreachable!("index form stage is bounded"),
            };
            self.mode = Some('E');
            self.prompt = match pending.stage {
                1 => pending.subentry.clone().unwrap_or_default(),
                2 => pending.sort_as.clone().unwrap_or_default(),
                3 => pending.see.clone().unwrap_or_default(),
                4 => pending.see_also.clone().unwrap_or_default(),
                _ => String::new(),
            };
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.prompt_selection_anchor = None;
            self.message = format!("{label} · {hint} · Enter continues · Esc cancels");
            self.document_insertion_state
                .set_semantic_index_entry(pending);
            return Ok(());
        }
        let was_edit = pending.entry_id.is_some();
        let id = if let Some(id) = pending.entry_id {
            self.app.update_semantic_index_entry(
                id,
                &pending.term,
                pending.subentry.as_deref(),
                pending.sort_as.as_deref(),
                pending.see.as_deref(),
                pending.see_also.as_deref(),
            )?;
            id
        } else {
            let Some(buffer) = self.editor.get_buffer(&pending.buffer_id) else {
                self.message =
                    "The source manuscript buffer closed · no index mark was created".into();
                return Ok(());
            };
            if buffer.revision != pending.buffer_revision {
                self.message = "The selected manuscript changed while the index form was open · select the passage again".into();
                return Ok(());
            }
            self.persist_manuscript_buffer(&pending.buffer_id)?;
            self.app.create_semantic_index_entry(
                pending.scene_id,
                pending.start_byte,
                pending.end_byte,
                &pending.quote,
                &pending.prefix,
                &pending.suffix,
                &pending.term,
                pending.subentry.as_deref(),
                pending.sort_as.as_deref(),
                pending.see.as_deref(),
                pending.see_also.as_deref(),
            )?
        };
        if was_edit {
            self.open_semantic_index_entry_manager()?;
            self.message = format!("Index entry “{}” updated · {}", pending.term, id);
        } else {
            self.message = format!("Index entry “{}” saved · {}", pending.term, id);
        }
        Ok(())
    }
}
