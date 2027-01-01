//! Rendering for the shared file browser and its task-specific dialogs.

use super::*;

pub(super) fn file_browser_region_block(title: &'static str, focused: bool) -> Block<'static> {
    Block::default()
        .title(format!(" {title} "))
        .borders(Borders::ALL)
        .border_type(if focused {
            BorderType::Double
        } else {
            BorderType::Plain
        })
        .border_style(if focused {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        })
}

pub(super) fn draw_file_browser_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(browser) = s.file_browser.as_ref() else {
        return;
    };
    if let Some(preview) = browser.text_import_preview.as_ref() {
        draw_text_import_preview(f, browser, preview);
        return;
    }
    let area = diagnostics::workspace_area(f.area());
    if browser.purpose == FileBrowserPurpose::NewProject {
        if area.width < 32 || area.height < 9 {
            return;
        }
        draw_new_project_dialog(f, area, browser, &s.message);
        return;
    }
    if area.width < 30 || area.height < 12 {
        return;
    }
    let popup = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };
    f.render_widget(Clear, popup);
    let purpose = match browser.purpose {
        FileBrowserPurpose::NewProject => {
            "New Project · choose book type and title; WIDE manages temporary storage"
        }
        FileBrowserPurpose::SaveProjectAs => "Save Project As · create an independent project copy",
        FileBrowserPurpose::SaveBufferAs => "Save Buffer As · choose a destination",
        FileBrowserPurpose::ExportCurrentScene => "Export Current Scene · create a Markdown copy",
        FileBrowserPurpose::BackupProjectArchive => "Back Up Project · choose archive destination",
        FileBrowserPurpose::RestoreProjectBackupSource => {
            "Restore Project Backup · choose a verified .wide.zip archive"
        }
        FileBrowserPurpose::RestoreProjectBackupDestination => {
            "Restore Project Backup · choose a new destination"
        }
        FileBrowserPurpose::OpenProject => "Open Project · choose a Writer's IDE project folder",
        FileBrowserPurpose::OpenTextFile => "Open Text File · read-only reference",
        FileBrowserPurpose::InsertFile => "Insert File · choose UTF-8 text to insert",
        FileBrowserPurpose::InsertPicture => "Insert Picture · choose a PNG or JPEG",
        FileBrowserPurpose::ImportDocument => "Import Document · choose a source file",
        FileBrowserPurpose::InspectDocxReview => {
            "Inspect DOCX Review · choose a tracked-changes document"
        }
        FileBrowserPurpose::ImportScrivenerSource => {
            "Import Scrivener · choose a .scriv folder or .scrivx manifest"
        }
        FileBrowserPurpose::ImportScrivenerCurrent => {
            "Import Scrivener into Current Project · choose source"
        }
        FileBrowserPurpose::ImportScrivenerSeries => {
            "Import Scrivener into Series · choose a .scriv folder or .scrivx manifest"
        }
        FileBrowserPurpose::ImportScrivenerDestination => {
            "Import Scrivener · choose a writable project destination"
        }
        FileBrowserPurpose::Compile(format) => match format {
            story_document::CompileFormat::Docx => "Compile · DOCX",
            story_document::CompileFormat::Epub => "Compile · EPUB",
            story_document::CompileFormat::Pdf => "Compile · PDF",
            story_document::CompileFormat::TypstPdf => "Compile · print PDF (Typst)",
            story_document::CompileFormat::Html => "Compile · HTML",
            story_document::CompileFormat::Markdown => "Compile · Markdown",
            story_document::CompileFormat::PlainText => "Compile · Plain text",
            story_document::CompileFormat::Latex => "Compile · LaTeX",
            story_document::CompileFormat::Odt => "Compile · ODT",
            story_document::CompileFormat::Rtf => "Compile · RTF",
            story_document::CompileFormat::Azw3 => "Compile · AZW3",
            story_document::CompileFormat::Mobi => "Compile · MOBI",
        },
    };
    let purpose = browser.print_scope.map_or_else(
        || purpose.to_owned(),
        |scope| {
            let scope = browser
                .print_context
                .as_ref()
                .map_or("Entire Manuscript", |context| context.label(scope));
            let format = match browser.purpose {
                FileBrowserPurpose::Compile(format) => format.extension().to_ascii_uppercase(),
                _ => "PDF".into(),
            };
            format!("Print · {scope} · {format}")
        },
    );
    let purpose = browser.compile_profile.as_ref().map_or_else(
        || purpose.clone(),
        |profile| format!("Compile with {} · {}", profile.display_name, purpose),
    );
    let block = Block::default()
        .title(format!(" {purpose} "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .split(inner);
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
        .split(chunks[0]);
    let ancestors = file_browser_ancestors(&browser.current_dir);
    let left = ancestors
        .iter()
        .map(|path| {
            ListItem::new(truncate_display_cells(
                &path.display().to_string(),
                columns[0].width.saturating_sub(2) as usize,
            ))
        })
        .collect::<Vec<_>>();
    f.render_stateful_widget(
        List::new(left)
            .block(file_browser_region_block(
                "Directory tree · Home/root",
                browser.focus == 0,
            ))
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        columns[0],
        &mut ListState::default().with_selected(Some(
            browser.tree_selected.min(ancestors.len().saturating_sub(1)),
        )),
    );
    let right = browser
        .entries
        .iter()
        .map(|(name, is_dir)| ListItem::new(format!("{}{name}", if *is_dir { "▸ " } else { "  " })))
        .collect::<Vec<_>>();
    f.render_stateful_widget(
        List::new(right)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White))
            .block(file_browser_region_block(
                if browser.purpose == FileBrowserPurpose::OpenProject {
                    "Projects"
                } else {
                    "Folder contents"
                },
                browser.focus == 1,
            )),
        columns[1],
        &mut ListState::default()
            .with_selected((!browser.entries.is_empty()).then_some(browser.selected)),
    );
    let selected_path = if browser.purpose == FileBrowserPurpose::NewProject {
        staged_projects_root()
    } else if browser.purpose == FileBrowserPurpose::ImportScrivenerDestination {
        browser.current_dir.join(&browser.folder_name)
    } else if matches!(
        browser.purpose,
        FileBrowserPurpose::ImportScrivenerSource
            | FileBrowserPurpose::ImportScrivenerCurrent
            | FileBrowserPurpose::ImportScrivenerSeries
            | FileBrowserPurpose::OpenProject
            | FileBrowserPurpose::OpenTextFile
            | FileBrowserPurpose::RestoreProjectBackupSource
    ) {
        browser
            .entries
            .get(browser.selected)
            .map(|(name, _)| browser.current_dir.join(name))
            .unwrap_or_else(|| browser.current_dir.join(&browser.name))
    } else {
        browser.current_dir.join(&browser.name)
    };
    f.render_widget(
        Paragraph::new(if browser.path_editing {
            single_line_field_line(
                &browser.path_input,
                browser.path_cursor,
                browser.path_selection_anchor,
                "Directory: ",
                true,
                chunks[1].width as usize,
            )
        } else if browser.purpose == FileBrowserPurpose::NewProject {
            Line::from(format!(
                "WIDE-managed temporary storage: {} · permanent location chosen when you Save",
                selected_path.display()
            ))
        } else {
            Line::from(format!("Selected path: {}", selected_path.display()))
        })
        .wrap(Wrap { trim: true }),
        chunks[1],
    );
    if !matches!(
        browser.purpose,
        FileBrowserPurpose::OpenProject | FileBrowserPurpose::RestoreProjectBackupSource
    ) {
        let title_label = if browser.purpose == FileBrowserPurpose::NewProject {
            "Project title"
        } else if browser.purpose == FileBrowserPurpose::InsertPicture {
            "Alternative text"
        } else {
            "Name"
        };
        f.render_widget(
            Paragraph::new(format!(
                "{title_label}: {}{}",
                browser.name,
                if browser.focus == 2 { "▏" } else { "" }
            ))
            .style(Style::default().fg(Color::Yellow)),
            chunks[2],
        );
    }
    if browser.purpose == FileBrowserPurpose::NewProject {
        f.render_widget(
            Paragraph::new("Temporary project folder will be assigned automatically")
                .style(Style::default().fg(Color::Yellow)),
            chunks[3],
        );
        let book_type = match browser.new_project_book_type {
            Some(story_core::BookType::Fiction) => "Fiction",
            Some(story_core::BookType::Nonfiction) => "Non-fiction",
            Some(story_core::BookType::Custom) | None => "Choose Fiction or Non-fiction",
        };
        f.render_widget(
            Paragraph::new(format!(
                "Book type: {}{book_type}{} · ←/→ or Space changes",
                if browser.focus == 4 { "[ " } else { "" },
                if browser.focus == 4 { " ]" } else { "" }
            ))
            .style(Style::default().fg(Color::Cyan)),
            chunks[4],
        );
        f.render_widget(
            Paragraph::new(format!(
                "{}  {}",
                if browser.focus == 5 {
                    "[ Create Project ]"
                } else {
                    "  Create Project  "
                },
                if browser.focus == 6 {
                    "[ Cancel ]"
                } else {
                    "  Cancel  "
                }
            ))
            .style(Style::default().fg(Color::Green)),
            chunks[5],
        );
    }
    f.render_widget(
        Paragraph::new(truncate_display_cells(&s.message, chunks[6].width as usize))
            .style(Style::default().fg(Color::Yellow)),
        chunks[6],
    );
    let (primary_action, navigation) = if browser.overwrite_confirmed {
        let action = if browser.purpose == FileBrowserPurpose::NewProject {
            "Enter Create · Esc Cancel"
        } else if browser.purpose == FileBrowserPurpose::SaveProjectAs {
            "Enter Save Copy · Esc Cancel"
        } else {
            "Enter Replace · Esc Cancel"
        };
        (action, "Review the selected destination before confirming")
    } else if browser.print_scope.is_some() {
        let scope = browser
            .print_scope
            .zip(browser.print_context.as_ref())
            .map_or("Entire Manuscript", |(scope, context)| context.label(scope));
        (
            "Enter saves PDF · F5 Print · F2 Format · Alt+S Scope · Esc Cancel",
            match scope {
                "Selection" => "Printing the captured selection · source remains unchanged",
                "Current Document" => "Printing the captured focused document only",
                "Current Continuous View" => {
                    "Printing the documents in the captured continuous view"
                }
                _ => "Printing the complete included manuscript",
            },
        )
    } else if matches!(browser.purpose, FileBrowserPurpose::Compile(_)) {
        (
            "Enter Compile · Alt+F Format · Alt+N New Folder… · Esc Cancel",
            "Tab/Shift+Tab: panes and filename · Home: Home · /: Root · Backspace: Parent",
        )
    } else if browser.purpose == FileBrowserPurpose::OpenProject {
        (
            "Enter Open project / browse folder · Esc Cancel",
            "Tab/Shift+Tab: tree and projects · Home: Home · /: Root · Backspace: Parent",
        )
    } else if browser.purpose == FileBrowserPurpose::OpenTextFile {
        (
            "Enter Open Read-only Reference or browse folder · Esc Cancel",
            "UTF-8 text, Markdown and Org · Tab/Shift+Tab: panes · Home: Home · /: Root · Backspace: Parent",
        )
    } else if browser.purpose == FileBrowserPurpose::ImportDocument {
        (
            "Enter Preview/Import selected document · Esc Cancel",
            "TXT, Markdown, Org, DOCX, RTF, ODT, HTML/HTM, EPUB · legacy DOC unsupported; HTML imports plain prose",
        )
    } else if browser.purpose == FileBrowserPurpose::InspectDocxReview {
        (
            "Enter Inspect selected DOCX · Esc Cancel",
            "Choose a DOCX to inspect tracked insertions, deletions, and comments without changing the manuscript",
        )
    } else if browser.purpose == FileBrowserPurpose::InsertPicture {
        (
            "Enter Insert Picture · Esc Cancel",
            "Choose a PNG or JPEG, then provide alternative text · selection inserts at the manuscript cursor",
        )
    } else if matches!(
        browser.purpose,
        FileBrowserPurpose::ImportScrivenerSource
            | FileBrowserPurpose::ImportScrivenerCurrent
            | FileBrowserPurpose::ImportScrivenerSeries
    ) {
        (
            "Enter imports selected project or browses folders · Alt+N New Folder… · Esc Cancel",
            "Tab/Shift+Tab: tree → contents → name · Home: Home · /: Root · Backspace: Parent",
        )
    } else if browser.purpose == FileBrowserPurpose::ImportScrivenerDestination {
        (
            "Enter selects destination · Alt+N New Folder… · Esc Back to Import Preview",
            "Tab/Shift+Tab: tree → contents → folder name · Enter opens folders · Backspace: Parent",
        )
    } else if browser.purpose == FileBrowserPurpose::NewProject {
        (
            "Tab: title → book type → Create → Cancel · Enter activates · Esc cancels",
            "WIDE saves a private working copy now; first Save asks where to keep the project",
        )
    } else if browser.purpose == FileBrowserPurpose::SaveProjectAs {
        (
            "Enter Save Project Copy · Alt+N New Folder… · Esc Cancel",
            "Tab/Shift+Tab: panes and project name · Parent = current folder",
        )
    } else if browser.purpose == FileBrowserPurpose::BackupProjectArchive {
        (
            "Enter Create Backup Archive · Alt+N New Folder… · Esc Cancel",
            "Includes all project files and Git history; keep backups private",
        )
    } else if browser.purpose == FileBrowserPurpose::RestoreProjectBackupSource {
        (
            "Enter Select Backup · Esc Cancel",
            "Select a regular .wide.zip archive in Folder Contents; symbolic links are rejected",
        )
    } else if browser.purpose == FileBrowserPurpose::RestoreProjectBackupDestination {
        (
            "Enter Restore Verified Copy · Esc Cancel",
            "Choose a new folder outside the open project; restore never overwrites existing data",
        )
    } else {
        (
            "Enter Confirm · Alt+N New Folder… · Esc Cancel",
            "Parent = current folder · Tab/Shift+Tab: panes and project name",
        )
    };
    let navigation = if browser.path_editing {
        "Path entry · arrows/Home/End edit · Ctrl+A select all · Enter opens · Esc cancels"
            .to_owned()
    } else {
        format!(
            "{navigation} · F3 Path · F6 Hidden {}",
            if browser.show_hidden { "on" } else { "off" }
        )
    };
    f.render_widget(
        Paragraph::new(vec![
            Line::from(truncate_display_cells(
                primary_action,
                chunks[7].width as usize,
            )),
            Line::from(truncate_display_cells(
                &navigation,
                chunks[7].width as usize,
            )),
        ]),
        chunks[7],
    );
    if let Some(dialog) = browser.new_folder_dialog.as_ref() {
        draw_new_folder_dialog(f, area, dialog, &s.message);
    }
}

