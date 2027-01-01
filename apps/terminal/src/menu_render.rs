//! Pure rendering and geometry for the persistent menu strip.
//!
//! The terminal application builds these items from its current workspace and
//! keymap. This module only turns that presentation model into terminal cells.

use ratatui::{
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
}
