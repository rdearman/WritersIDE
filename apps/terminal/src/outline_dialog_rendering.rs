use super::*;

pub(super) fn draw_structural_conversion_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.outline_dialog_state.conversion() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(68);
    let height = area.height.saturating_sub(4).min(13);
    if width < 28 || height < 7 {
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
        .title(" Change Outline Type ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let options = dialog
        .choices
        .iter()
        .map(|kind| {
            ListItem::new(format!(
                "{} {}",
                convertible_kind_label(*kind),
                if *kind == ConvertibleOutlineKind::Chapter {
                    "· contains scenes and prose"
                } else {
                    "· organisational container"
                }
            ))
        })
        .collect::<Vec<_>>();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(format!(
            "{} · currently {}",
            dialog.title,
            convertible_kind_label(dialog.current)
        )),
        chunks[0],
    );
    f.render_stateful_widget(
        List::new(options)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        chunks[1],
        &mut ListState::default().with_selected(Some(dialog.selected)),
    );
    f.render_widget(
        Paragraph::new(
            "↑/↓ choose · Enter convert · Esc cancel · invalid conversions leave the item unchanged",
        ),
        chunks[2],
    );
}

pub(super) fn draw_bulk_node_insert_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.outline_dialog_state.bulk_insert() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(72);
    let height = area.height.saturating_sub(2).min(15);
    if width < 32 || height < 9 {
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
        .title(" Insert Multiple Outline Items ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    let labels = [
        format!("Item type: {}", dialog.kind.label()),
        format!("Quantity: {}", dialog.count),
        format!("Name pattern: {}", dialog.pattern),
        format!("Starting number: {}", dialog.first_number),
        format!("Scenes per chapter: {}", dialog.scenes_per_chapter),
        format!("Scene name pattern: {}", dialog.scene_pattern),
    ];
    for (index, label) in labels.iter().enumerate() {
        let style = if dialog.focus == index {
            Style::default().fg(Color::White).bg(Color::Blue)
        } else {
            Style::default()
        };
        f.render_widget(Paragraph::new(label.as_str()).style(style), chunks[index]);
    }
    f.render_widget(
        Paragraph::new(
            "Use {n} in either pattern; 0 scenes keeps ordinary single-level insertion.",
        ),
        chunks[6],
    );
    f.render_widget(
        Paragraph::new("Tab fields · ↑/↓ or Space changes type · Enter inserts · Esc cancels"),
        chunks[7],
    );
}

pub(super) fn draw_scene_open_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = s.scene_open_picker_state.current() else {
        return;
    };
    let terminal = diagnostics::workspace_area(f.area());
    let width = terminal.width.saturating_sub(4).min(65);
    let height = terminal.height.saturating_sub(4).min(18);
    let area = Rect::new(
        terminal.x + terminal.width.saturating_sub(width) / 2,
        terminal.y + terminal.height.saturating_sub(height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, area);
    let items = picker
        .scenes
        .iter()
        .map(|(_, title)| ListItem::new(title.clone()))
        .collect::<Vec<_>>();
    let list = List::new(items)
        .highlight_symbol("▸ ")
        .highlight_style(Style::default().add_modifier(Modifier::BOLD))
        .block(
            Block::default()
                .title("Open Scene in Focused Pane · Enter opens · Esc cancels")
                .borders(Borders::ALL),
        );
    let mut selection = ListState::default().with_selected(Some(
        picker.selected.min(picker.scenes.len().saturating_sub(1)),
    ));
    f.render_stateful_widget(list, area, &mut selection);
}

pub(super) fn draw_scene_status_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = s.selection_picker_state.scene_status() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(58);
    let height = (picker.choices.len() as u16 + 5).min(area.height.saturating_sub(2));
    if width < 28 || height < 6 {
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
        .title(format!(" Status · {} ", picker.title))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let mut lines = picker
        .choices
        .iter()
        .enumerate()
        .map(|(index, definition)| {
            let selected = index == picker.selected;
            let style = if selected {
                Style::default().fg(Color::White).bg(Color::Blue)
            } else {
                Style::default()
            };
            Line::from(Span::styled(
                format!("{} {}", if selected { "▸" } else { " " }, definition.label),
                style,
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from("↑/↓ choose · Enter set · Esc cancel"));
    f.render_widget(Paragraph::new(lines), inner);
}
