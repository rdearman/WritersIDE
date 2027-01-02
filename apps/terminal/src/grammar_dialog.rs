use super::*;

#[derive(Clone, Debug)]
pub(super) struct GrammarProviderDialog {
    pub(super) provider: story_analysis::GrammarProviderKind,
    pub(super) endpoint: String,
    pub(super) selected: usize,
    pub(super) endpoint_cursor: usize,
    pub(super) editing_endpoint: bool,
    pub(super) rules: Option<GrammarRuleDialog>,
}

#[derive(Clone, Debug)]
pub(super) struct GrammarRuleDialog {
    pub(super) names: Vec<String>,
    pub(super) overrides: BTreeMap<String, bool>,
    pub(super) selected: usize,
    pub(super) filter: String,
    pub(super) adding_rule: bool,
    pub(super) new_rule: String,
}

impl AppState {
    pub(super) fn open_grammar_provider_dialog(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let config = self.app.proofreading_config()?;
        let endpoint_cursor = grapheme_count(&config.grammar.language_tool_endpoint);
        self.settings_dialogs
            .set_grammar_provider(GrammarProviderDialog {
                provider: config.grammar.provider,
                endpoint: config.grammar.language_tool_endpoint,
                selected: 0,
                endpoint_cursor,
                editing_endpoint: false,
                rules: None,
            });
        self.menu_state.close();
        self.message = "Grammar Engine Settings · ↑/↓ choose · ←/→ change engine · Enter edits endpoint · Ctrl+S saves · Esc cancels".into();
        Ok(())
    }

    pub(super) fn open_grammar_rules_dialog(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let config = self.app.proofreading_config()?;
        let mut names = if config.grammar.provider == story_analysis::GrammarProviderKind::Harper {
            story_analysis::harper_rule_names()
        } else {
            Vec::new()
        };
        names.extend(config.grammar.rule_overrides.keys().cloned());
        names.sort();
        names.dedup();
        self.settings_dialogs
            .set_grammar_provider(GrammarProviderDialog {
                provider: config.grammar.provider,
                endpoint: config.grammar.language_tool_endpoint,
                selected: 0,
                endpoint_cursor: 0,
                editing_endpoint: false,
                rules: Some(GrammarRuleDialog {
                    names,
                    overrides: config.grammar.rule_overrides,
                    selected: 0,
                    filter: String::new(),
                    adding_rule: false,
                    new_rule: String::new(),
                }),
            });
        self.menu_state.close();
        self.message = "Grammar Rules · type to filter · Space toggles · Ctrl+N adds an ID · Ctrl+S saves · Esc closes".into();
        Ok(())
    }

