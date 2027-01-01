//! Rendering for saved pane-layout selection.

use super::{AppState, diagnostics};
use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
};

pub(super) fn draw_window_layout_picker_overlay(f: &mut ratatui::Frame<'_>, state: &AppState) {
    let Some(picker) = state.pane_navigation.layout_picker() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    if area.width < 4 || area.height < 3 {
        return;
    }
    let width = area.width.saturating_sub(4).clamp(1, 72);
    let height = (picker.names.len() as u16)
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
        .title(" Workspace Layouts · ↑/↓ choose · Enter or Space load · Esc cancel ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let items = picker
        .names
        .iter()
        .map(|name| ListItem::new(name.as_str()))
        .collect::<Vec<_>>();
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        inner,
        &mut ListState::default().with_selected(Some(
            picker.selected.min(picker.names.len().saturating_sub(1)),
        )),
    );
}
