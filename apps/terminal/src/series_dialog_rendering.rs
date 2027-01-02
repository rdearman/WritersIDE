//! Presentation for book-type and series management dialogues.

use super::{
    AppState, SeriesFormKind, diagnostics, filtered_story_event_choices,
    filtered_story_link_choices,
};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

pub(super) fn book_type_label(book_type: story_core::BookType) -> &'static str {
    match book_type {
        story_core::BookType::Fiction => "Fiction",
        story_core::BookType::Nonfiction => "Non-fiction",
        story_core::BookType::Custom => "Custom",
    }
}

pub(super) fn draw_book_type_dialog(f: &mut ratatui::Frame<'_>, book_type: story_core::BookType) {
    let outer = diagnostics::workspace_area(f.area());
    let width = 44.min(outer.width.saturating_sub(2));
    let height = 9.min(outer.height.saturating_sub(2));
    let area = Rect {
        x: outer.x + outer.width.saturating_sub(width) / 2,
        y: outer.y + outer.height.saturating_sub(height) / 2,
        width,
        height,
    };
    f.render_widget(Clear, area);
    let choices = [
        story_core::BookType::Fiction,
        story_core::BookType::Nonfiction,
        story_core::BookType::Custom,
    ];
    let lines = choices
        .iter()
        .map(|choice| {
            format!(
                "{} {}",
                if *choice == book_type { "›" } else { " " },
                book_type_label(*choice)
            )
        })
        .collect::<Vec<_>>();
    let content = std::iter::once("Choose the kind of book this project contains".to_owned())
        .chain(std::iter::once(String::new()))
        .chain(lines)
        .chain(std::iter::once(String::new()))
        .chain(std::iter::once(
            "↑/↓ Choose · Enter Apply · Esc Cancel".to_owned(),
        ))
        .collect::<Vec<_>>()
        .join("\n");
    let block = Block::default()
        .title(" Book Type ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(content).block(block), area);
}

pub(super) fn draw_series_book_removal_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(book) = s.destructive_actions.series_book() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).clamp(1, 72);
    let height = 7.min(area.height.max(1));
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let text = Text::from(vec![
        Line::from(format!("Remove '{}' from this series?", book.title)),
        Line::from("Only its series membership will be removed."),
        Line::from("The book folder, manuscript, metadata and snapshots stay in place."),
        Line::from("The action can be reversed from File > Show Removed Books."),
        Line::from("Enter/Y confirms · Esc/N cancels"),
    ]);
    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(" Remove Book from Series ")
                .borders(Borders::ALL),
        ),
        rect,
    );
}

pub(super) fn draw_series_form_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(form) = s.project_action_dialogs.series_form() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.min(76);
    let link_picker = matches!(
        form.kind,
        SeriesFormKind::CreateStoryLink
            | SeriesFormKind::CreateCrossReference
            | SeriesFormKind::DeleteStoryLink
    ) && form.selected_entities.len() < 2;
    let event_picker =
        form.kind == SeriesFormKind::EditStoryEventChronology && form.selected_event.is_none();
    let picker = link_picker || event_picker;
    let height = if picker { 13 } else { 8 }.min(area.height);
    let popup = Rect {
        x: area.x + (area.width.saturating_sub(width)) / 2,
        y: area.y + (area.height.saturating_sub(height)) / 2,
        width,
        height,
    };
    let fields = form.kind.fields();
    let step = if form.kind == SeriesFormKind::CreateCrossReference {
        form.selected_entities.len().saturating_sub(1) + form.values.len()
    } else {
        form.selected_entities.len()
            + usize::from(form.selected_event.is_some())
            + form.values.len()
    };
    let field = fields.get(step).copied().unwrap_or("Value");
    let title = match form.kind {
        SeriesFormKind::CreateStoryLink => " Create Story Relationship ",
        SeriesFormKind::CreateCrossReference => " Insert Cross-Reference ",
        SeriesFormKind::DeleteStoryLink => " Remove Story Relationship ",
        SeriesFormKind::SetStoryStart
        | SeriesFormKind::SetStoryDeadline
        | SeriesFormKind::SetActiveStoryDeadline
        | SeriesFormKind::CreateTimedStoryEvent
        | SeriesFormKind::EditStoryEventChronology => " Story Chronology ",
        SeriesFormKind::CreateWritingGoal => " Create Writing Goal ",
        _ => " Series setup ",
    };
    f.render_widget(Clear, popup);
    let mut lines = vec![
        Line::from(format!("Step {} of {} · {}", step + 1, fields.len(), field)),
        Line::from(vec![
            Span::raw("Filter / value: "),
            Span::styled(
                format!("{}▏", form.input),
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];
    if link_picker {
        lines.push(Line::from("Existing story entities:"));
        let choices = filtered_story_link_choices(form);
        if choices.is_empty() {
            lines.push(Line::from("  No matching entities"));
        } else {
            let start = form.selected_choice.saturating_sub(2);
            for (index, (label, _)) in choices.iter().enumerate().skip(start).take(5) {
                lines.push(Line::from(format!(
                    "{} {}",
                    if index == form.selected_choice {
                        "▸"
                    } else {
                        " "
                    },
                    label
                )));
            }
        }
        lines.push(Line::from("↑/↓ choose · Enter selects · Esc cancels"));
    } else if event_picker {
        lines.push(Line::from("Story events:"));
        let choices = filtered_story_event_choices(form);
        if choices.is_empty() {
            lines.push(Line::from("  No matching events"));
        } else {
            let start = form.selected_choice.saturating_sub(2);
            for (index, (label, _)) in choices.iter().enumerate().skip(start).take(5) {
                lines.push(Line::from(format!(
                    "{} {}",
                    if index == form.selected_choice {
                        "▸"
                    } else {
                        " "
                    },
                    label
                )));
            }
        }
        lines.push(Line::from("↑/↓ choose · Enter selects · Esc cancels"));
    } else {
        lines.push(Line::from("Enter continues · Esc cancels"));
    }
    f.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Cyan)),
        ),
        popup,
    );
}
