//! Ratatui projections for destructive-action confirmation dialogues.
//!
//! Confirmation state and persistence transitions are owned by
//! `destructive_action_dialogs`; this module renders their author-facing choices.

use super::*;

pub(super) fn draw_reading_removal_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.destructive_actions.reading() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).clamp(1, 76);
    let height = if dialog.restoring { 7 } else { 16 }.min(area.height.max(1));
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let action = if dialog.restoring {
        "Restore this reference to the Reference Library?"
    } else {
        "Move this reference to Removed References?"
    };
    let text = Text::from(vec![
        Line::from(action),
        Line::from(truncate_display_cells(
            &dialog.title,
            width.saturating_sub(4) as usize,
        )),
        Line::from("The source file and its notes remain preserved."),
        Line::from("Enter/Y confirms · Esc/N cancels"),
    ]);
    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(if dialog.restoring {
                    " Restore Reference "
                } else {
                    " Remove Reference "
                })
                .borders(Borders::ALL),
        ),
        rect,
    );
}

pub(super) fn draw_scene_removal_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.destructive_actions.scene() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).clamp(1, 76);
    let height = 7.min(area.height.max(1));
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let text = Text::from(vec![
        Line::from(if dialog.restoring {
            "Restore this scene to the manuscript?"
        } else {
            "Move this scene to Removed Scenes?"
        }),
        Line::from(truncate_display_cells(
            &dialog.title,
            width.saturating_sub(4) as usize,
        )),
        Line::from("Its prose, identity, placement and story links will be retained."),
        Line::from("Enter/Y confirms · Esc/N cancels"),
    ]);
    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(if dialog.restoring {
                    " Restore Scene "
                } else {
                    " Remove Scene "
                })
                .borders(Borders::ALL),
        ),
        rect,
    );
}

pub(super) fn draw_content_unit_removal_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.destructive_actions.content_unit() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).clamp(1, 76);
    let height = 7.min(area.height.max(1));
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let text = Text::from(vec![
        Line::from(if dialog.restoring {
            "Restore this prose document to its original chapter or section?"
        } else {
            "Move this prose document to Removed Prose Documents?"
        }),
        Line::from(truncate_display_cells(
            &dialog.title,
            width.saturating_sub(4) as usize,
        )),
        Line::from("Its text, identity and original location will be retained."),
        Line::from("Enter/Y confirms · Esc/N cancels"),
    ]);
    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(if dialog.restoring {
                    " Restore Prose Document "
                } else {
                    " Remove Prose Document "
                })
                .borders(Borders::ALL),
        ),
        rect,
    );
}

