use super::{
    AnalyticsReportDialog, AppState, cycle_report_cross_tab, cycle_report_dimension,
    cycle_report_measure, diagnostics, report_dimension_label, report_measure_label,
    report_scope_labels,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
};

pub(super) fn draw_analytics_export_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = s.analytics_dialog_state.export_picker() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(54);
    let height = 14.min(area.height.saturating_sub(2));
    if width < 28 || height < 9 {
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
        .title(" Export Analysis Report ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let options = [
        "CSV · comma-separated values",
        "TSV · tab-separated values",
        "Markdown · structured headings and lists",
        "Plain text · readable category sections",
        "HTML · semantic report document",
        "SVG · scene status chart",
        "SVG · plotline coverage chart",
        "SVG · character coverage chart",
        "SVG · location coverage chart",
        "SVG · POV distribution chart",
        "SVG · actual vs planned words chart",
        "SVG · scene purpose distribution chart",
    ];
    let visible_options = inner.height.saturating_sub(1).max(1) as usize;
    let first_option = picker
        .selected
        .saturating_sub(visible_options.saturating_sub(1));
    let last_option = first_option
        .saturating_add(visible_options)
        .min(options.len());
    let mut lines = options
        .iter()
        .enumerate()
        .skip(first_option)
        .take(last_option.saturating_sub(first_option))
        .map(|(index, label)| {
            let selected = index == picker.selected;
            let style = if selected {
                Style::default().fg(Color::White).bg(Color::Blue)
            } else {
                Style::default()
            };
            Line::from(Span::styled(
                format!("{} {label}", if selected { "▸" } else { " " }),
                style,
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from("↑/↓ choose · Enter export · Esc cancel"));
    f.render_widget(Paragraph::new(lines), inner);
}

pub(super) fn handle_key(
    s: &mut AppState,
    k: KeyEvent,
) -> Result<bool, Box<dyn std::error::Error>> {
    if s.analytics_dialog_state.report_dialog().is_none() {
        return Ok(false);
    }
    let Some(dialog) = s.analytics_dialog_state.report_dialog_mut() else {
        return Ok(false);
    };
    match dialog {
        AnalyticsReportDialog::Builder {
            name,
            dimension,
            cross_tab_by,
            measure,
            scope_choices,
            scope_node_id,
            publication_profile_name,
            scope_index,
            filters,
            selected_filters,
            filter_index,
            focus,
            ..
        } => match k.code {
            KeyCode::Esc => {
                s.analytics_dialog_state.clear_report_dialog();
                s.message = "Report Builder cancelled · no report saved".into();
            }
            KeyCode::Tab | KeyCode::Down => *focus = (*focus + 1) % 6,
            KeyCode::BackTab | KeyCode::Up => *focus = (*focus + 5) % 6,
            KeyCode::Left | KeyCode::Right if *focus == 1 => {
                *dimension = cycle_report_dimension(*dimension, k.code == KeyCode::Right);
                if *cross_tab_by == Some(*dimension) {
                    *cross_tab_by = None;
                }
            }
            KeyCode::Left | KeyCode::Right if *focus == 2 => {
                *cross_tab_by =
                    cycle_report_cross_tab(*cross_tab_by, *dimension, k.code == KeyCode::Right);
            }
            KeyCode::Left | KeyCode::Right if *focus == 3 => {
                *measure = cycle_report_measure(*measure, k.code == KeyCode::Right);
            }
            KeyCode::Left | KeyCode::Right if *focus == 4 && !scope_choices.is_empty() => {
                *scope_index = if k.code == KeyCode::Right {
                    (*scope_index + 1) % scope_choices.len()
                } else {
                    (*scope_index + scope_choices.len() - 1) % scope_choices.len()
                };
                *scope_node_id = scope_choices
                    .get(*scope_index)
                    .and_then(|choice| choice.node_id.clone());
                *publication_profile_name = scope_choices
                    .get(*scope_index)
                    .and_then(|choice| choice.publication_profile_name.clone());
            }
            KeyCode::Left | KeyCode::Right if *focus == 5 && !filters.is_empty() => {
                *filter_index = if k.code == KeyCode::Right {
                    (*filter_index + 1) % filters.len()
                } else {
                    (*filter_index + filters.len() - 1) % filters.len()
                };
            }
            KeyCode::Char('a' | 'A') if k.modifiers == KeyModifiers::ALT && *focus == 5 => {
                if let Some(filter) = filters
                    .get(*filter_index)
                    .and_then(|choice| choice.filter.clone())
                {
                    if selected_filters.contains(&filter) {
                        s.message = "That report filter is already selected".into();
                    } else {
                        selected_filters.push(filter);
                        s.message = format!(
                            "Added report filter · {} active AND filter(s)",
                            selected_filters.len()
                        );
                    }
                } else {
                    selected_filters.clear();
                    s.message = "Report filters cleared".into();
                }
            }
            KeyCode::Char('r' | 'R') if k.modifiers == KeyModifiers::ALT && *focus == 5 => {
                if selected_filters.pop().is_some() {
                    s.message = format!(
                        "Removed last report filter · {} active AND filter(s)",
                        selected_filters.len()
                    );
                } else {
                    s.message = "No report filters to remove".into();
                }
            }
            KeyCode::Backspace if *focus == 0 => {
                name.pop();
            }
            KeyCode::Char(character)
                if *focus == 0
                    && !k
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                if !character.is_control() && name.len() < 80 {
                    name.push(character);
                }
            }
            KeyCode::Enter if *focus < 5 => *focus += 1,
            KeyCode::Enter => s.finish_analytics_report_builder()?,
            KeyCode::Char('s') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                s.finish_analytics_report_builder()?
            }
            _ => {}
        },
        AnalyticsReportDialog::Saved {
            reports,
            selected,
            confirm_delete,
            ..
        } => {
            let mut action: Option<(char, story_analysis::report_builder::ReportDefinition)> = None;
            match k.code {
                KeyCode::Esc if *confirm_delete => {
                    *confirm_delete = false;
                    s.message = "Saved report deletion cancelled".into();
                }
                KeyCode::Esc => {
                    s.analytics_dialog_state.clear_report_dialog();
                    s.message = "Saved Reports closed".into();
                }
                KeyCode::Up | KeyCode::Char('k') if !*confirm_delete => {
                    *selected = selected.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') if !*confirm_delete => {
                    *selected = selected
                        .saturating_add(1)
                        .min(reports.len().saturating_sub(1));
                }
                KeyCode::Char('e') | KeyCode::Char('E') if !*confirm_delete => {
                    action = reports.get(*selected).cloned().map(|report| ('e', report));
                }
                KeyCode::Char('d') | KeyCode::Char('D') if !*confirm_delete => {
                    if reports.get(*selected).is_some() {
                        *confirm_delete = true;
                        s.message = "Delete selected report? Enter confirms; Esc cancels".into();
                    }
                }
                KeyCode::Enter if *confirm_delete => {
                    action = reports.get(*selected).cloned().map(|report| ('d', report));
                }
                KeyCode::Enter => {
                    action = reports.get(*selected).cloned().map(|report| ('r', report));
                }
                _ => {}
            }
            if let Some((kind, definition)) = action {
                match kind {
                    'e' => s.edit_saved_analysis_report(definition)?,
                    'd' => {
                        s.app.delete_analysis_report_definition(&definition.name)?;
                        let reports = s.app.list_analysis_report_definitions()?;
                        if reports.is_empty() {
                            s.analytics_dialog_state.clear_report_dialog();
                            s.message = format!("Deleted saved report · {}", definition.name);
                        } else {
                            let selected = match s.analytics_dialog_state.report_dialog() {
                                Some(AnalyticsReportDialog::Saved { selected, .. }) => {
                                    (*selected).min(reports.len() - 1)
                                }
                                _ => 0,
                            };
                            s.analytics_dialog_state.set_report_dialog(
                                AnalyticsReportDialog::Saved {
                                    scope_labels: report_scope_labels(&s.app, &reports)?,
                                    reports,
                                    selected,
                                    confirm_delete: false,
                                },
                            );
                            s.message = format!("Deleted saved report · {}", definition.name);
                        }
                    }
                    _ => {
                        s.run_analytics_report(definition)?;
                        s.analytics_dialog_state.clear_report_dialog();
                    }
                }
            }
        }
    }
    Ok(true)
}

pub(super) fn draw(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.analytics_dialog_state.report_dialog() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(72);
    let requested_height = match dialog {
        AnalyticsReportDialog::Builder { .. } => 16,
        AnalyticsReportDialog::Saved { reports, .. } => {
            reports.len().saturating_add(5).min(18) as u16
        }
    };
    let height = requested_height.min(area.height.saturating_sub(2));
    if width < 34 || height < 8 {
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
        .title(" Analysis · Report Builder ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    match dialog {
        AnalyticsReportDialog::Builder {
            name,
            dimension,
            cross_tab_by,
            measure,
            scope_choices,
            scope_index,
            filters,
            selected_filters,
            filter_index,
            focus,
            ..
        } => {
            let filter_label = filters
                .get(*filter_index)
                .map_or("No filter", |choice| choice.label.as_str());
            let active_filters = if selected_filters.is_empty() {
                "none (all scenes)".to_owned()
            } else {
                selected_filters
                    .iter()
                    .filter_map(|filter| {
                        filters
                            .iter()
                            .find(|choice| choice.filter.as_ref() == Some(filter))
                            .map(|choice| choice.label.as_str())
                    })
                    .collect::<Vec<_>>()
                    .join(" AND ")
            };
            let scope_label = scope_choices
                .get(*scope_index)
                .map_or("Entire book", |choice| choice.label.as_str());
            let rows = [
                format!("{} Name: {}_", if *focus == 0 { "▸" } else { " " }, name),
                format!(
                    "{} Group by: {}",
                    if *focus == 1 { "▸" } else { " " },
                    report_dimension_label(*dimension)
                ),
                format!(
                    "{} Cross-tab by: {}",
                    if *focus == 2 { "▸" } else { " " },
                    cross_tab_by.map_or("None", report_dimension_label)
                ),
                format!(
                    "{} Measure: {}",
                    if *focus == 3 { "▸" } else { " " },
                    report_measure_label(*measure)
                ),
                format!(
                    "{} Scope: {scope_label}",
                    if *focus == 4 { "▸" } else { " " }
                ),
                format!(
                    "{} Filter: {filter_label}",
                    if *focus == 5 { "▸" } else { " " }
                ),
                format!("Active AND filters: {active_filters}"),
                "Alt+A add current · Alt+R remove last · No filter clears all".into(),
                "Cross-tab: None · Plotline · Character · POV · Location".into(),
                "Measures: Scene count · Actual words · Planned words".into(),
                "Tab / ↑↓ fields · ←→ values · Enter next · Ctrl+S save and run · Esc cancel"
                    .into(),
            ];
            f.render_widget(Paragraph::new(rows.join("\n")), inner);
        }
        AnalyticsReportDialog::Saved {
            reports,
            scope_labels,
            selected,
            confirm_delete,
        } => {
            let items = reports
                .iter()
                .enumerate()
                .map(|(index, definition)| {
                    ListItem::new(format!(
                        "{} · {} · {} · {}",
                        definition.name,
                        scope_labels
                            .get(index)
                            .map_or("Entire book", String::as_str),
                        definition.cross_tab_by.map_or_else(
                            || report_dimension_label(definition.group_by).to_owned(),
                            |cross_tab_by| {
                                format!(
                                    "{} × {}",
                                    report_dimension_label(definition.group_by),
                                    report_dimension_label(cross_tab_by)
                                )
                            }
                        ),
                        report_measure_label(definition.measure)
                    ))
                })
                .collect::<Vec<_>>();
            let mut state = ListState::default().with_selected(Some(*selected));
            f.render_stateful_widget(
                List::new(items)
                    .highlight_symbol("▸ ")
                    .highlight_style(Style::default().fg(Color::White).bg(Color::Blue))
                    .block(Block::default().title(if *confirm_delete {
                        "Delete selected report? · Enter confirm · Esc cancel"
                    } else {
                        "↑/↓ choose · Enter run · E edit · D delete · Esc close"
                    })),
                inner,
                &mut state,
            );
        }
    }
}