    pub(super) fn handle_grammar_provider_dialog_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut dialog) = self.settings_dialogs.take_grammar_provider() else {
            return Ok(());
        };
        if dialog.rules.is_some() {
            return self.handle_grammar_rules_dialog_key(dialog, key);
        }
        if dialog.editing_endpoint {
            match key.code {
                KeyCode::Esc => dialog.editing_endpoint = false,
                KeyCode::Enter => {
                    match story_analysis::LanguageToolGrammarProvider::new(&dialog.endpoint) {
                        Ok(_) => dialog.editing_endpoint = false,
                        Err(error) => {
                            self.message = format!("LanguageTool endpoint is invalid: {error}")
                        }
                    }
                }
                KeyCode::Left => dialog.endpoint_cursor = dialog.endpoint_cursor.saturating_sub(1),
                KeyCode::Right => {
                    dialog.endpoint_cursor =
                        (dialog.endpoint_cursor + 1).min(grapheme_count(&dialog.endpoint))
                }
                KeyCode::Home => dialog.endpoint_cursor = 0,
                KeyCode::End => dialog.endpoint_cursor = grapheme_count(&dialog.endpoint),
                KeyCode::Backspace if dialog.endpoint_cursor > 0 => {
                    let index = dialog.endpoint_cursor - 1;
                    let start = dialog
                        .endpoint
                        .grapheme_indices(true)
                        .nth(index)
                        .map(|(byte, _)| byte);
                    if let Some(start) = start {
                        let end = dialog
                            .endpoint
                            .grapheme_indices(true)
                            .nth(index + 1)
                            .map(|(byte, _)| byte)
                            .unwrap_or(dialog.endpoint.len());
                        dialog.endpoint.replace_range(start..end, "");
                        dialog.endpoint_cursor -= 1;
                    }
                }
                KeyCode::Delete => {
                    if let Some((start, _)) = dialog
                        .endpoint
                        .grapheme_indices(true)
                        .nth(dialog.endpoint_cursor)
                    {
                        let end = dialog
                            .endpoint
                            .grapheme_indices(true)
                            .nth(dialog.endpoint_cursor + 1)
                            .map(|(byte, _)| byte)
                            .unwrap_or(dialog.endpoint.len());
                        dialog.endpoint.replace_range(start..end, "");
                    }
                }
                KeyCode::Char(ch)
                    if !ch.is_control()
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    let byte = dialog
                        .endpoint
                        .grapheme_indices(true)
                        .nth(dialog.endpoint_cursor)
                        .map(|(byte, _)| byte)
                        .unwrap_or(dialog.endpoint.len());
                    dialog.endpoint.insert(byte, ch);
                    dialog.endpoint_cursor += 1;
                }
                _ => {}
            }
            self.settings_dialogs.set_grammar_provider(dialog);
            return Ok(());
        }
        match key.code {
            KeyCode::Esc => self.message = "Grammar settings unchanged".into(),
            KeyCode::Up | KeyCode::BackTab => dialog.selected = dialog.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Tab => dialog.selected = (dialog.selected + 1).min(1),
            KeyCode::Left | KeyCode::Right | KeyCode::Char(' ') if dialog.selected == 0 => {
                dialog.provider = match dialog.provider {
                    story_analysis::GrammarProviderKind::Harper => {
                        story_analysis::GrammarProviderKind::LanguageTool
                    }
                    story_analysis::GrammarProviderKind::LanguageTool => {
                        story_analysis::GrammarProviderKind::Harper
                    }
                };
            }
            KeyCode::Enter if dialog.selected == 0 => {
                dialog.provider = match dialog.provider {
                    story_analysis::GrammarProviderKind::Harper => {
                        story_analysis::GrammarProviderKind::LanguageTool
                    }
                    story_analysis::GrammarProviderKind::LanguageTool => {
                        story_analysis::GrammarProviderKind::Harper
                    }
                };
            }
            KeyCode::Enter if dialog.selected == 1 => dialog.editing_endpoint = true,
            KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                story_analysis::LanguageToolGrammarProvider::new(&dialog.endpoint)?;
                let mut config = self.app.proofreading_config()?;
                config.grammar.provider = dialog.provider;
                config.grammar.language_tool_endpoint = dialog.endpoint.clone();
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Grammar settings saved · {} · {}",
                    match dialog.provider {
                        story_analysis::GrammarProviderKind::Harper => "Harper (offline)",
                        story_analysis::GrammarProviderKind::LanguageTool => "LanguageTool (local)",
                    },
                    dialog.endpoint
                );
                return Ok(());
            }
            _ => {}
        }
        self.settings_dialogs.set_grammar_provider(dialog);
        Ok(())
    }

    pub(super) fn handle_grammar_rules_dialog_key(
        &mut self,
        mut parent: GrammarProviderDialog,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut dialog) = parent.rules.take() else {
            self.settings_dialogs.set_grammar_provider(parent);
            return Ok(());
        };
        if dialog.adding_rule {
            match key.code {
                KeyCode::Esc => {
                    dialog.adding_rule = false;
                    dialog.new_rule.clear();
                    self.message = "Adding a grammar rule cancelled".into();
                }
                KeyCode::Enter => {
                    let name = dialog.new_rule.trim().to_owned();
                    if name.is_empty() {
                        self.message = "Enter a grammar rule ID or Esc to cancel".into();
                    } else if parent.provider == story_analysis::GrammarProviderKind::Harper
                        && !story_analysis::harper_rule_names().contains(&name)
                    {
                        self.message = format!("Unknown Harper rule: {name}");
                    } else {
                        if !dialog.names.contains(&name) {
                            dialog.names.push(name.clone());
                            dialog.names.sort();
                        }
                        dialog.overrides.insert(name.clone(), true);
                        dialog.filter.clear();
                        dialog.selected = dialog
                            .names
                            .iter()
                            .position(|candidate| candidate == &name)
                            .unwrap_or(0);
                        dialog.adding_rule = false;
                        dialog.new_rule.clear();
                        self.message =
                            format!("Rule {name} enabled in this settings draft · Ctrl+S saves");
                    }
                }
                KeyCode::Backspace => {
                    dialog.new_rule.pop();
                }
                KeyCode::Char(character)
                    if !character.is_control()
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    if dialog.new_rule.len() < 128 {
                        dialog.new_rule.push(character);
                    }
                }
                _ => {}
            }
        } else {
            match key.code {
                KeyCode::Esc => {
                    self.message = "Grammar rule changes discarded".into();
                    return Ok(());
                }
                KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    let mut config = self.app.proofreading_config()?;
                    config.grammar.rule_overrides = dialog.overrides;
                    self.app.save_proofreading_config(&config)?;
                    self.message = "Grammar rule settings saved".into();
                    return Ok(());
                }
                KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    dialog.adding_rule = true;
                    dialog.new_rule.clear();
                    self.message = if parent.provider == story_analysis::GrammarProviderKind::Harper
                    {
                        "Enter a Harper rule name · Enter adds it enabled · Esc cancels".into()
                    } else {
                        "Enter a LanguageTool rule ID · Enter adds it enabled · Esc cancels".into()
                    };
                }
                KeyCode::Up | KeyCode::BackTab => {
                    dialog.selected = dialog.selected.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Tab => {
                    let count = filtered_grammar_rule_indices(&dialog).len();
                    if count > 0 {
                        dialog.selected = (dialog.selected + 1).min(count - 1);
                    }
                }
                KeyCode::Char(' ') | KeyCode::Enter => {
                    if let Some(index) = filtered_grammar_rule_indices(&dialog)
                        .get(dialog.selected)
                        .copied()
                    {
                        let name = dialog.names[index].clone();
                        let enabled = dialog.overrides.get(&name).copied().unwrap_or(true);
                        dialog.overrides.insert(name.clone(), !enabled);
                        self.message = format!(
                            "Rule {name} {} in this settings draft · Ctrl+S saves",
                            if enabled { "disabled" } else { "enabled" }
                        );
                    }
                }
                KeyCode::Backspace => {
                    dialog.filter.pop();
                    dialog.selected = 0;
                }
                KeyCode::Char(character)
                    if !character.is_control()
                        && !key
                            .modifiers
                            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    dialog.filter.push(character);
                    dialog.selected = 0;
                }
                _ => {}
            }
        }
        parent.rules = Some(dialog);
        self.settings_dialogs.set_grammar_provider(parent);
        Ok(())
    }
}