fn draw_new_folder_dialog(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    dialog: &NewFolderDialog,
    message: &str,
) {
    if area.width < 30 || area.height < 8 {
        return;
    }
    let width = area.width.saturating_sub(4).clamp(30, 64);
    let height = 8;
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    frame.render_widget(Clear, popup);
    frame.render_widget(
        Block::default()
            .title(" Create Folder ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Cyan)),
        popup,
    );
    let inner = Rect {
        x: popup.x + 1,
        y: popup.y + 1,
        width: popup.width.saturating_sub(2),
        height: popup.height.saturating_sub(2),
    };
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);
    frame.render_widget(
        Paragraph::new(single_line_field_line(
            &dialog.name,
            dialog.cursor,
            dialog.selection_anchor,
            "Folder name: ",
            dialog.focus == 0,
            inner.width as usize,
        )),
        rows[0],
    );
    frame.render_widget(
        Paragraph::new(format!(
            "{}  {}",
            if dialog.focus == 1 {
                "[ Create folder ]"
            } else {
                "  Create folder  "
            },
            if dialog.focus == 2 {
                "[ Cancel ]"
            } else {
                "  Cancel  "
            }
        )),
        rows[1],
    );
    frame.render_widget(
        Paragraph::new("Enter confirms · Tab/Shift+Tab moves controls · Esc cancels"),
        rows[2],
    );
    frame.render_widget(
        Paragraph::new(truncate_display_cells(message, inner.width as usize))
            .style(Style::default().fg(Color::Yellow)),
        rows[3],
    );
}

