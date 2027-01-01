//! Read-only reference-library pane rendering.
//!
//! Reference document buffers and annotations are resolved by the existing
//! application state; this module only projects that state into terminal UI.

use super::TimelineItem;
use super::character_workspace_projection::character_reference_text;
use super::timeline_workspace::{calendar_story_time, scene_duration_label, timeline_items};
use super::{AppState, PaneState, Workspace, WriterApp, pane_frame, reading_buffer_key};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
};
use std::path::{Path, PathBuf};

pub(super) fn reading_text_display(
    text: &str,
    annotations: &[story_storage::ReadingAnnotationRecord],
) -> Text<'static> {
    let mut byte_styles = vec![0u8; text.len()];
    for annotation in annotations
        .iter()
        .filter(|annotation| annotation.state == "current")
    {
        let Ok(start) = usize::try_from(annotation.start_byte) else {
            continue;
        };
        let Ok(end) = usize::try_from(annotation.end_byte) else {
            continue;
        };
        if start >= end
            || end > text.len()
            || !text.is_char_boundary(start)
            || !text.is_char_boundary(end)
        {
            continue;
        }
        let style = if annotation.kind == "highlight" { 1 } else { 2 };
        for byte in &mut byte_styles[start..end] {
            if *byte == 0 || style == 1 {
                *byte = style;
            }
        }
    }
    let style_for = |kind| match kind {
        1 => Style::default().fg(Color::Black).bg(Color::Yellow),
        2 => Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::UNDERLINED),
        _ => Style::default(),
    };
    let mut lines = Vec::new();
    let mut line_start = 0usize;
    for chunk in text.split_inclusive('\n') {
        let line = chunk.strip_suffix('\n').unwrap_or(chunk);
        let mut spans = Vec::new();
        let mut segment_start = 0usize;
        let mut current_style = line
            .chars()
            .next()
            .map(|_| byte_styles[line_start])
            .unwrap_or(0);
        for (offset, _) in line.char_indices() {
            let kind = byte_styles[line_start + offset];
            if kind != current_style {
                spans.push(Span::styled(
                    line[segment_start..offset].to_owned(),
                    style_for(current_style),
                ));
                segment_start = offset;
                current_style = kind;
            }
        }
        if !line.is_empty() {
            spans.push(Span::styled(
                line[segment_start..].to_owned(),
                style_for(current_style),
            ));
        }
        lines.push(Line::from(spans));
        line_start += chunk.len();
    }
    if text.is_empty() {
        lines.push(Line::from(""));
    }
    Text::from(lines)
}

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

// Reference and compilation projection helpers used by the Reference workspace.

pub(super) fn workspace_reference_text(state: &AppState, workspace: Workspace) -> String {
    match workspace {
        Workspace::Outline => outline_reference_text(&state.app)
            .unwrap_or_else(|error| format!("Outline is unavailable: {error}")),
        Workspace::Cards => state
            .app
            .list_scenes(false)
            .map(|scenes| {
                let mut content = String::from("Scene Cards\n\n");
                for row in scenes {
                    content.push_str(&format!(
                        "{} · {} words\n{}\n\n",
                        row.scene.title, row.actual_words, row.scene.synopsis
                    ));
                }
                content
            })
            .unwrap_or_else(|error| format!("Scene Cards are unavailable: {error}")),
        Workspace::Timeline => timeline_reference_text(&state.app),
        Workspace::CharacterReference => {
            character_reference_text(&state.app, state.focused_scene_id())
        }
        Workspace::Editor => state
            .focused_scene_id()
            .and_then(|scene| state.app.load_scene_text(scene).ok().map(|(text, _)| text))
            .unwrap_or_else(|| "No manuscript document is open".into()),
        _ => format!("{} view", workspace.title()),
    }
}

pub(super) fn outline_reference_text(
    app: &WriterApp,
) -> Result<String, Box<dyn std::error::Error>> {
    let nodes = app.list_structural_nodes()?;
    let scenes = app.list_scenes(false)?;
    let mut output = String::new();
    for node in nodes.iter().filter(|node| node.kind == "section") {
        output.push_str(&format!("{}\n", node.title));
        for chapter in nodes
            .iter()
            .filter(|chapter| chapter.parent_id == Some(node.id))
        {
            output.push_str(&format!("  {}\n", chapter.title));
            for scene in scenes
                .iter()
                .filter(|scene| scene.chapter_id == Some(chapter.id))
            {
                output.push_str(&format!("    {}\n", scene.scene.title));
            }
        }
    }
    for chapter in nodes
        .iter()
        .filter(|node| node.kind == "chapter" && node.parent_id.is_none())
    {
        output.push_str(&format!("{}\n", chapter.title));
        for scene in scenes
            .iter()
            .filter(|scene| scene.chapter_id == Some(chapter.id))
        {
            output.push_str(&format!("  {}\n", scene.scene.title));
        }
    }
    if output.is_empty() {
        output.push_str(
            "No structural outline entries yet.\n\
             Insert: new scene · Alt+Insert: new chapter · Alt+Shift+Insert: new section.\n\
             Use the Outline menu for more structure and planning options.\n",
        );
    }
    Ok(output)
}

