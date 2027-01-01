//! Pure rendering and geometry for the persistent menu strip.
//!
//! The terminal application builds these items from its current workspace and
//! keymap. This module only turns that presentation model into terminal cells.

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct MenuBarItem {
    pub(super) index: usize,
    pub(super) label: String,
    pub(super) shortcut: String,
}

pub(super) fn show_shortcuts(items: &[MenuBarItem], width: usize) -> Option<bool> {
    let names = items
        .iter()
        .map(|item| UnicodeWidthStr::width(item.label.as_str()))
        .sum::<usize>();
    if names + items.len() > width {
        None
    } else {
        Some(false)
    }
}

pub(super) fn category_x(items: &[MenuBarItem], category_index: usize, width: usize) -> u16 {
    let show_shortcuts = show_shortcuts(items, width).unwrap_or(false);
    let preceding = items
        .iter()
        .take_while(|item| item.index != category_index)
        .map(|item| {
            let label = if show_shortcuts && !item.shortcut.is_empty() {
                format!("{} {}", item.label, item.shortcut)
            } else {
                item.label.clone()
            };
            UnicodeWidthStr::width(label.as_str()) + if show_shortcuts { 2 } else { 1 }
        })
        .sum::<usize>();
    (preceding + 1).min(u16::MAX as usize) as u16
}

/// Places a menu popup beneath its category while respecting compact terminal
/// widths and preserving a usable number of visible command rows.
pub(super) fn dropdown_rect(
    area: Rect,
    items: &[MenuBarItem],
    category_index: usize,
    entry_count: usize,
) -> Rect {
    let width = area.width.min(48);
    let y = area.y.saturating_add(1);
    let height = area
        .height
        .saturating_sub(y.saturating_sub(area.y))
        // Keep enough rows visible to reach the first hierarchical groups in
        // menus with several direct actions, while leaving room for the rest
        // of the workspace. Ratatui scrolls the selected item into view when
        // a category has more entries than this viewport.
        .min(entry_count.min(12).saturating_add(4).max(5) as u16);
    let x = if show_shortcuts(items, area.width as usize).is_none() {
        area.x
    } else {
        area.x
            .saturating_add(category_x(items, category_index, area.width as usize))
            .min(area.x.saturating_add(area.width.saturating_sub(width)))
    };
    Rect {
        x,
        y,
        width,
        height,
    }
}

pub(super) fn render_bar(
    items: &[MenuBarItem],
    active: Option<usize>,
    width: usize,
    menu_key: &str,
) -> Line<'static> {
    if show_shortcuts(items, width).is_none() {
        let status = active
            .and_then(|index| items.iter().find(|item| item.index == index))
            .map_or_else(
                || format!("{menu_key} Menu · ? Help"),
                |item| format!("{} · ←/→ menus · Esc", item.label),
            );
        return Line::from(Span::styled(
            status,
            Style::default().add_modifier(Modifier::BOLD),
        ));
    }

    let mut spans = vec![Span::raw(" ")];
    for (position, item) in items.iter().enumerate() {
        if position > 0 {
            spans.push(Span::raw(" "));
        }
        let is_active = active == Some(item.index);
        let style = if is_active {
            Style::default()
                .fg(Color::Black)
                .bg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().add_modifier(Modifier::BOLD)
        };
        let mnemonic = item
            .shortcut
            .split(" or ")
            .next()
            .and_then(|shortcut| shortcut.rsplit('+').next())
            .and_then(|key| {
                (key.chars().count() == 1)
                    .then(|| key.chars().next())
                    .flatten()
            });
        let mnemonic_index = mnemonic.and_then(|mnemonic| {
            item.label
                .chars()
                .position(|character| character.eq_ignore_ascii_case(&mnemonic))
        });
        for (char_index, character) in item.label.chars().enumerate() {
            let char_style = if Some(char_index) == mnemonic_index {
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
                    .patch(if is_active {
                        Style::default().bg(Color::Yellow)
                    } else {
                        Style::default()
                    })
            } else {
                style
            };
            spans.push(Span::styled(character.to_string(), char_style));
        }
    }
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(index: usize, label: &str, shortcut: &str) -> MenuBarItem {
        MenuBarItem {
            index,
            label: label.into(),
            shortcut: shortcut.into(),
        }
    }

    #[test]
    fn renders_mnemonics_and_active_root_from_the_menu_model() {
        let line = render_bar(
            &[item(0, "File", "Alt+F"), item(1, "Edit", "Alt+E")],
            Some(0),
            20,
            "F10",
        );

        assert_eq!(line.spans[1].content, "F");
        assert_eq!(line.spans[1].style.fg, Some(Color::Blue));
        assert_eq!(line.spans[1].style.bg, Some(Color::Yellow));
        assert_eq!(
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>(),
            " File Edit"
        );
    }

    #[test]
    fn narrow_menu_strip_returns_contextual_status_instead_of_truncating_roots() {
        let items = [item(0, "File", "Alt+F"), item(1, "Characters", "Alt+C")];

        let closed = render_bar(&items, None, 4, "F10");
        let active = render_bar(&items, Some(1), 4, "F10");

        assert_eq!(closed.spans[0].content, "F10 Menu · ? Help");
        assert_eq!(active.spans[0].content, "Characters · ←/→ menus · Esc");
    }

    #[test]
    fn dropdown_geometry_anchors_to_category_and_clamps_to_terminal() {
        let items = [
            item(0, "File", "Alt+F"),
            item(1, "Edit", "Alt+E"),
            item(2, "Publish", "Alt+P"),
        ];
        let normal = dropdown_rect(
            Rect {
                x: 4,
                y: 2,
                width: 80,
                height: 24,
            },
            &items,
            2,
            30,
        );
        assert_eq!(normal.x, 15);
        assert_eq!(normal.y, 3);
        assert_eq!(normal.width, 48);
        assert_eq!(normal.height, 16);

        let narrow = dropdown_rect(
            Rect {
                x: 4,
                y: 2,
                width: 10,
                height: 5,
            },
            &items,
            2,
            0,
        );
        assert_eq!(narrow.x, 4);
        assert_eq!(narrow.width, 10);
        assert_eq!(narrow.height, 4);
    }
}
