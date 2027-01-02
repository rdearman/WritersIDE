//! Rendering for Unicode input review and policy dialogues.

use super::{
    AppState, UnicodePolicyDialogStage, diagnostics, unicode_policy_label,
    unicode_scope_label_for_state,
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

pub(super) fn draw_unicode_paste_review_overlay(f: &mut ratatui::Frame<'_>, state: &AppState) {
    let Some(review) = state.unicode_dialog_state.paste_review() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(78);
    let height = area.height.saturating_sub(4).min(17);
    if width < 30 || height < 8 {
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
        .title(" Review pasted text · manuscript is unchanged ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(2),
            Constraint::Length(3),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(format!(
            "The text contains {} unusual spacing or invisible character finding(s).\nChoose whether to preserve it exactly or apply only the scanner's safe spacing suggestions.",
            review.findings.len()
        ))
        .wrap(Wrap { trim: false }),
        chunks[0],
    );
    let findings = review
        .findings
        .iter()
        .take(chunks[1].height as usize)
        .map(|finding| {
            Line::from(format!(
                "{} · {} · {}:{} · {:?}",
                finding.code_point, finding.name, finding.line, finding.column, finding.action
            ))
        })
        .collect::<Vec<_>>();
    f.render_widget(
        Paragraph::new(findings).wrap(Wrap { trim: false }),
        chunks[1],
    );
    let mut choices = vec!["Insert unchanged".to_owned()];
    if review.safe_text.is_some() {
        choices.push("Insert with safe spacing fixes".to_owned());
    }
    let choice_lines = choices
        .iter()
        .enumerate()
        .map(|(index, choice)| {
            Line::from(Span::styled(
                format!(
                    "{} {choice}",
                    if index == review.selected { "▸" } else { " " }
                ),
                if index == review.selected {
                    Style::default().fg(Color::White).bg(Color::Blue)
                } else {
                    Style::default()
                },
            ))
        })
        .chain([Line::from("↑/↓ choose · Enter insert · Esc cancel")])
        .collect::<Vec<_>>();
    f.render_widget(Paragraph::new(choice_lines), chunks[2]);
}

pub(super) fn draw_unicode_scope_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = s.unicode_dialog_state.scope_picker() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(54);
    let height = (picker.choices.len() as u16 + 4).min(area.height.saturating_sub(2));
    if width < 26 || height < 5 {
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
        .title(" Inspect Unicode ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let mut lines = picker
        .choices
        .iter()
        .enumerate()
        .map(|(index, scope)| {
            let selected = index == picker.selected;
            Line::from(Span::styled(
                format!(
                    "{} {}",
                    if selected { "▸" } else { " " },
                    unicode_scope_label_for_state(s, *scope)
                ),
                if selected {
                    Style::default().fg(Color::White).bg(Color::Blue)
                } else {
                    Style::default()
                },
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from("↑/↓ choose · Enter inspect · Esc cancel"));
    f.render_widget(Paragraph::new(lines), inner);
}

pub(super) fn draw_unicode_policy_dialog_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.unicode_dialog_state.policy_dialog() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(68);
    let line_count = match &dialog.stage {
        UnicodePolicyDialogStage::Scope => 1 + dialog.languages.len(),
        UnicodePolicyDialogStage::Policy { language: Some(_) } => 4,
        UnicodePolicyDialogStage::Policy { language: None } => 3,
    };
    let height = (line_count as u16 + 4).min(area.height.saturating_sub(2));
    if width < 32 || height < 5 {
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
        .title(" Unicode Input Policy ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let labels = match &dialog.stage {
        UnicodePolicyDialogStage::Scope => std::iter::once(format!(
            "Project default · {}",
            unicode_policy_label(dialog.policy.default)
        ))
        .chain(dialog.languages.iter().map(|language| {
            let label = dialog
                .policy
                .language_overrides
                .get(language)
                .copied()
                .map_or("Inherit project default", unicode_policy_label);
            format!("{language} · {label}")
        }))
        .collect::<Vec<_>>(),
        UnicodePolicyDialogStage::Policy { language } => {
            let mut choices = vec![
                unicode_policy_label(story_core::unicode_hygiene::UnicodeInputPolicy::Preserve)
                    .to_owned(),
                unicode_policy_label(story_core::unicode_hygiene::UnicodeInputPolicy::Review)
                    .to_owned(),
                unicode_policy_label(story_core::unicode_hygiene::UnicodeInputPolicy::Normalise)
                    .to_owned(),
            ];
            if language.is_some() {
                choices.push("Inherit project default".into());
            }
            choices
        }
    };
    let mut lines = labels
        .iter()
        .enumerate()
        .map(|(index, label)| {
            Line::from(Span::styled(
                format!(
                    "{} {label}",
                    if index == dialog.selected { "▸" } else { " " }
                ),
                if index == dialog.selected {
                    Style::default().fg(Color::White).bg(Color::Blue)
                } else {
                    Style::default()
                },
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from(match dialog.stage {
        UnicodePolicyDialogStage::Scope => "↑/↓ or Tab choose · Enter continue · Esc close",
        UnicodePolicyDialogStage::Policy { .. } => "↑/↓ choose · Enter save · Esc back",
    }));
    f.render_widget(Paragraph::new(lines), inner);
}