pub(super) fn timeline_reference_text(app: &WriterApp) -> String {
    timeline_items(app)
        .into_iter()
        .map(|item| match item {
            TimelineItem::Scene(scene) => format!(
                "Scene · {} → {} · duration {} · {}",
                calendar_story_time(app, scene.scene.start_time),
                calendar_story_time(app, scene.scene.end_time),
                scene_duration_label(&scene.scene),
                scene.scene.title
            ),
            TimelineItem::Event(event) => format!(
                "Event · {} → {} · {} · {}",
                calendar_story_time(app, event.start),
                calendar_story_time(app, event.end),
                event.title,
                event.source_time
            ),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn search_reference_text(
    app: &WriterApp,
    terms: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let hits = app.search_project(terms, 200)?;
    if hits.is_empty() {
        return Ok(format!("No project matches for {terms:?}."));
    }
    Ok(hits
        .into_iter()
        .map(|hit| format!("{} · {}\n{}", hit.entity_kind, hit.title, hit.excerpt))
        .collect::<Vec<_>>()
        .join("\n\n"))
}

pub(super) fn compile_diagnostics_reference_text(
    app: &WriterApp,
) -> Result<String, Box<dyn std::error::Error>> {
    let diagnostics = app.compile_diagnostics()?;
    if diagnostics.is_empty() {
        return Ok("No current compile diagnostics.".into());
    }
    Ok(diagnostics
        .into_iter()
        .enumerate()
        .map(|(index, item)| {
            format!(
                "{}. {} [{}] · {:?}{} · {}{}{}{}",
                index + 1,
                item.code,
                item.category,
                item.severity,
                if item.effective_or_original_level()
                    != match item.severity {
                        story_document::DiagnosticSeverity::Error =>
                            story_document::DiagnosticLevel::Error,
                        story_document::DiagnosticSeverity::Warning =>
                            story_document::DiagnosticLevel::Warning,
                        story_document::DiagnosticSeverity::Information =>
                            story_document::DiagnosticLevel::Information,
                    }
                {
                    format!(" promoted to {:?}", item.effective_or_original_level())
                } else {
                    String::new()
                },
                item.message,
                item.suppressed_by
                    .as_deref()
                    .map(|id| format!(" · suppressed by {id}"))
                    .unwrap_or_default(),
                item.source_entity_id
                    .map(|id| format!(" · source {id}"))
                    .unwrap_or_default(),
                item.source_range
                    .map(|range| format!(" · range {}..{}", range.start, range.end))
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

pub(super) fn parse_compile_range(line: &str) -> Option<story_document::SourceRange> {
    let (start, end) = line.split_once(" · range ")?.1.split_once("..")?;
    Some(story_document::SourceRange {
        start: start.parse().ok()?,
        end: end.split(':').next()?.parse().ok()?,
    })
}

pub(super) fn latest_compile_output(
    app: &WriterApp,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let supported = [
        "html", "htm", "epub", "docx", "pdf", "odt", "rtf", "txt", "md", "mobi", "azw3",
    ];
    let path = app
        .list_compile_results()?
        .into_iter()
        .find(|record| record.succeeded)
        .and_then(|record| {
            record.outputs.into_iter().find(|output| {
                let path = Path::new(output);
                path.extension()
                    .and_then(|extension| extension.to_str())
                    .map(|extension| supported.contains(&extension.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
                    && !output.ends_with(".source-map.json")
            })
        })
        .ok_or("No successful Compile result contains a previewable artifact")?;
    let path = PathBuf::from(path);
    let path = if path.is_absolute() {
        path
    } else {
        app.project_root().join(path)
    };
    if !path.is_file() {
        return Err(format!("Compile output is no longer available: {}", path.display()).into());
    }
    Ok(path)
}

pub(super) fn compile_results_reference_text(
    app: &WriterApp,
    filter: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let filter = if filter.is_empty() { "all" } else { filter };
    if !matches!(
        filter,
        "all" | "errors" | "warnings" | "info" | "failed" | "success" | "stale" | "current"
    ) {
        return Err(
            "Compile Results filter must be all, errors, warnings, info, failed, success, stale, or current".into(),
        );
    }
    let records = app.list_compile_results()?;
    if records.is_empty() {
        return Ok("No Compile runs have been recorded.".into());
    }
    let records = records
        .into_iter()
        .filter(|record| match filter {
            "stale" => record.stale,
            "current" => !record.stale,
            "failed" => !record.succeeded,
            "success" => record.succeeded,
            "errors" => {
                record.error.is_some()
                    || record.diagnostics.iter().any(|item| {
                        item.effective_or_original_level() == story_document::DiagnosticLevel::Error
                    })
            }
            "warnings" => {
                !record.warnings.is_empty()
                    || record.diagnostics.iter().any(|item| {
                        item.effective_or_original_level()
                            == story_document::DiagnosticLevel::Warning
                    })
            }
            "info" => record.diagnostics.iter().any(|item| {
                item.effective_or_original_level() == story_document::DiagnosticLevel::Information
            }),
            _ => true,
        })
        .collect::<Vec<_>>();
    if records.is_empty() {
        return Ok(format!("No Compile results match the '{filter}' filter."));
    }
    let mut lines = Vec::new();
    for (index, record) in records.iter().enumerate() {
        lines.push(format!(
            "{}{}. {} · {} · {} · {} ms · run {}",
            if record.stale { "STALE " } else { "" },
            index + 1,
            record.configuration,
            record.format.as_deref().unwrap_or("unknown target"),
            if record.succeeded {
                "SUCCESS"
            } else {
                "FAILED"
            },
            record.elapsed_millis,
            record.created_unix_millis
        ));
        for output in &record.outputs {
            lines.push(format!("   Output: {output}"));
        }
        for diagnostic in &record.diagnostics {
            lines.push(format!(
                "   {}{:?}{} {} [{}]{}{}{}: {}",
                if record.stale { "STALE " } else { "" },
                diagnostic.severity,
                if diagnostic.effective_or_original_level()
                    != match diagnostic.severity {
                        story_document::DiagnosticSeverity::Error =>
                            story_document::DiagnosticLevel::Error,
                        story_document::DiagnosticSeverity::Warning =>
                            story_document::DiagnosticLevel::Warning,
                        story_document::DiagnosticSeverity::Information =>
                            story_document::DiagnosticLevel::Information,
                    }
                {
                    format!(
                        " promoted to {:?}",
                        diagnostic.effective_or_original_level()
                    )
                } else {
                    String::new()
                },
                diagnostic.code,
                diagnostic.category,
                diagnostic
                    .source_entity_id
                    .as_deref()
                    .map(|id| format!(" · source {id}"))
                    .unwrap_or_default(),
                diagnostic
                    .source_range
                    .map(|range| format!(" · range {}..{}", range.start, range.end))
                    .unwrap_or_default(),
                diagnostic
                    .generated_file
                    .as_deref()
                    .map(|file| {
                        format!(
                            " · generated {file}{}",
                            diagnostic
                                .generated_line
                                .map(|line| format!(":{line}"))
                                .unwrap_or_default()
                        )
                    })
                    .unwrap_or_default(),
                diagnostic.message
            ));
        }
        for warning in &record.warnings {
            if !record
                .diagnostics
                .iter()
                .any(|item| warning.starts_with(&format!("{}:", item.code)))
            {
                lines.push(format!("   Warning: {warning}"));
            }
        }
        if let Some(error) = &record.error {
            lines.push(format!("   Error: {error}"));
        }
    }
    Ok(lines.join("\n"))
}

pub(super) fn encode_hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(super) fn decode_hex(value: &str) -> Option<String> {
    if !value.len().is_multiple_of(2) {
        return None;
    }
    let bytes = value
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let digit = |byte: u8| match byte {
                b'0'..=b'9' => Some(byte - b'0'),
                b'a'..=b'f' => Some(byte - b'a' + 10),
                b'A'..=b'F' => Some(byte - b'A' + 10),
                _ => None,
            };
            Some(digit(pair[0])? * 16 + digit(pair[1])?)
        })
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

pub(super) fn format_location_reference(location: &story_core::Location) -> String {
    let mut lines = vec![format!("# {}", location.name)];
    if let Some(parent) = location.parent {
        lines.push(format!("Parent location: {parent}"));
    }
    if !location.description.trim().is_empty() {
        lines.push(format!("\n## Description\n{}", location.description));
    }
    lines.join("\n")
}
