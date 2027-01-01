//! Source-preserving semantic Markdown and renderer-neutral compilation IR.
pub mod continuous_edit;
pub mod spelling;
use pulldown_cmark::{Event, Options, Parser, Tag};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use unicode_segmentation::UnicodeSegmentation;

pub const SEMANTIC_SCHEMA_VERSION: u16 = 1;
pub const COMPILE_IR_VERSION: u16 = 4;

fn valid_language_tag(tag: &str) -> bool {
    let mut parts = tag.split('-');
    parts.next().is_some_and(|language| {
        !language.is_empty() && language.chars().all(|ch| ch.is_ascii_alphabetic())
    }) && parts.all(|part| {
        (1..=8).contains(&part.len()) && part.chars().all(|ch| ch.is_ascii_alphanumeric())
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SourceRange {
    pub start: usize,
    pub end: usize,
}

/// Presentation style for a grapheme in a rendered Markdown projection.
/// This is deliberately renderer-neutral; a terminal can map it to attributes
/// while a desktop renderer can map it to richer formatting.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectionStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub code: bool,
    pub strikethrough: bool,
    pub link: bool,
    pub block_quote: bool,
    pub heading_level: Option<u8>,
}

fn supported_inline_html_tag(raw: &str) -> Option<(&'static str, bool)> {
    let raw = raw.trim();
    let (opening, name) = if let Some(name) = raw.strip_prefix("</") {
        (false, name.strip_suffix('>')?)
    } else {
        (true, raw.strip_prefix('<')?.strip_suffix('>')?)
    };
    let name = name.trim().trim_end_matches('/').trim();
    let name = match name {
        "b" | "strong" => "strong",
        "i" | "em" => "em",
        "u" => "u",
        "del" | "s" | "strike" => "del",
        _ => return None,
    };
    Some((name, opening))
}

fn apply_inline_html_style(style: &mut ProjectionStyle, tag: &str, enabled: bool) {
    match tag {
        "strong" => style.bold = enabled,
        "em" => style.italic = enabled,
        "u" => style.underline = enabled,
        "del" => style.strikethrough = enabled,
        _ => {}
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProjectionGrapheme {
    /// UTF-8 byte range in `RenderedProjection::text`.
    pub display: SourceRange,
    /// UTF-8 byte range in the canonical Markdown source. Synthetic display
    /// characters (such as list bullets and paragraph separators) use an
    /// empty range at the source insertion boundary.
    pub source: SourceRange,
    pub style: ProjectionStyle,
}

/// Display-only projection of Markdown with explicit grapheme-to-source maps.
/// It never serializes back to manuscript text. Editing code must translate
/// through these maps rather than applying display offsets to canonical prose.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RenderedProjection {
    pub text: String,
    pub graphemes: Vec<ProjectionGrapheme>,
    pub source_len: usize,
    pub mode: ProjectionMode,
    source_boundaries: Vec<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ProjectionMode {
    Rendered,
    SourceFallback,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectionBias {
    Before,
    After,
}

impl RenderedProjection {
    /// Converts a display UTF-8 boundary into a canonical source boundary.
    /// A display boundary inside a multi-byte grapheme is rejected.
    pub fn display_to_source(&self, offset: usize, bias: ProjectionBias) -> Option<usize> {
        if offset > self.text.len() || !self.text.is_char_boundary(offset) {
            return None;
        }
        if offset == self.text.len() {
            return Some(match bias {
                ProjectionBias::Before => self
                    .graphemes
                    .last()
                    .map(|item| item.source.end)
                    .unwrap_or(0),
                ProjectionBias::After => self.source_len,
            });
        }
        let grapheme = self
            .graphemes
            .iter()
            .find(|item| item.display.start <= offset && offset < item.display.end)?;
        Some(match bias {
            ProjectionBias::Before => grapheme.source.start,
            ProjectionBias::After => grapheme.source.end,
        })
    }

    /// Converts a canonical source UTF-8 boundary into the nearest display
    /// boundary. Markdown delimiters collapse to the previous or next visible
    /// grapheme according to `bias`.
    pub fn source_to_display(&self, offset: usize, bias: ProjectionBias) -> Option<usize> {
        if offset > self.source_len || self.source_boundaries.binary_search(&offset).is_err() {
            return None;
        }
        if let Some(item) = self
            .graphemes
            .iter()
            .find(|item| item.source.start < offset && offset < item.source.end)
        {
            return Some(match bias {
                ProjectionBias::Before => item.display.start,
                ProjectionBias::After => item.display.end,
            });
        }
        if let Some(item) = self
            .graphemes
            .iter()
            .find(|item| item.source.start == offset)
        {
            return Some(item.display.start);
        }
        if let Some(item) = self.graphemes.iter().find(|item| item.source.end == offset) {
            return Some(item.display.end);
        }
        let previous = self
            .graphemes
            .iter()
            .rev()
            .find(|item| item.source.end <= offset)
            .map(|item| item.display.end)
            .unwrap_or(0);
        let next = self
            .graphemes
            .iter()
            .find(|item| item.source.start >= offset)
            .map(|item| item.display.start)
            .unwrap_or(self.text.len());
        Some(match bias {
            ProjectionBias::Before => previous,
            ProjectionBias::After => next,
        })
    }
}

impl SemanticDocument {
    /// Retains every authored line break for an editable display and cursor mapping.
    pub fn editable_projection(&self) -> RenderedProjection {
        let mut projection = self.rendered_projection();
        if projection.mode == ProjectionMode::SourceFallback {
            return projection;
        }
        let rendered_text = std::mem::take(&mut projection.text);
        let rendered_graphemes = std::mem::take(&mut projection.graphemes);
        let mut breaks = self
            .source
            .match_indices('\n')
            .map(|(offset, _)| offset)
            .peekable();
        let append_break = |projection: &mut RenderedProjection, source_start| {
            let display_start = projection.text.len();
            projection.text.push('\n');
            projection.graphemes.push(ProjectionGrapheme {
                display: SourceRange {
                    start: display_start,
                    end: display_start + 1,
                },
                source: SourceRange {
                    start: source_start,
                    end: source_start + 1,
                },
                style: ProjectionStyle::default(),
            });
        };
        for mut item in rendered_graphemes {
            let shown = &rendered_text[item.display.start..item.display.end];
            // Block separators from the Markdown renderer are synthetic;
            // rebuild them from the canonical source instead.
            if shown.contains('\n') {
                continue;
            }
            while breaks
                .peek()
                .is_some_and(|offset| *offset < item.source.start)
            {
                append_break(&mut projection, breaks.next().unwrap());
            }
            item.display.start = projection.text.len();
            projection.text.push_str(shown);
            item.display.end = projection.text.len();
            projection.graphemes.push(item);
        }
        for source_start in breaks {
            append_break(&mut projection, source_start);
        }
        projection
    }

    /// Builds a renderer-neutral display projection from the current Markdown
    /// source. Each visible grapheme retains a UTF-8 source range; delimiters
    /// are hidden and resolve to an adjacent visible position via `ProjectionBias`.
    pub fn rendered_projection(&self) -> RenderedProjection {
        #[derive(Clone, Copy)]
        struct Frame {
            style: ProjectionStyle,
            block: bool,
        }

        let requires_source_fallback = self.nodes.iter().any(|node| {
            matches!(
                node.kind,
                SemanticKind::Image { .. }
                    | SemanticKind::Table
                    | SemanticKind::TableHead
                    | SemanticKind::TableRow
                    | SemanticKind::TableCell
                    | SemanticKind::FootnoteDefinition { .. }
                    | SemanticKind::TaskListMarker { .. }
                    | SemanticKind::List { ordered: Some(_) }
            )
        }) || self.source.lines().any(|line| line.starts_with('\t'))
            || Parser::new_ext(&self.source, markdown_options())
                .into_offset_iter()
                .any(|(event, range)| match event {
                    Event::Text(value) => self.source.get(range) != Some(value.as_ref()),
                    Event::Code(value) => {
                        let raw = self.source.get(range.clone()).unwrap_or("");
                        let delimiters = raw.bytes().take_while(|byte| *byte == b'`').count();
                        delimiters == 0
                            || raw.bytes().rev().take_while(|byte| *byte == b'`').count()
                                != delimiters
                            || raw.get(delimiters..raw.len().saturating_sub(delimiters))
                                != Some(value.as_ref())
                    }
                    _ => false,
                });

        let projected_source = ProjectionMarkdown::from_source(&self.source);

        let mut projection = RenderedProjection {
            text: String::new(),
            graphemes: Vec::new(),
            source_len: self.source.len(),
            mode: if requires_source_fallback {
                ProjectionMode::SourceFallback
            } else {
                ProjectionMode::Rendered
            },
            source_boundaries: self
                .source
                .char_indices()
                .map(|(offset, _)| offset)
                .chain(std::iter::once(self.source.len()))
                .collect(),
        };
        if requires_source_fallback {
            return self.render_inline_fallback(projection);
        }
        let mut frames = Vec::<Frame>::new();
        let mut inline_html_frames = Vec::<(String, ProjectionStyle)>::new();
        let mut style = ProjectionStyle::default();

        let append = |projection: &mut RenderedProjection,
                      value: &str,
                      source: SourceRange,
                      style: ProjectionStyle| {
            let mut source_cursor = source.start;
            for grapheme in value.graphemes(true) {
                let display_start = projection.text.len();
                projection.text.push_str(grapheme);
                let display_end = projection.text.len();
                let source_end = if source.start == source.end {
                    source.start
                } else {
                    (source_cursor + grapheme.len()).min(source.end)
                };
                projection.graphemes.push(ProjectionGrapheme {
                    display: SourceRange {
                        start: display_start,
                        end: display_end,
                    },
                    source: SourceRange {
                        start: source_cursor.min(source_end),
                        end: source_end,
                    },
                    style,
                });
                source_cursor = source_end;
            }
        };
        let append_break = |projection: &mut RenderedProjection,
                            count: usize,
                            source_at: usize,
                            style: ProjectionStyle| {
            if projection.text.is_empty() {
                return;
            }
            let existing = projection
                .text
                .chars()
                .rev()
                .take_while(|ch| *ch == '\n')
                .count();
            for _ in existing..count {
                append(
                    projection,
                    "\n",
                    SourceRange {
                        start: source_at,
                        end: source_at,
                    },
                    style,
                );
            }
        };

        for (event, range) in
            Parser::new_ext(&projected_source.markdown, markdown_options()).into_offset_iter()
        {
            match event {
                Event::Start(tag) => {
                    let mut next = style;
                    let block = match &tag {
                        Tag::Paragraph => true,
                        Tag::Heading(level, _, _) => {
                            next.heading_level = Some(*level as u8);
                            true
                        }
                        Tag::BlockQuote => {
                            next.block_quote = true;
                            true
                        }
                        Tag::CodeBlock(_) => {
                            next.code = true;
                            true
                        }
                        Tag::List(_)
                        | Tag::Item
                        | Tag::Table(_)
                        | Tag::TableHead
                        | Tag::TableRow
                        | Tag::TableCell => true,
                        Tag::Emphasis => {
                            next.italic = true;
                            false
                        }
                        Tag::Strong => {
                            next.bold = true;
                            false
                        }
                        Tag::Strikethrough => {
                            if projected_source.underline_markers.contains(&range.start) {
                                next.underline = true;
                            } else {
                                next.strikethrough = true;
                            }
                            false
                        }
                        Tag::Link(..) => {
                            next.link = true;
                            false
                        }
                        Tag::Image(..) => false,
                        Tag::FootnoteDefinition(..) => true,
                    };
                    if block {
                        append_break(
                            &mut projection,
                            2,
                            projected_source.original_offset(range.start),
                            style,
                        );
                    }
                    if matches!(tag, Tag::Item) {
                        let offset = projected_source.original_offset(range.start);
                        append(
                            &mut projection,
                            "• ",
                            SourceRange {
                                start: offset,
                                end: offset,
                            },
                            style,
                        );
                    }
                    frames.push(Frame { style, block });
                    style = next;
                }
                Event::End(_) => {
                    if let Some(frame) = frames.pop() {
                        style = frame.style;
                        if frame.block {
                            append_break(
                                &mut projection,
                                2,
                                projected_source.original_offset(range.end),
                                style,
                            );
                        }
                    }
                }
                Event::Text(value) => {
                    let value = value.as_ref();
                    let raw = projected_source.markdown.get(range.clone()).unwrap_or("");
                    // Entities and backslash escapes do not have a one-to-one
                    // grapheme map. Keep their source spelling visible until a
                    // precise decoder map is available instead of misplacing edits.
                    let shown = if raw == value { value } else { raw };
                    append(
                        &mut projection,
                        shown,
                        projected_source.original_range(range.clone()),
                        style,
                    );
                }
                Event::Code(value) => {
                    let raw = projected_source.markdown.get(range.clone()).unwrap_or("");
                    let mut raw_style = style;
                    raw_style.code = true;
                    let delimiter_len = raw.bytes().take_while(|byte| *byte == b'`').count();
                    let rendered = if delimiter_len > 0
                        && raw.bytes().rev().take_while(|byte| *byte == b'`').count()
                            == delimiter_len
                    {
                        raw.get(delimiter_len..raw.len().saturating_sub(delimiter_len))
                            .filter(|inner| *inner == value.as_ref())
                    } else {
                        None
                    };
                    let (shown, source_range) = rendered.map_or(
                        (raw, projected_source.original_range(range.clone())),
                        |inner| {
                            (
                                inner,
                                projected_source.original_range(
                                    range.start + delimiter_len..range.end - delimiter_len,
                                ),
                            )
                        },
                    );
                    append(&mut projection, shown, source_range, raw_style);
                }
                Event::Html(_) => {
                    let raw = projected_source.markdown.get(range.clone()).unwrap_or("");
                    if let Some((tag, opening)) = supported_inline_html_tag(raw) {
                        if opening {
                            inline_html_frames.push((tag.to_owned(), style));
                            apply_inline_html_style(&mut style, tag, true);
                        } else if let Some(index) = inline_html_frames
                            .iter()
                            .rposition(|(open_tag, _)| open_tag == tag)
                        {
                            style = inline_html_frames[index].1;
                            inline_html_frames.truncate(index);
                        }
                    } else {
                        append(
                            &mut projection,
                            raw,
                            projected_source.original_range(range.clone()),
                            style,
                        );
                    }
                }
                // Keep an authored source line boundary visible in the
                // terminal editor. Collapsing it to a space makes separate
                // manuscript paragraphs impossible to navigate vertically
                // and maps the next visual row back onto the previous line.
                Event::SoftBreak => append(
                    &mut projection,
                    "\n",
                    projected_source.original_range(range.clone()),
                    style,
                ),
                Event::HardBreak => append_break(
                    &mut projection,
                    1,
                    projected_source.original_offset(range.end),
                    style,
                ),
                Event::FootnoteReference(_) | Event::Rule | Event::TaskListMarker(_) => {
                    let raw = projected_source.markdown.get(range.clone()).unwrap_or("");
                    append(
                        &mut projection,
                        raw,
                        projected_source.original_range(range.clone()),
                        style,
                    );
                }
            }
        }
        while projection.text.ends_with('\n') {
            if let Some(grapheme) = projection.graphemes.pop() {
                projection.text.truncate(grapheme.display.start);
            } else {
                break;
            }
        }
        projection
    }

    /// Preserve unsupported block/source syntax while still presenting the
    /// inline formatting the editor understands. A single table, entity, or
    /// other fallback construct must not make Bold/Italic delimiters appear
    /// throughout an otherwise formatted manuscript.
    fn render_inline_fallback(&self, mut projection: RenderedProjection) -> RenderedProjection {
        use std::ops::Range;

        let mut hidden = Vec::<Range<usize>>::new();
        let mut styled = Vec::<(Range<usize>, ProjectionStyle)>::new();
        let mut images = Vec::<(Range<usize>, Option<Range<usize>>, String)>::new();
        let mut descendant_text = vec![None::<Range<usize>>; self.nodes.len()];
        for (index, node) in self.nodes.iter().enumerate() {
            if matches!(node.kind, SemanticKind::Text { .. }) {
                descendant_text[index] = Some(node.source.start..node.source.end);
            }
        }
        for index in (0..self.nodes.len()).rev() {
            let (Some(parent), Some(range)) =
                (self.nodes[index].parent, descendant_text[index].clone())
            else {
                continue;
            };
            descendant_text[parent] =
                Some(descendant_text[parent].take().map_or(range.clone(), |old| {
                    old.start.min(range.start)..old.end.max(range.end)
                }));
        }

        for (index, node) in self.nodes.iter().enumerate() {
            let mut style = ProjectionStyle::default();
            let mut parent = node.parent;
            while let Some(ancestor) = parent {
                if let Some(parent_node) = self.nodes.get(ancestor) {
                    match &parent_node.kind {
                        SemanticKind::BlockQuote => style.block_quote = true,
                        SemanticKind::Strong => style.bold = true,
                        SemanticKind::Emphasis => style.italic = true,
                        SemanticKind::Underline => style.underline = true,
                        SemanticKind::Strikethrough => style.strikethrough = true,
                        SemanticKind::Link { .. } => style.link = true,
                        _ => {}
                    }
                    parent = parent_node.parent;
                } else {
                    break;
                }
            }
            if matches!(node.kind, SemanticKind::Text { .. }) && style != ProjectionStyle::default()
            {
                styled.push((node.source.start..node.source.end, style));
            }

            // Terminal editors cannot draw embedded bitmaps. Keep the image
            // semantic and its alt text visible without exposing Markdown
            // delimiters or destination paths. The alt text retains its
            // canonical source mapping; the generated label maps to the
            // image boundary so ordinary cursor movement remains stable.
            if let SemanticKind::Image { destination, .. } = &node.kind {
                let alt = descendant_text[index]
                    .as_ref()
                    .filter(|range| range.start < range.end)
                    .cloned();
                let fallback_alt = std::path::Path::new(destination)
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .filter(|stem| !stem.is_empty())
                    .unwrap_or("illustration");
                let label = alt
                    .as_ref()
                    .map(|range| self.source[range.clone()].to_owned())
                    .unwrap_or_else(|| fallback_alt.to_owned());
                images.push((node.source.start..node.source.end, alt, label));
            }

            if !matches!(
                node.kind,
                SemanticKind::Strong
                    | SemanticKind::Emphasis
                    | SemanticKind::Underline
                    | SemanticKind::Strikethrough
                    | SemanticKind::Link { .. }
            ) {
                continue;
            }
            let Some(content) = descendant_text[index].as_ref() else {
                continue;
            };
            if node.source.start < content.start && content.end < node.source.end {
                hidden.push(node.source.start..content.start);
                hidden.push(content.end..node.source.end);
            }
        }

        let mut inline_html_frames = Vec::<(String, Range<usize>, ProjectionStyle)>::new();
        for node in &self.nodes {
            let SemanticKind::Html { value } = &node.kind else {
                continue;
            };
            let Some((tag, opening)) = supported_inline_html_tag(value) else {
                continue;
            };
            if opening {
                inline_html_frames.push((tag.to_owned(), node.source.start..node.source.end, {
                    let mut style = ProjectionStyle::default();
                    apply_inline_html_style(&mut style, tag, true);
                    style
                }));
            } else if let Some(index) = inline_html_frames
                .iter()
                .rposition(|(open_tag, _, _)| open_tag == tag)
            {
                let (_, open_range, style) = inline_html_frames.remove(index);
                if open_range.end <= node.source.start {
                    hidden.push(open_range.clone());
                    hidden.push(node.source.start..node.source.end);
                    if open_range.end < node.source.start {
                        styled.push((open_range.end..node.source.start, style));
                    }
                }
            }
        }
        hidden.sort_by_key(|range| range.start);
        styled.sort_by_key(|(range, _)| range.start);
        images.sort_by_key(|(range, _, _)| range.start);

        let mut hidden_index = 0;
        let mut styled_index = 0;
        let mut image_index = 0;
        let mut image_skip_until = 0;
        let mut active_styles = Vec::<(Range<usize>, ProjectionStyle)>::new();
        for (source_start, grapheme) in self.source.grapheme_indices(true) {
            let source_end = source_start + grapheme.len();
            while image_index < images.len() && images[image_index].0.start == source_start {
                let (image_range, alt_range, label) = &images[image_index];
                let append_generated =
                    |projection: &mut RenderedProjection, text: &str, source_offset: usize| {
                        for shown in text.graphemes(true) {
                            let display_start = projection.text.len();
                            projection.text.push_str(shown);
                            projection.graphemes.push(ProjectionGrapheme {
                                display: SourceRange {
                                    start: display_start,
                                    end: projection.text.len(),
                                },
                                source: SourceRange {
                                    start: source_offset,
                                    end: source_offset,
                                },
                                style: ProjectionStyle::default(),
                            });
                        }
                    };
                append_generated(&mut projection, "[Image: ", image_range.start);
                if let Some(alt_range) = alt_range {
                    for (offset, shown) in self.source[alt_range.clone()].grapheme_indices(true) {
                        let display_start = projection.text.len();
                        projection.text.push_str(shown);
                        projection.graphemes.push(ProjectionGrapheme {
                            display: SourceRange {
                                start: display_start,
                                end: projection.text.len(),
                            },
                            source: SourceRange {
                                start: alt_range.start + offset,
                                end: alt_range.start + offset + shown.len(),
                            },
                            style: ProjectionStyle::default(),
                        });
                    }
                } else {
                    append_generated(&mut projection, label, image_range.start);
                }
                append_generated(&mut projection, "]", image_range.end);
                image_skip_until = image_range.end;
                image_index += 1;
            }
            if source_start < image_skip_until {
                continue;
            }
            while hidden_index < hidden.len() && hidden[hidden_index].end <= source_start {
                hidden_index += 1;
            }
            if hidden_index < hidden.len()
                && hidden[hidden_index].start <= source_start
                && source_end <= hidden[hidden_index].end
            {
                continue;
            }
            while styled_index < styled.len() && styled[styled_index].0.start <= source_start {
                active_styles.push(styled[styled_index].clone());
                styled_index += 1;
            }
            active_styles.retain(|(range, _)| range.end > source_start);
            let style =
                active_styles
                    .iter()
                    .fold(ProjectionStyle::default(), |mut result, (_, next)| {
                        result.bold |= next.bold;
                        result.italic |= next.italic;
                        result.block_quote |= next.block_quote;
                        result.underline |= next.underline;
                        result.strikethrough |= next.strikethrough;
                        result.link |= next.link;
                        result
                    });
            let display_start = projection.text.len();
            projection.text.push_str(grapheme);
            projection.graphemes.push(ProjectionGrapheme {
                display: SourceRange {
                    start: display_start,
                    end: projection.text.len(),
                },
                source: SourceRange {
                    start: source_start,
                    end: source_end,
                },
                style,
            });
        }
        projection.mode = ProjectionMode::Rendered;
        projection
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SemanticKind {
    Paragraph,
    Heading { level: u8 },
    BlockQuote,
    CodeBlock { info: String },
    List { ordered: Option<u64> },
    Item,
    FootnoteDefinition { label: String },
    Table,
    TableHead,
    TableRow,
    TableCell,
    Emphasis,
    Strong,
    Strikethrough,
    Underline,
    Link { destination: String, title: String },
    Image { destination: String, title: String },
    Text { value: String },
    InlineCode { value: String },
    Html { value: String },
    FootnoteReference { label: String },
    SoftBreak,
    HardBreak,
    Rule,
    TaskListMarker { checked: bool },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SemanticNode {
    pub kind: SemanticKind,
    pub source: SourceRange,
    pub parent: Option<usize>,
}

/// A lossless Markdown source plus a rebuildable semantic projection.
/// The original bytes remain authoritative; the projection never serializes
/// back into prose and therefore cannot normalize author formatting.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SemanticDocument {
    pub schema_version: u16,
    pub source: String,
    pub source_sha256: String,
    pub nodes: Vec<SemanticNode>,
}

/// Inline semantic formatting that can be used as a constraint when finding
/// manuscript text. This deliberately describes rendered meaning rather than
/// Markdown delimiter spelling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InlineFormatting {
    Bold,
    Italic,
    Underline,
    Strikethrough,
}

impl SemanticDocument {
    /// Return lossless source ranges for visible text carrying the requested
    /// inline formatting. Adjacent graphemes are coalesced, while Markdown
    /// delimiters remain outside the range so search navigation lands on text.
    pub fn ranges_with_format(&self, format: InlineFormatting) -> Vec<std::ops::Range<usize>> {
        let projection = self.editable_projection();
        let mut ranges = Vec::<std::ops::Range<usize>>::new();
        for grapheme in projection.graphemes.iter().filter(|grapheme| match format {
            InlineFormatting::Bold => grapheme.style.bold,
            InlineFormatting::Italic => grapheme.style.italic,
            InlineFormatting::Underline => grapheme.style.underline,
            InlineFormatting::Strikethrough => grapheme.style.strikethrough,
        }) {
            if let Some(previous) = ranges.last_mut()
                && previous.end == grapheme.source.start
            {
                previous.end = grapheme.source.end;
            } else {
                ranges.push(grapheme.source.start..grapheme.source.end);
            }
        }
        ranges
    }

    /// Keep only text matches whose complete source range is enclosed by the
    /// requested semantic formatting node. Match offsets remain offsets into
    /// the original, lossless source so callers can navigate or replace them.
    pub fn filter_matches_by_format(
        &self,
        matches: &[std::ops::Range<usize>],
        format: InlineFormatting,
    ) -> Vec<std::ops::Range<usize>> {
        let kind_matches = |kind: &SemanticKind| {
            matches!(
                (format, kind),
                (InlineFormatting::Bold, SemanticKind::Strong)
                    | (InlineFormatting::Italic, SemanticKind::Emphasis)
                    | (InlineFormatting::Underline, SemanticKind::Underline)
                    | (InlineFormatting::Strikethrough, SemanticKind::Strikethrough)
            )
        };
        matches
            .iter()
            .filter(|matched| {
                self.nodes.iter().any(|node| {
                    kind_matches(&node.kind)
                        && node.source.start <= matched.start
                        && node.source.end >= matched.end
                })
            })
            .cloned()
            .collect()
    }
}

/// Markdown fed to the CommonMark projection parser, with provenance back to
/// canonical source bytes. Pandoc's `{.underline}` span is lowered to a
/// temporary strike delimiter because this parser has no attribute-span
/// event. The generated delimiter is tracked so it renders as underline only.
struct ProjectionMarkdown {
    markdown: String,
    source_ranges: Vec<SourceRange>,
    underline_markers: std::collections::BTreeSet<usize>,
}

impl ProjectionMarkdown {
    fn from_source(source: &str) -> Self {
        const SUFFIX: &str = "]{.underline}";
        let mut markdown = String::with_capacity(source.len());
        let mut source_ranges = Vec::with_capacity(source.len());
        let mut underline_markers = std::collections::BTreeSet::new();
        let mut cursor = 0;
        let mut scan = 0;
        while scan < source.len() {
            let Some(relative) = source[scan..].find('[') else {
                break;
            };
            let open = scan + relative;
            if preceded_by_odd_backslashes(source.as_bytes(), open)
                || inside_backtick_span(source, open)
            {
                scan = open + 1;
                continue;
            }
            let Some(close) = matching_bracket(source, open) else {
                scan = open + 1;
                continue;
            };
            let suffix_end = close.saturating_add(SUFFIX.len());
            if source.get(close..suffix_end) != Some(SUFFIX) || close == open + 1 {
                scan = open + 1;
                continue;
            }

            Self::append_source(source, cursor..open, &mut markdown, &mut source_ranges);
            let marker = markdown.len();
            Self::append_generated("~~", open..open + 1, &mut markdown, &mut source_ranges);
            underline_markers.insert(marker);
            Self::append_source(source, open + 1..close, &mut markdown, &mut source_ranges);
            Self::append_generated("~~", close..suffix_end, &mut markdown, &mut source_ranges);
            cursor = suffix_end;
            scan = suffix_end;
        }
        Self::append_source(
            source,
            cursor..source.len(),
            &mut markdown,
            &mut source_ranges,
        );
        Self {
            markdown,
            source_ranges,
            underline_markers,
        }
    }

    fn append_source(
        source: &str,
        range: std::ops::Range<usize>,
        markdown: &mut String,
        source_ranges: &mut Vec<SourceRange>,
    ) {
        if range.is_empty() {
            return;
        }
        markdown.push_str(&source[range.clone()]);
        source_ranges.extend(range.map(|offset| SourceRange {
            start: offset,
            end: offset + 1,
        }));
    }

    fn append_generated(
        value: &str,
        source_range: std::ops::Range<usize>,
        markdown: &mut String,
        source_ranges: &mut Vec<SourceRange>,
    ) {
        markdown.push_str(value);
        source_ranges.extend(value.bytes().map(|_| SourceRange {
            start: source_range.start,
            end: source_range.end,
        }));
    }

    fn original_offset(&self, offset: usize) -> usize {
        self.source_ranges
            .get(offset)
            .map(|range| range.start)
            .or_else(|| self.source_ranges.last().map(|range| range.end))
            .unwrap_or(0)
    }

    fn original_range(&self, range: std::ops::Range<usize>) -> SourceRange {
        if range.is_empty() {
            let offset = self.original_offset(range.start);
            return SourceRange {
                start: offset,
                end: offset,
            };
        }
        match (
            self.source_ranges.get(range.start),
            self.source_ranges.get(range.end - 1),
        ) {
            (Some(first), Some(last)) => SourceRange {
                start: first.start,
                end: last.end,
            },
            _ => SourceRange { start: 0, end: 0 },
        }
    }
}

fn preceded_by_odd_backslashes(source: &[u8], offset: usize) -> bool {
    source[..offset]
        .iter()
        .rev()
        .take_while(|byte| **byte == b'\\')
        .count()
        % 2
        == 1
}

fn matching_bracket(source: &str, opening: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut depth = 0usize;
    let mut cursor = opening;
    while cursor < bytes.len() {
        match bytes[cursor] {
            b'\\' => cursor = (cursor + 2).min(bytes.len()),
            b'[' if !preceded_by_odd_backslashes(bytes, cursor) => {
                depth += 1;
                cursor += 1;
            }
            b']' if !preceded_by_odd_backslashes(bytes, cursor) => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(cursor);
                }
                cursor += 1;
            }
            b'`' => {
                let run = bytes[cursor..]
                    .iter()
                    .take_while(|byte| **byte == b'`')
                    .count();
                let delimiter = &source[cursor..cursor + run];
                let search_start = cursor + run;
                if let Some(relative) = source[search_start..].find(delimiter) {
                    cursor = search_start + relative + run;
                } else {
                    cursor += run;
                }
            }
            _ => cursor += 1,
        }
    }
    None
}

fn inside_backtick_span(source: &str, offset: usize) -> bool {
    let bytes = source.as_bytes();
    let mut cursor = 0;
    let mut active_run = None;
    while cursor < offset {
        if bytes[cursor] == b'`' && !preceded_by_odd_backslashes(bytes, cursor) {
            let run = bytes[cursor..]
                .iter()
                .take_while(|byte| **byte == b'`')
                .count();
            if cursor + run > offset {
                return active_run.is_some();
            }
            if active_run == Some(run) {
                active_run = None;
            } else if active_run.is_none() {
                active_run = Some(run);
            }
            cursor += run;
        } else {
            cursor += 1;
        }
    }
    active_run.is_some()
}

impl SemanticDocument {
    pub fn parse(source: impl Into<String>) -> Self {
        let source = source.into();
        let projected_source = ProjectionMarkdown::from_source(&source);
        let parser =
            Parser::new_ext(&projected_source.markdown, markdown_options()).into_offset_iter();
        let mut nodes: Vec<SemanticNode> = Vec::new();
        let mut parents: Vec<usize> = Vec::new();
        for (event, range) in parser {
            match event {
                Event::Start(tag) => {
                    let index = nodes.len();
                    nodes.push(SemanticNode {
                        kind: if matches!(&tag, Tag::Strikethrough)
                            && projected_source.underline_markers.contains(&range.start)
                        {
                            SemanticKind::Underline
                        } else {
                            kind_from_tag(tag)
                        },
                        source: projected_source.original_range(range.clone()),
                        parent: parents.last().copied(),
                    });
                    parents.push(index);
                }
                Event::End(_) => {
                    if let Some(index) = parents.pop() {
                        nodes[index].source.end = projected_source.original_offset(range.end);
                    }
                }
                event => nodes.push(SemanticNode {
                    kind: kind_from_leaf(event),
                    source: projected_source.original_range(range),
                    parent: parents.last().copied(),
                }),
            }
        }
        let source_sha256 = format!("{:x}", Sha256::digest(source.as_bytes()));
        Self {
            schema_version: SEMANTIC_SCHEMA_VERSION,
            source,
            source_sha256,
            nodes,
        }
    }

    pub fn validate_ranges(&self) -> bool {
        self.schema_version == SEMANTIC_SCHEMA_VERSION
            && self.source_sha256 == source_fingerprint(&self.source)
            && self.nodes.iter().enumerate().all(|(index, node)| {
                let parent_contains = node.parent.is_none_or(|parent| {
                    parent < index
                        && self.nodes.get(parent).is_some_and(|parent_node| {
                            parent_node.source.start <= node.source.start
                                && node.source.end <= parent_node.source.end
                        })
                });
                parent_contains
                    && node.source.start <= node.source.end
                    && node.source.end <= self.source.len()
                    && self.source.is_char_boundary(node.source.start)
                    && self.source.is_char_boundary(node.source.end)
            })
    }

    /// Returns the exact canonical Markdown bytes represented by this projection.
    pub fn to_markdown(&self) -> &str {
        &self.source
    }
}

fn markdown_options() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
}

fn kind_from_tag(tag: Tag<'_>) -> SemanticKind {
    match tag {
        Tag::Paragraph => SemanticKind::Paragraph,
        Tag::Heading(level, _, _) => SemanticKind::Heading { level: level as u8 },
        Tag::BlockQuote => SemanticKind::BlockQuote,
        Tag::CodeBlock(kind) => SemanticKind::CodeBlock {
            info: match kind {
                pulldown_cmark::CodeBlockKind::Indented => String::new(),
                pulldown_cmark::CodeBlockKind::Fenced(info) => info.into_string(),
            },
        },
        Tag::List(ordered) => SemanticKind::List { ordered },
        Tag::Item => SemanticKind::Item,
        Tag::FootnoteDefinition(label) => SemanticKind::FootnoteDefinition {
            label: label.into_string(),
        },
        Tag::Table(_) => SemanticKind::Table,
        Tag::TableHead => SemanticKind::TableHead,
        Tag::TableRow => SemanticKind::TableRow,
        Tag::TableCell => SemanticKind::TableCell,
        Tag::Emphasis => SemanticKind::Emphasis,
        Tag::Strong => SemanticKind::Strong,
        Tag::Strikethrough => SemanticKind::Strikethrough,
        Tag::Link(_, destination, title) => SemanticKind::Link {
            destination: destination.into_string(),
            title: title.into_string(),
        },
        Tag::Image(_, destination, title) => SemanticKind::Image {
            destination: destination.into_string(),
            title: title.into_string(),
        },
    }
}

fn kind_from_leaf(event: Event<'_>) -> SemanticKind {
    match event {
        Event::Text(value) => SemanticKind::Text {
            value: value.into_string(),
        },
        Event::Code(value) => SemanticKind::InlineCode {
            value: value.into_string(),
        },
        Event::Html(value) => SemanticKind::Html {
            value: value.into_string(),
        },
        Event::FootnoteReference(label) => SemanticKind::FootnoteReference {
            label: label.into_string(),
        },
        Event::SoftBreak => SemanticKind::SoftBreak,
        Event::HardBreak => SemanticKind::HardBreak,
        Event::Rule => SemanticKind::Rule,
        Event::TaskListMarker(checked) => SemanticKind::TaskListMarker { checked },
        Event::Start(_) | Event::End(_) => unreachable!("container events are handled separately"),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ContentUnitKind {
    FrontMatter,
    SectionBody,
    ChapterBody,
    Scene,
    BackMatter,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileSegment {
    pub source_entity_id: String,
    pub document: SemanticDocument,
    /// Original UTF-8 byte length before compile-only substitutions.
    #[serde(default)]
    pub source_length: Option<usize>,
    #[serde(default)]
    pub language_spans: Vec<CompileLanguageSpan>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileLanguageSpan {
    pub start_byte: u64,
    pub end_byte: u64,
    pub language_code: String,
}

impl CompileSegment {
    pub fn new(source_entity_id: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        Self {
            source_entity_id: source_entity_id.into(),
            document: SemanticDocument::parse(text.clone()),
            source_length: Some(text.len()),
            language_spans: Vec::new(),
        }
    }

    pub fn with_language_spans(mut self, spans: Vec<CompileLanguageSpan>) -> Self {
        self.language_spans = spans;
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileUnit {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: ContentUnitKind,
    pub title: String,
    #[serde(default)]
    pub language_code: Option<String>,
    pub segments: Vec<CompileSegment>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum StructuralKind {
    Section,
    Chapter,
    Group,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileGroup {
    pub id: String,
    pub parent_id: Option<String>,
    pub kind: StructuralKind,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileSourceMapEntry {
    pub output: SourceRange,
    pub source_entity_id: String,
    pub source_sha256: String,
    pub source: SourceRange,
}

/// Renderer-neutral ordered manuscript snapshot. A renderer may choose a
/// target-specific presentation while preserving unit identity and source maps.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileIr {
    pub version: u16,
    pub title: String,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub language_code: Option<String>,
    /// Presentation choices for structural and scene headings. This affects
    /// generated Compile output only and never changes canonical documents.
    #[serde(default)]
    pub presentation: CompilePresentation,
    pub groups: Vec<CompileGroup>,
    pub units: Vec<CompileUnit>,
    /// Scene identities known to the source project, including Scenes omitted
    /// from this publication profile. This lets validation distinguish an
    /// intentionally excluded destination from a dangling cross-reference.
    #[serde(default)]
    pub known_scene_ids: Vec<String>,
    /// Semantic subject-index marks, kept separate from manuscript source so
    /// publication output can regenerate them without exposing marker syntax.
    #[serde(default)]
    pub index_entries: Vec<CompileIndexEntry>,
    /// Stable Scene-to-Scene navigation relationships rendered as generated
    /// publication references, without copying labels into manuscript prose.
    #[serde(default)]
    pub cross_references: Vec<CompileCrossReference>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileIndexEntry {
    pub id: String,
    pub scene_id: String,
    /// UTF-8 byte offset of the marked passage in the saved Scene source.
    #[serde(default)]
    pub start_byte: u64,
    /// The source edit invalidated this stored passage anchor. Keep the record
    /// for diagnostics but never emit a locator at its old offset.
    #[serde(default)]
    pub stale: bool,
    pub term: String,
    pub subentry: Option<String>,
    pub sort_as: Option<String>,
    pub see: Option<String>,
    pub see_also: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileCrossReference {
    pub id: String,
    pub source_scene_id: String,
    /// Scene destination for passage and scene-heading references. Empty when
    /// the destination is a structural outline heading.
    pub target_scene_id: String,
    /// Stable Section/Chapter destination, independent of the Scene title.
    #[serde(default)]
    pub target_group_id: Option<String>,
    pub label: String,
    /// Optional revision-aware passage at which this reference originates.
    #[serde(default)]
    pub source_anchor_id: Option<String>,
    #[serde(default)]
    pub source_anchor_start_byte: Option<u64>,
    #[serde(default)]
    pub source_anchor_quote: Option<String>,
    #[serde(default)]
    pub source_anchor_stale: bool,
    /// Optional revision-aware passage at the destination of this reference.
    #[serde(default)]
    pub target_anchor_id: Option<String>,
    #[serde(default)]
    pub target_anchor_start_byte: Option<u64>,
    #[serde(default)]
    pub target_anchor_quote: Option<String>,
    #[serde(default)]
    pub target_anchor_stale: bool,
}

impl CompileIr {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            version: COMPILE_IR_VERSION,
            title: title.into(),
            author: None,
            language_code: None,
            presentation: CompilePresentation::default(),
            groups: Vec::new(),
            units: Vec::new(),
            known_scene_ids: Vec::new(),
            index_entries: Vec::new(),
            cross_references: Vec::new(),
        }
    }

    pub fn push_group(&mut self, group: CompileGroup) {
        self.groups.push(group);
    }

    pub fn push(&mut self, unit: CompileUnit) {
        self.units.push(unit);
    }

    fn published_group_ids(&self) -> std::collections::BTreeSet<&str> {
        let groups = self
            .groups
            .iter()
            .map(|group| (group.id.as_str(), group))
            .collect::<std::collections::BTreeMap<_, _>>();
        let units = self
            .units
            .iter()
            .map(|unit| (unit.id.as_str(), unit))
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut published = std::collections::BTreeSet::new();
        for unit in &self.units {
            let mut parent = unit.parent_id.as_deref();
            let mut visited = std::collections::BTreeSet::new();
            while let Some(id) = parent {
                if !visited.insert(id) {
                    break;
                }
                if let Some(group) = groups.get(id) {
                    published.insert(group.id.as_str());
                    parent = group.parent_id.as_deref();
                } else if let Some(parent_unit) = units.get(id) {
                    parent = parent_unit.parent_id.as_deref();
                } else {
                    break;
                }
            }
        }
        published
    }

    fn contents_entries(&self) -> Vec<CompileContentsEntry> {
        let groups = self
            .groups
            .iter()
            .map(|group| (group.id.as_str(), group))
            .collect::<std::collections::BTreeMap<_, _>>();
        let units = self
            .units
            .iter()
            .map(|unit| (unit.id.as_str(), unit))
            .collect::<std::collections::BTreeMap<_, _>>();
        enum Ancestor<'a> {
            Group(&'a CompileGroup),
            Unit(&'a CompileUnit),
        }
        let mut entries = Vec::new();
        let mut seen_groups = std::collections::BTreeSet::new();
        let mut seen_units = std::collections::BTreeSet::new();
        let mut chapter_numbers = std::collections::BTreeMap::<String, u64>::new();
        let mut next_chapter_number = 1u64;
        for unit in &self.units {
            let mut path = Vec::new();
            let mut parent = unit.parent_id.as_deref();
            let mut visited = std::collections::BTreeSet::new();
            while let Some(id) = parent {
                if !visited.insert(id) {
                    break;
                }
                if let Some(group) = groups.get(id) {
                    path.push(Ancestor::Group(group));
                    parent = group.parent_id.as_deref();
                } else if let Some(parent_unit) = units.get(id) {
                    path.push(Ancestor::Unit(parent_unit));
                    parent = parent_unit.parent_id.as_deref();
                } else {
                    break;
                }
            }
            path.reverse();
            let unit_depth = path.len();
            for (depth, ancestor) in path.into_iter().enumerate() {
                match ancestor {
                    Ancestor::Group(group) => {
                        if group.kind == StructuralKind::Chapter {
                            chapter_numbers.entry(group.id.clone()).or_insert_with(|| {
                                let number = next_chapter_number;
                                next_chapter_number = next_chapter_number.saturating_add(1);
                                number
                            });
                        }
                        let identity = format!("group:{}", group.id);
                        if !seen_groups.insert(group.id.as_str())
                            || !self.presentation.included_in_toc(&identity)
                        {
                            continue;
                        }
                        let title = if group.kind == StructuralKind::Chapter {
                            let number = chapter_numbers.get(&group.id).copied().unwrap_or(1);
                            self.presentation
                                .chapter_title_template
                                .as_ref()
                                .map_or_else(
                                    || group.title.clone(),
                                    |template| {
                                        template
                                            .replace("{number}", &number.to_string())
                                            .replace("{title}", &group.title)
                                    },
                                )
                        } else {
                            group.title.clone()
                        };
                        entries.push(CompileContentsEntry {
                            title,
                            anchor: compile_heading_id("group", &group.id),
                            depth,
                        });
                    }
                    Ancestor::Unit(parent_unit) => {
                        let identity = format!("unit:{}", parent_unit.id);
                        if !seen_units.insert(parent_unit.id.as_str())
                            || !self.presentation.included_in_toc(&identity)
                            || parent_unit.kind != ContentUnitKind::Scene
                        {
                            continue;
                        }
                        entries.push(CompileContentsEntry {
                            title: parent_unit.title.clone(),
                            anchor: compile_heading_id("unit", &parent_unit.id),
                            depth,
                        });
                    }
                }
            }
            let identity = format!("unit:{}", unit.id);
            if seen_units.insert(unit.id.as_str())
                && self.presentation.included_in_toc(&identity)
                && matches!(
                    unit.kind,
                    ContentUnitKind::Scene
                        | ContentUnitKind::FrontMatter
                        | ContentUnitKind::BackMatter
                )
            {
                entries.push(CompileContentsEntry {
                    title: unit.title.clone(),
                    anchor: compile_heading_id("unit", &unit.id),
                    depth: unit_depth,
                });
            }
        }
        entries
    }

    pub fn validate(&self) -> bool {
        if self.version != COMPILE_IR_VERSION {
            return false;
        }
        if self.presentation.validate().is_err() {
            return false;
        }
        if self
            .language_code
            .as_deref()
            .is_some_and(|tag| !valid_language_tag(tag))
        {
            return false;
        }
        let mut ids = std::collections::BTreeSet::new();
        let mut parents = std::collections::BTreeMap::<&str, Option<&str>>::new();
        for group in &self.groups {
            if group.id.is_empty() || !ids.insert(group.id.as_str()) {
                return false;
            }
            parents.insert(&group.id, group.parent_id.as_deref());
        }
        for unit in &self.units {
            if unit.id.is_empty()
                || unit
                    .language_code
                    .as_deref()
                    .is_some_and(|tag| !valid_language_tag(tag))
                || !ids.insert(unit.id.as_str())
            {
                return false;
            }
            parents.insert(&unit.id, unit.parent_id.as_deref());
            if unit.segments.iter().any(|segment| !segment_valid(segment)) {
                return false;
            }
        }
        if parents
            .values()
            .flatten()
            .any(|parent| !ids.contains(parent))
        {
            return false;
        }
        for id in parents.keys() {
            let mut path = std::collections::BTreeSet::new();
            let mut cursor = Some(*id);
            while let Some(current) = cursor {
                if !path.insert(current) {
                    return false;
                }
                cursor = parents.get(current).copied().flatten();
            }
        }
        true
    }

    pub fn render_markdown(&self) -> (String, Vec<CompileSourceMapEntry>) {
        self.render_markdown_with_language_markup(true, false)
    }

    fn render_markdown_with_language_markup(
        &self,
        include_language_markup: bool,
        include_stable_heading_ids: bool,
    ) -> (String, Vec<CompileSourceMapEntry>) {
        let mut output = String::new();
        let mut source_map = Vec::new();
        if let Some(language) = self.language_code.as_deref() {
            output.push_str("---\nlang: ");
            output.push_str(language);
            output.push_str("\n---\n\n");
        }
        let groups = self
            .groups
            .iter()
            .map(|group| (group.id.as_str(), group))
            .collect::<std::collections::BTreeMap<_, _>>();
        let published_group_ids = self.published_group_ids();
        let include_stable_heading_ids = include_stable_heading_ids
            || self.presentation.include_table_of_contents
            || self.index_entries.iter().any(|entry| !entry.stale)
            || (self.presentation.include_cross_references && !self.cross_references.is_empty());
        if self.presentation.include_table_of_contents {
            let entries = self.contents_entries();
            if !entries.is_empty() {
                output.push_str("# Contents\n\n");
                for entry in entries {
                    output.push_str(&"  ".repeat(entry.depth));
                    output.push_str("- [");
                    output.push_str(&escape_toc_label(&entry.title));
                    output.push_str("](#");
                    output.push_str(&entry.anchor);
                    output.push_str(")\n");
                }
                output.push('\n');
            }
        }
        let mut active_group_path: Vec<&str> = Vec::new();
        let mut chapter_numbers = std::collections::BTreeMap::<String, u64>::new();
        let mut next_chapter_number = 1u64;
        let mut previous_scene_parent: Option<&str> = None;
        for unit in &self.units {
            let language_wrapper = unit
                .language_code
                .as_deref()
                .filter(|language| Some(*language) != self.language_code.as_deref());
            if let Some(language) = language_wrapper {
                output.push_str("::: {lang=");
                output.push_str(language);
                output.push_str("}\n\n");
            }
            let mut target_group_path = Vec::new();
            let mut parent = unit.parent_id.as_deref();
            while let Some(id) = parent {
                let Some(group) = groups.get(id) else {
                    break;
                };
                target_group_path.push(id);
                parent = group.parent_id.as_deref();
            }
            target_group_path.reverse();
            let shared = active_group_path
                .iter()
                .zip(&target_group_path)
                .take_while(|(a, b)| a == b)
                .count();
            for id in target_group_path.iter().skip(shared) {
                if let Some(group) = groups.get(id) {
                    if group.kind == StructuralKind::Chapter {
                        let number =
                            *chapter_numbers.entry(group.id.clone()).or_insert_with(|| {
                                let number = next_chapter_number;
                                next_chapter_number = next_chapter_number.saturating_add(1);
                                number
                            });
                        let identity = format!("group:{}", group.id);
                        if !self
                            .presentation
                            .heading_visible(&identity, self.presentation.include_chapter_titles)
                        {
                            if self.presentation.include_table_of_contents
                                && self.presentation.included_in_toc(&identity)
                                || (self.presentation.include_cross_references
                                    && self.cross_references.iter().any(|reference| {
                                        reference.target_group_id.as_deref() == Some(&group.id)
                                    }))
                            {
                                append_compile_anchor(
                                    &mut output,
                                    &compile_heading_id("group", &group.id),
                                );
                            }
                            continue;
                        }
                        let title = self
                            .presentation
                            .chapter_title_template
                            .as_ref()
                            .map_or_else(
                                || group.title.clone(),
                                |template| {
                                    template
                                        .replace("{number}", &number.to_string())
                                        .replace("{title}", &group.title)
                                },
                            );
                        append_compile_heading(
                            &mut output,
                            &title,
                            2,
                            include_stable_heading_ids,
                            "group",
                            &group.id,
                        );
                        continue;
                    }
                    let include_title = match group.kind {
                        StructuralKind::Section => self.presentation.include_section_titles,
                        StructuralKind::Group => self.presentation.include_group_titles,
                        StructuralKind::Chapter => unreachable!(),
                    };
                    let identity = format!("group:{}", group.id);
                    if !self.presentation.heading_visible(&identity, include_title) {
                        if self.presentation.include_table_of_contents
                            && self.presentation.included_in_toc(&identity)
                            || (self.presentation.include_cross_references
                                && self.cross_references.iter().any(|reference| {
                                    reference.target_group_id.as_deref() == Some(&group.id)
                                }))
                        {
                            append_compile_anchor(
                                &mut output,
                                &compile_heading_id("group", &group.id),
                            );
                        }
                        continue;
                    }
                    let level = match group.kind {
                        StructuralKind::Section => 1,
                        StructuralKind::Chapter => unreachable!(),
                        StructuralKind::Group => 3,
                    };
                    append_compile_heading(
                        &mut output,
                        &group.title,
                        level,
                        include_stable_heading_ids,
                        "group",
                        &group.id,
                    );
                }
            }
            active_group_path = target_group_path;
            if unit.kind == ContentUnitKind::Scene
                && !self.presentation.include_scene_titles
                && previous_scene_parent == unit.parent_id.as_deref()
                && let Some(separator) = self.presentation.scene_separator.as_deref()
            {
                if !output.is_empty() && !output.ends_with("\n\n") {
                    output.push_str("\n\n");
                }
                output.push_str(separator);
                output.push_str("\n\n");
            }
            let include_unit_title = match unit.kind {
                ContentUnitKind::Scene => self.presentation.include_scene_titles,
                ContentUnitKind::FrontMatter | ContentUnitKind::BackMatter => {
                    self.presentation.include_matter_titles
                }
                ContentUnitKind::SectionBody | ContentUnitKind::ChapterBody => false,
            };
            let identity = format!("unit:{}", unit.id);
            let show_unit_title = self
                .presentation
                .heading_visible(&identity, include_unit_title);
            let needs_index_destination = self
                .index_entries
                .iter()
                .any(|entry| entry.scene_id == unit.id);
            let needs_cross_reference_destination = self.presentation.include_cross_references
                && self
                    .cross_references
                    .iter()
                    .any(|reference| reference.target_scene_id == unit.id);
            if (!show_unit_title
                && ((self.presentation.include_table_of_contents
                    && self.presentation.included_in_toc(&identity))
                    || needs_index_destination
                    || needs_cross_reference_destination))
                || (needs_cross_reference_destination && !include_stable_heading_ids)
            {
                append_compile_anchor(&mut output, &compile_heading_id("unit", &unit.id));
            }
            if show_unit_title {
                let level = if active_group_path.is_empty() { 2 } else { 3 };
                append_compile_heading(
                    &mut output,
                    &unit.title,
                    level,
                    include_stable_heading_ids,
                    "unit",
                    &unit.id,
                );
            }
            if !self.presentation.suppress_body_unit_ids.contains(&unit.id) {
                let mut source_offset = 0usize;
                for (index, segment) in unit.segments.iter().enumerate() {
                    if index > 0 {
                        output.push_str("\n\n---\n\n");
                    }
                    let source = &segment.document.source;
                    let anchors = if unit.kind == ContentUnitKind::Scene {
                        let mut anchors = index_anchor_positions(
                            source,
                            source_offset,
                            self.index_entries
                                .iter()
                                .filter(|entry| entry.scene_id == unit.id),
                        );
                        anchors.extend(cross_reference_anchor_positions(
                            source,
                            source_offset,
                            &unit.id,
                            self.cross_references.iter().filter(|reference| {
                                reference.source_scene_id == unit.id
                                    || reference.target_scene_id == unit.id
                            }),
                        ));
                        anchors.sort_by_key(|(position, kind, id)| (*position, *kind, *id));
                        anchors
                    } else {
                        Vec::new()
                    };
                    source_offset = source_offset.saturating_add(segment.document.source.len());
                    let inherited_language = unit
                        .language_code
                        .as_deref()
                        .or(self.language_code.as_deref());
                    if anchors.is_empty() {
                        let start = output.len();
                        if include_language_markup {
                            append_language_spans(
                                &mut output,
                                source,
                                &segment.language_spans,
                                inherited_language,
                            );
                        } else {
                            output.push_str(source);
                        }
                        source_map.push(CompileSourceMapEntry {
                            output: SourceRange {
                                start,
                                end: output.len(),
                            },
                            source_entity_id: segment.source_entity_id.clone(),
                            source_sha256: segment.document.source_sha256.clone(),
                            source: SourceRange {
                                start: 0,
                                end: segment
                                    .source_length
                                    .unwrap_or(segment.document.source.len()),
                            },
                        });
                    } else {
                        append_index_anchored_segment(
                            &mut output,
                            &mut source_map,
                            segment,
                            source,
                            &anchors,
                            include_language_markup.then_some(segment.language_spans.as_slice()),
                            inherited_language,
                        );
                    }
                }
            }
            output.push_str("\n\n");
            if language_wrapper.is_some() {
                output.push_str(":::\n\n");
            }
            previous_scene_parent = (unit.kind == ContentUnitKind::Scene)
                .then_some(unit.parent_id.as_deref())
                .flatten();
        }
        if !self.index_entries.is_empty() {
            let published_units = self
                .units
                .iter()
                .map(|unit| unit.id.as_str())
                .collect::<std::collections::BTreeSet<_>>();
            let mut grouped = std::collections::BTreeMap::<
                (String, String, Option<String>),
                Vec<&CompileIndexEntry>,
            >::new();
            for entry in self
                .index_entries
                .iter()
                .filter(|entry| !entry.stale && published_units.contains(entry.scene_id.as_str()))
            {
                grouped
                    .entry((
                        entry.sort_as.as_deref().unwrap_or(&entry.term).to_owned(),
                        entry.term.clone(),
                        entry.subentry.clone(),
                    ))
                    .or_default()
                    .push(entry);
            }
            let mut collation_options = icu_collator::options::CollatorOptions::default();
            collation_options.strength = Some(icu_collator::options::Strength::Secondary);
            let locale_preferences = self
                .language_code
                .as_deref()
                .and_then(|tag| tag.parse::<icu_locale::Locale>().ok())
                .map(icu_collator::CollatorPreferences::from)
                .unwrap_or_default();
            let collator =
                icu_collator::Collator::try_new(locale_preferences, collation_options).ok();
            let mut grouped = grouped.into_iter().collect::<Vec<_>>();
            grouped.sort_by(|(left, _), (right, _)| {
                collator
                    .as_ref()
                    .map_or_else(
                        || left.0.to_lowercase().cmp(&right.0.to_lowercase()),
                        |collator| collator.compare(&left.0, &right.0),
                    )
                    .then_with(|| left.1.cmp(&right.1))
                    .then_with(|| left.2.cmp(&right.2))
            });
            if !grouped.is_empty() {
                output.push_str("\n# Index\n\n");
                for ((_sort_key, term, subentry), occurrences) in grouped {
                    output.push_str("- ");
                    output.push_str(&escape_toc_label(&term));
                    if let Some(subentry) = subentry.as_deref() {
                        output.push_str(" — ");
                        output.push_str(&escape_toc_label(subentry));
                    }
                    let mut destinations = occurrences.clone();
                    destinations.sort_by(|left, right| {
                        left.scene_id
                            .cmp(&right.scene_id)
                            .then_with(|| left.start_byte.cmp(&right.start_byte))
                            .then_with(|| left.id.cmp(&right.id))
                    });
                    for (index, entry) in destinations.iter().enumerate() {
                        if index == 0 {
                            output.push_str(" — ");
                        } else {
                            output.push_str(", ");
                        }
                        output.push('[');
                        output.push_str(&escape_toc_label(
                            self.units
                                .iter()
                                .find(|unit| unit.id == entry.scene_id)
                                .map(|unit| unit.title.as_str())
                                .unwrap_or("Manuscript location"),
                        ));
                        output.push_str("](#");
                        output.push_str(&compile_heading_id("index", &entry.id));
                        output.push(')');
                    }
                    if let Some(see) = occurrences.iter().find_map(|entry| entry.see.as_deref()) {
                        output.push_str(" (see ");
                        output.push_str(&escape_toc_label(see));
                        output.push(')');
                    }
                    if let Some(see_also) = occurrences
                        .iter()
                        .find_map(|entry| entry.see_also.as_deref())
                    {
                        output.push_str(" (see also ");
                        output.push_str(&escape_toc_label(see_also));
                        output.push(')');
                    }
                    output.push('\n');
                }
                output.push('\n');
            }
        }
        let published_unit_ids = self
            .units
            .iter()
            .map(|unit| unit.id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let mut references = if self.presentation.include_cross_references {
            self.cross_references
                .iter()
                .filter(|reference| {
                    published_unit_ids.contains(reference.source_scene_id.as_str())
                        && (published_unit_ids.contains(reference.target_scene_id.as_str())
                            || reference
                                .target_group_id
                                .as_deref()
                                .is_some_and(|id| published_group_ids.contains(id)))
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        references.sort_by(|left, right| {
            left.source_scene_id
                .cmp(&right.source_scene_id)
                .then_with(|| left.target_scene_id.cmp(&right.target_scene_id))
                .then_with(|| left.target_group_id.cmp(&right.target_group_id))
                .then_with(|| left.label.cmp(&right.label))
                .then_with(|| left.id.cmp(&right.id))
        });
        if !references.is_empty() {
            output.push_str("\n# Cross-references\n\n");
            for reference in references {
                let source_title = self
                    .units
                    .iter()
                    .find(|unit| unit.id == reference.source_scene_id)
                    .map(|unit| unit.title.as_str())
                    .unwrap_or("Manuscript location");
                let source_label = if !reference.source_anchor_stale {
                    reference
                        .source_anchor_quote
                        .as_deref()
                        .unwrap_or(source_title)
                } else {
                    source_title
                };
                let target_title = reference
                    .target_group_id
                    .as_deref()
                    .and_then(|id| self.groups.iter().find(|group| group.id == id))
                    .map(|group| group.title.as_str())
                    .or_else(|| {
                        self.units
                            .iter()
                            .find(|unit| unit.id == reference.target_scene_id)
                            .map(|unit| unit.title.as_str())
                    })
                    .unwrap_or("Manuscript location");
                output.push_str("- ");
                if let Some(anchor_id) = reference
                    .source_anchor_id
                    .as_deref()
                    .filter(|_| !reference.source_anchor_stale)
                {
                    output.push('[');
                    output.push_str(&escape_inline_link_label(source_label));
                    output.push_str("](#");
                    output.push_str(&compile_heading_id("xref", anchor_id));
                    output.push(')');
                } else {
                    output.push_str(&escape_toc_label(source_label));
                }
                output.push_str(" — ");
                if reference.label.trim().is_empty() {
                    output.push_str("See ");
                } else {
                    output.push_str(&escape_toc_label(&reference.label));
                    output.push_str(": ");
                }
                output.push('[');
                output.push_str(&escape_toc_label(target_title));
                output.push_str("](#");
                if let Some(anchor_id) = reference
                    .target_anchor_id
                    .as_deref()
                    .filter(|_| !reference.target_anchor_stale)
                {
                    output.push_str(&compile_heading_id("xref-target", anchor_id));
                } else if let Some(group_id) = reference.target_group_id.as_deref() {
                    output.push_str(&compile_heading_id("group", group_id));
                } else {
                    output.push_str(&compile_heading_id("unit", &reference.target_scene_id));
                }
                output.push_str(")\n");
            }
            output.push('\n');
        }
        (output, source_map)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompilePresentation {
    pub include_section_titles: bool,
    pub include_chapter_titles: bool,
    pub include_group_titles: bool,
    pub include_scene_titles: bool,
    pub include_matter_titles: bool,
    /// Generate a contents page from the profile and per-item TOC choices.
    #[serde(default)]
    pub include_table_of_contents: bool,
    /// Render semantic Markdown note references as endnotes in Pandoc-backed
    /// publication formats. Markdown source remains unchanged.
    #[serde(default)]
    pub endnotes: bool,
    /// Generate a navigable cross-reference list from Story Links.
    #[serde(default = "default_include_cross_references")]
    pub include_cross_references: bool,
    /// Stable compile identity (`group:<id>` or `unit:<id>`) to heading override.
    #[serde(default)]
    pub heading_overrides: std::collections::BTreeMap<String, HeadingVisibility>,
    /// Stable compile identity (`group:<id>` or `unit:<id>`) to TOC inclusion.
    #[serde(default)]
    pub toc_overrides: std::collections::BTreeMap<String, bool>,
    /// Stable `unit:<id>` and `group:<id>` identities to profile-specific
    /// publication inclusion. Missing entries inherit manuscript inclusion;
    /// group values cascade to descendants unless a child overrides them.
    /// This never changes canonical manuscript inclusion.
    #[serde(default, alias = "unit_inclusion_overrides")]
    pub item_inclusion_overrides: std::collections::BTreeMap<String, bool>,
    /// Ordered, profile-only replacements applied to the publication
    /// projection after metadata variables have been resolved. The
    /// authoritative manuscript source is never changed.
    #[serde(default)]
    pub replacement_rules: Vec<PublicationReplacementRule>,
    /// Optional replacement chapter heading template using `{number}` and
    /// `{title}`. For example, `Chapter {number}` replaces binder titles.
    pub chapter_title_template: Option<String>,
    /// Optional single-line separator inserted between consecutive scenes
    /// when their scene titles are suppressed.
    pub scene_separator: Option<String>,
    /// Compile-unit identifiers whose headings may remain visible while their
    /// manuscript body is suppressed by a source publication layout.
    /// This is presentation-only; the canonical document remains untouched.
    #[serde(default)]
    pub suppress_body_unit_ids: std::collections::BTreeSet<String>,
}

impl Default for CompilePresentation {
    fn default() -> Self {
        Self {
            // Beta 1 publication defaults follow the approved author
            // convention: Sections and Scenes are structural aids in the
            // outline, while Chapter headings remain visible in the book.
            // Per-item overrides and manuscript inclusion are independent.
            include_section_titles: false,
            include_chapter_titles: true,
            include_group_titles: true,
            include_scene_titles: false,
            include_matter_titles: true,
            include_table_of_contents: false,
            endnotes: false,
            include_cross_references: true,
            heading_overrides: std::collections::BTreeMap::new(),
            toc_overrides: std::collections::BTreeMap::new(),
            item_inclusion_overrides: std::collections::BTreeMap::new(),
            replacement_rules: Vec::new(),
            chapter_title_template: None,
            scene_separator: None,
            suppress_body_unit_ids: std::collections::BTreeSet::new(),
        }
    }
}

fn default_include_cross_references() -> bool {
    true
}

/// Profile-specific per-item heading behavior. `Inherit` uses the matching
/// structural-type switch in `CompilePresentation`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HeadingVisibility {
    #[default]
    Inherit,
    Show,
    Hide,
}

impl CompilePresentation {
    fn heading_visible(&self, identity: &str, inherited: bool) -> bool {
        match self
            .heading_overrides
            .get(identity)
            .copied()
            .unwrap_or_default()
        {
            HeadingVisibility::Inherit => inherited,
            HeadingVisibility::Show => true,
            HeadingVisibility::Hide => false,
        }
    }

    fn included_in_toc(&self, identity: &str) -> bool {
        self.toc_overrides.get(identity).copied().unwrap_or(true)
    }

    pub fn validate(&self) -> Result<(), String> {
        if let Some(template) = self.chapter_title_template.as_deref()
            && (!template.contains("{number}")
                || !valid_chapter_title_template(template)
                || template.chars().any(|character| character.is_control()))
        {
            return Err(
                "chapter title template must contain {number}, may use {title}, and cannot contain control characters"
                    .into(),
            );
        }
        if let Some(separator) = self.scene_separator.as_deref()
            && (separator.trim().is_empty()
                || separator.len() > 80
                || separator.chars().any(char::is_control))
        {
            return Err(
                "scene separator must be a non-empty, single-line value up to 80 bytes".into(),
            );
        }
        if self
            .suppress_body_unit_ids
            .iter()
            .any(|id| id.trim().is_empty())
        {
            return Err("suppressed body unit identifiers cannot be empty".into());
        }
        if self.replacement_rules.len() > 100 {
            return Err("publication profiles support at most 100 replacement rules".into());
        }
        for (index, rule) in self.replacement_rules.iter().enumerate() {
            if rule.pattern.is_empty() || rule.pattern.len() > 512 {
                return Err(format!(
                    "publication replacement rule {} needs a pattern of 1 to 512 bytes",
                    index + 1
                ));
            }
            if rule.replacement.len() > 4096
                || rule.pattern.chars().any(char::is_control)
                || rule.replacement.chars().any(char::is_control)
            {
                return Err(format!(
                    "publication replacement rule {} contains an unsupported control character or oversized value",
                    index + 1
                ));
            }
            publication_replacement_regex(rule).map_err(|error| {
                format!(
                    "publication replacement rule {} is invalid: {error}",
                    index + 1
                )
            })?;
        }
        Ok(())
    }
}

/// A literal or regular-expression replacement scoped to one named
/// publication profile. Rules run in vector order against the compiled
/// publication projection only.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PublicationReplacementRule {
    pub pattern: String,
    pub replacement: String,
    pub regular_expression: bool,
    pub case_sensitive: bool,
    pub whole_word: bool,
    /// None means all publication formats.
    pub target_format: Option<CompileFormat>,
}

impl Default for PublicationReplacementRule {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            replacement: String::new(),
            regular_expression: false,
            case_sensitive: true,
            whole_word: false,
            target_format: None,
        }
    }
}

fn publication_replacement_regex(
    rule: &PublicationReplacementRule,
) -> Result<regex::Regex, regex::Error> {
    let pattern = if rule.regular_expression {
        rule.pattern.clone()
    } else {
        regex::escape(&rule.pattern)
    };
    regex::RegexBuilder::new(&pattern)
        .case_insensitive(!rule.case_sensitive)
        .build()
}

fn apply_publication_replacement_rule(
    source: &str,
    rule: &PublicationReplacementRule,
) -> Result<String, String> {
    let compiled = publication_replacement_regex(rule)
        .map_err(|error| format!("invalid publication replacement pattern: {error}"))?;
    if !rule.whole_word {
        return Ok(compiled
            .replace_all(source, regex::NoExpand(&rule.replacement))
            .into_owned());
    }
    let mut output = String::with_capacity(source.len());
    let mut copied_until = 0;
    for found in compiled.find_iter(source) {
        let before_is_word = source[..found.start()]
            .chars()
            .next_back()
            .is_some_and(|character| character.is_alphanumeric() || character == '_');
        let after_is_word = source[found.end()..]
            .chars()
            .next()
            .is_some_and(|character| character.is_alphanumeric() || character == '_');
        if before_is_word || after_is_word {
            continue;
        }
        output.push_str(&source[copied_until..found.start()]);
        output.push_str(&rule.replacement);
        copied_until = found.end();
    }
    output.push_str(&source[copied_until..]);
    Ok(output)
}

fn apply_publication_replacements(
    ir: &mut CompileIr,
    rules: &[PublicationReplacementRule],
    format: CompileFormat,
) -> Result<(), String> {
    for rule in rules {
        if rule.target_format.is_some_and(|target| target != format) {
            continue;
        }
        for group in &mut ir.groups {
            group.title = apply_publication_replacement_rule(&group.title, rule)?;
        }
        for unit in &mut ir.units {
            unit.title = apply_publication_replacement_rule(&unit.title, rule)?;
            for segment in &mut unit.segments {
                let source = apply_publication_replacement_rule(&segment.document.source, rule)?;
                if source != segment.document.source {
                    let original_hash = segment.document.source_sha256.clone();
                    segment.document = SemanticDocument::parse(source);
                    // Compile IR keeps the canonical input fingerprint for
                    // traceability even though the rendered projection varies.
                    segment.document.source_sha256 = original_hash;
                }
            }
        }
    }
    Ok(())
}

fn valid_chapter_title_template(template: &str) -> bool {
    let mut cursor = 0;
    while cursor < template.len() {
        let Some(relative_open) = template[cursor..].find(['{', '}']) else {
            return true;
        };
        let open = cursor + relative_open;
        if template.as_bytes()[open] == b'}' {
            return false;
        }
        let Some(relative_close) = template[open + 1..].find('}') else {
            return false;
        };
        let close = open + 1 + relative_close;
        if !matches!(&template[open + 1..close], "number" | "title") {
            return false;
        }
        cursor = close + 1;
    }
    true
}

fn append_compile_heading(
    output: &mut String,
    title: &str,
    level: usize,
    include_stable_heading_ids: bool,
    source_kind: &str,
    source_id: &str,
) {
    if !output.is_empty() && !output.ends_with("\n\n") {
        output.push_str("\n\n");
    }
    output.push_str(&"#".repeat(level));
    output.push(' ');
    output.push_str(title);
    if include_stable_heading_ids {
        output.push_str(" {#");
        output.push_str(&compile_heading_id(source_kind, source_id));
        output.push('}');
    }
    output.push_str("\n\n");
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompileContentsEntry {
    title: String,
    anchor: String,
    depth: usize,
}

fn escape_toc_label(title: &str) -> String {
    title.replace('\\', "\\\\").replace(']', "\\]")
}

fn escape_inline_link_label(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '[' | ']' => {
                escaped.push('\\');
                escaped.push(character);
            }
            '\n' | '\r' => escaped.push(' '),
            _ => escaped.push(character),
        }
    }
    escaped
}

fn append_compile_anchor(output: &mut String, anchor: &str) {
    if !output.is_empty() && !output.ends_with("\n\n") {
        output.push_str("\n\n");
    }
    // Pandoc's empty attributed span creates a bookmark/anchor without a
    // visible heading, allowing a TOC entry to exist independently.
    output.push_str("[]{#");
    output.push_str(anchor);
    output.push_str("}\n\n");
}

/// Replace the navigable HTML index anchors with native LaTeX index marks for
/// print output. Pandoc otherwise has no page number to attach to a semantic
/// index term because the visible generated index only contains scene labels.
fn markdown_with_print_index(markdown: &str, entries: &[CompileIndexEntry]) -> String {
    let mut output = markdown.to_owned();
    let mut inserted = false;
    for entry in entries.iter().filter(|entry| !entry.stale) {
        let anchor = compile_heading_id("index", &entry.id);
        let marker = format!("<span id=\"{anchor}\"></span>");
        if !output.contains(&marker) {
            continue;
        }
        let key = makeindex_entry_key(entry);
        output = output.replace(&marker, &format!("\\index{{{key}}}"));
        inserted = true;
    }
    if !inserted {
        return output;
    }

    // The renderer-neutral list uses scene labels as locations. A print index
    // must instead obtain page numbers from makeindex at each marked passage.
    if let Some(index_start) = output.find("\n# Index\n\n") {
        let after_heading = index_start + "\n# Index\n\n".len();
        let index_end = output[after_heading..]
            .find("\n# Cross-references\n\n")
            .map(|relative| after_heading + relative)
            .unwrap_or(output.len());
        output.replace_range(index_start..index_end, "\n");
    }
    output.push_str("\n\\printindex\n");
    output
}

fn makeindex_entry_key(entry: &CompileIndexEntry) -> String {
    let display_term = if let Some(see) = entry.see.as_deref().filter(|value| !value.is_empty()) {
        format!("{} (see {see})", entry.term)
    } else if let Some(see_also) = entry.see_also.as_deref().filter(|value| !value.is_empty()) {
        format!("{} (see also {see_also})", entry.term)
    } else {
        entry.term.clone()
    };
    let mut key = makeindex_escape(entry.sort_as.as_deref().unwrap_or(&entry.term));
    if entry.sort_as.is_some() || display_term != entry.term {
        key.push('@');
        key.push_str(&makeindex_escape(&display_term));
    }
    if let Some(subentry) = entry.subentry.as_deref().filter(|value| !value.is_empty()) {
        key.push('!');
        key.push_str(&makeindex_escape(subentry));
    }
    key
}

fn makeindex_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '!' | '@' | '|' | '"' | '{' | '}' => {
                escaped.push('"');
                escaped.push(character);
            }
            '\\' => escaped.push_str("\\textbackslash{}"),
            '#' => escaped.push_str("\\#"),
            '$' => escaped.push_str("\\$"),
            '%' => escaped.push_str("\\%"),
            '&' => escaped.push_str("\\&"),
            '_' => escaped.push_str("\\_"),
            '^' => escaped.push_str("\\textasciicircum{}"),
            '~' => escaped.push_str("\\textasciitilde{}"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn enable_latex_index(tex: &[u8]) -> Result<Vec<u8>, String> {
    let tex = std::str::from_utf8(tex)
        .map_err(|error| format!("generated LaTeX is not UTF-8: {error}"))?;
    let insertion = tex
        .find("\\begin{document}")
        .ok_or("generated LaTeX has no document start for the print index")?;
    let mut output = String::with_capacity(tex.len() + 48);
    output.push_str(&tex[..insertion]);
    output.push_str("\\usepackage{makeidx}\n\\makeindex\n");
    output.push_str(&tex[insertion..]);
    Ok(output.into_bytes())
}

fn compile_heading_id(kind: &str, source_id: &str) -> String {
    let digest = Sha256::digest(source_id.as_bytes());
    let mut result = String::with_capacity(kind.len() + 67);
    result.push_str("wide-");
    result.push_str(kind);
    result.push('-');
    for byte in digest {
        use std::fmt::Write as _;
        write!(&mut result, "{byte:02x}").expect("writing into a String cannot fail");
    }
    result
}

fn index_anchor_positions<'a>(
    source: &str,
    source_offset: usize,
    entries: impl Iterator<Item = &'a CompileIndexEntry>,
) -> Vec<(usize, &'static str, &'a str)> {
    let mut anchors = entries
        .filter(|entry| !entry.stale)
        .filter_map(|entry| {
            let absolute = usize::try_from(entry.start_byte).ok()?;
            let position = absolute.checked_sub(source_offset)?;
            (position <= source.len() && source.is_char_boundary(position)).then_some((
                position,
                "index",
                entry.id.as_str(),
            ))
        })
        .collect::<Vec<_>>();
    anchors.sort_by_key(|(position, _, id)| (*position, *id));
    anchors
}

fn cross_reference_anchor_positions<'a>(
    source: &str,
    source_offset: usize,
    scene_id: &str,
    references: impl Iterator<Item = &'a CompileCrossReference>,
) -> Vec<(usize, &'static str, &'a str)> {
    let mut anchors = Vec::new();
    for reference in references {
        for (matches_scene, stale, id, absolute, kind) in [
            (
                reference.source_scene_id == scene_id,
                reference.source_anchor_stale,
                reference.source_anchor_id.as_deref(),
                reference.source_anchor_start_byte,
                "xref",
            ),
            (
                reference.target_scene_id == scene_id,
                reference.target_anchor_stale,
                reference.target_anchor_id.as_deref(),
                reference.target_anchor_start_byte,
                "xref-target",
            ),
        ] {
            if !matches_scene || stale {
                continue;
            }
            let Some(id) = id else { continue };
            let Some(absolute) = absolute.and_then(|value| usize::try_from(value).ok()) else {
                continue;
            };
            let Some(position) = absolute.checked_sub(source_offset) else {
                continue;
            };
            if position <= source.len() && source.is_char_boundary(position) {
                anchors.push((position, kind, id));
            }
        }
    }
    anchors.sort_by_key(|(position, _, id)| (*position, *id));
    anchors
}

fn append_mapped_source_chunk(
    output: &mut String,
    source_map: &mut Vec<CompileSourceMapEntry>,
    segment: &CompileSegment,
    source: &str,
    range: SourceRange,
    language_spans: Option<&[CompileLanguageSpan]>,
    inherited_language: Option<&str>,
) {
    if range.start >= range.end {
        return;
    }
    let start = output.len();
    if let Some(spans) = language_spans {
        let local_spans = spans
            .iter()
            .filter_map(|span| {
                let span_start = usize::try_from(span.start_byte).ok()?;
                let span_end = usize::try_from(span.end_byte).ok()?;
                let start = span_start.max(range.start);
                let end = span_end.min(range.end);
                (start < end).then(|| CompileLanguageSpan {
                    start_byte: (start - range.start) as u64,
                    end_byte: (end - range.start) as u64,
                    language_code: span.language_code.clone(),
                })
            })
            .collect::<Vec<_>>();
        append_language_spans(
            output,
            &source[range.start..range.end],
            &local_spans,
            inherited_language,
        );
    } else {
        output.push_str(&source[range.start..range.end]);
    }
    source_map.push(CompileSourceMapEntry {
        output: SourceRange {
            start,
            end: output.len(),
        },
        source_entity_id: segment.source_entity_id.clone(),
        source_sha256: segment.document.source_sha256.clone(),
        source: range,
    });
}

fn append_index_anchored_segment(
    output: &mut String,
    source_map: &mut Vec<CompileSourceMapEntry>,
    segment: &CompileSegment,
    source: &str,
    anchors: &[(usize, &str, &str)],
    language_spans: Option<&[CompileLanguageSpan]>,
    inherited_language: Option<&str>,
) {
    let mut copied = 0;
    for (position, kind, id) in anchors {
        append_mapped_source_chunk(
            output,
            source_map,
            segment,
            source,
            SourceRange {
                start: copied,
                end: *position,
            },
            language_spans,
            inherited_language,
        );
        let start = output.len();
        output.push_str("<span id=\"");
        output.push_str(&compile_heading_id(kind, id));
        output.push_str("\"></span>");
        source_map.push(CompileSourceMapEntry {
            output: SourceRange {
                start,
                end: output.len(),
            },
            source_entity_id: segment.source_entity_id.clone(),
            source_sha256: segment.document.source_sha256.clone(),
            source: SourceRange {
                start: *position,
                end: *position,
            },
        });
        copied = *position;
    }
    append_mapped_source_chunk(
        output,
        source_map,
        segment,
        source,
        SourceRange {
            start: copied,
            end: source.len(),
        },
        language_spans,
        inherited_language,
    );
}

fn escape_markdown_literal(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(
            character,
            '\\' | '`'
                | '*'
                | '_'
                | '{'
                | '}'
                | '['
                | ']'
                | '<'
                | '>'
                | '#'
                | '+'
                | '-'
                | '.'
                | '!'
                | '|'
                | '~'
                | '^'
        ) {
            escaped.push('\\');
        }
        if character == '&' {
            escaped.push_str("&amp;");
        } else {
            escaped.push(character);
        }
    }
    escaped
}

fn placeholder_case(value: &str, name: &str) -> String {
    if name
        .chars()
        .all(|character| !character.is_ascii_alphabetic() || character.is_ascii_uppercase())
    {
        return value.to_uppercase();
    }
    value.to_owned()
}

fn resolve_variables_in_source(
    source: &str,
    source_entity_id: &str,
    title: &str,
    author: Option<&str>,
    genre: Option<&str>,
    custom_fields: &BTreeMap<String, String>,
    sequence_number: &mut u64,
) -> (String, Vec<CompileDiagnostic>) {
    let mut output = String::with_capacity(source.len());
    let mut diagnostics = Vec::new();
    let mut cursor = 0;
    while let Some(relative_open) = source[cursor..].find('<') {
        let open = cursor + relative_open;
        if source.as_bytes().get(open + 1) != Some(&b'$') {
            output.push_str(&source[cursor..=open]);
            cursor = open + 1;
            continue;
        }
        let mut name_end = open + 2;
        while source
            .as_bytes()
            .get(name_end)
            .is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':' | b'-'))
        {
            name_end += 1;
        }
        if name_end == open + 2 {
            output.push_str(&source[cursor..=open]);
            cursor = open + 1;
            continue;
        }
        let name = &source[open + 2..name_end];
        let close_end = if source.as_bytes().get(name_end..name_end + 2) == Some(b"\\>") {
            name_end + 2
        } else if source.as_bytes().get(name_end) == Some(&b'>') {
            name_end + 1
        } else {
            output.push_str(&source[cursor..=open]);
            cursor = open + 1;
            continue;
        };
        let start = if open > cursor && source.as_bytes()[open - 1] == b'\\' {
            open - 1
        } else {
            open
        };
        output.push_str(&source[cursor..start]);
        let replacement = match name.to_ascii_lowercase().as_str() {
            "projecttitle" | "project-title" | "title" if !title.trim().is_empty() => {
                Some(title.to_owned())
            }
            "fullname" | "author" | "authorname" | "author-name"
                if author.is_some_and(|value| !value.trim().is_empty()) =>
            {
                author.map(str::to_owned)
            }
            "genre" if genre.is_some_and(|value| !value.trim().is_empty()) => {
                genre.map(str::to_owned)
            }
            "n" => {
                *sequence_number = sequence_number.saturating_add(1);
                Some(sequence_number.to_string())
            }
            "projecttitle" | "project-title" | "title" | "fullname" | "author" | "authorname"
            | "author-name" | "genre" => None,
            _ => custom_fields
                .get(&name.to_ascii_lowercase())
                .filter(|value| !value.trim().is_empty())
                .cloned(),
        };
        if let Some(value) = replacement {
            output.push_str(&escape_markdown_literal(&placeholder_case(&value, name)));
        } else {
            let token = &source[open..close_end];
            let custom_missing = !custom_fields.contains_key(&name.to_ascii_lowercase());
            let metadata_missing = matches!(
                name.to_ascii_lowercase().as_str(),
                "projecttitle"
                    | "project-title"
                    | "title"
                    | "fullname"
                    | "author"
                    | "authorname"
                    | "author-name"
                    | "genre"
            );
            diagnostics.push(CompileDiagnostic {
                code: if metadata_missing || !custom_missing { "VAR002" } else { "VAR001" }.into(),
                category: "compile-variable".into(),
                severity: DiagnosticSeverity::Warning,
                effective_level: None,
                message: if metadata_missing || !custom_missing {
                    format!("compile variable {token} could not be resolved because its metadata value is empty")
                } else {
                    format!("Scrivener compile variable {token} is not supported")
                },
                remediation_hint: Some(if metadata_missing || !custom_missing {
                    "Set the corresponding project or publication metadata, or replace the variable with literal text".into()
                } else {
                    "Replace this variable with literal text or select a supported compile layout".into()
                }),
                source_entity_id: Some(source_entity_id.to_owned()),
                source_range: Some(SourceRange { start, end: close_end }),
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
            output.push_str(&source[start..close_end]);
        }
        cursor = close_end;
    }
    output.push_str(&source[cursor..]);
    (output, diagnostics)
}

fn resolve_compile_variables(
    ir: &mut CompileIr,
    metadata: &CompileMetadata,
) -> Vec<CompileDiagnostic> {
    let publication_title = metadata.title.as_deref().unwrap_or(&ir.title);
    let author = metadata.author.as_deref().or(ir.author.as_deref());
    let genre = metadata.genre.as_deref();
    let mut diagnostics = Vec::new();
    let mut sequence_number = 0u64;
    for group in &mut ir.groups {
        let (resolved_title, found) = resolve_variables_in_source(
            &group.title,
            &group.id,
            publication_title,
            author,
            genre,
            &metadata.custom_fields,
            &mut sequence_number,
        );
        group.title = resolved_title;
        diagnostics.extend(found);
    }
    for unit in &mut ir.units {
        let (resolved_title, found) = resolve_variables_in_source(
            &unit.title,
            &unit.id,
            publication_title,
            author,
            genre,
            &metadata.custom_fields,
            &mut sequence_number,
        );
        unit.title = resolved_title;
        diagnostics.extend(found);
        for segment in &mut unit.segments {
            let original_hash = segment.document.source_sha256.clone();
            let (source, found) = resolve_variables_in_source(
                &segment.document.source,
                &segment.source_entity_id,
                publication_title,
                author,
                genre,
                &metadata.custom_fields,
                &mut sequence_number,
            );
            if source != segment.document.source {
                segment.document = SemanticDocument::parse(source);
                segment.document.source_sha256 = original_hash;
            }
            diagnostics.extend(found);
        }
    }
    diagnostics
}

fn segment_valid(segment: &CompileSegment) -> bool {
    let source = &segment.document.source;
    if !segment.document.validate_ranges() {
        return false;
    }
    let mut spans = segment.language_spans.iter().collect::<Vec<_>>();
    spans.sort_by_key(|span| (span.start_byte, span.end_byte));
    let mut previous_end = 0u64;
    spans.into_iter().all(|span| {
        let start = span.start_byte as usize;
        let end = span.end_byte as usize;
        let valid = span.start_byte < span.end_byte
            && span.start_byte >= previous_end
            && end <= source.len()
            && source.is_char_boundary(start)
            && source.is_char_boundary(end)
            && valid_language_tag(&span.language_code);
        previous_end = span.end_byte;
        valid
    })
}

fn append_language_spans(
    output: &mut String,
    source: &str,
    spans: &[CompileLanguageSpan],
    inherited_language: Option<&str>,
) {
    let mut spans = spans.iter().collect::<Vec<_>>();
    spans.sort_by_key(|span| (span.start_byte, span.end_byte));
    let mut cursor = 0usize;
    for span in spans {
        let start = span.start_byte as usize;
        let end = span.end_byte as usize;
        output.push_str(&source[cursor..start]);
        let content = &source[start..end];
        if Some(span.language_code.as_str()) == inherited_language {
            output.push_str(content);
        } else {
            output.push('[');
            output.push_str(&content.replace(']', "\\]"));
            output.push_str("]{lang=");
            output.push_str(&span.language_code);
            output.push('}');
        }
        cursor = end;
    }
    output.push_str(&source[cursor..]);
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CompileFormat {
    PlainText,
    Markdown,
    Latex,
    Html,
    Epub,
    Docx,
    Pdf,
    /// Print PDF rendered by the optional Typst CLI through Pandoc's
    /// first-party Typst writer. Kept separate from the LuaLaTeX PDF backend.
    TypstPdf,
    Odt,
    Rtf,
    Azw3,
    Mobi,
}

impl CompileFormat {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "txt" | "text" | "plain-text" => Some(Self::PlainText),
            "md" | "markdown" => Some(Self::Markdown),
            "tex" | "latex" => Some(Self::Latex),
            "html" | "html5" => Some(Self::Html),
            "epub" | "epub3" => Some(Self::Epub),
            "docx" => Some(Self::Docx),
            "pdf" => Some(Self::Pdf),
            "typst" | "typst-pdf" => Some(Self::TypstPdf),
            "odt" => Some(Self::Odt),
            "rtf" => Some(Self::Rtf),
            "azw3" => Some(Self::Azw3),
            "mobi" => Some(Self::Mobi),
            _ => None,
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            Self::PlainText => "txt",
            Self::Markdown => "md",
            Self::Latex => "tex",
            Self::Html => "html",
            Self::Epub => "epub",
            Self::Docx => "docx",
            Self::Pdf => "pdf",
            Self::TypstPdf => "pdf",
            Self::Odt => "odt",
            Self::Rtf => "rtf",
            Self::Azw3 => "azw3",
            Self::Mobi => "mobi",
        }
    }
    pub fn media_type(self) -> &'static str {
        match self {
            Self::PlainText => "text/plain; charset=utf-8",
            Self::Markdown => "text/markdown; charset=utf-8",
            Self::Latex => "application/x-tex; charset=utf-8",
            Self::Html => "text/html; charset=utf-8",
            Self::Epub => "application/epub+zip",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Pdf => "application/pdf",
            Self::TypstPdf => "application/pdf",
            Self::Odt => "application/vnd.oasis.opendocument.text",
            Self::Rtf => "application/rtf",
            Self::Azw3 => "application/vnd.amazon.ebook",
            Self::Mobi => "application/x-mobipocket-ebook",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompileArtifact {
    pub format: CompileFormat,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
    /// Source offsets refer to the UTF-8 Compile IR Markdown stream supplied to the renderer.
    pub source_map: Vec<CompileSourceMapEntry>,
    /// Renderer inputs and diagnostics useful for inspecting print output.
    pub auxiliary_files: Vec<CompileAuxiliaryFile>,
    /// Deterministic findings from generated renderers, separate from
    /// source-level publication diagnostics.
    pub diagnostics: Vec<CompileDiagnostic>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompileAuxiliaryFile {
    pub name: String,
    pub bytes: Vec<u8>,
}

struct PdfRenderOutput {
    bytes: Vec<u8>,
    auxiliary_files: Vec<CompileAuxiliaryFile>,
    diagnostics: Vec<CompileDiagnostic>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookDesign {
    /// General purpose, one-sided book layout suitable for fiction.
    #[default]
    TradePaperback,
    /// Two-sided hardback trim with room for binding and facing pages.
    Hardback,
    /// Double-spaced manuscript layout suitable for editorial submission.
    Manuscript,
    /// One-sided, roomy layout for nonfiction and reference works.
    Nonfiction,
    /// Conventional article-like academic layout with numbered structural hierarchy.
    TechnicalAcademic,
}

/// Versioned, portable print profile. Numeric dimensions are represented as
/// integer hundredths to keep output deterministic and avoid float parsing.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BookDesignProfile {
    pub version: u16,
    pub name: String,
    pub document_class: String,
    pub paper_size: String,
    #[serde(default)]
    pub class_options: Vec<String>,
    #[serde(default)]
    pub template: Option<String>,
    pub geometry: String,
    pub font_size_pt: u8,
    pub line_spacing_hundredths: u16,
    #[serde(default)]
    pub main_font: Option<String>,
    #[serde(default)]
    pub sans_font: Option<String>,
    #[serde(default)]
    pub monospace_font: Option<String>,
    #[serde(default)]
    pub page_style: Option<PageStyle>,
    #[serde(default)]
    pub number_sections: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PageStyle {
    Plain,
    Headings,
    Empty,
}

impl BookDesignProfile {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 || self.name.trim().is_empty() {
            return Err("book design profile requires version 1 and a name".into());
        }
        if !matches!(self.document_class.as_str(), "book" | "report" | "article") {
            return Err("document_class must be book, report, or article".into());
        }
        if !matches!(
            self.paper_size.as_str(),
            "letter" | "a4" | "6in:9in" | "6.125in:9.25in"
        ) {
            return Err("paper_size must be letter, a4, 6in:9in, or 6.125in:9.25in".into());
        }
        if self.class_options.iter().any(|option| {
            !matches!(
                option.as_str(),
                "oneside" | "twoside" | "openany" | "openright"
            )
        }) {
            return Err("class_options contains an unsupported option".into());
        }
        if self.geometry.is_empty()
            || !self
                .geometry
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ',' | '=' | ':' | '-'))
        {
            return Err("geometry contains unsupported characters".into());
        }
        if !(8..=20).contains(&self.font_size_pt)
            || !(100..=300).contains(&self.line_spacing_hundredths)
        {
            return Err("book design dimensions are outside supported ranges".into());
        }
        if let Some(template) = &self.template {
            validate_project_relative_path(template)?;
        }
        for (label, font) in [
            ("main_font", self.main_font.as_deref()),
            ("sans_font", self.sans_font.as_deref()),
            ("monospace_font", self.monospace_font.as_deref()),
        ] {
            if let Some(font) = font
                && (font.trim().is_empty()
                    || font.len() > 80
                    || !font.chars().all(|character| {
                        character.is_ascii_alphanumeric() || matches!(character, ' ' | '-' | '_')
                    }))
            {
                return Err(format!("{label} contains unsupported font-name characters"));
            }
        }
        Ok(())
    }

    pub fn from_toml(source: &str) -> Result<Self, String> {
        let profile: Self = toml::from_str(source).map_err(|error| error.to_string())?;
        profile.validate()?;
        Ok(profile)
    }

    pub fn to_toml(&self) -> Result<String, String> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|error| error.to_string())
    }

    fn pandoc_variables(&self) -> Vec<String> {
        let mut variables = vec![format!("documentclass={}", self.document_class)];
        variables.extend(
            self.class_options
                .iter()
                .map(|option| format!("classoption={option}")),
        );
        variables.extend([
            format!("papersize={}", self.paper_size),
            format!("geometry={}", self.geometry),
            format!("fontsize={}pt", self.font_size_pt),
            format!(
                "linestretch={}.{}",
                self.line_spacing_hundredths / 100,
                self.line_spacing_hundredths % 100
            ),
        ]);
        if let Some(font) = &self.main_font {
            variables.push(format!("mainfont={font}"));
        }
        if let Some(font) = &self.sans_font {
            variables.push(format!("sansfont={font}"));
        }
        if let Some(font) = &self.monospace_font {
            variables.push(format!("monofont={font}"));
        }
        if let Some(style) = self.page_style {
            variables.push(format!(
                "pagestyle={}",
                match style {
                    PageStyle::Plain => "plain",
                    PageStyle::Headings => "headings",
                    PageStyle::Empty => "empty",
                }
            ));
        }
        if self.number_sections {
            variables.push("numbersections=true".into());
        }
        variables
    }
}

/// Portable, project-relative compile edition configuration.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CompileMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub genre: Option<String>,
    pub cover_image: Option<String>,
    /// Case-insensitive Book custom metadata used by `<$field-name>` tokens.
    pub custom_fields: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EditionRecipe {
    pub version: u16,
    pub name: String,
    pub format: CompileFormat,
    /// Optional selected manuscript assembly; omitted means canonical order.
    #[serde(default)]
    pub assembly_id: Option<String>,
    /// Destination within the project; absolute paths and parent traversal are forbidden.
    pub output: String,
    /// Publication title override. Omitted means the project title.
    #[serde(default)]
    pub metadata_title: Option<String>,
    /// Publication author override. Omitted means the project author.
    #[serde(default)]
    pub metadata_author: Option<String>,
    /// Optional project-relative EPUB cover image.
    #[serde(default)]
    pub cover_image: Option<String>,
    #[serde(default)]
    pub design: BookDesign,
    #[serde(default)]
    pub expand_transclusions: bool,
    #[serde(default)]
    pub spellcheck: bool,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub dictionary: Option<String>,
    #[serde(default)]
    pub spelling_engine: SpellcheckEngine,
    #[serde(default)]
    pub diagnostics: DiagnosticPolicy,
    #[serde(default)]
    pub presentation: CompilePresentation,
}

/// Optional local command-line spelling backends. Neither engine is required
/// to install or run Writer's IDE.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpellcheckEngine {
    #[default]
    Aspell,
    Hunspell,
}

impl SpellcheckEngine {
    pub fn command_arguments(self, language: &str) -> Vec<String> {
        match self {
            Self::Aspell => vec![format!("--lang={language}"), "list".into()],
            Self::Hunspell => vec!["-l".into(), "-d".into(), language.replace('-', "_")],
        }
    }
}

/// Parse a project-local personal word list. Supports plain one-word-per-line
/// files, Aspell personal-word-list headers, and Hunspell `.dic` count headers
/// with optional slash-delimited flags. Affix expansion remains the engine's
/// responsibility; flags are discarded while preserving the authored stem.
pub fn parse_personal_dictionary(
    source: &str,
) -> Result<std::collections::BTreeSet<String>, String> {
    let mut lines = source.lines().map(str::trim).peekable();
    let mut expected_count = None;
    if let Some(header) = lines.peek().copied() {
        let parts = header.split_whitespace().collect::<Vec<_>>();
        if parts.first() == Some(&"personal_ws-1.1") {
            if parts.len() < 4 || parts[3] != "UTF-8" {
                return Err("invalid Aspell personal dictionary header".into());
            }
            expected_count = Some(
                parts[2]
                    .parse::<usize>()
                    .map_err(|_| "invalid Aspell dictionary word count")?,
            );
            lines.next();
        } else if parts.len() == 1 && parts[0].parse::<usize>().is_ok() {
            expected_count = Some(
                parts[0]
                    .parse::<usize>()
                    .map_err(|_| "invalid Hunspell dictionary word count")?,
            );
            lines.next();
        }
    }
    let mut words = std::collections::BTreeSet::new();
    let mut entries = 0usize;
    for line in lines {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let stem = line.split('/').next().unwrap_or_default().trim();
        if stem.is_empty() || stem.chars().any(char::is_whitespace) {
            return Err(format!("invalid personal dictionary entry: {line}"));
        }
        entries += 1;
        words.insert(stem.to_lowercase());
    }
    if expected_count.is_some_and(|count| count != entries) {
        return Err(format!(
            "personal dictionary header declares {} entries, found {entries}",
            expected_count.unwrap_or_default()
        ));
    }
    Ok(words)
}

impl EditionRecipe {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!(
                "unsupported edition recipe version {}",
                self.version
            ));
        }
        if self.name.trim().is_empty() {
            return Err("edition name cannot be empty".into());
        }
        validate_project_relative_path(&self.output)?;
        for (label, value) in [
            ("metadata title", self.metadata_title.as_deref()),
            ("metadata author", self.metadata_author.as_deref()),
        ] {
            if value.is_some_and(|value| value.trim().is_empty()) {
                return Err(format!("edition {label} cannot be empty"));
            }
        }
        if let Some(cover) = &self.cover_image {
            validate_project_relative_path(cover)?;
            if !matches!(
                self.format,
                CompileFormat::Epub | CompileFormat::Azw3 | CompileFormat::Mobi
            ) {
                return Err(
                    "cover images are supported only for EPUB, AZW3, and MOBI editions".into(),
                );
            }
        }
        if self.presentation.endnotes
            && !matches!(
                self.format,
                CompileFormat::PlainText
                    | CompileFormat::Html
                    | CompileFormat::Epub
                    | CompileFormat::Docx
                    | CompileFormat::Odt
                    | CompileFormat::Rtf
                    | CompileFormat::Pdf
                    | CompileFormat::TypstPdf
                    | CompileFormat::Azw3
                    | CompileFormat::Mobi
                    | CompileFormat::Latex
            )
        {
            return Err(
                "endnote publication is currently supported for plain text, HTML, EPUB, DOCX, ODT, RTF, PDF, Typst PDF, LaTeX, AZW3, and MOBI".into(),
            );
        }
        self.presentation.validate()?;
        if self.spellcheck && self.language.as_deref().is_none_or(str::is_empty) {
            return Err("spellcheck editions require a language tag".into());
        }
        if !self.spellcheck && self.spelling_engine != SpellcheckEngine::Aspell {
            return Err("edition spelling engine is only valid when spellcheck is enabled".into());
        }
        if let Some(dictionary) = &self.dictionary {
            if !self.spellcheck {
                return Err("edition dictionary is only valid when spellcheck is enabled".into());
            }
            validate_project_relative_path(dictionary)?;
        }
        self.diagnostics.validate()?;
        Ok(())
    }
    pub fn from_toml(source: &str) -> Result<Self, String> {
        let recipe: Self = toml::from_str(source).map_err(|error| error.to_string())?;
        recipe.validate()?;
        Ok(recipe)
    }
    pub fn to_toml(&self) -> Result<String, String> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|error| error.to_string())
    }
}

fn validate_project_relative_path(value: &str) -> Result<(), String> {
    let path = Path::new(value);
    if value.trim().is_empty()
        || path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err(format!(
            "edition paths must be non-empty project-relative paths without traversal: {value}"
        ));
    }
    Ok(())
}

impl BookDesign {
    pub fn parse(value: &str) -> Option<Self> {
        match value.to_ascii_lowercase().as_str() {
            "trade" | "trade-paperback" => Some(Self::TradePaperback),
            "hardback" | "fiction-hardback" => Some(Self::Hardback),
            "manuscript" | "submission-manuscript" => Some(Self::Manuscript),
            "nonfiction" => Some(Self::Nonfiction),
            "technical" | "academic" | "technical-academic" => Some(Self::TechnicalAcademic),
            _ => None,
        }
    }

    pub fn profile(self) -> BookDesignProfile {
        let (
            name,
            document_class,
            paper_size,
            class_options,
            geometry,
            font_size_pt,
            line_spacing_hundredths,
        ) = match self {
            Self::TradePaperback => (
                "trade-paperback",
                "book",
                "6in:9in",
                vec!["oneside", "openany"],
                "margin=0.75in",
                11,
                115,
            ),
            Self::Hardback => (
                "hardback",
                "book",
                "6.125in:9.25in",
                vec!["twoside", "openright"],
                "inner=0.9in,outer=0.65in,top=0.8in,bottom=0.8in",
                11,
                115,
            ),
            Self::Manuscript => (
                "manuscript",
                "article",
                "letter",
                vec![],
                "margin=1in",
                12,
                200,
            ),
            Self::Nonfiction => (
                "nonfiction",
                "book",
                "letter",
                vec!["oneside", "openany"],
                "margin=1in",
                11,
                125,
            ),
            Self::TechnicalAcademic => (
                "technical-academic",
                "report",
                "letter",
                vec!["oneside"],
                "margin=1in",
                11,
                125,
            ),
        };
        BookDesignProfile {
            version: 1,
            name: name.into(),
            document_class: document_class.into(),
            paper_size: paper_size.into(),
            class_options: class_options.into_iter().map(str::to_owned).collect(),
            template: None,
            geometry: geometry.into(),
            font_size_pt,
            line_spacing_hundredths,
            main_font: None,
            sans_font: None,
            monospace_font: None,
            page_style: None,
            number_sections: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Information,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticLevel {
    Off,
    #[default]
    Information,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiagnosticPreset {
    Quiet,
    #[default]
    Standard,
    Thorough,
    Extended,
    Pedantic,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagnosticPolicy {
    pub preset: DiagnosticPreset,
    pub warnings_as_errors: bool,
    pub rules: std::collections::BTreeMap<String, DiagnosticLevel>,
    pub short_chapter_threshold_words: Option<u32>,
    #[serde(default)]
    pub minimum_plotline_gap_scenes: Option<u32>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DiagnosticOverrides {
    pub preset: Option<DiagnosticPreset>,
    pub warnings_as_errors: Option<bool>,
    pub rules: std::collections::BTreeMap<String, DiagnosticLevel>,
    pub short_chapter_threshold_words: Option<u32>,
    pub minimum_plotline_gap_scenes: Option<u32>,
}

impl DiagnosticOverrides {
    /// Parse one GCC-style diagnostic flag. Returns false for unrelated options.
    pub fn parse_flag(&mut self, flag: &str) -> Result<bool, String> {
        let preset = match flag {
            "-w" | "--quiet-diagnostics" => Some(DiagnosticPreset::Quiet),
            "-Wall" | "--thorough" => Some(DiagnosticPreset::Thorough),
            "-Wextra" | "--extended" => Some(DiagnosticPreset::Extended),
            "-Wpedantic" | "--pedantic" => Some(DiagnosticPreset::Pedantic),
            "-Wstandard" | "--standard" => Some(DiagnosticPreset::Standard),
            _ => None,
        };
        if let Some(preset) = preset {
            self.preset = Some(preset);
            return Ok(true);
        }
        if flag == "-Werror" || flag == "--warnings-as-errors" {
            self.warnings_as_errors = Some(true);
            return Ok(true);
        }
        if flag == "-Wno-error" || flag == "--no-warnings-as-errors" {
            self.warnings_as_errors = Some(false);
            return Ok(true);
        }
        if let Some(value) = flag.strip_prefix("--short-chapter-under=") {
            let threshold = value
                .parse::<u32>()
                .map_err(|_| "short-chapter threshold must be a positive integer".to_owned())?;
            if threshold == 0 {
                return Err("short-chapter threshold must be a positive integer".into());
            }
            self.short_chapter_threshold_words = Some(threshold);
            return Ok(true);
        }
        if let Some(value) = flag.strip_prefix("--plotline-gap-at-least=") {
            let threshold = value
                .parse::<u32>()
                .map_err(|_| "plotline gap threshold must be a positive integer".to_owned())?;
            if threshold == 0 {
                return Err("plotline gap threshold must be a positive integer".into());
            }
            self.minimum_plotline_gap_scenes = Some(threshold);
            return Ok(true);
        }
        for (prefix, level) in [
            ("-Wno-", DiagnosticLevel::Off),
            ("-Werror=", DiagnosticLevel::Error),
            ("-Wwarning=", DiagnosticLevel::Warning),
            ("-Winfo=", DiagnosticLevel::Information),
        ] {
            if let Some(rule) = flag.strip_prefix(prefix) {
                if rule.trim().is_empty() {
                    return Err(format!("diagnostic flag {prefix} requires a rule ID"));
                }
                self.rules.insert(rule.to_owned(), level);
                return Ok(true);
            }
        }
        if let Some(value) = flag.strip_prefix("--diagnostic-preset=") {
            self.preset = Some(match value {
                "quiet" => DiagnosticPreset::Quiet,
                "standard" => DiagnosticPreset::Standard,
                "thorough" => DiagnosticPreset::Thorough,
                "extended" => DiagnosticPreset::Extended,
                "pedantic" => DiagnosticPreset::Pedantic,
                _ => return Err(format!("unknown diagnostic preset: {value}")),
            });
            return Ok(true);
        }
        Ok(false)
    }
}

impl Default for DiagnosticPolicy {
    fn default() -> Self {
        Self {
            preset: DiagnosticPreset::Standard,
            warnings_as_errors: false,
            rules: std::collections::BTreeMap::new(),
            short_chapter_threshold_words: None,
            minimum_plotline_gap_scenes: None,
        }
    }
}

impl DiagnosticPolicy {
    pub fn apply_overrides(&mut self, overrides: &DiagnosticOverrides) {
        if let Some(preset) = overrides.preset {
            self.preset = preset;
        }
        if let Some(warnings_as_errors) = overrides.warnings_as_errors {
            self.warnings_as_errors = warnings_as_errors;
        }
        self.rules.extend(overrides.rules.clone());
        if overrides.short_chapter_threshold_words.is_some() {
            self.short_chapter_threshold_words = overrides.short_chapter_threshold_words;
        }
        if overrides.minimum_plotline_gap_scenes.is_some() {
            self.minimum_plotline_gap_scenes = overrides.minimum_plotline_gap_scenes;
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self
            .rules
            .keys()
            .any(|rule| rule.trim().is_empty() || rule.len() > 128)
        {
            return Err("diagnostic rule override has an invalid rule ID".into());
        }
        if self.short_chapter_threshold_words == Some(0) {
            return Err("short chapter threshold must be greater than zero".into());
        }
        if self.minimum_plotline_gap_scenes == Some(0) {
            return Err("plotline gap threshold must be greater than zero".into());
        }
        Ok(())
    }

    pub fn effective_level(&self, diagnostic: &CompileDiagnostic) -> DiagnosticLevel {
        if diagnostic.category == "renderer" && diagnostic.severity == DiagnosticSeverity::Error {
            return DiagnosticLevel::Error;
        }
        let base = self
            .rules
            .get(&diagnostic.code)
            .or_else(|| self.rules.get(&format!("group:{}", diagnostic.category)))
            .copied()
            .unwrap_or(match self.preset {
                DiagnosticPreset::Quiet => DiagnosticLevel::Off,
                DiagnosticPreset::Standard => match diagnostic.severity {
                    DiagnosticSeverity::Error => DiagnosticLevel::Error,
                    DiagnosticSeverity::Warning => DiagnosticLevel::Warning,
                    DiagnosticSeverity::Information => DiagnosticLevel::Information,
                },
                DiagnosticPreset::Thorough => match diagnostic.severity {
                    DiagnosticSeverity::Error => DiagnosticLevel::Error,
                    DiagnosticSeverity::Warning | DiagnosticSeverity::Information => {
                        DiagnosticLevel::Warning
                    }
                },
                DiagnosticPreset::Extended => match diagnostic.severity {
                    DiagnosticSeverity::Error => DiagnosticLevel::Error,
                    DiagnosticSeverity::Warning => DiagnosticLevel::Warning,
                    DiagnosticSeverity::Information => DiagnosticLevel::Information,
                },
                DiagnosticPreset::Pedantic => DiagnosticLevel::Error,
            });
        if self.warnings_as_errors && base == DiagnosticLevel::Warning {
            DiagnosticLevel::Error
        } else {
            base
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileDiagnostic {
    pub code: String,
    #[serde(default)]
    pub category: String,
    pub severity: DiagnosticSeverity,
    #[serde(default)]
    pub effective_level: Option<DiagnosticLevel>,
    pub message: String,
    #[serde(default)]
    pub remediation_hint: Option<String>,
    pub source_entity_id: Option<String>,
    #[serde(default)]
    pub source_range: Option<SourceRange>,
    #[serde(default)]
    pub generated_file: Option<String>,
    #[serde(default)]
    pub generated_line: Option<u32>,
    #[serde(default)]
    pub suppressed_by: Option<String>,
    #[serde(default)]
    pub suppressed: bool,
}

impl CompileDiagnostic {
    pub fn effective_or_original_level(&self) -> DiagnosticLevel {
        self.effective_level.unwrap_or(match self.severity {
            DiagnosticSeverity::Error => DiagnosticLevel::Error,
            DiagnosticSeverity::Warning => DiagnosticLevel::Warning,
            DiagnosticSeverity::Information => DiagnosticLevel::Information,
        })
    }

    /// Stable identity for a finding dismissal. Any changed rule, source
    /// entity, location, or diagnostic message requires revalidation.
    pub fn finding_fingerprint(&self) -> String {
        let material = format!(
            "{:?}",
            (
                &self.code,
                &self.category,
                &self.message,
                &self.source_entity_id,
                &self.source_range,
            )
        );
        format!("{:x}", Sha256::digest(material.as_bytes()))
    }
}

fn first_placeholder_range(source: &str) -> Option<SourceRange> {
    let lowered = source.to_ascii_lowercase();
    ["todo", "fixme", "[insert", "lorem ipsum"]
        .iter()
        .filter_map(|marker| {
            lowered.find(marker).map(|start| SourceRange {
                start,
                end: start + marker.len(),
            })
        })
        .min_by_key(|range| range.start)
}

/// Deterministic, non-mutating checks useful before publication or export.
pub fn publication_diagnostics(ir: &CompileIr) -> Vec<CompileDiagnostic> {
    let mut diagnostics = Vec::new();
    let mut checked_ir = ir.clone();
    diagnostics.extend(resolve_compile_variables(
        &mut checked_ir,
        &CompileMetadata::default(),
    ));
    if ir.title.trim().is_empty() {
        diagnostics.push(CompileDiagnostic {
            code: "PUB001".into(),
            category: "publication".into(),
            effective_level: None,
            severity: DiagnosticSeverity::Warning,
            message: "project title is empty".into(),
            remediation_hint: None,
            source_entity_id: None,
            source_range: None,
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        });
    }
    if ir.units.is_empty() {
        diagnostics.push(CompileDiagnostic {
            code: "PUB002".into(),
            category: "publication".into(),
            effective_level: None,
            severity: DiagnosticSeverity::Warning,
            message: "manuscript contains no content units or scenes".into(),
            remediation_hint: None,
            source_entity_id: None,
            source_range: None,
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        });
    }
    for unit in &ir.units {
        if unit
            .segments
            .iter()
            .all(|segment| segment.document.source.trim().is_empty())
        {
            diagnostics.push(CompileDiagnostic {
                code: "PUB003".into(),
                category: "publication".into(),
                effective_level: None,
                severity: DiagnosticSeverity::Information,
                message: format!("content unit '{}' has no prose", unit.title),
                remediation_hint: None,
                source_entity_id: Some(unit.id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
        let placeholder_count = unit
            .segments
            .iter()
            .map(|segment| {
                let source = segment.document.source.to_ascii_lowercase();
                ["todo", "fixme", "[insert", "lorem ipsum"]
                    .iter()
                    .map(|marker| source.matches(marker).count())
                    .sum::<usize>()
            })
            .sum::<usize>();
        if placeholder_count > 0 {
            diagnostics.push(CompileDiagnostic {
                code: "PUB004".into(),
                category: "publication".into(),
                effective_level: None,
                severity: DiagnosticSeverity::Warning,
                message: format!(
                    "content unit '{}' contains {placeholder_count} likely draft placeholder(s)",
                    unit.title
                ),
                remediation_hint: None,
                source_entity_id: Some(unit.id.clone()),
                source_range: unit
                    .segments
                    .iter()
                    .filter(|segment| segment.source_entity_id == unit.id)
                    .find_map(|segment| first_placeholder_range(&segment.document.source)),
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
    }
    diagnostics
}

pub fn deterministic_diagnostics(
    ir: &CompileIr,
    policy: &DiagnosticPolicy,
) -> Vec<CompileDiagnostic> {
    let mut diagnostics = publication_diagnostics(ir);
    let included_scene_ids = ir
        .units
        .iter()
        .filter(|unit| unit.kind == ContentUnitKind::Scene)
        .map(|unit| unit.id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let included_group_ids = ir.published_group_ids();
    for entry in ir
        .index_entries
        .iter()
        .filter(|entry| entry.stale && included_scene_ids.contains(entry.scene_id.as_str()))
    {
        diagnostics.push(CompileDiagnostic {
            code: "index-entry-anchor-stale".into(),
            category: "publication".into(),
            severity: DiagnosticSeverity::Warning,
            effective_level: None,
            message: format!(
                "subject index entry ‘{}’ no longer points to its marked passage",
                entry.term
            ),
            remediation_hint: Some(
                "Select the intended passage and create or update the index mark before compiling"
                    .into(),
            ),
            source_entity_id: Some(entry.scene_id.clone()),
            source_range: None,
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        });
    }
    for reference in ir
        .cross_references
        .iter()
        .filter(|_| ir.presentation.include_cross_references)
    {
        if reference.source_anchor_stale
            && included_scene_ids.contains(reference.source_scene_id.as_str())
        {
            diagnostics.push(CompileDiagnostic {
                code: "xref-source-anchor-stale".into(),
                category: "publication".into(),
                severity: DiagnosticSeverity::Warning,
                effective_level: None,
                message: format!(
                    "cross-reference ‘{}’ no longer points to its marked source passage",
                    reference.label
                ),
                remediation_hint: Some(
                    "Select the intended source passage and recreate the cross-reference".into(),
                ),
                source_entity_id: Some(reference.source_scene_id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
        if reference.target_anchor_stale
            && included_scene_ids.contains(reference.target_scene_id.as_str())
        {
            diagnostics.push(CompileDiagnostic {
                code: "xref-target-anchor-stale".into(),
                category: "publication".into(),
                severity: DiagnosticSeverity::Warning,
                effective_level: None,
                message: format!(
                    "cross-reference ‘{}’ no longer points to its marked destination passage",
                    reference.label
                ),
                remediation_hint: Some(
                    "Select a distinctive exact passage in the destination Scene and recreate the cross-reference".into(),
                ),
                source_entity_id: Some(reference.target_scene_id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
        let target_included = reference.target_group_id.as_deref().map_or_else(
            || included_scene_ids.contains(reference.target_scene_id.as_str()),
            |id| included_group_ids.contains(id),
        );
        if included_scene_ids.contains(reference.source_scene_id.as_str()) && !target_included {
            let destination = if reference.label.trim().is_empty() {
                reference
                    .target_group_id
                    .as_deref()
                    .unwrap_or(reference.target_scene_id.as_str())
            } else {
                reference.label.as_str()
            };
            let target_known = reference.target_group_id.as_deref().map_or_else(
                || {
                    ir.known_scene_ids
                        .iter()
                        .any(|scene_id| scene_id == &reference.target_scene_id)
                },
                |id| ir.groups.iter().any(|group| group.id == id),
            );
            let code = if target_known {
                "xref-target-excluded"
            } else {
                "xref-target-missing"
            };
            let (message, remediation_hint) = if target_known {
                (
                    format!(
                        "cross-reference target ‘{destination}’ exists but is excluded from this publication"
                    ),
                    "Include the target item in this publication or remove/update the Story Link"
                        .into(),
                )
            } else {
                (
                    format!(
                        "cross-reference target ‘{destination}’ no longer exists in the project"
                    ),
                    "Choose an existing destination item or remove the dangling Story Link".into(),
                )
            };
            diagnostics.push(CompileDiagnostic {
                code: code.into(),
                category: "publication".into(),
                severity: DiagnosticSeverity::Warning,
                effective_level: None,
                message,
                remediation_hint: Some(remediation_hint),
                source_entity_id: Some(reference.source_scene_id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
    }
    let chapter_for = |unit: &CompileUnit| {
        let mut parent = unit.parent_id.as_deref();
        while let Some(id) = parent {
            let Some(group) = ir.groups.iter().find(|group| group.id == id) else {
                break;
            };
            if group.kind == StructuralKind::Chapter {
                return Some(group.id.as_str());
            }
            parent = group.parent_id.as_deref();
        }
        None
    };
    for chapter in ir
        .groups
        .iter()
        .filter(|group| group.kind == StructuralKind::Chapter)
    {
        let words = ir
            .units
            .iter()
            .filter(|unit| chapter_for(unit) == Some(chapter.id.as_str()))
            .flat_map(|unit| unit.segments.iter())
            .map(|segment| segment.document.source.unicode_word_indices().count() as u32)
            .fold(0u32, u32::saturating_add);
        if words == 0 {
            diagnostics.push(CompileDiagnostic {
                code: "empty-chapter".into(),
                category: "structure".into(),
                severity: DiagnosticSeverity::Information,
                effective_level: None,
                message: format!("chapter '{}' contains no words", chapter.title),
                remediation_hint: None,
                source_entity_id: Some(chapter.id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        } else if policy
            .short_chapter_threshold_words
            .is_some_and(|threshold| words < threshold)
        {
            let threshold = policy.short_chapter_threshold_words.unwrap_or_default();
            diagnostics.push(CompileDiagnostic {
                code: "short-chapter".into(),
                category: "structure".into(),
                severity: DiagnosticSeverity::Information,
                effective_level: None,
                message: format!(
                    "chapter '{}' has {words} words, below the configured {threshold}-word threshold",
                    chapter.title
                ),
                remediation_hint: Some(
                    "Review this informational measurement against the intended chapter structure"
                        .into(),
                ),
                source_entity_id: Some(chapter.id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
    }
    diagnostics
}

#[derive(Clone, Debug)]
pub struct PandocRenderer {
    program: PathBuf,
    converter: PathBuf,
    typst_program: PathBuf,
}

impl Default for PandocRenderer {
    fn default() -> Self {
        Self {
            program: PathBuf::from("pandoc"),
            converter: PathBuf::from("ebook-convert"),
            typst_program: PathBuf::from("typst"),
        }
    }
}

fn typst_yaml_scalar(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}

fn typst_metadata_yaml(
    design: &BookDesignProfile,
    metadata: &CompileMetadata,
    default_title: &str,
    default_author: Option<&str>,
) -> Result<String, String> {
    design.validate()?;
    let mut lines = vec![format!(
        "papersize: {}",
        match design.paper_size.as_str() {
            "letter" => "us-letter",
            "a4" => "a4",
            // Typst's built-in page names do not cover the trim sizes used by
            // WIDE's paperback profiles. The generated header rule below
            // supplies those dimensions explicitly.
            "6in:9in" | "6.125in:9.25in" => "a4",
            _ => return Err("unsupported Typst paper size".into()),
        }
    )];
    lines.push(format!(
        "title: {}",
        typst_yaml_scalar(metadata.title.as_deref().unwrap_or(default_title))
    ));
    if let Some(author) = metadata.author.as_deref().or(default_author) {
        lines.push(format!("author: {}", typst_yaml_scalar(author)));
    }
    lines.push(format!("fontsize: {}pt", design.font_size_pt));
    if let Some(font) = design.main_font.as_deref() {
        lines.push(format!("mainfont: {}", typst_yaml_scalar(font)));
    }
    let mut margins = Vec::new();
    for pair in design.geometry.split(',') {
        let (name, value) = pair
            .split_once('=')
            .ok_or_else(|| format!("invalid print margin entry {pair:?}"))?;
        match name {
            "margin" => {
                margins.push(format!("  x: {value}"));
                margins.push(format!("  y: {value}"));
            }
            "inner" => margins.push(format!("  inside: {value}")),
            "outer" => margins.push(format!("  outside: {value}")),
            "top" | "bottom" | "left" | "right" => margins.push(format!("  {name}: {value}")),
            _ => return Err(format!("unsupported Typst print margin {name:?}")),
        }
    }
    if !margins.is_empty() {
        lines.push("margin:".into());
        lines.extend(margins);
    }
    let typst_overrides = typst_header_overrides(design);
    lines.push(format!(
        "header-includes: {}",
        typst_yaml_scalar(&typst_overrides.join("\n"))
    ));
    Ok(lines.join("\n") + "\n")
}

fn typst_header_overrides(design: &BookDesignProfile) -> Vec<String> {
    let mut typst_overrides = Vec::new();
    if design.paper_size == "6in:9in" || design.paper_size == "6.125in:9.25in" {
        let (width, height) = if design.paper_size == "6in:9in" {
            ("6in", "9in")
        } else {
            ("6.125in", "9.25in")
        };
        typst_overrides.push(format!("#set page(width: {width}, height: {height})"));
    }
    // WIDE stores a percentage (1.15 means 115%); Typst expresses the gap
    // between lines as an em length. Scale its documented 0.65em default at
    // 115% proportionally and round to hundredths for deterministic output.
    let leading = (u32::from(design.line_spacing_hundredths) * 65 + 57) / 115;
    typst_overrides.push(format!(
        "#set par(leading: {}.{:02}em)",
        leading / 100,
        leading % 100
    ));
    typst_overrides
}

/// Convert Pandoc's DOCX footnote package parts to the corresponding OOXML
/// endnote parts. Pandoc's HTML/EPUB writers honour `reference-location`, but
/// its DOCX writer leaves note references in the footnote part regardless of
/// that option. Keep the source semantics unchanged and translate only the
/// package relationship, content type, reference and note markup.
fn convert_docx_footnotes_to_endnotes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::{Cursor, Read};

    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| format!("read Pandoc DOCX package for endnotes: {error}"))?;
    if archive.by_name("word/footnotes.xml").is_err() {
        return Ok(bytes.to_vec());
    }
    let output = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(output);
    let options =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("read DOCX package entry {index}: {error}"))?;
        let name = entry.name().to_owned();
        let target_name = match name.as_str() {
            "word/footnotes.xml" => "word/endnotes.xml",
            "word/_rels/footnotes.xml.rels" => "word/_rels/endnotes.xml.rels",
            _ => &name,
        };
        let mut contents = Vec::new();
        entry
            .read_to_end(&mut contents)
            .map_err(|error| format!("read DOCX package entry {name}: {error}"))?;
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let xml = String::from_utf8(contents)
                .map_err(|error| format!("DOCX XML entry {name} is not UTF-8: {error}"))?;
            let xml = match name.as_str() {
                "[Content_Types].xml" => xml
                    .replace("/word/footnotes.xml", "/word/endnotes.xml")
                    .replace(
                        "wordprocessingml.footnotes+xml",
                        "wordprocessingml.endnotes+xml",
                    ),
                "word/_rels/document.xml.rels" => xml
                    .replace("/relationships/footnotes\"", "/relationships/endnotes\"")
                    .replace("Target=\"footnotes.xml\"", "Target=\"endnotes.xml\""),
                "word/document.xml" => xml
                    .replace("<w:footnoteReference", "<w:endnoteReference")
                    .replace("FootnoteReference", "EndnoteReference"),
                "word/footnotes.xml" => xml
                    .replace("w:footnotes", "w:endnotes")
                    .replace("w:footnoteRef", "w:endnoteRef")
                    .replace("<w:footnote", "<w:endnote")
                    .replace("</w:footnote>", "</w:endnote>")
                    .replace("FootnoteText", "EndnoteText")
                    .replace("FootnoteReference", "EndnoteReference"),
                "word/styles.xml" => xml
                    .replace("FootnoteText", "EndnoteText")
                    .replace("FootnoteReference", "EndnoteReference"),
                _ => xml,
            };
            contents = xml.into_bytes();
        }
        writer
            .start_file(target_name, options)
            .map_err(|error| format!("write DOCX package entry {target_name}: {error}"))?;
        writer
            .write_all(&contents)
            .map_err(|error| format!("write DOCX package entry {target_name}: {error}"))?;
    }
    writer
        .finish()
        .map(Cursor::into_inner)
        .map_err(|error| format!("finish DOCX endnote package: {error}"))
}

/// Pandoc emits ODT notes as footnotes even when `reference-location` asks for
/// document-level notes. ODT represents the distinction on each semantic note;
/// rewrite only that package metadata and retain the required first, uncompressed
/// `mimetype` member of the OpenDocument container.
fn convert_odt_footnotes_to_endnotes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use std::io::{Cursor, Read};

    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|error| format!("read Pandoc ODT package for endnotes: {error}"))?;
    let mut entries = Vec::with_capacity(archive.len());
    let mut has_footnote = false;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("read ODT package entry {index}: {error}"))?;
        let name = entry.name().to_owned();
        let mut content = Vec::new();
        entry
            .read_to_end(&mut content)
            .map_err(|error| format!("read ODT package entry {name}: {error}"))?;
        if name == "content.xml" {
            let xml = String::from_utf8(content)
                .map_err(|error| format!("ODT content.xml is not UTF-8: {error}"))?;
            has_footnote = xml.contains("text:note-class=\"footnote\"");
            content = xml
                .replace(
                    "text:note-class=\"footnote\"",
                    "text:note-class=\"endnote\"",
                )
                .into_bytes();
        }
        entries.push((name, content));
    }
    if !has_footnote {
        return Ok(bytes.to_vec());
    }

    let output = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(output);
    let compressed =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let stored =
        zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Stored);
    // OpenDocument requires `mimetype` to be first and uncompressed.
    if let Some(index) = entries.iter().position(|(name, _)| name == "mimetype") {
        let (name, content) = entries.remove(index);
        writer
            .start_file(&name, stored)
            .map_err(|error| format!("write ODT package entry {name}: {error}"))?;
        writer
            .write_all(&content)
            .map_err(|error| format!("write ODT package entry {name}: {error}"))?;
    }
    for (name, content) in entries {
        writer
            .start_file(&name, compressed)
            .map_err(|error| format!("write ODT package entry {name}: {error}"))?;
        writer
            .write_all(&content)
            .map_err(|error| format!("write ODT package entry {name}: {error}"))?;
    }
    writer
        .finish()
        .map(Cursor::into_inner)
        .map_err(|error| format!("finish ODT endnote package: {error}"))
}

/// Pandoc's RTF writer emits footnote destinations. RTF marks an endnote with
/// `\\ftnalt`; `\\fet1` declares endnotes-only content and `\\aenddoc` places
/// those notes at the end of the document.
fn convert_rtf_footnotes_to_endnotes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut rtf = String::from_utf8(bytes.to_vec())
        .map_err(|error| format!("Pandoc RTF output is not UTF-8: {error}"))?;
    if !rtf.contains("{\\*\\footnote") {
        return Ok(bytes.to_vec());
    }
    if !rtf.contains("\\fet1") {
        if !rtf.contains("{\\rtf1") {
            return Err("Pandoc RTF output has no RTF document header for endnotes".into());
        }
        rtf = rtf.replacen("{\\rtf1", "{\\rtf1\\fet1\\aenddoc\\aftnnar", 1);
    }
    rtf = rtf.replace("{\\*\\footnote", "{\\*\\footnote\\ftnalt");
    Ok(rtf.into_bytes())
}

/// Convert Pandoc Typst footnote calls to numbered references and a generated
/// endnote list. The parser balances nested Typst brackets and escaped bytes so
/// formatted note bodies remain intact.
fn typst_footnotes_to_endnotes(source: &str) -> Result<String, String> {
    const MARKER: &str = "#footnote[";
    let mut output = String::with_capacity(source.len());
    let mut notes = Vec::new();
    let mut cursor = 0;
    while let Some(relative_start) = source[cursor..].find(MARKER) {
        let start = cursor + relative_start;
        let body_start = start + MARKER.len();
        let mut depth = 1usize;
        let mut escaped = false;
        let mut closing = None;
        for (offset, byte) in source.as_bytes()[body_start..].iter().copied().enumerate() {
            if escaped {
                escaped = false;
                continue;
            }
            match byte {
                b'\\' => escaped = true,
                b'[' => depth = depth.saturating_add(1),
                b']' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        closing = Some(body_start + offset);
                        break;
                    }
                }
                _ => {}
            }
        }
        let closing = closing.ok_or("generated Typst footnote has no closing bracket")?;
        output.push_str(&source[cursor..start]);
        output.push_str(&format!("[{}]", notes.len() + 1));
        notes.push(source[body_start..closing].trim().to_owned());
        cursor = closing + 1;
    }
    if notes.is_empty() {
        return Ok(source.to_owned());
    }
    output.push_str(&source[cursor..]);
    output.push_str("\n\n= Endnotes\n\n");
    for note in notes {
        output.push_str("+ [");
        output.push_str(&note);
        output.push_str("]\n");
    }
    Ok(output)
}

/// Convert Pandoc's LaTeX footnotes to endnotes using the standard `endnotes`
/// package. This changes only generated output; the semantic manuscript source
/// continues to store ordinary note definitions and references.
fn convert_latex_footnotes_to_endnotes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut latex = String::from_utf8(bytes.to_vec())
        .map_err(|error| format!("Pandoc LaTeX output is not UTF-8: {error}"))?;
    if !latex.contains(r"\footnote{") {
        return Ok(latex.into_bytes());
    }
    let document_start = latex
        .find(r"\begin{document}")
        .ok_or("Pandoc LaTeX output has no document start for endnotes")?;
    let document_end = latex
        .rfind(r"\end{document}")
        .ok_or("Pandoc LaTeX output has no document end for endnotes")?;
    if document_end < document_start {
        return Err("Pandoc LaTeX document boundaries are out of order".into());
    }
    if !latex[..document_start].contains(r"\usepackage{endnotes}") {
        latex.insert_str(document_start, "\\usepackage{endnotes}\n");
    }
    // Re-find the closing marker after the preamble insertion. Do this as an
    // explicit check so malformed/custom templates fail with an actionable
    // diagnostic instead of silently dropping the endnote list.
    let document_end = latex
        .rfind(r"\end{document}")
        .ok_or("Pandoc LaTeX output has no document end for endnotes")?;
    latex = format!(
        "{}{}{}",
        &latex[..document_end],
        "\\theendnotes\n",
        &latex[document_end..]
    );
    latex = latex.replace(r"\footnote{", r"\endnote{");
    Ok(latex.into_bytes())
}

impl PandocRenderer {
    pub fn with_program(program: impl Into<PathBuf>) -> Self {
        Self {
            program: program.into(),
            converter: PathBuf::from("ebook-convert"),
            typst_program: PathBuf::from("typst"),
        }
    }

    pub fn with_program_and_converter(
        program: impl Into<PathBuf>,
        converter: impl Into<PathBuf>,
    ) -> Self {
        Self {
            program: program.into(),
            converter: converter.into(),
            typst_program: PathBuf::from("typst"),
        }
    }

    /// Select the optional Typst executable used by the Typst PDF output.
    /// This keeps the core renderer usable without bundling an external
    /// typesetter and makes the subprocess boundary testable.
    pub fn with_typst_program(mut self, program: impl Into<PathBuf>) -> Self {
        self.typst_program = program.into();
        self
    }

    pub fn render(
        &self,
        ir: &CompileIr,
        format: CompileFormat,
        resource_root: Option<&Path>,
    ) -> Result<CompileArtifact, String> {
        self.render_with_design(ir, format, resource_root, BookDesign::default())
    }

    pub fn render_with_design(
        &self,
        ir: &CompileIr,
        format: CompileFormat,
        resource_root: Option<&Path>,
        design: BookDesign,
    ) -> Result<CompileArtifact, String> {
        self.render_with_profile(ir, format, resource_root, &design.profile())
    }

    pub fn render_with_profile(
        &self,
        ir: &CompileIr,
        format: CompileFormat,
        resource_root: Option<&Path>,
        design: &BookDesignProfile,
    ) -> Result<CompileArtifact, String> {
        self.render_with_profile_and_metadata(
            ir,
            format,
            resource_root,
            design,
            &CompileMetadata::default(),
        )
    }

    pub fn render_with_profile_and_metadata(
        &self,
        ir: &CompileIr,
        format: CompileFormat,
        resource_root: Option<&Path>,
        design: &BookDesignProfile,
        metadata: &CompileMetadata,
    ) -> Result<CompileArtifact, String> {
        // Renderer subprocesses run from a temporary working directory. Keep
        // project resource paths anchored to the caller's working directory;
        // otherwise relative project paths stop resolving when Pandoc looks
        // for images and other linked resources.
        let absolute_resource_root = resource_root
            .map(|root| {
                root.canonicalize().map_err(|error| {
                    format!("resolve project resource root {}: {error}", root.display())
                })
            })
            .transpose()?;
        let resource_root = absolute_resource_root.as_deref();
        if !ir.validate() {
            return Err("refusing to render invalid Compile IR".into());
        }
        if ir.presentation.endnotes
            && !matches!(
                format,
                CompileFormat::PlainText
                    | CompileFormat::Html
                    | CompileFormat::Epub
                    | CompileFormat::Docx
                    | CompileFormat::Odt
                    | CompileFormat::Rtf
                    | CompileFormat::Pdf
                    | CompileFormat::TypstPdf
                    | CompileFormat::Azw3
                    | CompileFormat::Mobi
                    | CompileFormat::Latex
            )
        {
            return Err(
                "endnote publication is currently supported for plain text, HTML, EPUB, DOCX, ODT, RTF, PDF, Typst PDF, LaTeX, AZW3, and MOBI".into(),
            );
        }
        design.validate()?;
        let mut resolved_ir = ir.clone();
        let mut compile_variable_diagnostics =
            resolve_compile_variables(&mut resolved_ir, metadata);
        resolved_ir.presentation.validate()?;
        let replacement_rules = resolved_ir.presentation.replacement_rules.clone();
        apply_publication_replacements(&mut resolved_ir, &replacement_rules, format)?;
        let ir = &resolved_ir;
        let template_path = if let Some(template) = &design.template {
            if !matches!(format, CompileFormat::Latex | CompileFormat::Pdf) {
                return Err("custom book templates are supported only for LaTeX and PDF".into());
            }
            let root = resource_root.ok_or("custom book templates require a project root")?;
            let root = root
                .canonicalize()
                .map_err(|error| format!("resolve project root: {error}"))?;
            let path = root
                .join(template)
                .canonicalize()
                .map_err(|error| format!("resolve custom book template: {error}"))?;
            if !path.starts_with(&root) || !path.is_file() {
                return Err("custom book template must be a project-local regular file".into());
            }
            Some(path)
        } else {
            None
        };
        let cover_path = if let Some(cover) = metadata.cover_image.as_deref() {
            if !matches!(
                format,
                CompileFormat::Epub | CompileFormat::Azw3 | CompileFormat::Mobi
            ) {
                return Err(
                    "cover images are supported only for EPUB, AZW3, and MOBI editions".into(),
                );
            }
            validate_project_relative_path(cover)?;
            let root = resource_root.ok_or("EPUB cover images require a project root")?;
            let root = root
                .canonicalize()
                .map_err(|error| format!("resolve project root: {error}"))?;
            let path = root
                .join(cover)
                .canonicalize()
                .map_err(|error| format!("resolve EPUB cover image: {error}"))?;
            if !path.starts_with(&root) || !path.is_file() {
                return Err("EPUB cover image must be a project-local regular file".into());
            }
            Some(path)
        } else {
            None
        };
        let (markdown, source_map) = ir.render_markdown_with_language_markup(
            format != CompileFormat::PlainText,
            !matches!(
                format,
                CompileFormat::Markdown
                    | CompileFormat::PlainText
                    | CompileFormat::Pdf
                    | CompileFormat::Latex
            ),
        );
        let markdown = if matches!(format, CompileFormat::Latex | CompileFormat::Pdf) {
            markdown_with_print_index(&markdown, &ir.index_entries)
        } else {
            markdown
        };
        let mut auxiliary_files = Vec::new();
        let mut renderer_diagnostics = Vec::new();
        let bytes = if format == CompileFormat::PlainText && !ir.presentation.endnotes {
            let language_metadata_present = ir.language_code.is_some()
                || ir.units.iter().any(|unit| unit.language_code.is_some());
            let plain_source = if language_metadata_present {
                strip_compile_language_markup(&markdown)
            } else {
                markdown.clone()
            };
            markdown_to_plain_text(&plain_source).into_bytes()
        } else if format == CompileFormat::Markdown {
            markdown.into_bytes()
        } else if format == CompileFormat::Pdf {
            let rendered = self.render_lualatex_pdf(ir, resource_root, design, metadata)?;
            auxiliary_files = rendered.auxiliary_files;
            renderer_diagnostics = rendered.diagnostics;
            rendered.bytes
        } else if format == CompileFormat::TypstPdf {
            let rendered = self.render_typst_pdf(&markdown, resource_root, design, metadata, ir)?;
            auxiliary_files = rendered.auxiliary_files;
            renderer_diagnostics = rendered.diagnostics;
            rendered.bytes
        } else {
            let temporary =
                tempfile::tempdir().map_err(|e| format!("create renderer workspace: {e}"))?;
            let output_path = temporary
                .path()
                .join(format!("output.{}", format.extension()));
            let needs_calibre = matches!(format, CompileFormat::Azw3 | CompileFormat::Mobi);
            let pandoc_output_path = if needs_calibre {
                temporary.path().join("intermediate.epub")
            } else {
                output_path.clone()
            };
            let mut command = Command::new(&self.program);
            command
                .arg(
                    "--from=markdown-smart+footnotes+pipe_tables+task_lists+strikeout+fenced_code_blocks+fenced_divs+bracketed_spans",
                )
                .arg(match format {
                    CompileFormat::PlainText => "--to=plain",
                    CompileFormat::Html => "--to=html5",
                    CompileFormat::Latex => "--to=latex",
                    CompileFormat::Epub => "--to=epub3",
                    CompileFormat::Docx => "--to=docx",
                    CompileFormat::Pdf => unreachable!(),
                    CompileFormat::TypstPdf => "--to=typst",
                    CompileFormat::Odt => "--to=odt",
                    CompileFormat::Rtf => "--to=rtf",
                    CompileFormat::Azw3 | CompileFormat::Mobi => "--to=epub3",
                    CompileFormat::Markdown => unreachable!(),
                })
                .arg("--standalone")
                .arg("--wrap=none")
                .arg("--metadata")
                .arg(format!(
                    "title={}",
                    metadata.title.as_deref().unwrap_or(&ir.title)
                ))
                .arg("--output")
                .arg(&pandoc_output_path)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            if let Some(language) = ir.language_code.as_deref() {
                command.arg("--metadata").arg(format!("lang={language}"));
            }
            if ir.presentation.endnotes {
                command.arg("--reference-location=document");
            }
            if let Some(author) = metadata.author.as_deref().or(ir.author.as_deref()) {
                command.arg("--metadata").arg(format!("author={author}"));
            }
            if let Some(cover) = &cover_path {
                command.arg("--epub-cover-image").arg(cover);
            }
            if matches!(format, CompileFormat::Latex | CompileFormat::Pdf) {
                for variable in design.pandoc_variables() {
                    command.arg(format!("--variable={variable}"));
                }
            }
            if let Some(template) = &template_path {
                command.arg("--template").arg(template);
            }
            if let Some(root) = resource_root {
                command.arg(format!("--resource-path={}", root.display()));
            }
            command.current_dir(temporary.path());
            let mut child = command
                .spawn()
                .map_err(|e| format!("cannot start {}: {e}", self.program.display()))?;
            if let Some(mut stdin) = child.stdin.take() {
                stdin
                    .write_all(markdown.as_bytes())
                    .map_err(|e| format!("write renderer input: {e}"))?;
            }
            let result = child
                .wait_with_output()
                .map_err(|e| format!("wait for renderer: {e}"))?;
            if !result.status.success() {
                let engine_log =
                    std::fs::read_to_string(temporary.path().join("input.log")).unwrap_or_default();
                return Err(format!(
                    "{} failed ({}): {}{}",
                    self.program.display(),
                    result.status,
                    String::from_utf8_lossy(&result.stderr).trim(),
                    if engine_log.is_empty() {
                        String::new()
                    } else {
                        format!("\nLuaLaTeX log:\n{engine_log}")
                    }
                ));
            }
            if needs_calibre {
                let conversion = Command::new(&self.converter)
                    .arg(&pandoc_output_path)
                    .arg(&output_path)
                    .current_dir(temporary.path())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .output()
                    .map_err(|error| {
                        format!(
                            "{} compilation requires the optional Calibre 'ebook-convert' tool: {error}",
                            format.extension().to_ascii_uppercase()
                        )
                    })?;
                if !conversion.status.success() {
                    return Err(format!(
                        "Calibre ebook-convert failed for {} ({}): {}",
                        format.extension().to_ascii_uppercase(),
                        conversion.status,
                        String::from_utf8_lossy(&conversion.stderr).trim()
                    ));
                }
            }
            let mut bytes =
                std::fs::read(&output_path).map_err(|e| format!("read rendered output: {e}"))?;
            if ir.presentation.endnotes && format == CompileFormat::Docx {
                bytes = convert_docx_footnotes_to_endnotes(&bytes)?;
            } else if ir.presentation.endnotes && format == CompileFormat::Odt {
                bytes = convert_odt_footnotes_to_endnotes(&bytes)?;
            } else if ir.presentation.endnotes && format == CompileFormat::Rtf {
                bytes = convert_rtf_footnotes_to_endnotes(&bytes)?;
            } else if ir.presentation.endnotes && format == CompileFormat::Latex {
                bytes = convert_latex_footnotes_to_endnotes(&bytes)?;
            }
            if format == CompileFormat::Latex && markdown.contains("\\index{") {
                bytes = enable_latex_index(&bytes)?;
            }
            bytes
        };
        compile_variable_diagnostics.extend(renderer_diagnostics);
        Ok(CompileArtifact {
            format,
            media_type: format.media_type(),
            bytes,
            source_map,
            auxiliary_files,
            diagnostics: compile_variable_diagnostics,
        })
    }

    fn render_typst_pdf(
        &self,
        markdown: &str,
        resource_root: Option<&Path>,
        design: &BookDesignProfile,
        metadata: &CompileMetadata,
        ir: &CompileIr,
    ) -> Result<PdfRenderOutput, String> {
        if design.template.is_some() {
            return Err(
                "Typst PDF currently uses its built-in publication layout; project LaTeX templates are not Typst templates".into(),
            );
        }
        let temporary = tempfile::tempdir()
            .map_err(|error| format!("create Typst publication workspace: {error}"))?;
        // Put the temporary Typst source beside project resources so relative
        // image references emitted by WIDE's shared Compile IR resolve exactly
        // as they do for the other publication backends.
        let typst_directory = resource_root.unwrap_or(temporary.path());
        let typst_path = tempfile::Builder::new()
            .prefix(".wide-print-")
            .suffix(".typ")
            .tempfile_in(typst_directory)
            .map_err(|error| format!("create temporary Typst source: {error}"))?
            .into_temp_path();
        let pdf_path = temporary.path().join("compiled.pdf");
        let metadata_path = temporary.path().join("typst-metadata.yaml");
        let yaml = typst_metadata_yaml(design, metadata, &ir.title, ir.author.as_deref())?;
        std::fs::write(&metadata_path, yaml)
            .map_err(|error| format!("write Typst publication settings: {error}"))?;

        let mut pandoc = Command::new(&self.program);
        pandoc
            .arg("--from=markdown-smart+footnotes+pipe_tables+task_lists+strikeout+fenced_code_blocks+fenced_divs+bracketed_spans")
            .arg("--to=typst")
            .arg("--standalone")
            .arg("--wrap=none")
            .arg("--metadata-file")
            .arg(&metadata_path)
            .arg("--output")
            .arg(&typst_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        if let Some(root) = resource_root {
            pandoc.arg(format!("--resource-path={}", root.display()));
            pandoc.current_dir(root);
        } else {
            pandoc.current_dir(temporary.path());
        }
        let mut child = pandoc
            .spawn()
            .map_err(|error| format!("cannot start {}: {error}", self.program.display()))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(markdown.as_bytes())
                .map_err(|error| format!("write Typst renderer input: {error}"))?;
        }
        let converted = child
            .wait_with_output()
            .map_err(|error| format!("wait for Pandoc Typst conversion: {error}"))?;
        if !converted.status.success() {
            return Err(format!(
                "Pandoc Typst conversion failed ({}): {}",
                converted.status,
                String::from_utf8_lossy(&converted.stderr).trim()
            ));
        }
        let source = std::fs::read_to_string(&typst_path)
            .map_err(|error| format!("read generated Typst source: {error}"))?;
        if source.is_empty() {
            return Err("Pandoc produced an empty Typst source file".into());
        }
        let source = if ir.presentation.endnotes {
            typst_footnotes_to_endnotes(&source)?
        } else {
            source
        };
        // Pandoc treats header-includes supplied as metadata text as ordinary
        // prose and escapes its leading '#'. These directives were generated
        // solely from the validated print profile, so restore their Typst
        // syntax before passing the document to the typesetter.
        let source = typst_header_overrides(design)
            .iter()
            .fold(source, |source, directive| {
                source.replacen(&format!("\\{directive}"), &format!("\n{directive}"), 1)
            });
        std::fs::write(&typst_path, &source)
            .map_err(|error| format!("apply Typst print profile: {error}"))?;
        let output = Command::new(&self.typst_program)
            .arg("compile")
            .arg(&typst_path)
            .arg(&pdf_path)
            .current_dir(typst_directory)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|error| {
                format!(
                    "cannot start Typst ({}). Install the optional Typst CLI to compile print PDFs: {error}",
                    self.typst_program.display()
                )
            })?;
        if !output.status.success() {
            return Err(format!(
                "Typst compilation failed ({}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        let pdf =
            std::fs::read(&pdf_path).map_err(|error| format!("read Typst PDF output: {error}"))?;
        if !pdf.starts_with(b"%PDF-") {
            return Err("Typst output is not a PDF file".into());
        }
        Ok(PdfRenderOutput {
            bytes: pdf,
            auxiliary_files: vec![CompileAuxiliaryFile {
                name: "compiled.typ".into(),
                bytes: source.into_bytes(),
            }],
            diagnostics: Vec::new(),
        })
    }

    fn render_lualatex_pdf(
        &self,
        ir: &CompileIr,
        resource_root: Option<&Path>,
        design: &BookDesignProfile,
        metadata: &CompileMetadata,
    ) -> Result<PdfRenderOutput, String> {
        let temporary =
            tempfile::tempdir().map_err(|error| format!("create PDF workspace: {error}"))?;
        let texmf_var = temporary.path().join("texmf-var");
        let texmf_config = temporary.path().join("texmf-config");
        std::fs::create_dir_all(&texmf_var)
            .map_err(|error| format!("create writable TeX cache: {error}"))?;
        std::fs::create_dir_all(&texmf_config)
            .map_err(|error| format!("create writable TeX config: {error}"))?;

        let tex = self.render_with_profile_and_metadata(
            ir,
            CompileFormat::Latex,
            resource_root,
            design,
            metadata,
        )?;
        let tex_path = temporary.path().join("compiled.tex");
        std::fs::write(&tex_path, &tex.bytes)
            .map_err(|error| format!("write generated TeX source: {error}"))?;
        let output = Command::new("lualatex")
            .arg("--interaction=nonstopmode")
            .arg("--halt-on-error")
            .arg(format!("--output-directory={}", temporary.path().display()))
            .arg(&tex_path)
            .current_dir(resource_root.unwrap_or(temporary.path()))
            .env("TEXMFVAR", &texmf_var)
            .env("TEXMFCACHE", &texmf_var)
            .env("TEXMFCONFIG", &texmf_config)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|error| format!("cannot start LuaLaTeX: {error}"))?;
        let log_path = temporary.path().join("compiled.log");
        if !output.status.success() {
            let log = std::fs::read(&log_path).unwrap_or_else(|_| output.stderr.clone());
            return Err(format!(
                "LuaLaTeX failed ({}): {}\nLuaLaTeX log:\n{}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim(),
                String::from_utf8_lossy(&log).trim()
            ));
        }
        let index_path = temporary.path().join("compiled.idx");
        let mut final_stderr = output.stderr;
        if index_path.is_file()
            && std::fs::metadata(&index_path)
                .map(|metadata| metadata.len() > 0)
                .unwrap_or(false)
        {
            let makeindex = Command::new("makeindex")
                .arg("-o")
                .arg("compiled.ind")
                .arg("compiled.idx")
                .current_dir(temporary.path())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output()
                .map_err(|error| format!("print index requires the makeindex tool: {error}"))?;
            if !makeindex.status.success() {
                return Err(format!(
                    "makeindex failed ({}): {}",
                    makeindex.status,
                    String::from_utf8_lossy(&makeindex.stderr).trim()
                ));
            }
            let rerun = Command::new("lualatex")
                .arg("--interaction=nonstopmode")
                .arg("--halt-on-error")
                .arg(format!("--output-directory={}", temporary.path().display()))
                .arg(&tex_path)
                .current_dir(resource_root.unwrap_or(temporary.path()))
                .env("TEXMFVAR", &texmf_var)
                .env("TEXMFCACHE", &texmf_var)
                .env("TEXMFCONFIG", &texmf_config)
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output()
                .map_err(|error| format!("cannot rerun LuaLaTeX after makeindex: {error}"))?;
            if !rerun.status.success() {
                let log = std::fs::read(&log_path).unwrap_or_else(|_| rerun.stderr.clone());
                return Err(format!(
                    "LuaLaTeX failed after makeindex ({}): {}\nLuaLaTeX log:\n{}",
                    rerun.status,
                    String::from_utf8_lossy(&rerun.stderr).trim(),
                    String::from_utf8_lossy(&log).trim()
                ));
            }
            final_stderr = rerun.stderr;
        }
        let log = std::fs::read(&log_path).unwrap_or(final_stderr);
        let pdf = std::fs::read(temporary.path().join("compiled.pdf"))
            .map_err(|error| format!("read LuaLaTeX PDF output: {error}"))?;
        if !pdf.starts_with(b"%PDF-") {
            return Err("LuaLaTeX output is not a PDF file".into());
        }
        let diagnostics = parse_lualatex_log(&log);
        Ok(PdfRenderOutput {
            bytes: pdf,
            auxiliary_files: vec![
                CompileAuxiliaryFile {
                    name: "compiled.tex".into(),
                    bytes: tex.bytes,
                },
                CompileAuxiliaryFile {
                    name: "lualatex.log".into(),
                    bytes: log,
                },
            ],
            diagnostics,
        })
    }
}

fn parse_lualatex_log(log: &[u8]) -> Vec<CompileDiagnostic> {
    let log = String::from_utf8_lossy(log);
    let mut findings = Vec::new();
    for (index, line) in log.lines().enumerate() {
        let normalized = line.trim();
        let classified = if normalized.contains("Missing character:") {
            Some((
                "TEXGLYPH",
                DiagnosticSeverity::Warning,
                "LuaLaTeX reports a missing glyph",
            ))
        } else if normalized.contains("Overfull \\hbox") || normalized.contains("Overfull \\vbox") {
            Some((
                "TEXOVER",
                DiagnosticSeverity::Warning,
                "LuaLaTeX reports an overfull box",
            ))
        } else if normalized.contains("Underfull \\hbox") || normalized.contains("Underfull \\vbox")
        {
            Some((
                "TEXUNDER",
                DiagnosticSeverity::Information,
                "LuaLaTeX reports an underfull box",
            ))
        } else if normalized.contains("Reference `") && normalized.contains("undefined") {
            Some((
                "TEXREF",
                DiagnosticSeverity::Warning,
                "LuaLaTeX reports an unresolved reference",
            ))
        } else if normalized.contains("Citation `") && normalized.contains("undefined") {
            Some((
                "TEXCITE",
                DiagnosticSeverity::Warning,
                "LuaLaTeX reports an unresolved citation",
            ))
        } else if normalized.contains("Label(s) may have changed") {
            Some((
                "TEXRERUN",
                DiagnosticSeverity::Information,
                "LuaLaTeX recommends rerunning to update cross-references",
            ))
        } else if normalized.contains("not loadable")
            || normalized.contains("fontspec error")
            || normalized.starts_with("! LaTeX Error:")
            || normalized.starts_with("! ")
        {
            Some((
                "TEXERROR",
                DiagnosticSeverity::Error,
                "LuaLaTeX reports a fatal font or document error",
            ))
        } else if normalized.starts_with("LaTeX Warning:")
            || (normalized.starts_with("Package ") && normalized.contains(" Warning:"))
        {
            Some((
                "TEXWARN",
                DiagnosticSeverity::Warning,
                "LuaLaTeX or a package reports a warning",
            ))
        } else {
            None
        };
        let Some((code, severity, description)) = classified else {
            continue;
        };
        findings.push(CompileDiagnostic {
            code: code.into(),
            category: "renderer".into(),
            effective_level: None,
            severity,
            message: format!("{description}: {normalized}"),
            remediation_hint: None,
            source_entity_id: None,
            source_range: None,
            generated_file: Some("lualatex.log".into()),
            generated_line: Some(index.saturating_add(1).min(u32::MAX as usize) as u32),
            suppressed_by: None,
            suppressed: false,
        });
    }
    findings
}

fn strip_compile_language_markup(markdown: &str) -> String {
    let mut lines = markdown.lines().peekable();
    let mut output = String::new();
    while let Some(line) = lines.next() {
        if line == "---" && lines.peek().is_some_and(|next| next.starts_with("lang: ")) {
            let _ = lines.next();
            if lines.next_if_eq(&"---").is_some() {
                continue;
            }
            return markdown.to_owned();
        }
        if line.starts_with("::: {lang=") || line == ":::" {
            continue;
        }
        output.push_str(line);
        if lines.peek().is_some() {
            output.push('\n');
        }
    }
    output
}

fn markdown_to_plain_text(markdown: &str) -> String {
    let mut text = String::new();
    let mut list_stack: Vec<Option<u64>> = Vec::new();
    let parser = Parser::new_ext(markdown, markdown_options());
    for event in parser {
        match event {
            Event::Start(Tag::Heading(..)) | Event::Start(Tag::Paragraph) => {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Event::Start(Tag::List(start)) => {
                list_stack.push(start.map(|value| value.saturating_sub(1)));
            }
            Event::Start(Tag::Item) => {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                match list_stack.last_mut() {
                    Some(Some(number)) => {
                        *number = number.saturating_add(1);
                        text.push_str(&format!("{number}. "));
                    }
                    _ => text.push_str("• "),
                }
            }
            Event::Start(Tag::CodeBlock(_)) => {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Event::Start(Tag::TableCell) => {
                if !text.is_empty() && !text.ends_with(['\n', '\t']) {
                    text.push('\t');
                }
            }
            Event::End(Tag::Heading(..)) | Event::End(Tag::Paragraph) => {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push('\n');
            }
            Event::End(Tag::Item) => {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Event::End(Tag::List(_)) => {
                list_stack.pop();
                if !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Event::End(Tag::CodeBlock(_)) => {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push('\n');
            }
            Event::End(Tag::TableCell) => text.push('\t'),
            Event::End(Tag::TableRow) | Event::End(Tag::TableHead) => {
                if !text.ends_with('\n') {
                    text.push('\n');
                }
            }
            Event::End(Tag::Table(_)) => text.push('\n'),
            Event::Text(value) | Event::Code(value) => text.push_str(&value),
            Event::FootnoteReference(value) => {
                text.push('[');
                text.push_str(&value);
                text.push(']');
            }
            Event::SoftBreak => text.push(' '),
            Event::HardBreak => text.push('\n'),
            Event::Rule => text.push_str("\n---\n\n"),
            Event::Html(_) => {}
            Event::TaskListMarker(checked) => text.push_str(if checked { "[x] " } else { "[ ] " }),
            Event::Start(_) | Event::End(_) => {}
        }
    }
    let mut output = String::new();
    let mut blank = false;
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            if !blank && !output.is_empty() {
                output.push('\n');
            }
            blank = true;
        } else {
            output.push_str(line);
            output.push('\n');
            blank = false;
        }
    }
    output
}

pub fn source_fingerprint(source: &str) -> String {
    format!("{:x}", Sha256::digest(source.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_dictionary_accepts_plain_aspell_and_hunspell_lists() {
        let plain = parse_personal_dictionary("TARDIS\nTime-Lord\n").unwrap();
        assert!(plain.contains("tardis"));
        let aspell =
            parse_personal_dictionary("personal_ws-1.1 en_GB 2 UTF-8\nTARDIS\nGallifrey\n")
                .unwrap();
        assert_eq!(aspell.len(), 2);
        let hunspell = parse_personal_dictionary("2\nTARDIS/SM\nGallifrey\n").unwrap();
        assert!(hunspell.contains("tardis"));
        assert!(parse_personal_dictionary("2\nTARDIS\n").is_err());
    }

    #[test]
    fn spellcheck_engine_builds_local_backend_arguments() {
        assert_eq!(
            SpellcheckEngine::Aspell.command_arguments("en-GB"),
            ["--lang=en-GB", "list"]
        );
        assert_eq!(
            SpellcheckEngine::Hunspell.command_arguments("tr-TR"),
            ["-l", "-d", "tr_TR"]
        );
    }

    #[test]
    fn edition_recipes_validate_round_trip_and_reject_path_escape() {
        let recipe = EditionRecipe {
            version: 1,
            name: "Reader EPUB".into(),
            format: CompileFormat::Epub,
            assembly_id: None,
            output: "exports/reader.epub".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: BookDesign::Nonfiction,
            expand_transclusions: true,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: SpellcheckEngine::default(),
            diagnostics: DiagnosticPolicy::default(),
            presentation: CompilePresentation::default(),
        };
        assert_eq!(
            EditionRecipe::from_toml(&recipe.to_toml().unwrap()).unwrap(),
            recipe
        );
        let legacy = r#"version = 1
name = "Old recipe"
format = "markdown"
output = "exports/old.md"
"#;
        let parsed = EditionRecipe::from_toml(legacy).unwrap();
        assert_eq!(parsed.metadata_title, None);
        assert_eq!(parsed.metadata_author, None);
        assert_eq!(parsed.cover_image, None);
        let mut invalid = recipe;
        invalid.output = "../outside.epub".into();
        assert!(invalid.validate().is_err());
        invalid.output = "exports/out.epub".into();
        invalid.metadata_author = Some("  ".into());
        assert!(invalid.validate().is_err());
        invalid.metadata_author = None;
        invalid.cover_image = Some("attachments/cover.png".into());
        invalid.format = CompileFormat::Markdown;
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn diagnostic_presets_overrides_and_werror_are_separate_and_deterministic() {
        let mut diagnostic = CompileDiagnostic {
            code: "PUB004".into(),
            category: "publication".into(),
            severity: DiagnosticSeverity::Warning,
            effective_level: None,
            message: "placeholder".into(),
            remediation_hint: Some("review placeholder".into()),
            source_entity_id: Some("scene-id".into()),
            source_range: Some(SourceRange { start: 4, end: 8 }),
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        };
        let standard = DiagnosticPolicy::default();
        assert_eq!(
            standard.effective_level(&diagnostic),
            DiagnosticLevel::Warning
        );
        let mut thorough = DiagnosticPolicy {
            preset: DiagnosticPreset::Thorough,
            ..DiagnosticPolicy::default()
        };
        diagnostic.severity = DiagnosticSeverity::Information;
        assert_eq!(
            thorough.effective_level(&diagnostic),
            DiagnosticLevel::Warning
        );
        let extended = DiagnosticPolicy {
            preset: DiagnosticPreset::Extended,
            ..DiagnosticPolicy::default()
        };
        assert_eq!(
            extended.effective_level(&diagnostic),
            DiagnosticLevel::Information
        );
        thorough.preset = DiagnosticPreset::Extended;
        assert_eq!(
            thorough.effective_level(&diagnostic),
            DiagnosticLevel::Information
        );
        thorough.preset = DiagnosticPreset::Pedantic;
        assert_eq!(
            thorough.effective_level(&diagnostic),
            DiagnosticLevel::Error
        );
        diagnostic.severity = DiagnosticSeverity::Warning;
        let mut strict = DiagnosticPolicy {
            warnings_as_errors: true,
            ..DiagnosticPolicy::default()
        };
        assert_eq!(strict.effective_level(&diagnostic), DiagnosticLevel::Error);
        strict
            .rules
            .insert("PUB004".into(), DiagnosticLevel::Information);
        assert_eq!(
            strict.effective_level(&diagnostic),
            DiagnosticLevel::Information
        );
        strict.rules.insert("PUB004".into(), DiagnosticLevel::Off);
        assert_eq!(strict.effective_level(&diagnostic), DiagnosticLevel::Off);
        strict.rules.clear();
        strict
            .rules
            .insert("group:publication".into(), DiagnosticLevel::Information);
        assert_eq!(
            strict.effective_level(&diagnostic),
            DiagnosticLevel::Information
        );
        strict.rules.clear();
        strict.preset = DiagnosticPreset::Quiet;
        assert_eq!(strict.effective_level(&diagnostic), DiagnosticLevel::Off);
        diagnostic.category = "renderer".into();
        diagnostic.severity = DiagnosticSeverity::Error;
        strict.rules.insert("PUB004".into(), DiagnosticLevel::Off);
        assert_eq!(strict.effective_level(&diagnostic), DiagnosticLevel::Error);
        diagnostic.category = "publication".into();
        diagnostic.severity = DiagnosticSeverity::Warning;
        diagnostic.effective_level = Some(DiagnosticLevel::Error);
        let round_trip = serde_json::to_string(&diagnostic).unwrap();
        assert_eq!(
            serde_json::from_str::<CompileDiagnostic>(&round_trip).unwrap(),
            diagnostic
        );

        let mut flags = DiagnosticOverrides::default();
        assert!(flags.parse_flag("-Wall").unwrap());
        assert_eq!(flags.preset, Some(DiagnosticPreset::Thorough));
        assert!(flags.parse_flag("-Werror=PUB004").unwrap());
        assert_eq!(flags.rules["PUB004"], DiagnosticLevel::Error);
        assert!(flags.parse_flag("-Wno-error").unwrap());
        assert_eq!(flags.warnings_as_errors, Some(false));
        assert!(flags.parse_flag("-w").unwrap());
        assert_eq!(flags.preset, Some(DiagnosticPreset::Quiet));
        assert!(flags.parse_flag("--short-chapter-under=1200").unwrap());
        assert!(flags.parse_flag("--plotline-gap-at-least=7").unwrap());
        let mut policy = DiagnosticPolicy::default();
        policy.apply_overrides(&flags);
        assert_eq!(policy.short_chapter_threshold_words, Some(1200));
        assert_eq!(policy.minimum_plotline_gap_scenes, Some(7));
        assert!(
            flags
                .clone()
                .parse_flag("--plotline-gap-at-least=0")
                .is_err()
        );
        assert!(!flags.parse_flag("--overwrite").unwrap());
    }

    #[test]
    fn deterministic_compile_diagnostics_measure_chapters_with_configured_thresholds() {
        let mut ir = CompileIr::new("Novel");
        ir.push_group(CompileGroup {
            id: "chapter-one".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "One".into(),
        });
        ir.push_group(CompileGroup {
            id: "chapter-two".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "Two".into(),
        });
        ir.push(CompileUnit {
            id: "scene-one".into(),
            parent_id: Some("chapter-one".into()),
            kind: ContentUnitKind::Scene,
            title: "Opening".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-one", "Élodie ran swiftly.")],
        });
        let policy = DiagnosticPolicy {
            short_chapter_threshold_words: Some(5),
            ..DiagnosticPolicy::default()
        };
        let findings = deterministic_diagnostics(&ir, &policy);
        assert!(findings.iter().any(|item| {
            item.code == "short-chapter"
                && item.source_entity_id.as_deref() == Some("chapter-one")
                && item.message.contains("3 words")
        }));
        assert!(findings.iter().any(|item| {
            item.code == "empty-chapter" && item.source_entity_id.as_deref() == Some("chapter-two")
        }));
        assert!(
            DiagnosticPolicy {
                short_chapter_threshold_words: Some(0),
                ..DiagnosticPolicy::default()
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn compile_diagnostics_distinguish_missing_and_excluded_cross_reference_targets() {
        let mut ir = CompileIr::new("Novel");
        ir.push(CompileUnit {
            id: "source-scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The discovery".into(),
            language_code: None,
            segments: vec![CompileSegment::new("source-scene", "See the later report.")],
        });
        ir.cross_references.push(CompileCrossReference {
            id: "navigates-link".into(),
            source_scene_id: "source-scene".into(),
            target_scene_id: "excluded-scene".into(),
            target_group_id: None,
            label: "The report".into(),
            source_anchor_id: Some("lost-passage".into()),
            source_anchor_start_byte: None,
            source_anchor_quote: None,
            source_anchor_stale: true,
            target_anchor_id: None,
            target_anchor_start_byte: None,
            target_anchor_quote: None,
            target_anchor_stale: true,
        });

        let diagnostics = deterministic_diagnostics(&ir, &DiagnosticPolicy::default());
        let diagnostic = diagnostics
            .iter()
            .find(|item| item.code == "xref-target-missing")
            .expect("publication should identify a dangling cross-reference target");
        assert_eq!(diagnostic.category, "publication");
        assert!(
            diagnostics
                .iter()
                .any(|item| item.code == "xref-source-anchor-stale")
        );
        assert_eq!(diagnostic.severity, DiagnosticSeverity::Warning);
        assert_eq!(diagnostic.source_entity_id.as_deref(), Some("source-scene"));
        assert!(diagnostic.message.contains("The report"));
        assert!(
            diagnostic
                .remediation_hint
                .as_deref()
                .unwrap()
                .contains("existing destination Scene")
        );

        ir.push(CompileUnit {
            id: "excluded-scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The report".into(),
            language_code: None,
            segments: vec![CompileSegment::new("excluded-scene", "The report follows.")],
        });
        assert!(
            deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
                .iter()
                .all(|item| !matches!(
                    item.code.as_str(),
                    "xref-target-missing" | "xref-target-excluded"
                )),
            "an included target should not produce an unavailable-target warning"
        );
        ir.known_scene_ids.push("excluded-scene".into());
        ir.units.retain(|unit| unit.id != "excluded-scene");
        let excluded = deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
            .into_iter()
            .find(|item| item.code == "xref-target-excluded")
            .expect("an existing but omitted target should be reported as excluded");
        assert!(excluded.message.contains("exists but is excluded"));
        assert!(
            excluded
                .remediation_hint
                .as_deref()
                .unwrap()
                .contains("Include")
        );
        ir.known_scene_ids.clear();
        let missing = deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
            .into_iter()
            .find(|item| item.code == "xref-target-missing")
            .expect("a deleted target should be reported as missing");
        assert!(missing.message.contains("no longer exists"));
        ir.cross_references.push(CompileCrossReference {
            id: "stale-target-link".into(),
            source_scene_id: "source-scene".into(),
            target_scene_id: "excluded-scene".into(),
            target_group_id: None,
            label: "The passage".into(),
            source_anchor_id: None,
            source_anchor_start_byte: None,
            source_anchor_quote: None,
            source_anchor_stale: false,
            target_anchor_id: Some("lost-target-passage".into()),
            target_anchor_start_byte: None,
            target_anchor_quote: None,
            target_anchor_stale: true,
        });
        ir.known_scene_ids.push("excluded-scene".into());
        ir.push(CompileUnit {
            id: "excluded-scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The report".into(),
            language_code: None,
            segments: vec![CompileSegment::new("excluded-scene", "The report follows.")],
        });
        assert!(
            deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
                .iter()
                .any(|item| item.code == "xref-target-anchor-stale"),
            "a stale destination passage should produce a clear warning"
        );
    }

    #[test]
    fn publication_profile_can_omit_generated_cross_references() {
        let mut ir = CompileIr::new("Cross-reference profile");
        for (id, title) in [("source", "Source"), ("target", "Target")] {
            ir.push(CompileUnit {
                id: id.into(),
                parent_id: None,
                kind: ContentUnitKind::Scene,
                title: title.into(),
                language_code: None,
                segments: vec![CompileSegment::new(id, "Manuscript prose.")],
            });
        }
        ir.cross_references.push(CompileCrossReference {
            id: "link".into(),
            source_scene_id: "source".into(),
            target_scene_id: "target".into(),
            target_group_id: None,
            label: "Read the target".into(),
            source_anchor_id: None,
            source_anchor_start_byte: None,
            source_anchor_quote: None,
            source_anchor_stale: false,
            target_anchor_id: None,
            target_anchor_start_byte: None,
            target_anchor_quote: None,
            target_anchor_stale: false,
        });
        ir.presentation.include_cross_references = false;
        let (output, _) = ir.render_markdown();
        assert!(!output.contains("# Cross-references"), "{output}");
        assert!(
            deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
                .iter()
                .all(|diagnostic| {
                    !matches!(
                        diagnostic.code.as_str(),
                        "xref-target-missing" | "xref-target-excluded"
                    )
                })
        );
    }

    #[test]
    fn stale_index_marks_are_diagnosed_and_never_generate_a_locator() {
        let mut ir = CompileIr::new("Stale index mark");
        ir.push(CompileUnit {
            id: "scene-one".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Arrival".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "scene-one",
                "The old passage has been replaced.",
            )],
        });
        ir.index_entries.push(CompileIndexEntry {
            id: "mark-old".into(),
            scene_id: "scene-one".into(),
            start_byte: 8,
            stale: true,
            term: "old clue".into(),
            subentry: None,
            sort_as: None,
            see: None,
            see_also: None,
        });

        let (output, _) = ir.render_markdown();
        assert!(!output.contains("# Index"), "{output}");
        assert!(!output.contains("wide-index-mark-old"), "{output}");
        let diagnostic = deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
            .into_iter()
            .find(|diagnostic| diagnostic.code == "index-entry-anchor-stale")
            .expect("a stale passage locator must be visible before publication");
        assert!(diagnostic.message.contains("old clue"));
        assert_eq!(diagnostic.source_entity_id.as_deref(), Some("scene-one"));
        assert!(
            diagnostic
                .remediation_hint
                .unwrap()
                .contains("create or update")
        );
    }
    use std::io::Read;

    #[test]
    fn parses_markdown_semantics_with_utf8_source_ranges_without_rewriting_source() {
        let source = "# Chapter\n\nÉlodie *saw* **three** lights.\n\n> A quoted line.\n\n- first\n- second\n\nA note[^1].\n\n[^1]: source note\n\n```rust\nlet x = 1;\n```\n";
        let document = SemanticDocument::parse(source);
        assert_eq!(document.source, source);
        assert_eq!(document.to_markdown(), source);
        assert!(document.validate_ranges());
        assert_eq!(document.source_sha256, source_fingerprint(source));
        assert!(
            document
                .nodes
                .iter()
                .any(|node| matches!(node.kind, SemanticKind::Heading { level: 1 }))
        );
        assert!(
            document
                .nodes
                .iter()
                .any(|node| node.kind == SemanticKind::Emphasis)
        );
        assert!(
            document
                .nodes
                .iter()
                .any(|node| node.kind == SemanticKind::Strong)
        );
        assert!(
            document
                .nodes
                .iter()
                .any(|node| node.kind == SemanticKind::BlockQuote)
        );
        assert!(
            document
                .nodes
                .iter()
                .any(|node| matches!(node.kind, SemanticKind::List { .. }))
        );
        assert!(
            document
                .nodes
                .iter()
                .any(|node| matches!(node.kind, SemanticKind::FootnoteDefinition { .. }))
        );
        assert!(
            document
                .nodes
                .iter()
                .any(|node| matches!(node.kind, SemanticKind::CodeBlock { .. }))
        );
        for node in &document.nodes {
            assert!(source.is_char_boundary(node.source.start));
            assert!(source.is_char_boundary(node.source.end));
        }
    }

    #[test]
    fn semantic_find_filter_matches_only_text_inside_requested_formatting() {
        let source = "Plain Élodie; **bold Élodie**; *italic Élodie*; [under Élodie]{.underline}; ~~struck Élodie~~.";
        let all_matches = source
            .match_indices("Élodie")
            .map(|(start, value)| start..start + value.len())
            .collect::<Vec<_>>();
        let document = SemanticDocument::parse(source);

        let bold = document.filter_matches_by_format(&all_matches, InlineFormatting::Bold);
        let italic = document.filter_matches_by_format(&all_matches, InlineFormatting::Italic);
        let underline =
            document.filter_matches_by_format(&all_matches, InlineFormatting::Underline);
        let strike =
            document.filter_matches_by_format(&all_matches, InlineFormatting::Strikethrough);

        assert_eq!(bold.len(), 1);
        assert_eq!(italic.len(), 1);
        assert_eq!(underline.len(), 1);
        assert_eq!(strike.len(), 1);
        assert!(bold[0].start > all_matches[0].start);
        assert_ne!(bold, italic);
        assert_ne!(underline, strike);
    }

    #[test]
    fn formatting_only_ranges_return_visible_text_without_markdown_delimiters() {
        let document = SemanticDocument::parse("plain **bold Élodie** and *italic text*.");
        let bold = document.ranges_with_format(InlineFormatting::Bold);
        let italic = document.ranges_with_format(InlineFormatting::Italic);
        assert_eq!(bold.len(), 1);
        assert_eq!(&document.source[bold[0].clone()], "bold Élodie");
        assert_eq!(italic.len(), 1);
        assert_eq!(&document.source[italic[0].clone()], "italic text");
    }

    #[test]
    fn rendered_projection_hides_supported_delimiters_and_maps_unicode_graphemes() {
        let source = "# Title\n\nA *small* **bold** [link](https://example.test) — Élodie 👩‍🚀.\n";
        let document = SemanticDocument::parse(source);
        let projection = document.rendered_projection();

        assert_eq!(projection.text, "Title\n\nA small bold link — Élodie 👩‍🚀.");
        assert_eq!(projection.source_len, source.len());
        assert!(projection.graphemes.iter().all(|item| {
            projection.text.is_char_boundary(item.display.start)
                && projection.text.is_char_boundary(item.display.end)
                && source.is_char_boundary(item.source.start)
                && source.is_char_boundary(item.source.end)
        }));

        let bold_offset = projection.text.find("bold").unwrap();
        let bold = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == bold_offset)
            .unwrap();
        assert!(bold.style.bold);
        assert_eq!(&source[bold.source.start..bold.source.end], "b");

        let italic_offset = projection.text.find("small").unwrap();
        let italic = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == italic_offset)
            .unwrap();
        assert!(italic.style.italic);

        let heading = projection.graphemes.first().unwrap();
        assert_eq!(heading.style.heading_level, Some(1));

        let emoji = projection.text.find("👩‍🚀").unwrap();
        let emoji_source = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == emoji)
            .unwrap();
        assert_eq!(
            &source[emoji_source.source.start..emoji_source.source.end],
            "👩‍🚀"
        );
        assert_eq!(
            projection.display_to_source(emoji, ProjectionBias::Before),
            Some(emoji_source.source.start)
        );
        assert_eq!(
            projection.source_to_display(emoji_source.source.start, ProjectionBias::After),
            Some(emoji)
        );
        assert!(
            projection
                .display_to_source(emoji + 1, ProjectionBias::Before)
                .is_none()
        );
        assert!(
            projection
                .source_to_display(emoji_source.source.start + 1, ProjectionBias::Before)
                .is_none()
        );
        assert_eq!(
            projection.display_to_source(projection.text.len(), ProjectionBias::Before),
            Some(source.find(".\n").unwrap() + 1)
        );
        assert_eq!(
            projection.display_to_source(projection.text.len(), ProjectionBias::After),
            Some(source.len())
        );
    }

    #[test]
    fn editable_projection_preserves_authored_trailing_line_breaks_and_cursor_mapping() {
        for source in ["", "\n", "\n\n", "prose\n", "prose\n\n", "**bold**\n\n"] {
            let projection = SemanticDocument::parse(source).editable_projection();
            let trailing = source
                .bytes()
                .rev()
                .take_while(|byte| *byte == b'\n')
                .count();
            assert_eq!(
                projection
                    .text
                    .bytes()
                    .rev()
                    .take_while(|byte| *byte == b'\n')
                    .count(),
                trailing,
                "{source:?}"
            );
            for offset in source.len() - trailing..=source.len() {
                let display = projection
                    .source_to_display(offset, ProjectionBias::After)
                    .unwrap();
                assert_eq!(
                    projection.display_to_source(display, ProjectionBias::Before),
                    Some(offset),
                    "{source:?} at {offset}"
                );
            }
        }
    }

    #[test]
    fn editable_projection_maps_every_authored_empty_line() {
        for source in [
            "\n\n**one**\n\n\n\n*two*\n\n",
            "a\n\nb",
            "a\n\n\nb",
            "é\n\n🙂\n",
        ] {
            let projection = SemanticDocument::parse(source).editable_projection();
            let expected = source.replace("**", "").replace('*', "");
            assert_eq!(projection.text, expected, "{source:?}");
            for (offset, _) in source.match_indices('\n') {
                let display = projection
                    .source_to_display(offset, ProjectionBias::After)
                    .unwrap();
                assert_eq!(
                    projection.display_to_source(display, ProjectionBias::Before),
                    Some(offset),
                    "{source:?} at {offset}"
                );
                if offset + 1 == source.len() || source.as_bytes()[offset + 1] == b'\n' {
                    let display = projection
                        .source_to_display(offset + 1, ProjectionBias::After)
                        .unwrap();
                    assert_eq!(
                        projection.display_to_source(display, ProjectionBias::Before),
                        Some(offset + 1),
                        "{source:?} after {offset}"
                    );
                }
            }
        }
    }

    #[test]
    fn rendered_projection_preserves_authored_line_breaks_for_editor_navigation() {
        let source = "First thought\nSecond **thought**";
        let projection = SemanticDocument::parse(source).rendered_projection();

        assert_eq!(projection.text, "First thought\nSecond thought");
        let second = projection.text.find("Second").unwrap();
        let source_offset = projection
            .display_to_source(second, ProjectionBias::Before)
            .unwrap();
        assert_eq!(&source[source_offset..source_offset + 6], "Second");
    }

    #[test]
    fn rendered_projection_hides_pandoc_underline_spans_and_preserves_source_ranges() {
        let source = "Before [**Élodie\u{301} and Sam**]{.underline} after [second]{.underline}.";
        let projection = SemanticDocument::parse(source).rendered_projection();
        assert_eq!(
            projection.text,
            "Before Élodie\u{301} and Sam after second."
        );
        assert_eq!(projection.source_len, source.len());
        let document = SemanticDocument::parse(source);
        assert!(document.validate_ranges());
        let underline = document
            .nodes
            .iter()
            .find(|node| node.kind == SemanticKind::Underline)
            .unwrap();
        assert_eq!(
            &source[underline.source.start..underline.source.end],
            "[**Élodie\u{301} and Sam**]{.underline}"
        );

        let start = projection.text.find("Élodie").unwrap();
        let lead = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == start)
            .unwrap();
        assert!(lead.style.bold);
        assert!(lead.style.underline);
        assert_eq!(&source[lead.source.start..lead.source.end], "É");

        let after = projection.text.find("after").unwrap();
        let outside = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == after)
            .unwrap();
        assert!(!outside.style.underline);
        assert_eq!(&source[outside.source.start..outside.source.end], "a");
        assert!(projection.graphemes.iter().all(|item| {
            source.is_char_boundary(item.source.start) && source.is_char_boundary(item.source.end)
        }));
    }

    #[test]
    fn underline_projection_does_not_rewrite_literals_inside_code_or_escaped_markers() {
        let source = "`[literal]{.underline}` and \\[also literal\\] and [real]{.underline}.";
        let projected = ProjectionMarkdown::from_source(source);
        assert!(projected.markdown.contains("`[literal]{.underline}`"));
        assert!(projected.markdown.contains("\\[also literal\\]"));
        assert!(projected.markdown.ends_with("~~real~~."));
        assert_eq!(projected.underline_markers.len(), 1);
    }

    #[test]
    fn rendered_projection_preserves_unsupported_syntax_and_exact_source_mapping() {
        for source in [
            "An &amp; entity and \\*escaped stars\\*.\n",
            "| Name | Value |\n| --- | --- |\n| Ada | 42 |\n",
            "1. first\n2. second\n",
        ] {
            let projection = SemanticDocument::parse(source).rendered_projection();
            assert_eq!(projection.mode, ProjectionMode::Rendered);
            assert_eq!(projection.text, source);
            assert!(projection.graphemes.iter().all(|item| {
                source[item.source.start..item.source.end]
                    == projection.text[item.display.start..item.display.end]
            }));
        }

        let source = "Before ![alt text](attachments/figure.png) after\n";
        let projection = SemanticDocument::parse(source).rendered_projection();
        assert_eq!(projection.text, "Before [Image: alt text] after\n");
        assert!(!projection.text.contains("attachments/"));
        let placeholder_start = projection.text.find("[Image:").unwrap();
        let placeholder_end = placeholder_start + "[Image: alt text]".len();
        assert_eq!(
            projection.display_to_source(placeholder_start, ProjectionBias::Before),
            Some(source.find("![").unwrap())
        );
        assert_eq!(
            projection.display_to_source(placeholder_end, ProjectionBias::Before),
            Some(source.find(")").unwrap() + 1),
            "selecting the complete placeholder maps to the complete semantic image"
        );
        for item in projection.graphemes.iter().filter(|item| {
            item.display.start >= projection.text.find("alt text").unwrap()
                && item.display.end <= projection.text.find("alt text").unwrap() + 8
        }) {
            assert!(
                source[item.source.start..item.source.end]
                    == projection.text[item.display.start..item.display.end]
            );
        }
    }

    #[test]
    fn rendered_projection_preserves_leading_tab_indentation() {
        let source = "\tINDENTED-PROSE remains indented.\n\nA **bold** line.";
        let projection = SemanticDocument::parse(source).editable_projection();

        assert_eq!(projection.mode, ProjectionMode::Rendered);
        assert_eq!(
            projection.text,
            "\tINDENTED-PROSE remains indented.\n\nA bold line."
        );
        assert!(projection.graphemes.iter().all(|item| {
            source[item.source.start..item.source.end]
                == projection.text[item.display.start..item.display.end]
        }));
        let bold = projection.text.find("bold").unwrap();
        assert!(
            projection
                .graphemes
                .iter()
                .find(|item| item.display.start == bold)
                .unwrap()
                .style
                .bold
        );
    }

    #[test]
    fn inline_formatting_remains_rendered_when_other_source_syntax_requires_fallback() {
        let source = "An &amp; entity, **bold**, and *italic*.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |\n";
        let projection = SemanticDocument::parse(source).rendered_projection();

        assert_eq!(projection.mode, ProjectionMode::Rendered);
        assert_eq!(
            projection.text,
            "An &amp; entity, bold, and italic.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |\n"
        );
        assert!(!projection.text.contains("**"));
        assert!(!projection.text.contains("*italic*"));
        let bold = projection.text.find("bold").unwrap();
        let bold_grapheme = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == bold)
            .unwrap();
        assert!(bold_grapheme.style.bold);
        let italic = projection.text.find("italic").unwrap();
        let italic_grapheme = projection
            .graphemes
            .iter()
            .find(|item| item.display.start == italic)
            .unwrap();
        assert!(italic_grapheme.style.italic);
        assert!(projection.graphemes.iter().all(|item| {
            source.is_char_boundary(item.source.start) && source.is_char_boundary(item.source.end)
        }));
    }

    #[test]
    fn active_inline_html_formatting_is_hidden_and_styled_with_fallback_content() {
        for source in [
            "<strong>ALPHA</strong><strong>BRAVO<em>COMBO</em></strong><em>CHARLIE</em>plain",
            "<strong>ALPHA</strong><strong>BRAVO<em>COMBO</em></strong><em>CHARLIE</em>plain\n\n| A | B |\n|---|---|\n| 1 | 2 |",
        ] {
            let projection = SemanticDocument::parse(source).rendered_projection();
            assert!(
                projection.text.starts_with("ALPHABRAVOCOMBOCHARLIEplain"),
                "{:?} => {:?}",
                source,
                projection.text
            );
            let style = |word: &str| {
                let offset = projection.text.find(word).unwrap();
                projection
                    .graphemes
                    .iter()
                    .find(|item| item.display.start == offset)
                    .unwrap()
                    .style
            };
            assert!(style("ALPHA").bold);
            assert!(style("BRAVO").bold);
            assert!(style("COMBO").bold && style("COMBO").italic);
            assert!(!style("CHARLIE").bold && style("CHARLIE").italic);
            assert!(!style("plain").bold && !style("plain").italic);
        }
    }

    #[test]
    fn rendered_projection_maps_inline_code_without_exposing_delimiters() {
        let source = "Use `let answer = 42;` in the example.\n";
        let projection = SemanticDocument::parse(source).rendered_projection();
        assert_eq!(projection.mode, ProjectionMode::Rendered);
        assert!(projection.text.contains("let answer = 42;"));
        assert!(!projection.text.contains("`let answer = 42;`"));
        assert!(projection.graphemes.iter().any(|item| item.style.code));
        for item in &projection.graphemes {
            assert!(source.is_char_boundary(item.source.start));
            assert!(source.is_char_boundary(item.source.end));
        }
    }

    #[test]
    fn semantic_projection_covers_the_declared_markdown_subset_deterministically() {
        let source = "# Heading\n\nPlain [link](https://example.test \"title\") and ![alt](figure.png) with `code` and ~~deleted~~.\n\n- [x] checked\n- [ ] pending\n\n> quoted\n\nA hard break.  \nNext line.\n\n| Name | Value |\n| --- | --- |\n| Élodie | 2 |\n\n---\n\n[^note]: note text\n\n<aside>raw HTML</aside>\n";
        let first = SemanticDocument::parse(source);
        let second = SemanticDocument::parse(source);
        assert_eq!(first, second);
        assert_eq!(first.to_markdown(), source);
        assert!(first.validate_ranges());

        let has = |predicate: fn(&SemanticKind) -> bool| {
            first.nodes.iter().any(|node| predicate(&node.kind))
        };
        assert!(has(|kind| matches!(
            kind,
            SemanticKind::Heading { level: 1 }
        )));
        assert!(has(|kind| matches!(kind, SemanticKind::Paragraph)));
        assert!(has(|kind| matches!(kind, SemanticKind::Link { .. })));
        assert!(has(|kind| matches!(kind, SemanticKind::Image { .. })));
        assert!(has(|kind| matches!(kind, SemanticKind::InlineCode { .. })));
        assert!(has(|kind| matches!(kind, SemanticKind::Strikethrough)));
        assert!(has(|kind| matches!(
            kind,
            SemanticKind::TaskListMarker { checked: true }
        )));
        assert!(has(|kind| matches!(
            kind,
            SemanticKind::TaskListMarker { checked: false }
        )));
        assert!(has(|kind| matches!(kind, SemanticKind::BlockQuote)));
        assert!(has(|kind| matches!(kind, SemanticKind::HardBreak)));
        assert!(has(|kind| matches!(kind, SemanticKind::Table)));
        assert!(has(|kind| matches!(kind, SemanticKind::TableCell)));
        assert!(has(|kind| matches!(kind, SemanticKind::Rule)));
        assert!(has(|kind| matches!(
            kind,
            SemanticKind::FootnoteDefinition { .. }
        )));
        assert!(has(|kind| matches!(kind, SemanticKind::Html { .. })));
        assert!(first.nodes.iter().all(|node| {
            source.is_char_boundary(node.source.start)
                && source.is_char_boundary(node.source.end)
                && node.parent.is_none_or(|parent| parent < first.nodes.len())
        }));
    }

    #[test]
    fn compile_ir_is_ordered_renderer_neutral_and_maps_unicode_source_segments() {
        let text = "Mara — then left.";
        let mut ir = CompileIr::new("Novel");
        ir.push_group(CompileGroup {
            id: "section-1".into(),
            parent_id: None,
            kind: StructuralKind::Section,
            title: "Part One".into(),
        });
        ir.push_group(CompileGroup {
            id: "chapter-1".into(),
            parent_id: Some("section-1".into()),
            kind: StructuralKind::Chapter,
            title: "Chapter One".into(),
        });
        ir.push(CompileUnit {
            id: "scene-1".into(),
            parent_id: Some("chapter-1".into()),
            kind: ContentUnitKind::Scene,
            title: "Chapter One".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-1", text)],
        });
        // This test verifies ordered rendering of all structural heading
        // types, independent of the author-facing profile defaults.
        ir.presentation.include_section_titles = true;
        ir.presentation.include_scene_titles = true;
        let (markdown, map) = ir.render_markdown();
        assert_eq!(
            markdown,
            "# Part One\n\n## Chapter One\n\n### Chapter One\n\nMara — then left.\n\n"
        );
        assert_eq!(&markdown[map[0].output.start..map[0].output.end], text);
        assert_eq!(map[0].source.end, text.len());
        let json = serde_json::to_vec(&ir).unwrap();
        assert_eq!(serde_json::from_slice::<CompileIr>(&json).unwrap(), ir);
        assert!(ir.validate());
    }

    #[test]
    fn compile_presentation_suppresses_container_and_scene_titles_and_numbers_chapters() {
        let mut ir = CompileIr::new("Novel");
        ir.push_group(CompileGroup {
            id: "part".into(),
            parent_id: None,
            kind: StructuralKind::Section,
            title: "Internal Part Container".into(),
        });
        for (chapter_id, binder_title, scene_id, scene_title, text) in [
            ("chapter-a", "...", "scene-a", "Event 1", "Mara entered."),
            ("chapter-a", "...", "scene-b", "Event 2", "The door closed."),
            ("chapter-b", "...", "scene-c", "Event 3", "Morning came."),
        ] {
            if !ir.groups.iter().any(|group| group.id == chapter_id) {
                ir.push_group(CompileGroup {
                    id: chapter_id.into(),
                    parent_id: Some("part".into()),
                    kind: StructuralKind::Chapter,
                    title: binder_title.into(),
                });
            }
            ir.push(CompileUnit {
                id: scene_id.into(),
                parent_id: Some(chapter_id.into()),
                kind: ContentUnitKind::Scene,
                title: scene_title.into(),
                language_code: None,
                segments: vec![CompileSegment::new(scene_id, text)],
            });
        }
        ir.presentation.include_section_titles = false;
        ir.presentation.include_scene_titles = false;
        ir.presentation.chapter_title_template = Some("Chapter {number}".into());
        ir.presentation.scene_separator = Some("* * *".into());

        let (compiled, _) = ir.render_markdown();
        assert!(ir.validate());
        assert!(!compiled.contains("Internal Part Container"));
        assert!(!compiled.contains("..."));
        assert!(!compiled.contains("Event 1"));
        assert!(!compiled.contains("Event 2"));
        assert!(!compiled.contains("Event 3"));
        assert!(compiled.contains("## Chapter 1\n\nMara entered.\n\n* * *\n\nThe door closed."));
        assert!(compiled.contains("## Chapter 2\n\nMorning came."));
        assert!(!compiled.contains("Chapter 3"));
    }

    #[test]
    fn compile_heading_and_toc_visibility_are_independent_per_structural_item() {
        let mut ir = CompileIr::new("Novel");
        ir.push_group(CompileGroup {
            id: "legacy-manuscript-group".into(),
            parent_id: None,
            kind: StructuralKind::Group,
            title: "Manuscript".into(),
        });
        ir.push_group(CompileGroup {
            id: "section".into(),
            parent_id: Some("legacy-manuscript-group".into()),
            kind: StructuralKind::Section,
            title: "Part One".into(),
        });
        ir.push_group(CompileGroup {
            id: "chapter".into(),
            parent_id: Some("section".into()),
            kind: StructuralKind::Chapter,
            title: "The Arrival".into(),
        });
        ir.push(CompileUnit {
            id: "scene-visible".into(),
            parent_id: Some("chapter".into()),
            kind: ContentUnitKind::Scene,
            title: "At the Station".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-visible", "Thomas waited.")],
        });
        ir.push(CompileUnit {
            id: "scene-hidden".into(),
            parent_id: Some("chapter".into()),
            kind: ContentUnitKind::Scene,
            title: "The Informant".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-hidden", "No one came.")],
        });
        ir.push(CompileUnit {
            id: "title-page".into(),
            parent_id: Some("legacy-manuscript-group".into()),
            kind: ContentUnitKind::FrontMatter,
            title: "Title Page".into(),
            language_code: None,
            segments: vec![CompileSegment::new("title-page", "A novel by the author.")],
        });
        ir.presentation.include_section_titles = false;
        ir.presentation.include_chapter_titles = true;
        ir.presentation.include_scene_titles = false;
        ir.presentation.include_group_titles = false;
        ir.presentation.include_matter_titles = false;
        ir.presentation.include_table_of_contents = true;
        ir.presentation
            .heading_overrides
            .insert("group:section".into(), HeadingVisibility::Hide);
        ir.presentation
            .toc_overrides
            .insert("group:section".into(), true);
        ir.presentation
            .heading_overrides
            .insert("unit:scene-visible".into(), HeadingVisibility::Show);
        ir.presentation
            .toc_overrides
            .insert("unit:scene-visible".into(), false);
        ir.presentation
            .heading_overrides
            .insert("unit:scene-hidden".into(), HeadingVisibility::Hide);
        ir.presentation
            .toc_overrides
            .insert("unit:scene-hidden".into(), true);

        let (compiled, _) = ir.render_markdown();
        assert!(compiled.contains("# Contents"));
        assert!(compiled.contains(&format!(
            "- [Part One](#{})",
            compile_heading_id("group", "section")
        )));
        assert!(compiled.contains(&format!(
            "- [The Arrival](#{})",
            compile_heading_id("group", "chapter")
        )));
        assert!(!compiled.contains("At the Station](#"));
        assert!(compiled.contains(&format!(
            "The Informant](#{})",
            compile_heading_id("unit", "scene-hidden")
        )));
        assert!(!compiled.contains("# Part One"));
        assert!(!compiled.contains("# Manuscript\n"));
        assert!(!compiled.contains("### Title Page\n"));
        assert!(compiled.contains("A novel by the author."));
        assert!(compiled.contains("## The Arrival"));
        assert!(compiled.contains("### At the Station"));
        assert!(!compiled.contains("The Informant\n"));
        assert!(compiled.contains("Thomas waited."));
        assert!(compiled.contains("No one came."));
        assert!(compiled.contains(&format!(
            "[]{{#{}}}",
            compile_heading_id("group", "section")
        )));
        assert!(compiled.contains(&format!(
            "[]{{#{}}}",
            compile_heading_id("unit", "scene-hidden")
        )));
        assert!(ir.validate());
    }

    #[test]
    fn default_publication_hides_section_and_scene_headings_but_keeps_chapters_and_prose() {
        let mut ir = CompileIr::new("Novel");
        ir.push_group(CompileGroup {
            id: "section".into(),
            parent_id: None,
            kind: StructuralKind::Section,
            title: "Part One".into(),
        });
        ir.push_group(CompileGroup {
            id: "chapter".into(),
            parent_id: Some("section".into()),
            kind: StructuralKind::Chapter,
            title: "The Arrival".into(),
        });
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: Some("chapter".into()),
            kind: ContentUnitKind::Scene,
            title: "At the Station".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene", "Thomas waited.")],
        });

        let (compiled, _) = ir.render_markdown();

        assert!(!ir.presentation.include_section_titles);
        assert!(ir.presentation.include_chapter_titles);
        assert!(!ir.presentation.include_scene_titles);
        assert!(!compiled.contains("Part One"), "{compiled}");
        assert!(compiled.contains("## The Arrival"), "{compiled}");
        assert!(!compiled.contains("At the Station"), "{compiled}");
        assert!(compiled.contains("Thomas waited."), "{compiled}");
    }

    #[test]
    fn recursive_scene_children_keep_hierarchical_table_of_contents_depth() {
        let mut ir = CompileIr::new("Novel");
        ir.push_group(CompileGroup {
            id: "chapter".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "Chapter One".into(),
        });
        ir.push(CompileUnit {
            id: "parent-scene".into(),
            parent_id: Some("chapter".into()),
            kind: ContentUnitKind::Scene,
            title: "Parent Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("parent-scene", "Parent prose.")],
        });
        ir.push_group(CompileGroup {
            id: "nested-section".into(),
            parent_id: Some("parent-scene".into()),
            kind: StructuralKind::Section,
            title: "Nested Section".into(),
        });
        ir.push(CompileUnit {
            id: "child-scene".into(),
            parent_id: Some("nested-section".into()),
            kind: ContentUnitKind::Scene,
            title: "Child Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("child-scene", "Child prose.")],
        });
        ir.presentation.include_table_of_contents = true;

        let (compiled, _) = ir.render_markdown();
        let contents = compiled
            .split("# Contents\n\n")
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap();
        assert!(contents.contains("- [Chapter One]"), "{contents}");
        assert!(contents.contains("  - [Parent Scene]"), "{contents}");
        assert!(contents.contains("    - [Nested Section]"), "{contents}");
        assert!(contents.contains("      - [Child Scene]"), "{contents}");
    }

    #[test]
    fn semantic_index_is_generated_alphabetically_with_stable_scene_links() {
        let mut ir = CompileIr::new("Novel");
        ir.push(CompileUnit {
            id: "scene-z".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The Harbour".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-z", "A compass turned.")],
        });
        ir.push(CompileUnit {
            id: "scene-a".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The Map Room".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-a", "She unfolded a map.")],
        });
        ir.index_entries = vec![
            CompileIndexEntry {
                id: "two".into(),
                scene_id: "scene-a".into(),
                start_byte: 15,
                stale: false,
                term: "Maps".into(),
                subentry: None,
                sort_as: None,
                see: None,
                see_also: None,
            },
            CompileIndexEntry {
                id: "three".into(),
                scene_id: "scene-z".into(),
                start_byte: 2,
                stale: false,
                term: "Maps".into(),
                subentry: None,
                sort_as: None,
                see: None,
                see_also: None,
            },
            CompileIndexEntry {
                id: "one".into(),
                scene_id: "scene-z".into(),
                start_byte: 2,
                stale: false,
                term: "Navigation".into(),
                subentry: Some("Compass".into()),
                sort_as: None,
                see: None,
                see_also: Some("Maps".into()),
            },
        ];
        let (output, _) = ir.render_markdown();
        let maps = output.find("- Maps —").unwrap();
        let navigation = output.find("- Navigation — Compass").unwrap();
        assert!(maps < navigation, "{output}");
        assert_eq!(
            output
                .lines()
                .filter(|line| line.starts_with("- Maps —"))
                .count(),
            1,
            "repeated subject marks should group into one generated row: {output}"
        );
        assert!(output.contains(&format!(
            "[The Map Room](#{})",
            compile_heading_id("index", "two")
        )));
        assert!(output.contains(&format!(
            "<span id=\"{}\"></span>map.",
            compile_heading_id("index", "two")
        )));
        assert!(output.contains(&format!("[]{{#{}}}", compile_heading_id("unit", "scene-a"))));
        assert!(output.contains("(see also Maps)"));
        assert!(!output.contains("index-entry"));
    }

    #[test]
    fn semantic_index_order_uses_the_book_language_collation() {
        fn generated_order(language: &str) -> Vec<String> {
            let mut ir = CompileIr::new("Novel");
            ir.language_code = Some(language.into());
            ir.push(CompileUnit {
                id: "scene-index".into(),
                parent_id: None,
                kind: ContentUnitKind::Scene,
                title: "Index source".into(),
                language_code: None,
                segments: vec![CompileSegment::new("scene-index", "Index source prose.")],
            });
            ir.index_entries = ["Apple", "Zulu", "Ångström"]
                .into_iter()
                .enumerate()
                .map(|(index, term)| CompileIndexEntry {
                    id: format!("entry-{index}"),
                    scene_id: "scene-index".into(),
                    start_byte: 0,
                    stale: false,
                    term: term.into(),
                    subentry: None,
                    sort_as: None,
                    see: None,
                    see_also: None,
                })
                .collect();
            ir.render_markdown()
                .0
                .lines()
                .filter(|line| line.starts_with("- "))
                .map(|line| {
                    line.split(" — ")
                        .next()
                        .unwrap()
                        .trim_start_matches("- ")
                        .to_owned()
                })
                .collect()
        }

        assert_eq!(generated_order("en-GB"), ["Ångström", "Apple", "Zulu"]);
        assert_eq!(generated_order("sv-SE"), ["Apple", "Zulu", "Ångström"]);
    }

    #[test]
    fn generated_index_links_to_the_marked_passage_in_html_and_epub() {
        if Command::new("pandoc").arg("--version").output().is_err() {
            eprintln!("skipping semantic index output test: pandoc is unavailable");
            return;
        }
        let mut ir = CompileIr::new("Passage index test");
        ir.push(CompileUnit {
            id: "scene-one".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Arrival".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "scene-one",
                "She studied the compass, then hid it again.",
            )],
        });
        let marked = "compass";
        let start_byte = "She studied the ".len() as u64;
        ir.index_entries.push(CompileIndexEntry {
            id: "mark-compass".into(),
            scene_id: "scene-one".into(),
            start_byte,
            stale: false,
            term: "Compass! 100%".into(),
            subentry: None,
            sort_as: None,
            see: None,
            see_also: Some("Maps".into()),
        });
        let (_, source_map) = ir.render_markdown();
        assert_eq!(source_map.len(), 3);
        assert_eq!(
            source_map[0].source,
            SourceRange {
                start: 0,
                end: start_byte as usize
            }
        );
        assert_eq!(
            source_map[1].source,
            SourceRange {
                start: start_byte as usize,
                end: start_byte as usize
            }
        );
        assert_eq!(source_map[2].source.start, start_byte as usize);
        let anchor = compile_heading_id("index", "mark-compass");
        let renderer = PandocRenderer::default();
        let html = renderer.render(&ir, CompileFormat::Html, None).unwrap();
        let html = String::from_utf8(html.bytes).unwrap();
        assert!(html.contains(&format!("href=\"#{anchor}\"")), "{html}");
        let marked_occurrence = html.find(&format!("id=\"{anchor}\"")).unwrap();
        let prose_occurrence = html.find(marked).unwrap();
        assert!(marked_occurrence < prose_occurrence, "{html}");

        let epub = renderer.render(&ir, CompileFormat::Epub, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(epub.bytes)).unwrap();
        let (mut has_link, mut has_target) = (false, false);
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).unwrap();
            if !entry.name().ends_with(".xhtml") {
                continue;
            }
            let mut body = String::new();
            entry.read_to_string(&mut body).unwrap();
            has_link |= body.contains(&format!("#{anchor}\""));
            has_target |= body.contains(&format!("id=\"{anchor}\""));
        }
        assert!(has_link, "EPUB index omitted the passage link");
        assert!(has_target, "EPUB omitted the marked passage destination");

        let docx = renderer.render(&ir, CompileFormat::Docx, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(docx.bytes)).unwrap();
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        let linked_anchor = document
            .split("<w:hyperlink w:anchor=\"")
            .nth(1)
            .and_then(|value| value.split('\"').next())
            .expect("DOCX should link the generated index entry");
        assert!(
            document.contains(&format!("w:name=\"{linked_anchor}\"")),
            "DOCX index hyperlink should target the marked passage bookmark: {document}"
        );

        if Command::new("lualatex").arg("--version").output().is_ok()
            && Command::new("makeindex").arg("--version").output().is_ok()
        {
            let latex = renderer.render(&ir, CompileFormat::Latex, None).unwrap();
            let latex = String::from_utf8(latex.bytes).unwrap();
            assert!(latex.contains("\\usepackage{makeidx}"), "{latex}");
            assert!(latex.contains("\\makeindex"), "{latex}");
            assert!(
                latex.contains("\\index{Compass\"! 100\\%@Compass\"! 100\\% (see also Maps)}"),
                "{latex}"
            );
            assert!(latex.contains("\\printindex"), "{latex}");
            assert!(
                !latex.contains("- Compass —"),
                "print index kept scene-list output: {latex}"
            );

            if Command::new("pdftotext").arg("-v").output().is_ok() {
                let pdf = renderer.render(&ir, CompileFormat::Pdf, None).unwrap();
                let directory = tempfile::tempdir().unwrap();
                let path = directory.path().join("passage-index.pdf");
                std::fs::write(&path, pdf.bytes).unwrap();
                let extracted = Command::new("pdftotext")
                    .arg("-layout")
                    .arg(&path)
                    .arg("-")
                    .output()
                    .unwrap();
                assert!(extracted.status.success());
                let text = String::from_utf8_lossy(&extracted.stdout);
                let display_term = "Compass! 100% (see also Maps)";
                assert!(
                    text.contains(display_term),
                    "PDF omitted the generated index term or See Also annotation: {text}"
                );
                let index_term = text
                    .rfind(display_term)
                    .map(|position| &text[position + display_term.len()..])
                    .expect("PDF index term is present");
                assert_eq!(
                    index_term
                        .split_whitespace()
                        .find(|token| !token.trim_matches(',').is_empty())
                        .map(|token| token.trim_matches(',')),
                    Some("1"),
                    "PDF index omitted the marked passage's page locator: {text}"
                );
            }
        }
    }

    #[test]
    fn generated_cross_references_keep_stable_links_in_html_epub_and_docx() {
        if Command::new("pandoc").arg("--version").output().is_err() {
            eprintln!("skipping generated cross-reference format test: pandoc is unavailable");
            return;
        }
        let mut ir = CompileIr::new("Cross-reference test");
        for (id, title, prose) in [
            ("scene-source", "The clue", "A clue points ahead."),
            ("scene-target", "The answer", "The answer is here."),
        ] {
            ir.push(CompileUnit {
                id: id.into(),
                parent_id: None,
                kind: ContentUnitKind::Scene,
                title: title.into(),
                language_code: None,
                segments: vec![CompileSegment::new(id, prose)],
            });
        }
        ir.cross_references.push(CompileCrossReference {
            id: "link-1".into(),
            source_scene_id: "scene-source".into(),
            target_scene_id: "scene-target".into(),
            target_group_id: None,
            label: "Read the answer".into(),
            source_anchor_id: Some("source-passage".into()),
            source_anchor_start_byte: Some(2),
            source_anchor_quote: Some("clue".into()),
            source_anchor_stale: false,
            target_anchor_id: Some("target-passage".into()),
            target_anchor_start_byte: Some(4),
            target_anchor_quote: Some("answer".into()),
            target_anchor_stale: false,
        });
        let anchor = compile_heading_id("unit", "scene-target");
        let source_anchor = compile_heading_id("xref", "source-passage");
        let target_anchor = compile_heading_id("xref-target", "target-passage");
        let renderer = PandocRenderer::default();

        let html = renderer.render(&ir, CompileFormat::Html, None).unwrap();
        let html = String::from_utf8(html.bytes).unwrap();
        assert!(html.contains(&format!("id=\"{anchor}\"")), "{html}");
        assert!(
            html.contains(&format!("id=\"{source_anchor}\"")),
            "compiled source passage has no stable cross-reference destination: {html}"
        );
        assert!(
            html.contains(&format!("href=\"#{source_anchor}\"")) && html.contains(">clue</a>"),
            "generated cross-reference did not link back to the marked source passage: {html}"
        );
        assert!(
            html.contains(&format!("id=\"{target_anchor}\"")),
            "compiled target passage has no stable cross-reference destination: {html}"
        );
        assert!(
            html.contains(&format!("href=\"#{target_anchor}\"")),
            "generated cross-reference did not link to the marked target passage: {html}"
        );

        let epub = renderer.render(&ir, CompileFormat::Epub, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(epub.bytes)).unwrap();
        let epub_has_reference = (0..archive.len()).any(|index| {
            let mut entry = archive.by_index(index).unwrap();
            if !entry.name().ends_with(".xhtml") {
                return false;
            }
            let mut body = String::new();
            entry.read_to_string(&mut body).unwrap();
            body.contains(&format!("#{target_anchor}\""))
        });
        assert!(epub_has_reference, "EPUB omitted the generated target link");

        let docx = renderer.render(&ir, CompileFormat::Docx, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(docx.bytes)).unwrap();
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        let linked_anchor = document
            .split("<w:hyperlink w:anchor=\"")
            .nth(1)
            .and_then(|value| value.split('"').next())
            .expect("DOCX should contain a generated hyperlink anchor");
        assert!(
            document.contains(&format!("w:name=\"{linked_anchor}\"")),
            "DOCX hyperlink must target the generated Scene bookmark: {document}"
        );
        let linked_target_anchor = document
            .split("<w:hyperlink w:anchor=\"")
            .nth(2)
            .and_then(|value| value.split('"').next())
            .expect("DOCX should contain a destination-passage hyperlink");
        assert!(
            document.contains(&format!("w:name=\"{linked_target_anchor}\"")),
            "DOCX target-passage hyperlink must resolve to a generated bookmark: {document}"
        );
        assert!(document.contains("The answer"), "{document}");

        if Command::new("lualatex").arg("--version").output().is_ok()
            && Command::new("pdftohtml").arg("-h").output().is_ok()
        {
            let pdf = renderer.render(&ir, CompileFormat::Pdf, None).unwrap();
            let directory = tempfile::tempdir().unwrap();
            let pdf_path = directory.path().join("cross-reference.pdf");
            let xml_path = directory.path().join("cross-reference.xml");
            std::fs::write(&pdf_path, pdf.bytes).unwrap();
            let converted = Command::new("pdftohtml")
                .arg("-q")
                .arg("-xml")
                .arg("-i")
                .arg(&pdf_path)
                .arg(&xml_path)
                .output()
                .unwrap();
            assert!(
                converted.status.success(),
                "pdftohtml failed: {}",
                String::from_utf8_lossy(&converted.stderr)
            );
            let xml = std::fs::read_to_string(&xml_path).unwrap();
            assert!(
                xml.contains("href=\"cross-reference.html#"),
                "PDF omitted internal links: {xml}"
            );
            assert!(
                xml.contains("Read the answer"),
                "PDF omitted the generated cross-reference label: {xml}"
            );
        }
    }

    #[test]
    fn cross_reference_to_structural_heading_uses_stable_group_identity() {
        let mut ir = CompileIr::new("Structural reference test");
        ir.push_group(CompileGroup {
            id: "chapter-stable".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "The Quiet Chapter".into(),
        });
        ir.push(CompileUnit {
            id: "source-scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "A clue".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "source-scene",
                "The clue points forward.",
            )],
        });
        ir.push(CompileUnit {
            id: "chapter-body".into(),
            parent_id: Some("chapter-stable".into()),
            kind: ContentUnitKind::ChapterBody,
            title: "Chapter prose".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "chapter-body",
                "The chapter's prose remains.",
            )],
        });
        ir.cross_references.push(CompileCrossReference {
            id: "chapter-link".into(),
            source_scene_id: "source-scene".into(),
            target_scene_id: String::new(),
            target_group_id: Some("chapter-stable".into()),
            label: "Read the chapter".into(),
            source_anchor_id: None,
            source_anchor_start_byte: None,
            source_anchor_quote: None,
            source_anchor_stale: false,
            target_anchor_id: None,
            target_anchor_start_byte: None,
            target_anchor_quote: None,
            target_anchor_stale: false,
        });
        ir.presentation.include_chapter_titles = false;

        let rendered = ir.render_markdown().0;
        let anchor = compile_heading_id("group", "chapter-stable");
        assert!(rendered.contains(&format!("[]{{#{anchor}}}")), "{rendered}");
        assert!(
            rendered.contains(&format!("[The Quiet Chapter](#{anchor})")),
            "{rendered}"
        );
        assert!(
            rendered.contains("The chapter's prose remains."),
            "{rendered}"
        );
        assert!(
            !deterministic_diagnostics(&ir, &DiagnosticPolicy::default())
                .iter()
                .any(|diagnostic| diagnostic.code.starts_with("xref-target-"))
        );

        let mut excluded = CompileIr::new("Structural reference test");
        excluded.push_group(CompileGroup {
            id: "excluded-chapter".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "Excluded".into(),
        });
        excluded.push(CompileUnit {
            id: "source-scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "A clue".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "source-scene",
                "The clue points forward.",
            )],
        });
        excluded.cross_references.push(CompileCrossReference {
            id: "excluded-link".into(),
            source_scene_id: "source-scene".into(),
            target_scene_id: String::new(),
            target_group_id: Some("excluded-chapter".into()),
            label: "Excluded chapter".into(),
            source_anchor_id: None,
            source_anchor_start_byte: None,
            source_anchor_quote: None,
            source_anchor_stale: false,
            target_anchor_id: None,
            target_anchor_start_byte: None,
            target_anchor_quote: None,
            target_anchor_stale: false,
        });
        assert!(
            deterministic_diagnostics(&excluded, &DiagnosticPolicy::default())
                .iter()
                .any(|diagnostic| diagnostic.code == "xref-target-excluded")
        );
    }

    #[test]
    fn endnote_publication_is_rendered_in_plain_text_html_epub_docx_odt_rtf_latex_and_kindle_formats()
     {
        if Command::new("pandoc").arg("--version").output().is_err() {
            eprintln!("skipping endnote format test: pandoc is unavailable");
            return;
        }
        let mut ir = CompileIr::new("Endnote test");
        ir.presentation.endnotes = true;
        ir.push(CompileUnit {
            id: "scene-notes".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The letter".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "scene-notes",
                "The clue was a letter.[^source]\n\n[^source]: Retrieved from a private archive.",
            )],
        });
        let renderer = PandocRenderer::default();

        let plain_text = renderer
            .render(&ir, CompileFormat::PlainText, None)
            .unwrap();
        let plain_text = String::from_utf8(plain_text.bytes).unwrap();
        assert!(
            plain_text.contains("The clue was a letter.[1]"),
            "{plain_text}"
        );
        assert!(
            plain_text.contains("[1] Retrieved from a private archive."),
            "{plain_text}"
        );

        let latex = renderer.render(&ir, CompileFormat::Latex, None).unwrap();
        let latex = String::from_utf8(latex.bytes).unwrap();
        assert!(latex.contains(r"\usepackage{endnotes}"), "{latex}");
        assert!(
            latex.contains(r"\endnote{Retrieved from a private archive.}"),
            "{latex}"
        );
        assert!(latex.contains(r"\theendnotes"), "{latex}");
        assert!(!latex.contains(r"\footnote{"), "{latex}");

        let html = renderer.render(&ir, CompileFormat::Html, None).unwrap();
        let html = String::from_utf8(html.bytes).unwrap();
        assert!(html.contains("footnotes-end-of-document"), "{html}");
        assert!(html.contains("role=\"doc-endnotes\""), "{html}");
        assert!(html.contains("Retrieved from a private archive."), "{html}");

        let epub = renderer.render(&ir, CompileFormat::Epub, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(epub.bytes)).unwrap();
        let endnote_output = (0..archive.len()).any(|index| {
            let mut file = archive.by_index(index).unwrap();
            if !file.name().ends_with(".xhtml") {
                return false;
            }
            let mut body = String::new();
            file.read_to_string(&mut body).unwrap();
            body.contains("footnotes-end-of-document")
                && body.contains("Retrieved from a private archive.")
        });
        assert!(endnote_output, "EPUB has no generated endnote section");

        let docx = renderer.render(&ir, CompileFormat::Docx, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(docx.bytes)).unwrap();
        assert!(archive.by_name("word/footnotes.xml").is_err());
        let mut endnotes = String::new();
        archive
            .by_name("word/endnotes.xml")
            .unwrap()
            .read_to_string(&mut endnotes)
            .unwrap();
        assert!(endnotes.contains("<w:endnotes"), "{endnotes}");
        assert!(
            endnotes.contains("Retrieved from a private archive."),
            "{endnotes}"
        );
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        assert!(document.contains("<w:endnoteReference"), "{document}");
        assert!(!document.contains("<w:footnoteReference"), "{document}");
        let mut relationships = String::new();
        archive
            .by_name("word/_rels/document.xml.rels")
            .unwrap()
            .read_to_string(&mut relationships)
            .unwrap();
        assert!(relationships.contains("/endnotes\""), "{relationships}");
        let mut types = String::new();
        archive
            .by_name("[Content_Types].xml")
            .unwrap()
            .read_to_string(&mut types)
            .unwrap();
        assert!(types.contains("/word/endnotes.xml"), "{types}");
        assert!(types.contains("wordprocessingml.endnotes+xml"), "{types}");

        let odt = renderer.render(&ir, CompileFormat::Odt, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(odt.bytes)).unwrap();
        let mimetype = archive.by_index(0).unwrap();
        assert_eq!(mimetype.name(), "mimetype");
        assert_eq!(mimetype.compression(), zip::CompressionMethod::Stored);
        drop(mimetype);
        let mut content = String::new();
        archive
            .by_name("content.xml")
            .unwrap()
            .read_to_string(&mut content)
            .unwrap();
        assert!(content.contains("text:note-class=\"endnote\""), "{content}");
        assert!(
            !content.contains("text:note-class=\"footnote\""),
            "{content}"
        );
        assert!(
            content.contains("Retrieved from a private archive."),
            "{content}"
        );

        let rtf = renderer.render(&ir, CompileFormat::Rtf, None).unwrap();
        let rtf = String::from_utf8(rtf.bytes).unwrap();
        assert!(rtf.contains("\\fet1\\aenddoc\\aftnnar"), "{rtf}");
        assert!(rtf.contains("{\\*\\footnote\\ftnalt\\chftn"), "{rtf}");
        assert!(rtf.contains("Retrieved from a private archive."), "{rtf}");

        if Command::new("ebook-convert")
            .arg("--version")
            .output()
            .is_ok()
        {
            let directory = tempfile::tempdir().unwrap();
            for format in [CompileFormat::Azw3, CompileFormat::Mobi] {
                let artifact = renderer.render(&ir, format, None).unwrap();
                let source_path = directory
                    .path()
                    .join(format!("notes.{}", format.extension()));
                let epub_path = directory
                    .path()
                    .join(format!("round-trip-{}.epub", format.extension()));
                std::fs::write(&source_path, artifact.bytes).unwrap();
                let conversion = Command::new("ebook-convert")
                    .arg(&source_path)
                    .arg(&epub_path)
                    .output()
                    .unwrap();
                assert!(
                    conversion.status.success(),
                    "round-trip {} failed: {}",
                    format.extension(),
                    String::from_utf8_lossy(&conversion.stderr)
                );
                let mut archive =
                    zip::ZipArchive::new(std::fs::File::open(&epub_path).unwrap()).unwrap();
                let rendered = (0..archive.len())
                    .filter_map(|index| {
                        let mut file = archive.by_index(index).ok()?;
                        if !file.name().ends_with(".xhtml") && !file.name().ends_with(".html") {
                            return None;
                        }
                        let mut text = String::new();
                        file.read_to_string(&mut text).ok()?;
                        Some(text)
                    })
                    .collect::<String>();
                assert!(rendered.contains("The clue was a letter."), "{rendered}");
                assert!(
                    rendered.contains("Retrieved from a private archive."),
                    "{rendered}"
                );
            }
        }

        if Command::new("lualatex").arg("--version").output().is_ok() {
            let artifact = renderer.render(&ir, CompileFormat::Pdf, None).unwrap();
            assert!(artifact.bytes.starts_with(b"%PDF-"));
            assert_eq!(artifact.format, CompileFormat::Pdf);
            if Command::new("pdftotext").arg("-v").output().is_ok() {
                let directory = tempfile::tempdir().unwrap();
                let pdf_path = directory.path().join("endnotes.pdf");
                std::fs::write(&pdf_path, artifact.bytes).unwrap();
                let extracted = Command::new("pdftotext")
                    .arg("-layout")
                    .arg(&pdf_path)
                    .arg("-")
                    .output()
                    .unwrap();
                assert!(extracted.status.success());
                let text = String::from_utf8_lossy(&extracted.stdout);
                assert!(text.contains("The clue was a letter."), "{text}");
                assert!(text.contains("Retrieved from a private archive."), "{text}");
            }
        }
    }

    #[test]
    fn typst_endnote_conversion_numbers_references_and_balances_note_markup() {
        let converted = typst_footnotes_to_endnotes(
            "First#footnote[Text #strong[with [nested] marks]] and second#footnote[Another note].",
        )
        .unwrap();
        assert!(converted.contains("First[1] and second[2]."), "{converted}");
        assert!(converted.contains("= Endnotes"), "{converted}");
        assert!(
            converted.contains("+ [Text #strong[with [nested] marks]]"),
            "{converted}"
        );
        assert!(converted.contains("+ [Another note]"), "{converted}");
        assert!(
            typst_footnotes_to_endnotes("#footnote[unclosed").is_err(),
            "malformed generated note markup needs a diagnostic"
        );
    }

    #[test]
    fn compile_presentation_round_trips_heading_and_toc_controls_and_defaults_legacy_profiles() {
        let presentation = CompilePresentation {
            include_section_titles: false,
            include_table_of_contents: true,
            endnotes: true,
            include_cross_references: false,
            heading_overrides: std::collections::BTreeMap::from([(
                "group:section-42".into(),
                HeadingVisibility::Show,
            )]),
            toc_overrides: std::collections::BTreeMap::from([("unit:scene-42".into(), false)]),
            ..CompilePresentation::default()
        };
        let recipe = EditionRecipe {
            version: 1,
            name: "Reader EPUB".into(),
            format: CompileFormat::Epub,
            assembly_id: None,
            output: "exports/reader.epub".into(),
            metadata_title: None,
            metadata_author: None,
            cover_image: None,
            design: BookDesign::Nonfiction,
            expand_transclusions: false,
            spellcheck: false,
            language: None,
            dictionary: None,
            spelling_engine: SpellcheckEngine::default(),
            diagnostics: DiagnosticPolicy::default(),
            presentation,
        };
        let encoded = recipe.to_toml().unwrap();
        assert_eq!(EditionRecipe::from_toml(&encoded).unwrap(), recipe);
        let mut odt_endnotes = recipe.clone();
        odt_endnotes.format = CompileFormat::Odt;
        assert!(odt_endnotes.validate().is_ok());
        let mut rtf_endnotes = recipe.clone();
        rtf_endnotes.format = CompileFormat::Rtf;
        assert!(rtf_endnotes.validate().is_ok());
        for format in [CompileFormat::Azw3, CompileFormat::Mobi] {
            let mut kindle_endnotes = recipe.clone();
            kindle_endnotes.format = format;
            assert!(kindle_endnotes.validate().is_ok());
        }
        let mut pdf_endnotes = recipe.clone();
        pdf_endnotes.format = CompileFormat::Pdf;
        assert!(pdf_endnotes.validate().is_ok());
        let mut typst_endnotes = recipe.clone();
        typst_endnotes.format = CompileFormat::TypstPdf;
        assert!(typst_endnotes.validate().is_ok());
        let mut unsupported_endnotes = recipe.clone();
        unsupported_endnotes.format = CompileFormat::Markdown;
        assert!(unsupported_endnotes.validate().unwrap_err().contains("ODT"));

        let legacy = r#"version = 1
name = "Old recipe"
format = "markdown"
output = "exports/old.md"
"#;
        let parsed = EditionRecipe::from_toml(legacy).unwrap();
        assert!(!parsed.presentation.include_table_of_contents);
        assert!(!parsed.presentation.endnotes);
        assert!(parsed.presentation.include_cross_references);
        assert!(parsed.presentation.heading_overrides.is_empty());
        assert!(parsed.presentation.toc_overrides.is_empty());
    }

    #[test]
    fn compile_presentation_rejects_ambiguous_or_multiline_rules() {
        let presentation = CompilePresentation {
            chapter_title_template: Some("Chapter".into()),
            ..CompilePresentation::default()
        };
        assert!(presentation.validate().is_err());
        let presentation = CompilePresentation {
            chapter_title_template: Some("Chapter {number}".into()),
            scene_separator: Some("\n---".into()),
            ..CompilePresentation::default()
        };
        assert!(presentation.validate().is_err());
        let presentation = CompilePresentation {
            scene_separator: Some(" * * * ".into()),
            ..presentation
        };
        assert!(presentation.validate().is_ok());
    }

    #[test]
    fn inline_language_spans_validate_render_and_leave_plain_prose_untouched() {
        let text = "Hello, bonjour.";
        let mut ir = CompileIr::new("Book");
        ir.language_code = Some("en-GB".into());
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene", text).with_language_spans(vec![
                CompileLanguageSpan {
                    start_byte: 7,
                    end_byte: 14,
                    language_code: "fr-FR".into(),
                },
            ])],
        });
        assert!(ir.validate());
        let (markdown, _) = ir.render_markdown();
        assert!(markdown.contains("Hello, [bonjour]{lang=fr-FR}."));
        let (plain_markdown, _) = ir.render_markdown_with_language_markup(false, false);
        assert!(plain_markdown.contains(text));
        assert!(!plain_markdown.contains("{lang=fr-FR}"));

        ir.units[0].segments[0].language_spans[0].end_byte = 15;
        ir.units[0].segments[0]
            .language_spans
            .push(CompileLanguageSpan {
                start_byte: 8,
                end_byte: 10,
                language_code: "it-IT".into(),
            });
        assert!(!ir.validate());
    }

    #[test]
    fn plain_text_compile_uses_the_compile_ir_without_external_tools() {
        let mut ir = CompileIr::new("Novel");
        ir.language_code = Some("en-GB".into());
        ir.push_group(CompileGroup {
            id: "chapter".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "Chapter One".into(),
        });
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: Some("chapter".into()),
            kind: ContentUnitKind::Scene,
            title: "Harbour Lights".into(),
            language_code: Some("fr-FR".into()),
            segments: vec![CompileSegment::new(
                "scene",
                "Mara *waited* by the harbour.\n\n- A lantern\n- A signal\n\n1. First clue\n2. Second clue",
            )],
        });
        ir.presentation.include_scene_titles = true;
        let renderer = PandocRenderer::with_program("unavailable-pandoc");
        let artifact = renderer
            .render(&ir, CompileFormat::PlainText, None)
            .unwrap();
        let text = String::from_utf8(artifact.bytes).unwrap();
        assert!(text.contains("Chapter One"));
        assert!(text.contains("Harbour Lights"));
        assert!(text.contains("Mara waited by the harbour."));
        assert!(text.contains("• A lantern"));
        assert!(text.contains("• A signal"));
        assert!(text.contains("1. First clue"));
        assert!(text.contains("2. Second clue"));
        assert!(!text.contains("**") && !text.contains('*'));
        assert!(!text.contains("fr-FR") && !text.contains(":::"));
        assert_eq!(artifact.media_type, "text/plain; charset=utf-8");
        assert_eq!(artifact.format.extension(), "txt");
    }

    #[test]
    fn compile_ir_rejects_duplicate_ids_missing_parents_and_cycles() {
        let mut ir = CompileIr::new("Book");
        ir.push_group(CompileGroup {
            id: "a".into(),
            parent_id: Some("b".into()),
            kind: StructuralKind::Section,
            title: "A".into(),
        });
        ir.push_group(CompileGroup {
            id: "b".into(),
            parent_id: Some("a".into()),
            kind: StructuralKind::Section,
            title: "B".into(),
        });
        assert!(!ir.validate());
        ir.groups[0].parent_id = None;
        assert!(ir.validate());
        ir.push(CompileUnit {
            id: "b".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Duplicate".into(),
            language_code: None,
            segments: Vec::new(),
        });
        assert!(!ir.validate());
    }

    #[test]
    fn scrivener_compile_variables_resolve_without_changing_canonical_sources() {
        let source = "Title: <$PROJECTTITLE\\> / <$project-title>\n\nBy <$fullname\\> / <$authorname>\n\nGenre: <$genre>\n\nCover artist: <$cover-artist>\n\n<$n> and <$n>";
        let mut ir = CompileIr::new("Working title");
        ir.author = Some("Ada Lovelace".into());
        ir.push(CompileUnit {
            id: "scene-1".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Title page".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-1", source)],
        });
        let original = ir.units[0].segments[0].document.source.clone();
        let artifact = PandocRenderer::default()
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Markdown,
                None,
                &BookDesign::default().profile(),
                &CompileMetadata {
                    title: Some("Published title".into()),
                    author: None,
                    genre: Some("Mystery".into()),
                    cover_image: None,
                    custom_fields: BTreeMap::from([(
                        "cover-artist".into(),
                        "Alfred Artist".into(),
                    )]),
                },
            )
            .unwrap();
        let output = String::from_utf8(artifact.bytes).unwrap();
        assert!(output.contains("PUBLISHED TITLE"), "{output}");
        assert!(
            output.contains("PUBLISHED TITLE / Published title"),
            "{output}"
        );
        assert!(output.contains("Ada Lovelace"), "{output}");
        assert!(output.contains("Ada Lovelace / Ada Lovelace"), "{output}");
        assert!(output.contains("Genre: Mystery"), "{output}");
        assert!(output.contains("Alfred Artist"), "{output}");
        assert!(output.contains("1 and 2"), "{output}");
        assert!(!output.contains("<$"), "{output}");
        assert_eq!(ir.units[0].segments[0].document.source, original);
        assert_eq!(artifact.source_map[0].source.end, source.len());
        assert_eq!(
            artifact.source_map[0].source_sha256,
            format!("{:x}", Sha256::digest(source.as_bytes()))
        );
        assert!(artifact.diagnostics.is_empty());
    }

    #[test]
    fn publication_replacements_are_ordered_profile_only_and_support_literal_regex_options() {
        let mut ir = CompileIr::new("Novel");
        ir.push(CompileUnit {
            id: "scene-1".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "The old title".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "scene-1",
                "Élodie met OLD town and old-town. OLD OLDLY. <$n>",
            )],
        });
        ir.presentation.replacement_rules = vec![
            PublicationReplacementRule {
                pattern: "old".into(),
                replacement: "new".into(),
                regular_expression: false,
                case_sensitive: false,
                whole_word: true,
                target_format: Some(CompileFormat::Markdown),
            },
            PublicationReplacementRule {
                pattern: r"Élodie met new town".into(),
                replacement: "Élodie met revised town".into(),
                regular_expression: true,
                case_sensitive: true,
                whole_word: false,
                target_format: None,
            },
        ];
        let original = ir.units[0].segments[0].document.source.clone();
        let artifact = PandocRenderer::default()
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Markdown,
                None,
                &BookDesign::default().profile(),
                &CompileMetadata::default(),
            )
            .unwrap();
        let output = String::from_utf8(artifact.bytes).unwrap();
        assert!(
            output.contains("Élodie met revised town and new-town. new OLDLY. 1"),
            "{output}"
        );
        assert_eq!(ir.units[0].segments[0].document.source, original);
        assert_eq!(artifact.source_map[0].source.end, original.len());

        let html = PandocRenderer::default()
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Html,
                None,
                &BookDesign::default().profile(),
                &CompileMetadata::default(),
            )
            .unwrap();
        let html = String::from_utf8(html.bytes).unwrap();
        assert!(html.contains("OLD town"), "{html}");
        assert!(html.contains("old-town"), "{html}");
    }

    #[test]
    fn publication_replacement_rules_reject_invalid_regex_before_rendering() {
        let presentation = CompilePresentation {
            replacement_rules: vec![PublicationReplacementRule {
                pattern: "[".into(),
                replacement: "safe".into(),
                regular_expression: true,
                ..PublicationReplacementRule::default()
            }],
            ..CompilePresentation::default()
        };
        assert!(presentation.validate().unwrap_err().contains("invalid"));
    }

    #[test]
    fn unresolved_scrivener_compile_variables_have_source_diagnostics() {
        let source = "Écrit par <$fullname\\> (<$customField\\>)";
        let mut ir = CompileIr::new("A title");
        ir.push(CompileUnit {
            id: "page-1".into(),
            parent_id: None,
            kind: ContentUnitKind::FrontMatter,
            title: "Title page".into(),
            language_code: None,
            segments: vec![CompileSegment::new("page-1", source)],
        });
        let artifact = PandocRenderer::default()
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Markdown,
                None,
                &BookDesign::default().profile(),
                &CompileMetadata::default(),
            )
            .unwrap();
        let mut diagnostics = artifact.diagnostics.iter().collect::<Vec<_>>();
        diagnostics.sort_by(|left, right| left.code.cmp(&right.code));
        assert_eq!(
            diagnostics
                .iter()
                .map(|item| item.code.as_str())
                .collect::<Vec<_>>(),
            ["VAR001", "VAR002"]
        );
        let checked = publication_diagnostics(&ir);
        assert!(checked.iter().any(|item| item.code == "VAR001"));
        assert!(checked.iter().any(|item| item.code == "VAR002"));
        for diagnostic in diagnostics {
            let range = diagnostic.source_range.unwrap();
            assert_eq!(diagnostic.source_entity_id.as_deref(), Some("page-1"));
            assert!(source.is_char_boundary(range.start));
            assert!(source.is_char_boundary(range.end));
            assert!(range.end <= source.len());
        }
        assert_eq!(ir.units[0].segments[0].document.source, source);
    }

    #[test]
    fn pandoc_renderer_produces_html_docx_epub_pdf_and_source_maps() {
        if Command::new("pandoc").arg("--version").output().is_err() {
            return;
        }
        let mut ir = CompileIr::new("Writer’s Novel");
        ir.author = Some("Project Author".into());
        ir.language_code = Some("en-GB".into());
        ir.push_group(CompileGroup {
            id: "chapter".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "Chapter One".into(),
        });
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: Some("chapter".into()),
            kind: ContentUnitKind::Scene,
            title: "A Door Opens".into(),
            language_code: Some("fr-FR".into()),
            segments: vec![
                CompileSegment::new(
                    "scene-uuid",
                    "Élodie *opened* the **door** and [checked the latch]{.underline}. Active insertion styles: <strong>bold</strong>, <strong>bold+<em>italic</em></strong>, and <em>italic</em>.\n\n- One\n- Two\n",
                )
                .with_language_spans(vec![CompileLanguageSpan {
                    start_byte: 0,
                    end_byte: 7,
                    language_code: "it-IT".into(),
                }]),
            ],
        });
        let renderer = PandocRenderer::default();
        for format in [
            CompileFormat::Latex,
            CompileFormat::Html,
            CompileFormat::Docx,
            CompileFormat::Epub,
            CompileFormat::Odt,
            CompileFormat::Rtf,
        ] {
            let artifact = renderer.render(&ir, format, None).unwrap();
            assert!(!artifact.bytes.is_empty());
            assert_eq!(artifact.media_type, format.media_type());
            assert_eq!(artifact.source_map.len(), 1);
            if format == CompileFormat::Html {
                let html = String::from_utf8_lossy(&artifact.bytes);
                assert!(html.contains("lang=\"en-GB\""), "{html}");
                assert!(html.contains("lang=\"fr-FR\""), "{html}");
                assert!(html.contains("lang=\"it-IT\""), "{html}");
                assert!(html.contains("<u>checked the latch</u>"), "{html}");
                assert!(html.contains("<strong>bold</strong>"), "{html}");
                assert!(
                    html.contains("<strong>bold+<em>italic</em></strong>"),
                    "{html}"
                );
                assert!(html.contains("<em>italic</em>"), "{html}");
            }
            if format == CompileFormat::Latex {
                assert!(String::from_utf8_lossy(&artifact.bytes).contains("\\documentclass"));
                assert!(
                    String::from_utf8_lossy(&artifact.bytes).contains("\\ul{checked the latch}")
                );
            }
        }
        let docx = renderer.render(&ir, CompileFormat::Docx, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(docx.bytes)).unwrap();
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        assert!(document.contains("Élodie"));
        assert!(document.contains("<w:u w:val=\"single\""), "{document}");
        assert!(document.contains("checked the latch"), "{document}");
        assert!(document.contains("bold+"), "{document}");
        assert!(document.contains("italic"), "{document}");
        assert!(document.contains("fr-FR"), "{document}");
        assert!(document.contains("it-IT"), "{document}");
        let epub = renderer.render(&ir, CompileFormat::Epub, None).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(epub.bytes)).unwrap();
        assert!(archive.by_name("META-INF/container.xml").is_ok());
        let package_name = (0..archive.len())
            .map(|index| archive.by_index(index).unwrap().name().to_owned())
            .find(|name| name.ends_with(".opf"))
            .unwrap();
        let mut package = String::new();
        archive
            .by_name(&package_name)
            .unwrap()
            .read_to_string(&mut package)
            .unwrap();
        assert!(package.contains("en-GB"), "{package}");
        assert!(package.contains("Project Author"), "{package}");

        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("attachments")).unwrap();
        const ONE_PIXEL_PNG: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00,
            0x00, 0xb5, 0x1c, 0x0c, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78,
            0xda, 0x63, 0xfc, 0xff, 0x1f, 0x00, 0x03, 0x03, 0x02, 0x00, 0xef, 0xa3, 0x35, 0x2b,
            0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        std::fs::write(
            directory.path().join("attachments/cover.png"),
            ONE_PIXEL_PNG,
        )
        .unwrap();
        let customized = renderer
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Epub,
                Some(directory.path()),
                &BookDesign::TradePaperback.profile(),
                &CompileMetadata {
                    title: Some("Reader’s Edition".into()),
                    author: Some("Edition Author".into()),
                    genre: None,
                    cover_image: Some("attachments/cover.png".into()),
                    custom_fields: BTreeMap::new(),
                },
            )
            .unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(customized.bytes)).unwrap();
        let package_name = (0..archive.len())
            .map(|index| archive.by_index(index).unwrap().name().to_owned())
            .find(|name| name.ends_with(".opf"))
            .unwrap();
        let mut package = String::new();
        archive
            .by_name(&package_name)
            .unwrap()
            .read_to_string(&mut package)
            .unwrap();
        assert!(package.contains("Reader’s Edition"), "{package}");
        assert!(package.contains("Edition Author"), "{package}");
        assert!(package.contains("cover-image"), "{package}");
        assert!(archive.file_names().any(|name| name.ends_with("cover.png")));
        if Command::new("lualatex").arg("--version").output().is_ok() {
            let pdf = renderer.render(&ir, CompileFormat::Pdf, None).unwrap();
            assert!(pdf.bytes.starts_with(b"%PDF-"));
            assert_eq!(pdf.source_map[0].source_entity_id, "scene-uuid");
            assert_eq!(pdf.auxiliary_files.len(), 2);
            assert!(pdf.auxiliary_files[0].name.ends_with(".tex"));
            assert!(
                String::from_utf8_lossy(&pdf.auxiliary_files[0].bytes).contains("\\documentclass")
            );
            assert!(pdf.auxiliary_files[1].name.ends_with(".log"));
            assert!(!pdf.auxiliary_files[1].bytes.is_empty());
        }
    }

    #[test]
    fn pandoc_epub_heading_ids_are_unique_for_repeated_structural_titles() {
        if Command::new("pandoc").arg("--version").output().is_err() {
            return;
        }
        let mut ir = CompileIr::new("A Book");
        ir.push_group(CompileGroup {
            id: "chapter-stable-id".into(),
            parent_id: None,
            kind: StructuralKind::Chapter,
            title: "Adderand".into(),
        });
        ir.push(CompileUnit {
            id: "scene-stable-id".into(),
            parent_id: Some("chapter-stable-id".into()),
            kind: ContentUnitKind::Scene,
            title: "Adderand".into(),
            language_code: None,
            segments: vec![CompileSegment::new("source-scene", "A short paragraph.")],
        });
        ir.presentation.include_scene_titles = true;

        let (markdown, _) = ir.render_markdown();
        assert!(!markdown.contains("{#wide-"));

        let artifact = PandocRenderer::default()
            .render(&ir, CompileFormat::Epub, None)
            .unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(artifact.bytes)).unwrap();
        let mut identifiers = std::collections::BTreeSet::new();
        let mut found_group = false;
        let mut found_unit = false;
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).unwrap();
            if !entry.name().ends_with(".xhtml") {
                continue;
            }
            let mut source = String::new();
            entry.read_to_string(&mut source).unwrap();
            for fragment in source.split(" id=\"").skip(1) {
                let Some(identifier) = fragment.split('"').next() else {
                    continue;
                };
                assert!(
                    identifiers.insert(identifier.to_owned()),
                    "duplicate EPUB element id: {identifier}"
                );
                found_group |= identifier == compile_heading_id("group", "chapter-stable-id");
                found_unit |= identifier == compile_heading_id("unit", "scene-stable-id");
            }
        }
        assert!(found_group, "the structural heading must have a stable ID");
        assert!(found_unit, "the manuscript heading must have a stable ID");
    }

    #[test]
    fn pandoc_renderer_preserves_literal_ascii_quote_pairs_without_smart_typography() {
        if Command::new("pandoc").arg("--version").output().is_err() {
            return;
        }
        let mut ir = CompileIr::new("Quote preservation");
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Quotes".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "scene",
                "He said ``Hello'' and it's fine.",
            )],
        });
        let artifact = PandocRenderer::default()
            .render(&ir, CompileFormat::Html, None)
            .unwrap();
        let html = String::from_utf8(artifact.bytes).unwrap();
        assert!(html.contains("He said ``Hello'' and it's fine."), "{html}");
        assert!(!html.contains("Hello”"), "{html}");
    }

    #[test]
    fn pandoc_backend_errors_are_explicit_and_markdown_needs_no_external_tool() {
        let mut ir = CompileIr::new("Book");
        ir.push(CompileUnit {
            id: "unit".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene", "Prose.")],
        });
        ir.presentation.include_scene_titles = true;
        let missing = PandocRenderer::with_program("writers-ide-test-missing-pandoc");
        assert!(
            missing
                .render(&ir, CompileFormat::Html, None)
                .unwrap_err()
                .contains("cannot start")
        );
        assert_eq!(
            missing
                .render(&ir, CompileFormat::Markdown, None)
                .unwrap()
                .bytes,
            b"## Scene\n\nProse.\n\n"
        );
    }

    #[test]
    fn typst_metadata_maps_wide_print_profiles_and_escapes_metadata() {
        assert_eq!(CompileFormat::parse("typst"), Some(CompileFormat::TypstPdf));
        assert_eq!(
            CompileFormat::parse("typst-pdf"),
            Some(CompileFormat::TypstPdf)
        );
        let mut design = BookDesign::TradePaperback.profile();
        design.main_font = Some("Libertinus Serif".into());
        let yaml = typst_metadata_yaml(
            &design,
            &CompileMetadata {
                title: Some("A Writer's \"Book\"".into()),
                author: Some("Author".into()),
                genre: None,
                cover_image: None,
                custom_fields: BTreeMap::new(),
            },
            "Default title",
            None,
        )
        .unwrap();
        assert!(yaml.contains("papersize: a4\n"));
        assert!(yaml.contains("title: \"A Writer's \\\"Book\\\"\""));
        assert!(yaml.contains("mainfont: \"Libertinus Serif\""));
        assert!(yaml.contains("margin:\n  x: 0.75in\n  y: 0.75in"));
        assert!(yaml.contains("#set page(width: 6in, height: 9in)"));
    }

    #[cfg(unix)]
    #[test]
    fn typst_pdf_uses_shared_pandoc_conversion_and_returns_print_source() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let pandoc = directory.path().join("pandoc-mock");
        std::fs::write(
            &pandoc,
            "#!/bin/sh\nout=\nwhile [ $# -gt 0 ]; do if [ \"$1\" = \"--output\" ]; then shift; out=$1; fi; shift; done\ncat >/dev/null\nprintf '#set page(paper: \\\"a4\\\")\\n= Book\\n\\nA typographic paragraph.\\n' > \"$out\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&pandoc, std::fs::Permissions::from_mode(0o755)).unwrap();
        let typst = directory.path().join("typst-mock");
        std::fs::write(
            &typst,
            "#!/bin/sh\n[ \"$1\" = compile ] || exit 20\n[ -s \"$2\" ] || exit 21\nprintf '%%PDF-1.7\\nsynthetic print output\\n' > \"$3\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&typst, std::fs::Permissions::from_mode(0o755)).unwrap();

        let mut ir = CompileIr::new("Book");
        ir.push(CompileUnit {
            id: "scene-stable-id".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "A Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("source", "A typographic paragraph.")],
        });
        let renderer = PandocRenderer::with_program(&pandoc).with_typst_program(&typst);
        let artifact = renderer
            .render_with_profile(
                &ir,
                CompileFormat::TypstPdf,
                Some(&project),
                &BookDesign::TradePaperback.profile(),
            )
            .unwrap();
        assert!(artifact.bytes.starts_with(b"%PDF-"));
        assert_eq!(artifact.media_type, "application/pdf");
        assert_eq!(artifact.format.extension(), "pdf");
        assert_eq!(artifact.source_map[0].source_entity_id, "source");
        assert_eq!(artifact.auxiliary_files.len(), 1);
        assert_eq!(artifact.auxiliary_files[0].name, "compiled.typ");
        let source = String::from_utf8_lossy(&artifact.auxiliary_files[0].bytes);
        assert!(source.contains("A typographic paragraph."));
        assert!(std::fs::read_dir(&project).unwrap().next().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn installed_pandoc_typst_writer_receives_wide_print_metadata_and_formatting() {
        use std::os::unix::fs::PermissionsExt;

        if Command::new("pandoc").arg("--version").output().is_err() {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let typst = directory.path().join("typst-mock");
        std::fs::write(
            &typst,
            "#!/bin/sh\n[ \"$1\" = compile ] || exit 20\n[ -s \"$2\" ] || exit 21\nprintf '%%PDF-1.7\\nsynthetic print output\\n' > \"$3\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&typst, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut ir = CompileIr::new("Typst Test Book");
        ir.presentation.endnotes = true;
        ir.push(CompileUnit {
            id: "scene-stable-id".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Chapter Heading".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "source",
                "A **bold** passage with an _emphasis_ span. A citation.[^source]\n\n[^source]: The source note.",
            )],
        });
        let artifact = PandocRenderer::default()
            .with_typst_program(typst)
            .render_with_profile(
                &ir,
                CompileFormat::TypstPdf,
                Some(&project),
                &BookDesign::TradePaperback.profile(),
            )
            .unwrap();
        let source = String::from_utf8(artifact.auxiliary_files[0].bytes.clone()).unwrap();
        assert!(source.contains("paper: \"a4\""), "{source}");
        assert!(source.contains("width: 6in, height: 9in"), "{source}");
        assert!(source.contains("#strong[bold]"), "{source}");
        assert!(source.contains("#emph[emphasis]"), "{source}");
        assert!(!source.contains("#footnote["), "{source}");
        assert!(source.contains("citation.[1]"), "{source}");
        assert!(source.contains("= Endnotes"), "{source}");
        assert!(source.contains("The source note."), "{source}");
        assert!(source.contains("#set par(leading: 0.65em)"), "{source}");
        assert!(source.contains("Typst Test Book"), "{source}");
    }

    #[cfg(unix)]
    #[test]
    fn odt_and_rtf_use_pandoc_and_kindle_formats_report_optional_calibre_dependency() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let pandoc = directory.path().join("pandoc-mock");
        std::fs::write(
            &pandoc,
            "#!/bin/sh\nout=\nwhile [ $# -gt 0 ]; do if [ \"$1\" = \"--output\" ]; then shift; out=$1; fi; shift; done\ncat >/dev/null\nprintf 'rendered' > \"$out\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&pandoc, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut ir = CompileIr::new("Book");
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene", "Prose.")],
        });
        let renderer = PandocRenderer::with_program(&pandoc);
        for format in [CompileFormat::Odt, CompileFormat::Rtf] {
            let artifact = renderer.render(&ir, format, None).unwrap();
            assert_eq!(artifact.bytes, b"rendered");
            assert_eq!(artifact.format.extension(), format.extension());
        }
        let missing_calibre = PandocRenderer::with_program_and_converter(
            &pandoc,
            directory.path().join("missing-ebook-convert"),
        );
        for format in [CompileFormat::Azw3, CompileFormat::Mobi] {
            let error = missing_calibre.render(&ir, format, None).unwrap_err();
            assert!(error.contains("optional Calibre 'ebook-convert'"));
        }
    }

    #[cfg(unix)]
    #[test]
    fn epub_metadata_and_cover_are_project_local_and_passed_as_arguments() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let cover = directory.path().join("attachments/cover.png");
        std::fs::create_dir_all(cover.parent().unwrap()).unwrap();
        std::fs::write(&cover, b"test cover bytes").unwrap();
        let arguments = directory.path().join("arguments.txt");
        let program = directory.path().join("pandoc-mock");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nwhile [ \"$1\" != \"--output\" ]; do shift; done\nshift\nprintf 'epub' > \"$1\"\ncat >/dev/null\n",
                arguments.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut ir = CompileIr::new("Project title");
        ir.author = Some("Project author".into());
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene", "Prose.")],
        });
        let metadata = CompileMetadata {
            title: Some("Edition title".into()),
            author: Some("Edition author".into()),
            genre: None,
            cover_image: Some("attachments/cover.png".into()),
            custom_fields: BTreeMap::new(),
        };
        let renderer = PandocRenderer::with_program(&program);
        let artifact = renderer
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Epub,
                Some(directory.path()),
                &BookDesign::TradePaperback.profile(),
                &metadata,
            )
            .unwrap();
        assert_eq!(artifact.bytes, b"epub");
        let args = std::fs::read_to_string(&arguments).unwrap();
        assert!(args.contains("title=Edition title"));
        assert!(args.contains("author=Edition author"));
        assert!(args.contains("--epub-cover-image"));
        assert!(args.contains(cover.to_str().unwrap()));

        let fallback = CompileMetadata {
            title: None,
            author: None,
            genre: None,
            cover_image: None,
            custom_fields: BTreeMap::new(),
        };
        renderer
            .render_with_profile_and_metadata(
                &ir,
                CompileFormat::Epub,
                Some(directory.path()),
                &BookDesign::TradePaperback.profile(),
                &fallback,
            )
            .unwrap();
        let args = std::fs::read_to_string(&arguments).unwrap();
        assert!(args.contains("title=Project title"));
        assert!(args.contains("author=Project author"));
        assert!(!args.contains("--epub-cover-image"));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let outside_directory = tempfile::tempdir().unwrap();
            let external = outside_directory.path().join("outside.png");
            std::fs::write(&external, b"outside").unwrap();
            let linked = directory.path().join("attachments/external.png");
            symlink(&external, &linked).unwrap();
            let external_cover = CompileMetadata {
                title: None,
                author: None,
                genre: None,
                cover_image: Some("attachments/external.png".into()),
                custom_fields: BTreeMap::new(),
            };
            assert!(
                renderer
                    .render_with_profile_and_metadata(
                        &ir,
                        CompileFormat::Epub,
                        Some(directory.path()),
                        &BookDesign::TradePaperback.profile(),
                        &external_cover,
                    )
                    .unwrap_err()
                    .contains("project-local regular file")
            );
        }
    }

    #[test]
    fn epub_renderer_resolves_resources_from_a_relative_project_root() {
        let project = tempfile::Builder::new()
            .prefix(".wide-relative-epub-project-")
            .tempdir_in(".")
            .unwrap();
        let relative_project = project
            .path()
            .strip_prefix(std::env::current_dir().unwrap())
            .unwrap()
            .to_path_buf();
        assert!(relative_project.is_relative());
        let attachments = project.path().join("attachments");
        std::fs::create_dir_all(&attachments).unwrap();
        const ONE_PIXEL_PNG: &[u8] = &[
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00,
            0x00, 0xb5, 0x1c, 0x0c, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78,
            0xda, 0x63, 0xfc, 0xff, 0x1f, 0x00, 0x03, 0x03, 0x02, 0x00, 0xef, 0xa3, 0x35, 0x2b,
            0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        std::fs::write(attachments.join("one.png"), ONE_PIXEL_PNG).unwrap();
        let mut ir = CompileIr::new("Image resource regression");
        ir.push(CompileUnit {
            id: "chapter-one".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Chapter One".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "chapter-one",
                "![A demonstration image](attachments/one.png)",
            )],
        });

        let artifact = PandocRenderer::default()
            .render(&ir, CompileFormat::Epub, Some(&relative_project))
            .unwrap();
        let archive = zip::ZipArchive::new(std::io::Cursor::new(artifact.bytes)).unwrap();
        assert!(
            archive
                .file_names()
                .any(|name| name.to_ascii_lowercase().ends_with(".png")),
            "relative project resources must be packaged into the EPUB"
        );
    }

    #[test]
    fn book_designs_are_typed_and_publication_diagnostics_are_read_only() {
        assert_eq!(BookDesign::parse("trade"), Some(BookDesign::TradePaperback));
        assert_eq!(BookDesign::parse("hardback"), Some(BookDesign::Hardback));
        assert_eq!(
            BookDesign::parse("technical-academic"),
            Some(BookDesign::TechnicalAcademic)
        );
        assert_eq!(
            BookDesign::parse("manuscript"),
            Some(BookDesign::Manuscript)
        );
        assert_eq!(BookDesign::parse("invalid"), None);
        assert!(
            BookDesign::Manuscript
                .profile()
                .pandoc_variables()
                .contains(&"linestretch=2.0".to_owned())
        );
        assert!(
            BookDesign::Hardback
                .profile()
                .pandoc_variables()
                .contains(&"classoption=twoside".to_owned())
        );
        assert!(
            BookDesign::TechnicalAcademic
                .profile()
                .pandoc_variables()
                .contains(&"documentclass=report".to_owned())
        );
        let mut ir = CompileIr::new(" ");
        ir.push(CompileUnit {
            id: "empty-unit".into(),
            parent_id: None,
            kind: ContentUnitKind::ChapterBody,
            title: "Empty chapter".into(),
            language_code: None,
            segments: vec![CompileSegment::new("empty-unit", "  ")],
        });
        ir.push(CompileUnit {
            id: "draft-scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Draft scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new(
                "draft-scene",
                "Mara finds the key. TODO: check the lock; [INSERT FINAL CLUE].",
            )],
        });
        let diagnostics = publication_diagnostics(&ir);
        assert_eq!(diagnostics.len(), 3);
        assert_eq!(diagnostics[0].code, "PUB001");
        assert_eq!(
            diagnostics[1].source_entity_id.as_deref(),
            Some("empty-unit")
        );
        assert!(ir.units[0].segments[0].document.source.trim().is_empty());
        assert_eq!(diagnostics[2].code, "PUB004");
        assert_eq!(
            diagnostics[2].source_entity_id.as_deref(),
            Some("draft-scene")
        );
        let range = diagnostics[2].source_range.unwrap();
        assert_eq!(
            &ir.units[1].segments[0].document.source[range.start..range.end],
            "TODO"
        );
        assert_eq!(
            ir.units[1].segments[0].document.source,
            "Mara finds the key. TODO: check the lock; [INSERT FINAL CLUE]."
        );
    }

    #[test]
    fn placeholder_diagnostic_range_is_utf8_byte_exact() {
        let source = "Élodie checks the door. [INSERT clue]";
        let mut ir = CompileIr::new("Novel");
        ir.push(CompileUnit {
            id: "scene-1".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene-1", source)],
        });
        let diagnostic = publication_diagnostics(&ir)
            .into_iter()
            .find(|item| item.code == "PUB004")
            .unwrap();
        let range = diagnostic.source_range.unwrap();
        assert_eq!(&source[range.start..range.end], "[INSERT");
        assert!(source.is_char_boundary(range.start));
        assert!(source.is_char_boundary(range.end));
    }

    #[test]
    fn lualatex_log_diagnostics_classify_layout_fonts_glyphs_and_references() {
        let log = br#"
Missing character: There is no Q (U+0051) in font Latin Modern Roman.
Overfull \hbox (5.0pt too wide) in paragraph at lines 12--13
Underfull \vbox (badness 10000) has occurred while \output is active
LaTeX Warning: Reference `chapter:missing' on page 2 undefined on input line 44.
! LaTeX Error: Font `Missing Font' not loadable.
"#;
        let findings = parse_lualatex_log(log);
        assert_eq!(
            findings
                .iter()
                .map(|finding| finding.code.as_str())
                .collect::<Vec<_>>(),
            ["TEXGLYPH", "TEXOVER", "TEXUNDER", "TEXREF", "TEXERROR"]
        );
        assert_eq!(findings[1].severity, DiagnosticSeverity::Warning);
        assert_eq!(findings[2].severity, DiagnosticSeverity::Information);
        assert_eq!(findings[4].severity, DiagnosticSeverity::Error);
        assert_eq!(findings[3].generated_file.as_deref(), Some("lualatex.log"));
        assert_eq!(findings[3].generated_line, Some(5));
    }

    #[test]
    fn lualatex_log_diagnostics_retain_package_warnings_citations_and_fatal_errors() {
        let log = br#"
LaTeX Warning: Citation `missing-source' on page 1 undefined on input line 8.
Package hyperref Warning: Token not allowed in a PDF string.
LaTeX Warning: Label(s) may have changed. Rerun to get cross-references right.
! Package fontspec Error: The font cannot be found.
! Emergency stop.
"#;
        let findings = parse_lualatex_log(log);
        assert_eq!(
            findings
                .iter()
                .map(|finding| finding.code.as_str())
                .collect::<Vec<_>>(),
            ["TEXCITE", "TEXWARN", "TEXRERUN", "TEXERROR", "TEXERROR"]
        );
        assert_eq!(findings[0].severity, DiagnosticSeverity::Warning);
        assert_eq!(findings[1].generated_line, Some(3));
        assert_eq!(findings[2].severity, DiagnosticSeverity::Information);
        assert_eq!(findings[3].severity, DiagnosticSeverity::Error);
        assert_eq!(findings[4].severity, DiagnosticSeverity::Error);
        assert!(findings.iter().all(|finding| {
            finding.generated_file.as_deref() == Some("lualatex.log")
                && finding.generated_line.is_some()
        }));
    }

    #[test]
    fn custom_book_design_profiles_validate_and_round_trip_toml() {
        let profile = BookDesignProfile {
            version: 1,
            name: "Pocket edition".into(),
            document_class: "book".into(),
            paper_size: "a4".into(),
            class_options: vec!["oneside".into(), "openany".into()],
            template: None,
            geometry: "margin=0.8in".into(),
            font_size_pt: 10,
            line_spacing_hundredths: 118,
            main_font: Some("Libertinus Serif".into()),
            sans_font: None,
            monospace_font: Some("DejaVu Sans Mono".into()),
            page_style: Some(PageStyle::Headings),
            number_sections: true,
        };
        let encoded = profile.to_toml().unwrap();
        assert_eq!(BookDesignProfile::from_toml(&encoded).unwrap(), profile);
        assert!(profile.pandoc_variables().contains(&"fontsize=10pt".into()));
        let variables = profile.pandoc_variables();
        assert!(variables.contains(&"mainfont=Libertinus Serif".into()));
        assert!(variables.contains(&"monofont=DejaVu Sans Mono".into()));
        assert!(variables.contains(&"pagestyle=headings".into()));
        assert!(variables.contains(&"numbersections=true".into()));
        let malicious = encoded.replace("margin=0.8in", "margin=0.8in\\\\input{evil}");
        assert!(BookDesignProfile::from_toml(&malicious).is_err());
        let malicious_font = encoded.replace("Libertinus Serif", "{\\\\input{evil}}");
        assert!(BookDesignProfile::from_toml(&malicious_font).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn custom_latex_template_is_project_local_and_passed_to_pandoc() {
        use std::os::unix::fs::PermissionsExt;
        let directory = tempfile::tempdir().unwrap();
        let template = directory.path().join("templates/custom.tex");
        std::fs::create_dir_all(template.parent().unwrap()).unwrap();
        std::fs::write(
            &template,
            "\\documentclass{book}\\begin{document}$body$\\end{document}",
        )
        .unwrap();
        let arguments = directory.path().join("arguments.txt");
        let program = directory.path().join("pandoc-mock");
        std::fs::write(
            &program,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\nwhile [ \"$1\" != \"--output\" ]; do shift; done\nshift\nprintf 'latex' > \"$1\"\ncat >/dev/null\n",
                arguments.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut ir = CompileIr::new("Novel");
        ir.push(CompileUnit {
            id: "scene".into(),
            parent_id: None,
            kind: ContentUnitKind::Scene,
            title: "Scene".into(),
            language_code: None,
            segments: vec![CompileSegment::new("scene", "Prose.")],
        });
        let profile = BookDesignProfile {
            version: 1,
            name: "Custom".into(),
            document_class: "book".into(),
            paper_size: "letter".into(),
            class_options: vec![],
            template: Some("templates/custom.tex".into()),
            geometry: "margin=1in".into(),
            font_size_pt: 11,
            line_spacing_hundredths: 120,
            main_font: Some("Libertinus Serif".into()),
            sans_font: None,
            monospace_font: None,
            page_style: Some(PageStyle::Plain),
            number_sections: true,
        };
        let renderer = PandocRenderer::with_program(&program);
        let artifact = renderer
            .render_with_profile(&ir, CompileFormat::Latex, Some(directory.path()), &profile)
            .unwrap();
        assert_eq!(artifact.bytes, b"latex");
        let args = std::fs::read_to_string(&arguments).unwrap();
        assert!(args.contains("--template"));
        assert!(args.contains(template.to_str().unwrap()));
        assert!(args.contains("--variable=mainfont=Libertinus Serif"));
        assert!(args.contains("--variable=pagestyle=plain"));
        assert!(args.contains("--variable=numbersections=true"));
        let mut escaping = profile;
        escaping.template = Some("../outside.tex".into());
        assert!(escaping.validate().is_err());
    }
}
