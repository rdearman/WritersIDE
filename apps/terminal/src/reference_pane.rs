//! Read-only reference-library pane rendering.
//!
//! Reference document buffers and annotations are resolved by the existing
//! application state; this module only projects that state into terminal UI.

use super::{AppState, PaneState, pane_frame, reading_buffer_key, reading_text_display};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};

pub(super) fn draw_reading_pane(
    frame: &mut ratatui::Frame<'_>,
    state: &AppState,
    pane: &PaneState,
    area: Rect,
    number: u8,
) {
    let outer = pane_frame(number, "Reference Library", false);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);
    let [list_area, document_area] = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(36), Constraint::Percentage(64)])
        .areas(inner);

    let documents = if pane.reading_removed_list {
        state
            .app
            .list_removed_reading_documents()
            .unwrap_or_default()
    } else {
        state.app.list_reading_documents().unwrap_or_default()
    };
    let items = documents
        .iter()
        .map(|document| ListItem::new(format!("{} · {}", document.title, document.media_type)))
        .collect::<Vec<_>>();
    let selected = pane
        .reading_document
        .and_then(|id| documents.iter().position(|document| document.id == id))
        .or_else(|| (!items.is_empty()).then_some(pane.selected.min(items.len() - 1)));
    let mut list_state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().add_modifier(Modifier::BOLD))
            .block(
                Block::default()
                    .title(if pane.reading_removed_list {
                        "Removed references"
                    } else {
                        "References"
                    })
                    .borders(Borders::ALL),
            ),
        list_area,
        &mut list_state,
    );

    let reading_id = pane.reading_document;
    let text = reading_id
        .and_then(|id| {
            let key = reading_buffer_key(Some(id), pane.pane_id);
            state
                .editor
                .get_buffer(&key)
                .map(|buffer| buffer.join("\n"))
                .or_else(|| {
                    state
                        .app
                        .get_reading_document(id)
                        .ok()
                        .map(|document| document.extracted_text)
                })
        })
        .unwrap_or_else(|| {
            if pane.reading_removed_list {
                "Select a removed reference to inspect its source text.".into()
            } else {
                "Select a reference to inspect its source text. The original file is unchanged."
                    .into()
            }
        });
    let annotations = reading_id
        .and_then(|id| state.app.list_reading_annotations(id).ok())
        .unwrap_or_default();
    let text_area = if annotations.is_empty() {
        document_area
    } else {
        let [text_area, annotations_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(1), Constraint::Length(3)])
            .areas(document_area);
        frame.render_widget(
            Paragraph::new(
                annotations
                    .iter()
                    .map(|annotation| {
                        format!(
                            "{}: {} [{}]",
                            annotation.kind, annotation.quote, annotation.state
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · "),
            )
            .wrap(Wrap { trim: true })
            .block(Block::default().title("Annotations").borders(Borders::ALL)),
            annotations_area,
        );
        text_area
    };
    frame.render_widget(
        Paragraph::new(reading_text_display(&text, &annotations))
            .scroll((pane.scroll.min(u16::MAX as usize) as u16, 0))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Reference text · source unchanged")
                    .borders(Borders::ALL),
            ),
        text_area,
    );
}