fn draw_new_project_dialog(
    f: &mut ratatui::Frame<'_>,
    area: Rect,
    browser: &FileBrowserState,
    message: &str,
) {
    let width = area.width.clamp(32, 58);
    let height = area.height.clamp(9, 13);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" New Project ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            // The bordered editor needs an inner row in addition to its two
            // borders; a height of two silently hid the project title.
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);
    f.render_widget(Paragraph::new("Title"), rows[0]);
    f.render_widget(
        Paragraph::new(single_line_field_line(
            &browser.name,
            browser.name_cursor,
            browser.name_selection_anchor,
            "",
            browser.focus == 2,
            rows[1].width.saturating_sub(2) as usize,
        ))
        .block(Block::default().borders(Borders::ALL))
        .style(if browser.focus == 2 {
            Style::default().fg(Color::Yellow)
        } else {
            Style::default()
        }),
        rows[1],
    );
    f.render_widget(Paragraph::new("Book type"), rows[2]);
    let fiction = browser.new_project_book_type == Some(story_core::BookType::Fiction);
    let type_line = Line::from(vec![
        Span::styled(
            if fiction {
                "[ Fiction ]"
            } else {
                "  Fiction  "
            },
            if browser.focus == 4 && fiction {
                Style::default().fg(Color::White).bg(Color::Blue)
            } else {
                Style::default().fg(Color::Cyan)
            },
        ),
        Span::raw("   "),
        Span::styled(
            if fiction {
                "  Non-fiction  "
            } else {
                "[ Non-fiction ]"
            },
            if browser.focus == 4 && !fiction {
                Style::default().fg(Color::White).bg(Color::Blue)
            } else {
                Style::default().fg(Color::Cyan)
            },
        ),
    ]);
    f.render_widget(Paragraph::new(type_line), rows[3]);
    f.render_widget(
        Paragraph::new(format!(
            "{}   {}",
            if browser.focus == 5 {
                "[ Create ]"
            } else {
                "  Create  "
            },
            if browser.focus == 6 {
                "[ Cancel ]"
            } else {
                "  Cancel  "
            }
        ))
        .style(Style::default().fg(Color::Green)),
        rows[4],
    );
    let instructions = if message.is_empty() {
        "Edit title · arrows/Home/End · Ctrl+A select all · Tab changes choice · Enter selects · Esc cancels"
    } else {
        message
    };
    f.render_widget(
        Paragraph::new(truncate_display_cells(
            instructions,
            rows[5].width.saturating_sub(1) as usize,
        ))
        .style(Style::default().fg(Color::Gray)),
        rows[5],
    );
}