pub(super) fn draw_structural_node_removal_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = s.destructive_actions.structural_node() else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).clamp(1, 78);
    // The lifecycle dialogue includes both the object counts and the compile
    // consequences. Keep enough room for wrapped text at the standard 80x24
    // terminal size so the final action instructions cannot disappear below
    // the border.
    let height = if dialog.content_unit_count > 0 {
        19
    } else {
        16
    }
    .min(area.height.max(1));
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, rect);
    let mut lines = vec![Line::from(truncate_display_cells(
        &format!("{}: {}", dialog.kind, dialog.title),
        width.saturating_sub(4) as usize,
    ))];
    if dialog.restoring {
        lines.push(Line::from(
            "Restore its original hierarchy, ordering and identity?",
        ));
        lines.push(Line::from(
            "Any moved scenes must still be where this removal placed them.",
        ));
        lines.push(Line::from("Enter restores · Esc cancels"));
    } else {
        lines.push(Line::from(format!(
            "Contains {} scene(s), {} scene words, {} prose document(s), {} prose words.",
            dialog.scene_count,
            dialog.scene_words,
            dialog.content_unit_count,
            dialog.content_unit_words
        )));
        if dialog.scene_count > 0 {
            lines.push(Line::from(format!(
                "Compile impact: {} included, {} excluded scene(s).",
                dialog.included_scene_count, dialog.excluded_scene_count
            )));
        }
        if dialog.descendant_nodes > 0 {
            lines.push(Line::from(format!(
                "Also contains {} subordinate heading(s).",
                dialog.descendant_nodes
            )));
        }
        if dialog.kind == "section" && dialog.owned_content_unit_count > 0 {
            lines.push(Line::from(format!(
                "Direct heading prose: {} document(s), {} words.",
                dialog.owned_content_unit_count, dialog.owned_content_unit_words
            )));
        }
        if dialog.can_rehome_scenes {
            lines.push(Line::from(if dialog.scene_count == 0 {
                "Choose how to handle the chapter prose:"
            } else {
                "Choose how to handle the chapter:"
            }));
            if dialog.scene_count == 0 {
                lines.push(Line::from(format!(
                    "{} Keep prose in another chapter… {}",
                    if dialog.choice == 0 { ">" } else { " " },
                    dialog
                        .target_chapters
                        .get(dialog.target_index)
                        .and_then(|target| s
                            .app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == *target)
                            .map(|node| node.title))
                        .unwrap_or_else(|| "No destination chapter".into())
                )));
                lines.push(Line::from(format!(
                    "{} Move prose to Removed Documents",
                    if dialog.choice == 1 { ">" } else { " " }
                )));
            } else {
                lines.push(Line::from(format!(
                    "{} Move scenes to Unplaced",
                    if dialog.choice == 0 { ">" } else { " " }
                )));
                lines.push(Line::from(format!(
                    "{} Move scenes to another chapter… {}",
                    if dialog.choice == 1 { ">" } else { " " },
                    dialog
                        .target_chapters
                        .get(dialog.target_index)
                        .and_then(|target| s
                            .app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == *target)
                            .map(|node| node.title))
                        .unwrap_or_else(|| "No destination chapter".into())
                )));
            }
            lines.push(Line::from(format!(
                "{} Delete chapter and all its contents recoverably",
                if dialog.choice == 2 { ">" } else { " " }
            )));
            lines.push(Line::from(
                if dialog.content_unit_count > 0 && dialog.choice == 2 {
                    "The chapter prose stays recoverable with the removed chapter."
                } else if dialog.scene_count == 0 && dialog.choice == 1 {
                    "Chapter prose moves to Removed Documents and is omitted from Compile."
                } else if dialog.content_unit_count > 0 && dialog.keep_chapter_prose {
                    "Chapter prose moves to the selected chapter and stays in Compile."
                } else if dialog.content_unit_count > 0 {
                    "Chapter prose moves to Removed Documents and is omitted from Compile."
                } else {
                    "Unplaced scenes are omitted from Compile. Delete retains the full subtree in Removed Documents."
                },
            ));
            lines.push(Line::from(if dialog.scene_count == 0 {
                match dialog.choice {
                    0 => "Compile: chapter prose moves to the selected chapter and remains included.",
                    1 => "Compile: prose moves to Removed Documents and is omitted; it can be restored.",
                    _ => "Compile: removed chapter prose is omitted; the removal can be restored.",
                }
            } else {
                match dialog.choice {
                0 => "Compile: included scenes become Unplaced and are omitted until placed in a chapter.",
                1 => "Compile: included scenes append to the selected chapter in their current order.",
                _ => "Compile: removed scenes and chapter prose are omitted; the removal can be restored.",
                }
            }));
            if dialog.content_unit_count > 0 {
                let prose_destination = dialog
                    .target_chapters
                    .get(dialog.target_index)
                    .and_then(|target| {
                        s.app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == *target)
                            .map(|node| node.title)
                    })
                    .unwrap_or_else(|| "no active destination".into());
                lines.push(Line::from(if dialog.choice == 2 {
                    "Prose: retained with the recoverable chapter; Restore returns it".into()
                } else if dialog.scene_count == 0 && dialog.choice == 1 {
                    "Prose: moved to Removed Documents; Restore returns it".into()
                } else if dialog.keep_chapter_prose {
                    format!(
                        "Prose: keep in ‘{}’ · P moves it to Removed Documents",
                        prose_destination
                    )
                } else {
                    "Prose: move to Removed Documents (recoverable) · P keeps it active".into()
                }));
                if dialog.scene_count > 0 || dialog.choice == 0 {
                    lines.push(Line::from(
                        "Left/Right changes the selected chapter for scenes and prose.",
                    ));
                }
            }
            lines.push(Line::from("Up/Down choose · Enter confirm · Esc cancel"));
        } else if dialog.can_promote_children {
            lines.push(Line::from("Choose how to handle this non-fiction section:"));
            lines.push(Line::from(format!(
                "{} Promote child sections to the current parent level",
                if dialog.choice == 0 { ">" } else { " " }
            )));
            lines.push(Line::from(format!(
                "{} Move child sections to another section… {}",
                if dialog.choice == 1 { ">" } else { " " },
                dialog
                    .target_sections
                    .get(dialog.target_section_index)
                    .and_then(|target| s
                        .app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title))
                    .unwrap_or_else(|| "No compatible destination".into())
            )));
            lines.push(Line::from(format!(
                "{} Delete the whole subtree recoverably",
                if dialog.choice == 2 { ">" } else { " " }
            )));
            lines.push(Line::from(
                "Child order and IDs are preserved. The removed heading is recoverable.",
            ));
            if dialog.owned_content_unit_count > 0 {
                let prose_destination = dialog
                    .target_prose_sections
                    .get(dialog.target_prose_section_index)
                    .and_then(|target| {
                        s.app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == *target)
                            .map(|node| node.title)
                    })
                    .unwrap_or_else(|| "no compatible section".into());
                lines.push(Line::from(if dialog.choice == 2 {
                    "Owned prose stays with the recoverable heading. Restore returns it.".into()
                } else if dialog.keep_section_prose {
                    format!(
                        "Prose: keep in ‘{}’ and in Compile · Shift+Left/Right changes destination · P archives it",
                        prose_destination
                    )
                } else {
                    "Prose: move to Removed Documents (recoverable) · P keeps it active".into()
                }));
            }
            lines.push(Line::from(match dialog.choice {
                0 => "Compile order may change as child headings move to the current parent level.",
                1 => "Compile order may change as child headings move to the selected section.",
                _ => "Compile: this subtree and its prose are omitted until restored.",
            }));
            lines.push(Line::from(
                "Up/Down choose · Left/Right destination · Enter confirm · Esc cancel",
            ));
        } else if dialog.can_rehome_section_prose {
            let destination = dialog
                .target_prose_sections
                .get(dialog.target_prose_section_index)
                .and_then(|target| {
                    s.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "No compatible section".into());
            lines.push(Line::from("Choose how to handle this section's prose:"));
            lines.push(Line::from(format!(
                "{} Keep prose in ‘{}’ · remains in Compile",
                if dialog.choice == 0 { ">" } else { " " },
                destination
            )));
            lines.push(Line::from(format!(
                "{} Move prose to Removed Documents",
                if dialog.choice == 1 { ">" } else { " " }
            )));
            lines.push(Line::from(
                "Prose document IDs, text and ordering are preserved. The heading is recoverable.",
            ));
            lines.push(Line::from(
                "Up/Down choose · Left/Right destination · Enter confirm · Esc cancel",
            ));
        } else {
            lines.push(Line::from(
                "The entire heading subtree, scenes and prose will be retained in Removed Documents.",
            ));
            lines.push(Line::from(
                "This changes manuscript inclusion and Compile output.",
            ));
            lines.push(Line::from("Enter removes recoverably · Esc cancels"));
        }
    }
    let text = Text::from(lines);
    f.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::default()
                .title(if dialog.restoring {
                    " Restore Outline Heading "
                } else if dialog.can_rehome_scenes {
                    " Delete Chapter · Keep or Move Content "
                } else {
                    " Delete Heading and Contents "
                })
                .borders(Borders::ALL),
        ),
        rect,
    );
}
