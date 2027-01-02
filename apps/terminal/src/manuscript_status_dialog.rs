//! Manuscript status configuration dialogue lifecycle, input and rendering.

use super::*;

impl AppState {
    pub(super) fn open_manuscript_status_settings(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.settings_dialogs
            .set_manuscript_status(ManuscriptStatusSettings {
                definitions: self.app.list_manuscript_statuses()?,
                selected: 0,
                editing_label: false,
                adding_status: false,
                new_status_label: String::new(),
            });
        Ok(())
    }

    pub(super) fn save_manuscript_status_settings(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(settings) = self.settings_dialogs.manuscript_status() else {
            return Ok(());
        };
        self.app.update_manuscript_statuses(&settings.definitions)?;
        self.settings_dialogs.clear_manuscript_status();
        self.message = "Manuscript status choices saved to this project".into();
        Ok(())
    }
}

pub(super) fn handle_key(
    s: &mut AppState,
    k: KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(settings) = s.settings_dialogs.manuscript_status_mut() {
        if settings.adding_status {
            match k.code {
                KeyCode::Esc => {
                    settings.adding_status = false;
                    settings.new_status_label.clear();
                }
                KeyCode::Enter => {
                    let label = settings.new_status_label.trim().to_owned();
                    if label.is_empty() {
                        s.message = "Enter a status name, or Esc to cancel".into();
                        return Ok(false);
                    }
                    let next_code = settings
                        .definitions
                        .iter()
                        .filter_map(|definition| match definition.status {
                            SceneStatus::Custom(code) => Some(code),
                            _ => None,
                        })
                        .max()
                        .unwrap_or(0)
                        .checked_add(1);
                    let Some(code) = next_code else {
                        s.message = "No more custom status identifiers are available".into();
                        return Ok(false);
                    };
                    let position = settings.definitions.len() as u32;
                    settings
                        .definitions
                        .push(story_core::ManuscriptStatusDefinition {
                            status: SceneStatus::Custom(code),
                            label,
                            position,
                            enabled: true,
                        });
                    settings.selected = settings.definitions.len() - 1;
                    settings.adding_status = false;
                    settings.new_status_label.clear();
                }
                KeyCode::Backspace => {
                    settings.new_status_label.pop();
                }
                KeyCode::Char(character)
                    if !k.modifiers.contains(KeyModifiers::CONTROL)
                        && !k.modifiers.contains(KeyModifiers::ALT)
                        && settings.new_status_label.chars().count() < 40 =>
                {
                    settings.new_status_label.push(character);
                }
                _ => {}
            }
            return Ok(false);
        }
        if settings.editing_label {
            match k.code {
                KeyCode::Esc => settings.editing_label = false,
                KeyCode::Enter => settings.editing_label = false,
                KeyCode::Backspace => {
                    settings.definitions[settings.selected].label.pop();
                }
                KeyCode::Char(character)
                    if !k.modifiers.contains(KeyModifiers::CONTROL)
                        && !k.modifiers.contains(KeyModifiers::ALT)
                        && settings.definitions[settings.selected]
                            .label
                            .chars()
                            .count()
                            < 40 =>
                {
                    settings.definitions[settings.selected]
                        .label
                        .push(character);
                }
                _ => {}
            }
            return Ok(false);
        }
        match k.code {
            KeyCode::Esc => {
                s.settings_dialogs.clear_manuscript_status();
                s.message = "Manuscript status changes cancelled".into();
            }
            KeyCode::Up => {
                settings.selected = settings.selected.saturating_sub(1);
            }
            KeyCode::Down => {
                settings.selected =
                    (settings.selected + 1).min(settings.definitions.len().saturating_sub(1));
            }
            KeyCode::Left | KeyCode::Right => {
                let current = settings.selected;
                let target = if k.code == KeyCode::Left {
                    current.saturating_sub(1)
                } else {
                    (current + 1).min(settings.definitions.len().saturating_sub(1))
                };
                settings.definitions.swap(current, target);
                settings.selected = target;
                for (position, definition) in settings.definitions.iter_mut().enumerate() {
                    definition.position = position as u32;
                }
            }
            KeyCode::Char(' ') => {
                let enabled_count = settings
                    .definitions
                    .iter()
                    .filter(|item| item.enabled)
                    .count();
                let item = &mut settings.definitions[settings.selected];
                if item.enabled && enabled_count == 1 {
                    s.message = "At least one manuscript status must remain available".into();
                } else {
                    item.enabled = !item.enabled;
                }
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                settings.editing_label = true;
            }
            KeyCode::Char('a') | KeyCode::Char('A') => {
                settings.adding_status = true;
                settings.new_status_label.clear();
                s.message = "New manuscript status · type a name · Enter adds · Esc cancels".into();
            }
            KeyCode::Enter => {
                if let Err(error) = s.save_manuscript_status_settings() {
                    s.message = format!("Status choices were not saved: {error}");
                }
            }
            _ => {}
        }
        return Ok(false);
    }
    Ok(false)
}

pub(super) fn draw_manuscript_status_settings_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(settings) = s.settings_dialogs.manuscript_status() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(68);
    let height = (settings.definitions.len() as u16 + 6).min(area.height.saturating_sub(2));
    if width < 34 || height < 7 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Manuscript Status Choices ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let mut lines = settings
        .definitions
        .iter()
        .enumerate()
        .map(|(index, definition)| {
            let selected = index == settings.selected;
            let enabled = if definition.enabled { "[x]" } else { "[ ]" };
            let label = if selected && settings.editing_label {
                format!("{enabled} {}▏", definition.label)
            } else {
                format!("{enabled} {}", definition.label)
            };
            Line::from(Span::styled(
                format!("{} {label}", if selected { "▸" } else { " " }),
                if selected {
                    Style::default().fg(Color::White).bg(Color::Blue)
                } else {
                    Style::default()
                },
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from(if settings.adding_status {
        format!(
            "New status: {}▏ · Enter add · Esc cancel",
            settings.new_status_label
        )
    } else {
        "↑/↓ select · Space enable · R rename · A add · ←/→ reorder".into()
    }));
    lines.push(Line::from("Enter save · Esc cancel"));
    f.render_widget(Paragraph::new(lines), inner);
}
