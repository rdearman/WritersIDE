//! Rendering for project transition and selection overlays.

use super::{AppState, diagnostics, truncate_display_cells};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
};

pub(super) fn draw_recent_project_picker_overlay(f: &mut ratatui::Frame<'_>, state: &AppState) {
    let Some(picker) = state.recent_project_picker_state.current() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    if area.width < 4 || area.height < 3 {
        return;
    }
    let width = area.width.saturating_sub(4).clamp(1, 92);
    let height = (picker.paths.len() as u16)
        .saturating_add(4)
        .min(area.height.saturating_sub(2));
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 3,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Recent Projects · ↑/↓ choose · Enter open · Esc close ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let items = picker
        .paths
        .iter()
        .map(|path| {
            let availability = if path.join("project.toml").is_file() {
                ""
            } else {
                "  · unavailable"
            };
            ListItem::new(truncate_display_cells(
                &format!("{}{}", path.display(), availability),
                inner.width as usize,
            ))
            .style(if availability.is_empty() {
                Style::default()
            } else {
                Style::default().fg(Color::DarkGray)
            })
        })
        .collect::<Vec<_>>();
    let selected =
        (!items.is_empty()).then_some(picker.selected.min(items.len().saturating_sub(1)));
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        inner,
        &mut ListState::default().with_selected(selected),
    );
}
