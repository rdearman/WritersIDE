//! Composition of registered workspace panes and active overlays.

use super::pane_rendering::revision_diff_view;
use super::*;

pub(super) fn draw_workspace(f: &mut ratatui::Frame<'_>, s: &mut AppState) {
    let area = diagnostics::workspace_area(f.area());
    let status_definitions = s.app.list_manuscript_statuses().unwrap_or_default();
    s.planning_board_area = None;
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(if s.find_replace_state.is_open() {
                7
            } else if s.mode.is_some() {
                5
            } else if s.workspace == Workspace::Editor {
                3
            } else {
                2
            }),
        ])
        .split(area);
    s.width = area.width as usize;
    let head = Paragraph::new(menu_bar_line(s, area.width as usize));
    f.render_widget(head, rows[0]);
    let mut active_workspace_area = rows[1];
    s.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: rows[1].x,
        y: rows[1].y,
        width: rows[1].width,
        height: rows[1].height,
    });
    // Every view uses common geometry. Older Writing sessions also need their
    // unregistered Scenes sidebar restored as an Outline pane.
    if s.pane_layout.is_none() {
        let result = if s.workspace == Workspace::Editor && !s.editor_focus.is_enabled() {
            s.ensure_editor_outline_pane(s.pane_layout_state.bounds())
        } else {
            s.ensure_manual_pane_layout()
        };
        if let Err(error) = result {
            s.message = format!("Could not restore the workspace pane layout: {error}");
        }
    }
    if s.workspace != Workspace::Editor
        && let Some(layout) = s.pane_layout.as_ref()
        && let Some((pane_id, pane_rect)) = layout
            .rectangles(
                s.pane_states.focused_id(),
                pane_layout::PaneRect {
                    x: rows[1].x,
                    y: rows[1].y,
                    width: rows[1].width,
                    height: rows[1].height,
                },
                18,
                6,
            )
            .into_iter()
            .find(|(pane_id, _)| *pane_id == s.pane_states.focused_id())
    {
        let pane_number = layout.number(pane_id).unwrap_or(1);
        let pane_area = Rect::new(pane_rect.x, pane_rect.y, pane_rect.width, pane_rect.height);
        let pane_title = s
            .focused_registered_pane()
            .filter(|pane| is_scene_metadata_pane(pane))
            .map(|pane| pane.title.as_str())
            .unwrap_or_else(|| s.workspace.pane_title());
        let pane_block = pane_frame(pane_number, pane_title, true);
        active_workspace_area = pane_block.inner(pane_area);
        f.render_widget(pane_block, pane_area);
    }
    let focused_scene_metadata = s
        .focused_registered_pane()
        .is_some_and(is_scene_metadata_pane);
    let content_ratio = if s.workspace == Workspace::Analytics || focused_scene_metadata {
        100
    } else if pane_direction(active_workspace_area.width as usize) == Direction::Vertical {
        s.pane_layout_state
            .ratio_for(pane_layout::Orientation::Vertical)
    } else {
        s.pane_layout_state
            .ratio_for(pane_layout::Orientation::Horizontal)
    };
    let body = if pane_direction(active_workspace_area.width as usize) == Direction::Vertical {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(content_ratio),
                Constraint::Percentage(100 - content_ratio),
            ])
            .split(active_workspace_area)
    } else {
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(content_ratio),
                Constraint::Percentage(100 - content_ratio),
            ])
            .split(active_workspace_area)
    };
    if s.workspace == Workspace::Editor {
        let mut editor_area = rows[1];
        if let Some(layout) = s.pane_layout.clone()
            && let Some(rect) = layout
                .rectangles(
                    s.pane_states.focused_id(),
                    pane_layout::PaneRect {
                        x: editor_area.x,
                        y: editor_area.y,
                        width: editor_area.width,
                        height: editor_area.height,
                    },
                    18,
                    6,
                )
                .into_iter()
                .find_map(|(id, rect)| (id == s.pane_states.focused_id()).then_some(rect))
        {
            editor_area = Rect::new(rect.x, rect.y, rect.width, rect.height);
        }
        s.editor_screen_area = editor_area;
        let viewport_width = editor_area.width.saturating_sub(2).max(1) as usize;
        let viewport_height = editor_area.height.saturating_sub(2).max(1) as usize;
        let viewport_changed = s.editor_viewport_width != viewport_width
            || s.editor_viewport_height != viewport_height;
        s.editor_viewport_width = viewport_width;
        s.editor_viewport_height = viewport_height;
        // The saved cursor-follow calculation is pane-local. Keep its
        // geometry current when the terminal or split layout changes; stale
        // dimensions otherwise rebase the restored scroll offset against the
        // wrong wrapping width and move the caret after reopen/resize.
        let focused_pane_id = s.pane_states.focused_id();
        if let Some(pane) = s.pane_states.get_mut(focused_pane_id)
            && pane.workspace == Workspace::Editor
        {
            pane.editor_viewport_width = viewport_width;
            pane.editor_viewport_height = viewport_height;
        }
        // A split, resize or maximise changes wrapping and visible row count.
        // Preserve the pane's current passage when possible, adjusting only
        // enough to keep its caret visible. Reference panes have their own
        // scroll positions and must not be rebased as manuscript editors.
        if viewport_changed {
            let preserve_restored_scroll =
                s.pane_states.take_preserve_scroll_after_layout_restore();
            let focused_pane = s.pane_states.focused_id();
            let authoring_buffer = s.pane_states.get(focused_pane).is_some_and(|pane| {
                pane.workspace == Workspace::Editor && pane_is_authoring_view(pane)
            });
            if authoring_buffer
                && !preserve_restored_scroll
                && let Some(buffer_id) = s.focused_registered_buffer_identity().map(str::to_owned)
            {
                s.update_editor_scroll_to_cursor_for_buffer_with_context(&buffer_id, true);
            }
        }
    }
    if s.workspace == Workspace::Cards {
        draw_scene_cards_workspace(f, s, s, active_workspace_area);
    } else if s.workspace == Workspace::Search {
        draw_search_workspace(f, s, s, active_workspace_area);
    } else if s.workspace == Workspace::Editor {
        draw_editor_workspace(f, s, rows[1]);
    } else if s.workspace == Workspace::Reading {
        let items = workspace_items(s)
            .into_iter()
            .map(ListItem::new)
            .collect::<Vec<_>>();
        let mut list_state = ListState::default().with_selected(Some(
            s.reading_list_selection()
                .min(items.len().saturating_sub(1)),
        ));
        f.render_stateful_widget(
            List::new(items).highlight_symbol("▸ ").block(
                Block::default()
                    .title(if s.reading_removed_list() {
                        "Removed References · Enter restores selection · h/l changes pane"
                    } else {
                        "Reference Library · Delete removes selection · Tools shows removed · h/l changes pane"
                    })
                    .borders(Borders::ALL),
            ),
            body[0],
            &mut list_state,
        );
        let reading_text = s.reading_text();
        let text = if reading_text.is_empty() {
            if s.reading_removed_list() {
                "Choose a removed reference and press Enter to inspect it. Restore Selected Reference returns it to the library."
            } else {
                "Choose a reference and press Enter. Delete moves it to Removed References; the original source is unchanged."
            }
                .to_owned()
        } else {
            reading_text
        };
        let notes = s
            .focused_reading_document()
            .and_then(|id| s.app.list_reading_annotations(id).ok())
            .unwrap_or_default();
        let content_area = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(1),
                Constraint::Length(if notes.is_empty() { 0 } else { 3 }),
            ])
            .split(body[1]);
        f.render_widget(
            Paragraph::new(reading_text_display(&text, &notes))
                .scroll((s.reading_scroll() as u16, 0))
                .wrap(Wrap { trim: false })
                .block(
                    Block::default()
                        .title("Reading material · source remains unchanged")
                        .borders(Borders::ALL),
                ),
            content_area[0],
        );
        let annotation_text = notes
            .iter()
            .map(|a| format!("{}: {} [{}]", a.kind, a.quote, a.state))
            .collect::<Vec<_>>()
            .join(" · ");
        f.render_widget(
            Paragraph::new(annotation_text)
                .block(Block::default().title("Annotations").borders(Borders::ALL)),
            content_area[1],
        );
    } else {
        let mut workspace_rows = workspace_items(s);
        if s.workspace == Workspace::Outline && workspace_rows.is_empty() {
            workspace_rows = vec![
                "No outline items yet.".into(),
                "Insert · create a scene".into(),
                "Alt+Insert · create a chapter".into(),
                "Alt+Shift+Insert · create a section".into(),
                "Outline menu · more structure and planning options".into(),
            ];
        }
        let panel_borders = if s.workspace == Workspace::Outline && s.pane_layout.is_some() {
            Borders::TOP
        } else {
            Borders::ALL
        };
        if s.workspace == Workspace::Analytics {
            let expanded = s
                .focused_registered_pane()
                .map(|pane| pane.analytics_expanded_categories.clone())
                .unwrap_or_default();
            draw_analytics_browser(
                f,
                body[0],
                &workspace_rows,
                s.selected,
                s.analytics_selected_result.as_deref(),
                &expanded,
                (
                    s.scroll,
                    s.focused_registered_pane()
                        .is_some_and(|pane| pane.analytics_results_focused),
                ),
            );
        } else {
            let character_matrix_focused = s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix");
            if character_matrix_focused {
                draw_character_relationship_matrix(f, body[0], s);
            } else {
                let timeline_has_clock = s.workspace == Workspace::Timeline
                    && workspace_rows
                        .first()
                        .is_some_and(|row| row.starts_with("Story clock"));
                let items = workspace_rows
                    .into_iter()
                    .map(ListItem::new)
                    .collect::<Vec<_>>();
                let list_selection = if s.workspace == Workspace::Revisions {
                    s.revision_index
                } else if s.workspace == Workspace::Research && s.proposal_review_active {
                    s.proposal_review_index
                } else if timeline_has_clock {
                    s.selected.saturating_add(1)
                } else {
                    s.selected
                };
                let mut state = ListState::default()
                    .with_selected(Some(list_selection.min(items.len().saturating_sub(1))));
                let list_title = if s.scrivener_import_state.is_open() {
                    "Scrivener Import · Review"
                } else {
                    s.workspace.title()
                };
                let list = List::new(items)
                    .highlight_symbol("▸ ")
                    .highlight_style(Style::default().add_modifier(Modifier::BOLD))
                    .block(Block::default().title(list_title).borders(panel_borders));
                f.render_stateful_widget(list, body[0], &mut state);
            }
        }
        if s.workspace == Workspace::Revisions
            && let Some(pane) = s.focused_registered_pane()
            && let Some(diff_view) = revision_diff_view(s, pane)
        {
            f.render_widget(
                Paragraph::new(diff_view.lines)
                    .scroll((pane.scroll.min(u16::MAX as usize) as u16, 0))
                    .wrap(Wrap { trim: false })
                    .block(
                        Block::default()
                            .title(diff_view.title)
                            .borders(Borders::ALL),
                    ),
                body[1],
            );
        } else if s.workspace == Workspace::PlanningBoards
            && let Some(board) = s.planning_board_id
        {
            let items = s.app.list_planning_board_items(board).unwrap_or_default();
            let connectors = s
                .app
                .list_planning_board_connectors(board)
                .unwrap_or_default();
            let default_bounds = planning_board_bounds(&items);
            if s.planning_board_view
                .as_ref()
                .is_some_and(|view| view.board_id != board)
            {
                s.planning_board_view = None;
            }
            let (x_bounds, y_bounds) = s
                .planning_board_view
                .as_ref()
                .map(|view| (view.x_bounds, view.y_bounds))
                .unwrap_or(default_bounds);
            let selected = s.selected;
            let board_block = Block::default()
                .title("Board · drag move · c connect · wheel pan · Ctrl+wheel zoom · 0 reset")
                .borders(Borders::ALL);
            s.planning_board_area = Some(board_block.inner(body[1]));
            let canvas = Canvas::default()
                .x_bounds(x_bounds)
                .y_bounds(y_bounds)
                .paint(|context| {
                    for connector in &connectors {
                        let source = items
                            .iter()
                            .find(|item| item.id == connector.source_item_id);
                        let target = items
                            .iter()
                            .find(|item| item.id == connector.target_item_id);
                        if let (Some(source), Some(target)) = (source, target) {
                            context.draw(&CanvasLine::new(
                                source.x + source.width / 2.0,
                                source.y + source.height / 2.0,
                                target.x + target.width / 2.0,
                                target.y + target.height / 2.0,
                                Color::Gray,
                            ));
                        }
                    }
                    for (index, item) in items.iter().enumerate() {
                        let short_id = item.entity_id.chars().take(6).collect::<String>();
                        let label = if item.note.trim().is_empty() {
                            format!("{}:{short_id}", item.entity_kind)
                        } else {
                            format!(
                                "{}:{}",
                                item.entity_kind,
                                item.note.chars().take(12).collect::<String>()
                            )
                        };
                        let color = if s.planning_connector_source == Some(item.id) {
                            Color::Magenta
                        } else if index == selected {
                            Color::Yellow
                        } else {
                            Color::Cyan
                        };
                        context.draw(&Rectangle {
                            x: item.x,
                            y: item.y,
                            width: item.width,
                            height: item.height,
                            color,
                        });
                        context.print(
                            item.x,
                            item.y,
                            Span::styled(label, Style::default().fg(color)),
                        );
                    }
                })
                .block(board_block);
            f.render_widget(canvas, body[1]);
        } else {
            if focused_scene_metadata {
                if let Some(pane) = s.focused_registered_pane() {
                    draw_selected_outline_item_panel(f, s, pane, body[0]);
                }
            } else if s.workspace == Workspace::Outline {
                if let Some(pane) = s.focused_registered_pane() {
                    draw_selected_outline_item_panel(f, s, pane, body[1]);
                } else {
                    f.render_widget(
                        Paragraph::new("No outline pane is focused").block(
                            Block::default()
                                .title(detail_panel_title(s))
                                .borders(panel_borders),
                        ),
                        body[1],
                    );
                }
            } else {
                let detail = if let Some(wizard) = s.scrivener_import_state.current() {
                    scrivener_import_detail(wizard, s.selected, &s.message)
                } else if s.workspace == Workspace::Dashboard
                    && s.scene_projection.scenes().is_empty()
                {
                    "Welcome to Writer's IDE\n\nSelect Start Writing to create a chapter and first scene, then start drafting. Select Open or Import to continue an existing manuscript. Offline Help is available with ? .".into()
                } else if s.workspace == Workspace::Research && s.proposal_review_active {
                    format!(
                        "{}\n\n{}",
                        workspace_items(s)
                            .get(s.proposal_review_index)
                            .map(String::as_str)
                            .unwrap_or("No proposal claim selected"),
                        "Use :approve PROPOSAL-PATH CLAIM-INDEX or :dismiss PROPOSAL-PATH CLAIM-INDEX to record a decision."
                    )
                } else if s.workspace == Workspace::Characters {
                    if s.focused_registered_pane().is_some_and(|pane| {
                        pane.source_key.starts_with("workspace:character-scenes:")
                    }) {
                        workspace_items(s)
                            .get(s.selected)
                            .cloned()
                            .unwrap_or_else(|| {
                                "Select a scene and press Enter to open its manuscript buffer"
                                    .into()
                            })
                    } else if s
                        .focused_registered_pane()
                        .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
                    {
                        character_relationship_detail(s, s.selected)
                    } else {
                        character_workspace_detail(s, s.selected)
                    }
                } else if matches!(
                    s.workspace,
                    Workspace::StoryBible | Workspace::Issues | Workspace::Research
                ) {
                    let selected = workspace_items(s).get(s.selected).cloned();
                    format!(
                        "{}\n\n{}",
                        selected.as_deref().unwrap_or("No record selected"),
                        "Enter inspects this record and its related story information."
                    )
                } else if let Some((_, title, status, words)) = s.active_scene().and_then(|id| {
                    s.scene_projection
                        .scenes()
                        .iter()
                        .find(|scene| scene.0 == id)
                }) {
                    format!(
                        "Scene: {title}\nStatus: {}\nWords: {words}\n\nEnter opens the manuscript editor.",
                        manuscript_status_label(*status, &status_definitions)
                    )
                } else {
                    s.workspace.title().to_owned()
                };
                let detail_scroll = if s.workspace == Workspace::Characters {
                    s.focused_registered_pane()
                        .map(|pane| {
                            character_profile_scroll_offset(
                                &detail,
                                pane.outline_detail_field,
                                body[1].height.saturating_sub(2) as usize,
                                body[1].width.saturating_sub(2),
                            )
                        })
                        .unwrap_or(0)
                } else {
                    0
                };
                f.render_widget(
                    Paragraph::new(detail)
                        .scroll((detail_scroll, 0))
                        .wrap(Wrap { trim: false })
                        .block(
                            Block::default()
                                .title(detail_panel_title(s))
                                .borders(panel_borders),
                        ),
                    body[1],
                );
            }
        }
    }
    let (project_identity, save_state) = match s.app.get_project() {
        Ok(project) => (
            format!(
                " Project: {}{} · {}",
                project.title,
                if s.project_session.is_temporary() {
                    " (temporary)"
                } else {
                    ""
                },
                s.app.project_root().display()
            ),
            project_save_indicator(s),
        ),
        Err(error) => (
            format!(" Project unavailable: {error}"),
            ("[PROJECT ERROR]", Color::Red),
        ),
    };
    if let Some(panel) = s.find_replace_state.panel() {
        let focused = |field| {
            if panel.field == field {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            }
        };
        let mode = match panel.mode {
            story_core::FindMode::Normal => "Literal",
            story_core::FindMode::Extended => "Escapes",
            story_core::FindMode::Wildcard => "Wildcards (*, ?)",
            story_core::FindMode::Regex => "Regex",
        };
        let pattern_text = render_find_field(
            &panel.pattern,
            panel.pattern_cursor,
            panel.field == FindPanelField::Pattern,
        );
        let replace_text = if panel.replacing {
            render_find_field(
                &panel.replacement,
                panel.replacement_cursor,
                panel.field == FindPanelField::Replacement,
            )
        } else {
            "Ctrl+H to show this field".to_owned()
        };
        let scope_text = render_find_field(
            &panel.scope,
            panel.scope_cursor,
            panel.field == FindPanelField::Scope,
        );
        let help = if panel.replacing && s.find_replace_state.has_pending_targets() {
            [
                "Alt+N: Next/Skip · Alt+I: Include/exclude match · Alt+P: Include/exclude scene",
                "Enter: Apply Replace All · Esc: Back to fields",
            ]
        } else if panel.replacing {
            [
                "Tab/Shift+Tab: fields · Enter: Preview all · Alt+N: Next/Skip · Alt+S: Scope",
                "Alt+R: Replace This · Alt+T: Mode · Alt+C: Case · Alt+W: Whole word · Alt+A: Accents · Alt+F: Format · Esc: Close",
            ]
        } else {
            [
                "Enter: Find · Alt+N: Next · Alt+S: Scope · Ctrl+H: Replace",
                "Alt+T: Mode · Alt+C: Case · Alt+W: Whole word · Alt+A: Accents · Alt+F: Format · Esc: Close",
            ]
        };
        let format_only_hint =
            if !panel.replacing && panel.pattern.is_empty() && panel.format_filter.is_some() {
                " · empty pattern finds all"
            } else {
                ""
            };
        let options = format!(
            "Case-sensitive matching: [{}] · words {} · accents {} · formatting: {}",
            if panel.case_sensitive { "x" } else { " " },
            if panel.whole_word { "on" } else { "off" },
            if panel.accent_sensitive {
                "sensitive"
            } else {
                "folded"
            },
            find_format_filter_label(panel.format_filter)
        );
        let options = format!("{options}{format_only_hint}");
        let match_count = if let Some(targets) = s.find_replace_state.pending_targets() {
            targets.iter().map(|target| target.replacements).sum()
        } else {
            s.search_locations.len()
        };
        let scope = s.find_scope_label(&panel.scope);
        let lines = vec![
            Line::from(vec![
                Span::styled(" Find: ", Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(pattern_text, focused(FindPanelField::Pattern)),
                Span::raw("    "),
                Span::styled(
                    "Replace with: ",
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(replace_text, focused(FindPanelField::Replacement)),
            ]),
            Line::from(vec![
                Span::raw(" Search in: "),
                Span::styled(
                    if panel.field == FindPanelField::Scope {
                        scope_text
                    } else {
                        scope
                    },
                    focused(FindPanelField::Scope),
                ),
                Span::raw(format!(" · {mode} · {match_count} match(es)")),
            ]),
            Line::from(format!(" {options}")),
            Line::from(format!(" {}", help[0])),
            Line::from(format!(" {}", help[1])),
            Line::from(format!(
                " {}",
                truncate_display_cells(&s.message, rows[2].width.saturating_sub(2) as usize)
            )),
        ];
        f.render_widget(Paragraph::new(lines), rows[2]);
    } else {
        let _footer = if let Some(mode) = s.mode {
            let inner = Rect {
                height: rows[2].height.saturating_sub(1),
                ..rows[2]
            };
            let sections = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Min(2),
                    Constraint::Length(1),
                ])
                .split(inner);
            let prompt_text = s
                .hidden_command_prefix_len
                .and_then(|prefix_len| s.prompt.get(prefix_len..))
                .unwrap_or(&s.prompt);
            let prompt_text = if mode == 'q'
                && s.prompt != QUIT_INSPECTION_FAILED_PROMPT
                && sections[0].width <= 70
            {
                if s.prompt.starts_with("Keep Work (k)") {
                    "Keep(k) Try(s) View(v) Copy(r) Discard(d) Esc"
                } else {
                    "Save(s) Keep(k) Discard(d) Cancel(Esc)"
                }
            } else {
                prompt_text
            };
            let prompt_text = if mode == 'Y' {
                "Synopsis editor · Enter new paragraph · Ctrl+S saves · Esc cancels"
            } else {
                prompt_text
            };
            f.render_widget(
                Paragraph::new(if matches!(s.mode, Some('T' | 'J' | 'U')) {
                    single_line_field_line(
                        &s.prompt,
                        s.prompt_cursor,
                        s.prompt_selection_anchor,
                        &format!(" {mode} "),
                        true,
                        sections[0].width as usize,
                    )
                } else {
                    Line::from(format!(" {mode} {prompt_text}_"))
                }),
                sections[0],
            );
            f.render_widget(
                Paragraph::new(truncate_display_cells(
                    &s.message,
                    sections[1].width.saturating_sub(2) as usize,
                ))
                .wrap(Wrap { trim: true }),
                sections[1],
            );
            let focus = if s.menu_state.is_open() {
                "menu"
            } else if s.workspace == Workspace::Editor
                && !s.focused_pane_is_editable_manuscript_buffer()
            {
                "reference"
            } else if s.workspace == Workspace::Editor {
                "manuscript"
            } else {
                "navigation"
            };
            let pane_hint: String = if s.workspace == Workspace::Editor {
                if s.focused_registered_pane()
                    .is_some_and(|pane| pane.unicode.is_some())
                {
                    "↑/↓ finding · Enter jump · N normalise preview · Esc manuscript".into()
                } else if s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.spelling.is_some())
                {
                    "↑/↓ error · Enter follow text · Esc closes Spell Check".into()
                } else if s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.proofreading.is_some())
                {
                    "↑/↓ finding · a apply · i ignore · Esc manuscript".into()
                } else {
                    "Esc cancels pending action · idle Esc keeps this view".into()
                }
            } else {
                workspace_action_hint(s)
            };
            let pane_hint = if s
                .pane_layout
                .as_ref()
                .is_some_and(|layout| layout.pane_count() > 1)
            {
                format!("{pane_hint} · Ctrl+\\ Tab / 1–4 · click pane")
            } else {
                pane_hint
            };
            let status = if !s.editor_preferences.contextual_help
                && !s.pane_navigation.prefix_active()
                && tutorial_footer_status(s).is_none()
            {
                format!(" Active:{focus}")
            } else if s.pane_navigation.prefix_active() {
                r" Pane prefix · 1–4 focus · Tab next · Shift+Tab previous · H/V split · G/R resize · X close · M maximise · P layouts · ? help · Esc cancel".to_owned()
            } else if let Some(tutorial) = tutorial_footer_status(s) {
                format!(
                    " Active:{focus} · Save {} · {tutorial}",
                    effective_shortcut_label(s, "file.save", "Ctrl+S")
                )
            } else {
                format!(
                    " Active:{focus} · Save {} · Menu {} · Help {} · {pane_hint}",
                    effective_shortcut_label(s, "file.save", "Ctrl+S"),
                    effective_shortcut_label(s, "menu.main", "F10"),
                    effective_shortcut_label(s, "help.context", "Help menu")
                )
            };
            f.render_widget(Paragraph::new(status), sections[2]);
            String::new()
        } else {
            let challenge = s
                .writing_challenge
                .active()
                .map(|challenge| {
                    let policy = s
                        .app
                        .get_project()
                        .map(|project| project.word_count_policy)
                        .unwrap_or_default();
                    if s.editor.get_buffer(&challenge.buffer_id).is_none() {
                        return "Challenge draft unavailable".into();
                    }
                    let (source, projection) = s
                        .editor
                        .render_data(&challenge.buffer_id, true)
                        .expect("active challenge buffer remains loaded");
                    let visible_text = projection
                        .as_ref()
                        .map_or(source.as_ref(), |projection| projection.text.as_str());
                    challenge_footer(challenge, visible_text, policy)
                })
                .unwrap_or_default();
            let challenge = if challenge.is_empty() {
                String::new()
            } else {
                format!("{challenge} · ")
            };
            if let Some(tutorial) = tutorial_footer_status(s) {
                format!(
                    " {challenge}{tutorial} · Ctrl+/ Menu · {}{}",
                    workspace_action_hint(s),
                    if s.message.is_empty() {
                        String::new()
                    } else {
                        format!(" · {}", s.message)
                    }
                )
            } else if let Some(wizard) = s.scrivener_import_state.current() {
                let destination = if wizard.target == ScrivenerImportTarget::Standalone {
                    "WIDE temporary workspace"
                } else {
                    "selected project"
                };
                format!(
                    " Enter Import to {destination} · ←/→ Advanced Mapping · Space Include/Exclude · Esc Cancel"
                )
            } else if s.workspace == Workspace::Cards {
                format!(
                    " {}",
                    if s.message.is_empty() {
                        workspace_action_hint(s)
                    } else {
                        s.message.clone()
                    }
                )
            } else {
                let focus = if s.menu_state.is_open() {
                    "menu"
                } else if s.workspace == Workspace::Editor
                    && !s.focused_pane_is_editable_manuscript_buffer()
                {
                    "reference"
                } else if s.workspace == Workspace::Editor {
                    "manuscript"
                } else {
                    "navigation"
                };
                if s.message.is_empty() {
                    format!(
                        " {challenge}Active:{focus} · Menu {} · Help {} · Save {} · q quit",
                        effective_shortcut_label(s, "menu.main", "F10"),
                        effective_shortcut_label(s, "help.context", "Help menu"),
                        effective_shortcut_label(s, "file.save", "unbound"),
                    )
                } else {
                    format!(
                        " {challenge}{} · Active:{focus} · Save {}",
                        s.message,
                        effective_shortcut_label(s, "file.save", "unbound"),
                    )
                }
            }
        };
        if s.mode.is_none() && s.workspace != Workspace::Editor {
            let footer = if !s.editor_preferences.contextual_help
                && !s.pane_navigation.prefix_active()
                && tutorial_footer_status(s).is_none()
                && !s.scrivener_import_state.is_open()
            {
                format!(" {}", s.message)
            } else {
                _footer
            };
            f.render_widget(
                Paragraph::new(truncate_display_cells(
                    &footer,
                    rows[2].width.saturating_sub(2) as usize,
                )),
                rows[2],
            );
        } else if s.mode.is_none() {
            let inner = Rect {
                height: rows[2].height.saturating_sub(1),
                ..rows[2]
            };
            let footer_rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(1), Constraint::Length(1)])
                .split(inner);
            let breadcrumb = if s.workspace == Workspace::Editor {
                s.selected_scene()
            } else {
                let book = s
                    .app
                    .get_project()
                    .map(|project| project.title)
                    .unwrap_or_else(|_| "Book".into());
                format!("{book} > {}", destination_title(s.workspace))
            };
            f.render_widget(Paragraph::new(format!(" {breadcrumb}")), footer_rows[0]);
            let pane_hint: String = if s.pane_navigation.prefix_active() {
                r"Pane prefix · 1–4 pane · Tab/Shift+Tab · H/V split · G/R resize · X close · M maximise · P layouts · ? help · Esc cancels".into()
            } else if s.workspace == Workspace::Editor {
                if s.focused_registered_pane()
                    .is_some_and(|pane| pane.unicode.is_some())
                {
                    "↑/↓ findings · Enter: jump · N: normalise preview · Esc: manuscript".into()
                } else if s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.spelling.is_some())
                {
                    "↑/↓ occurrence · Enter jump · Esc manuscript".into()
                } else if s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.proofreading.is_some())
                {
                    "↑/↓ finding · a apply · i ignore · Esc manuscript".into()
                } else {
                    "Esc cancels pending action · idle Esc keeps this view".into()
                }
            } else {
                workspace_action_hint(s)
            };
            let pane_hint = if s
                .pane_layout
                .as_ref()
                .is_some_and(|layout| layout.pane_count() > 1)
                && !s.pane_navigation.prefix_active()
            {
                format!("{pane_hint} · Ctrl+\\ Tab / 1–4 · click pane")
            } else {
                pane_hint
            };
            let menu_hint = display_shortcut_label(effective_shortcut_label(s, "menu.main", "F10"));
            let actions = if s.pane_navigation.prefix_active() {
                pane_hint.clone()
            } else if let Some(pane) = s.focused_registered_pane()
                && let Some(review) = pane.unicode.as_ref()
            {
                if review.preview.is_some() {
                    "Unicode preview · Enter apply · Esc cancel".into()
                } else {
                    format!(
                        "Unicode {} finding(s) · Enter jump · N preview normalise · Esc manuscript",
                        review.findings.len()
                    )
                }
            } else if let Some(pane) = s.focused_registered_pane()
                && let Some(review) = pane.thesaurus.as_ref()
            {
                if review.selected_range.is_some() && review.replacement.is_some() {
                    format!(
                        "Thesaurus · [/] choose from {} · R replace selection · Esc manuscript",
                        review.synonyms.len()
                    )
                } else {
                    "Thesaurus · Esc manuscript".into()
                }
            } else if let Some(pane) = s.focused_registered_pane()
                && let Some(review) = pane.spelling.as_ref()
            {
                format!(
                    "Spell Check · {} finding(s) · Tab actions · Enter selected · ↑↓ errors · Esc closes",
                    review.occurrences.len(),
                )
            } else if let Some(pane) = s.focused_registered_pane()
                && let Some(review) = pane.proofreading.as_ref()
            {
                format!(
                    "Grammar review · finding {}/{} · a apply · i ignore · Esc manuscript",
                    review.selected.saturating_add(1).min(review.findings.len()),
                    review.findings.len(),
                )
            } else if let Some(wizard) = s.scrivener_import_state.current() {
                let destination = if wizard.target == ScrivenerImportTarget::Standalone {
                    "temporary working project"
                } else {
                    "current project"
                };
                format!(
                    "Enter Import to {destination} · Esc Cancel · ←/→ Mapping · Space Include/Exclude"
                )
            } else if let Some(tutorial) = tutorial_footer_status(s) {
                format!(
                    " Save {} · Esc pauses tutorial · {tutorial}",
                    effective_shortcut_label(s, "file.save", "Ctrl+S")
                )
            } else {
                format!(
                    " {} · Save {} · Menu {} · Help {} · {pane_hint}",
                    if s.message.is_empty() {
                        ""
                    } else {
                        s.message.as_str()
                    },
                    effective_shortcut_label(s, "file.save", "Ctrl+S"),
                    menu_hint,
                    effective_shortcut_label(s, "help.context", "Help menu")
                )
            };
            let actions = if !s.editor_preferences.contextual_help
                && !s.pane_navigation.prefix_active()
                && tutorial_footer_status(s).is_none()
                && !s.scrivener_import_state.is_open()
            {
                s.message.clone()
            } else {
                actions
            };
            let actions = if let Some(format) = active_insertion_format_label(s) {
                format!("Typing: {format} · {actions}")
            } else {
                actions
            };
            let challenge_status = s.writing_challenge.active().map(|challenge| {
                s.editor
                    .render_data(&challenge.buffer_id, true)
                    .map(|(source, projection)| {
                        let visible_text = projection
                            .as_ref()
                            .map_or(source.as_ref(), |projection| projection.text.as_str());
                        let policy = s
                            .app
                            .get_project()
                            .map(|project| project.word_count_policy)
                            .unwrap_or_default();
                        challenge_footer(challenge, visible_text, policy)
                    })
                    .unwrap_or_else(|| "WOD draft unavailable".to_owned())
            });
            let available_width = footer_rows[1].width.saturating_sub(2) as usize;
            let action_line = if let Some(challenge_status) = challenge_status {
                let status_width = challenge_status.width().min(available_width);
                let status = truncate_display_cells(&challenge_status, status_width);
                let remaining_width = available_width.saturating_sub(status.width());
                let action_text = if remaining_width > 3 {
                    format!(
                        " · {}",
                        truncate_display_cells(&actions, remaining_width - 3)
                    )
                } else {
                    String::new()
                };
                let warning = s
                    .writing_challenge
                    .active()
                    .map(|challenge| challenge_warning_background(challenge, Instant::now()))
                    .unwrap_or(Color::Reset);
                Line::from(vec![
                    Span::styled(
                        status,
                        Style::default()
                            .fg(Color::White)
                            .bg(warning)
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::raw(action_text),
                ])
            } else {
                Line::from(truncate_display_cells(&actions, available_width))
            };
            let warning_style = s
                .writing_challenge
                .active()
                .map(|challenge| {
                    Style::default().bg(challenge_warning_background(challenge, Instant::now()))
                })
                .unwrap_or_default();
            f.render_widget(
                Paragraph::new(action_line).style(warning_style),
                footer_rows[1],
            );
        }
    }
    if rows[2].height > 0 {
        let buffer_notice = if s.editor.has_dirty_buffers() {
            " · buffers UNSAVED"
        } else {
            ""
        };
        let working_notice = if s.message == "Autosaved" {
            " · [AUTOSAVED]"
        } else {
            ""
        };
        let status_text = format!(" {}{working_notice}{buffer_notice} ", save_state.0);
        let status_width = status_text.width().min(rows[2].width as usize) as u16;
        let identity_row = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(1), Constraint::Length(status_width)])
            .split(Rect::new(
                rows[2].x,
                rows[2].bottom().saturating_sub(1),
                rows[2].width,
                1,
            ));
        f.render_widget(
            Paragraph::new(truncate_display_cells(
                &project_identity,
                identity_row[0].width as usize,
            )),
            identity_row[0],
        );
        f.render_widget(
            Paragraph::new(status_text).style(Style::default().fg(save_state.1)),
            identity_row[1],
        );
    }
    if s.workspace != Workspace::Editor
        && let Some(layout) = s.pane_layout.clone()
    {
        draw_inactive_workspace_panes(f, s, rows[1], layout);
    }
    if s.menu_state.is_open() {
        draw_menu_overlay(f, s);
    }
    if s.file_browser.is_some() {
        draw_file_browser_overlay(f, s);
    }
    if s.project_action_dialogs.has_series_form() {
        draw_series_form_overlay(f, s);
    }
    if let Some(book_type) = s.project_action_dialogs.book_type() {
        draw_book_type_dialog(f, book_type);
    }
    if s.keybinding_interaction.manager_is_open() {
        draw_keybinding_manager_overlay(f, s);
    }
    if s.macro_preview_state.is_open() {
        draw_macro_preview_overlay(f, s);
    }
    if s.find_replace_state.has_multi_preview() {
        draw_multi_replace_preview_overlay(f, s);
    }
    if s.snippet_state.preview().is_some() {
        draw_snippet_preview_overlay(f, s);
    }
    if s.snippet_state.has_chooser() {
        draw_snippet_chooser_overlay(f, s);
    }
    if s.special_character_picker_state.is_open() {
        draw_special_character_picker_overlay(f, s);
    }
    if s.outline_dialog_state.conversion().is_some() {
        draw_structural_conversion_overlay(f, s);
    }
    if s.outline_dialog_state.bulk_insert().is_some() {
        draw_bulk_node_insert_overlay(f, s);
    }
    if s.writing_challenge.setup().is_some() {
        draw_challenge_setup_overlay(f, s);
    }
    if s.writing_challenge.draft_picker().is_some() {
        draw_challenge_draft_picker_overlay(f, s);
    }
    if s.writing_challenge.draft_save().is_some() {
        draw_challenge_draft_save_overlay(f, s);
    }
    if s.scene_open_picker_state.is_open() {
        draw_scene_open_picker_overlay(f, s);
    }
    if s.selection_picker_state.scene_status().is_some() {
        draw_scene_status_picker_overlay(f, s);
    }
    if s.selection_picker_state.character_choice().is_some() {
        draw_character_choice_picker_overlay(f, s);
    }
    if s.analytics_dialog_state.export_picker().is_some() {
        draw_analytics_export_picker_overlay(f, s);
    }
    if s.analytics_dialog_state.report_dialog().is_some() {
        analytics_report_dialog::draw(f, s);
    }
    if s.unicode_dialog_state.scope_picker().is_some() {
        draw_unicode_scope_picker_overlay(f, s);
    }
    if s.unicode_dialog_state.policy_dialog().is_some() {
        draw_unicode_policy_dialog_overlay(f, s);
    }
    if s.settings_dialogs.editor_preferences().is_some() {
        draw_editor_preferences_dialog_overlay(f, s);
    }
    if s.settings_dialogs.grammar_provider().is_some() {
        draw_grammar_provider_dialog_overlay(f, s);
    }
    draw_spelling_suggestions_overlay(f, s);
    if s.settings_dialogs.manuscript_status().is_some() {
        draw_manuscript_status_settings_overlay(f, s);
    }
    if s.command_palette_state.is_open() {
        draw_command_palette_overlay(f, s);
    }
    if s.recent_project_picker_state.is_open() {
        draw_recent_project_picker_overlay(f, s);
    }
    if s.pane_navigation.has_layout_picker() {
        if let Some(picker) = s.pane_navigation.layout_picker() {
            draw_window_layout_picker_overlay(f, diagnostics::workspace_area(f.area()), picker);
        }
    }
    if s.destructive_actions.reading().is_some() {
        draw_reading_removal_overlay(f, s);
    }
    if s.destructive_actions.scene().is_some() {
        draw_scene_removal_overlay(f, s);
    }
    if s.destructive_actions.content_unit().is_some() {
        draw_content_unit_removal_overlay(f, s);
    }
    if s.destructive_actions.structural_node().is_some() {
        draw_structural_node_removal_overlay(f, s);
    }
    if s.destructive_actions.series_book().is_some() {
        draw_series_book_removal_overlay(f, s);
    }
    if s.help_panel.is_some() {
        draw_help_overlay(f, s);
    }
    if s.unicode_dialog_state.paste_review().is_some() {
        draw_unicode_paste_review_overlay(f, s);
    }
    if s.mode == Some('Y') {
        draw_synopsis_editor_overlay(f, s);
    }
}

pub(super) fn multiline_editor_context_label(state: &AppState) -> &'static str {
    if state.custom_metadata_state.pending_scene_value().is_some() {
        "metadata text"
    } else if state.workspace == Workspace::Characters
        && state
            .focused_registered_pane()
            .is_some_and(|pane| pane.outline_detail_focused)
    {
        "character detail text"
    } else {
        "synopsis text"
    }
}