fn draw_text_import_preview(
    frame: &mut ratatui::Frame<'_>,
    browser: &FileBrowserState,
    preview: &story_import::ManuscriptStaging,
) {
    let area = diagnostics::workspace_area(frame.area());
    if area.width < 30 || area.height < 8 {
        return;
    }
    let popup = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };
    frame.render_widget(Clear, popup);
    let mode = match browser.org_import_mode {
        story_import::OrgImportMode::SingleDocument => "single document",
        story_import::OrgImportMode::HeadingHierarchy => "heading hierarchy",
    };
    let words = preview
        .units
        .iter()
        .map(|unit| unit.body_markdown.split_whitespace().count())
        .sum::<usize>();
    let mut lines = vec![
        format!("Source: {}", preview.source_path),
        format!(
            "Format: {:?} · {} unit(s) · about {words} words",
            preview.source_type,
            preview.units.len()
        ),
        format!(
            "SHA-256: {}",
            preview
                .source_fingerprint
                .chars()
                .take(16)
                .collect::<String>()
        ),
    ];
    if preview.source_type == story_import::SourceType::Org {
        lines.push(format!("Org import mode: {mode} · Alt+O changes mode"));
    }
    lines.push("Proposed content".into());
    for unit in &preview.units {
        let depth = unit.heading_level.map_or_else(String::new, |level| {
            format!("{} ", "*".repeat(level as usize))
        });
        let count = unit.body_markdown.split_whitespace().count();
        lines.push(format!("{depth}{} · {count} words", unit.title));
        if !unit.body_markdown.trim().is_empty() {
            let excerpt = unit
                .body_markdown
                .lines()
                .take(2)
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" / ");
            lines.push(format!("  {excerpt}"));
        }
    }
    if !preview.warnings.is_empty() {
        lines.push("Warnings".into());
        lines.extend(
            preview
                .warnings
                .iter()
                .map(|warning| format!("• {warning}")),
        );
    }
    if !preview.unsupported.is_empty() {
        lines.push("Needs review · source is unchanged".into());
        lines.extend(preview.unsupported.iter().map(|item| format!("• {item}")));
    }
    let block = Block::default()
        .title(" Import Document · Preview ")
        .borders(Borders::ALL);
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(2)])
        .split(inner);
    frame.render_widget(
        Paragraph::new(lines.join("\n"))
            .scroll((browser.preview_scroll.min(u16::MAX as usize) as u16, 0))
            .wrap(Wrap { trim: true }),
        chunks[0],
    );
    let footer = if preview.source_type == story_import::SourceType::Org {
        "Enter Import · ↑/↓ scroll · Alt+O Org mode · Esc back to files"
    } else {
        "Enter Import · ↑/↓ scroll · Esc back to files"
    };
    frame.render_widget(
        Paragraph::new(footer)
            .wrap(Wrap { trim: true })
            .style(Style::default().fg(Color::Yellow)),
        chunks[1],
    );
}