pub(super) fn draw_grammar_provider_dialog_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.settings_dialogs.grammar_provider() else {
        return;
    };
    if dialog.rules.is_some() {
        draw_grammar_rules_dialog_overlay(f, dialog);
        return;
    }
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(78);
    let height = 10.min(area.height.saturating_sub(2));
    if width < 40 || height < 8 {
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
        .title(" Grammar Engine Settings ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let provider = match dialog.provider {
        story_analysis::GrammarProviderKind::Harper => "Harper · embedded and offline",
        story_analysis::GrammarProviderKind::LanguageTool => "LanguageTool · local server",
    };
    let endpoint = if dialog.editing_endpoint {
        let byte = dialog
            .endpoint
            .grapheme_indices(true)
            .nth(dialog.endpoint_cursor)
            .map(|(byte, _)| byte)
            .unwrap_or(dialog.endpoint.len());
        format!("{}│{}", &dialog.endpoint[..byte], &dialog.endpoint[byte..])
    } else {
        dialog.endpoint.clone()
    };
    let values = [
        Line::from(format!(
            "{} Grammar provider: {provider}",
            if dialog.selected == 0 { "›" } else { " " }
        )),
        Line::from(format!(
            "{} Local LanguageTool address: {}",
            if dialog.selected == 1 { "›" } else { " " },
            endpoint
        )),
        Line::from(
            "Harper works without a service. LanguageTool sends text only to the address above.",
        ),
        Line::from(if dialog.editing_endpoint {
            "Edit address · Enter accepts · Esc cancels address edit"
        } else {
            "↑/↓ or Tab select · ←/→ or Enter change/edit · Ctrl+S saves · Esc cancels"
        }),
    ];
    f.render_widget(
        Paragraph::new(values.to_vec()).wrap(Wrap { trim: false }),
        inner,
    );
}

fn filtered_grammar_rule_indices(dialog: &GrammarRuleDialog) -> Vec<usize> {
    let filter = dialog.filter.trim().to_lowercase();
    dialog
        .names
        .iter()
        .enumerate()
        .filter_map(|(index, name)| {
            (filter.is_empty() || name.to_lowercase().contains(&filter)).then_some(index)
        })
        .collect()
}

fn draw_grammar_rules_dialog_overlay(f: &mut ratatui::Frame<'_>, parent: &GrammarProviderDialog) {
    let Some(dialog) = &parent.rules else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(88);
    let height = area.height.saturating_sub(2).min(19);
    if width < 36 || height < 8 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let provider = match parent.provider {
        story_analysis::GrammarProviderKind::Harper => "Harper",
        story_analysis::GrammarProviderKind::LanguageTool => "LanguageTool",
    };
    let block = Block::default()
        .title(format!(" Grammar Rule Settings · {provider} "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let mut lines = Vec::new();
    if dialog.adding_rule {
        lines.push(Line::from(format!("New rule ID: {}▏", dialog.new_rule)));
        lines.push(Line::from("Enter adds enabled · Esc cancels"));
    } else {
        lines.push(Line::from(format!("Filter: {}▏", dialog.filter)));
        let indices = filtered_grammar_rule_indices(dialog);
        if indices.is_empty() {
            lines.push(Line::from(
                if parent.provider == story_analysis::GrammarProviderKind::LanguageTool {
                    "No LanguageTool rule IDs configured; Ctrl+N adds an ID from a finding"
                } else {
                    "No rules match this filter"
                },
            ));
        } else {
            let visible = inner.height.saturating_sub(4) as usize;
            let start = dialog.selected.saturating_sub(visible / 2);
            for (relative, index) in indices
                .iter()
                .copied()
                .enumerate()
                .skip(start)
                .take(visible)
            {
                let name = &dialog.names[index];
                let state = match dialog.overrides.get(name) {
                    Some(true) => "enabled",
                    Some(false) => "disabled",
                    None => "default enabled",
                };
                lines.push(Line::from(format!(
                    "{} {} · {state}",
                    if relative == dialog.selected {
                        "›"
                    } else {
                        " "
                    },
                    name
                )));
            }
        }
        lines.push(Line::from(
            "Type filters · ↑/↓ select · Space toggles · Ctrl+N adds rule ID",
        ));
        lines.push(Line::from("Ctrl+S saves · Esc discards changes"));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
}
