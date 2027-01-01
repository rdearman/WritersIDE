//! AppState editor operations grouped by author-facing responsibility.

use crate::picture_edit_workflow::PictureReplacementTarget;
use crate::*;

pub(crate) fn parse_table_dimensions(input: &str) -> Result<(usize, usize), &'static str> {
    let input = input.trim();
    if input.is_empty() {
        return Ok((2, 2));
    }
    let mut dimensions = input.split(['x', 'X', '×']).map(str::trim);
    let rows = dimensions
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .ok_or("enter table dimensions as rows × columns, for example 3 × 4")?;
    let columns = dimensions
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .ok_or("enter table dimensions as rows × columns, for example 3 × 4")?;
    if dimensions.next().is_some() || !(1..=50).contains(&rows) || !(1..=12).contains(&columns) {
        return Err("table dimensions must be 1–50 rows by 1–12 columns");
    }
    Ok((rows, columns))
}

pub(crate) fn markdown_image_alt_range(
    source: &str,
    image: &story_document::SemanticNode,
) -> Option<std::ops::Range<usize>> {
    if !matches!(image.kind, story_document::SemanticKind::Image { .. })
        || image.source.end > source.len()
        || !source.is_char_boundary(image.source.start)
        || !source.is_char_boundary(image.source.end)
    {
        return None;
    }
    let markdown = &source[image.source.start..image.source.end];
    if !markdown.starts_with("![") {
        return None;
    }
    let bytes = markdown.as_bytes();
    let mut cursor = 2;
    let mut nested_brackets = 0usize;
    let mut escaped = false;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if escaped {
            escaped = false;
            cursor += 1;
            continue;
        }
        match byte {
            b'\\' => escaped = true,
            b'[' => nested_brackets += 1,
            b']' if nested_brackets > 0 => nested_brackets -= 1,
            b']' if bytes.get(cursor + 1) == Some(&b'(') => {
                return Some(image.source.start + 2..image.source.start + cursor);
            }
            _ => {}
        }
        cursor += 1;
    }
    None
}

pub(crate) fn escape_markdown_image_alt_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]")
}

impl AppState {
    pub(crate) fn start_picture_replacement(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Editor {
            self.message =
                "Focus a manuscript editor and place the cursor on a picture first".into();
            return Ok(());
        }
        let Some(target) = self.picture_replacement_target() else {
            self.message = "Place the manuscript cursor on an inserted picture first".into();
            return Ok(());
        };
        self.start_file_browser(FileBrowserPurpose::InsertPicture)?;
        if let Some(browser) = self.file_browser.as_mut() {
            browser.picture_replacement = Some(target.clone());
            browser.name = target.alt_text;
            browser.name_cursor = grapheme_count(&browser.name);
            browser.name_selection_anchor = None;
        }
        self.message = "Replace picture · choose PNG/JPEG · alternative text and title are preserved; edit the description if needed · Esc cancels".into();
        Ok(())
    }

    pub(crate) fn import_and_replace_picture(
        &mut self,
        source: &Path,
        alt_text: &str,
        target: &PictureReplacementTarget,
    ) -> bool {
        if self.focused_registered_buffer_identity() != Some(target.buffer_id.as_str()) {
            self.message =
                "The picture's manuscript buffer is no longer focused; replacement was cancelled"
                    .into();
            return false;
        }
        let Some(buffer) = self.editor.get_buffer(&target.buffer_id) else {
            self.message = "The picture's manuscript buffer is no longer available".into();
            return false;
        };
        let current = buffer.lines().join("\n");
        if current.get(target.range.clone()) != Some(target.original.as_str()) {
            self.message =
                "The picture changed while the file chooser was open; nothing was replaced".into();
            return false;
        }

        let prior_cursor = self.cursor;
        let prior_selection = self.editor_selection;
        let anchor = editor_position_from_byte(&current, target.range.start);
        let cursor = editor_position_from_byte(&current, target.range.end);
        let (Some(anchor), Some(cursor)) = (anchor, cursor) else {
            self.message =
                "The picture source range is no longer valid; nothing was replaced".into();
            return false;
        };
        self.cursor = cursor;
        self.editor_selection = Some(anchor);
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.cursor = cursor;
            pane.editor_selection = Some(anchor);
        }
        let imported = self.import_and_insert_picture(source, alt_text, target.title.as_deref());
        if imported {
            self.message =
                "Picture replaced · alternative text and title preserved · Undo available".into();
            return true;
        }
        self.cursor = prior_cursor;
        self.editor_selection = prior_selection;
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.cursor = prior_cursor;
            pane.editor_selection = prior_selection;
        }
        false
    }

    pub(crate) fn insert_table_with_dimensions(
        &mut self,
        rows: usize,
        columns: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pane) = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Editor)
        else {
            self.message = "Tables can be inserted from a focused manuscript editor".into();
            return Ok(());
        };
        if self.editor_selection.is_some()
            || pane
                .continuous_edit
                .as_ref()
                .is_some_and(|context| context.selection_anchor.is_some())
        {
            self.message = "Clear the current text selection before inserting a table".into();
            return Ok(());
        }
        if self.narrowed_passage.is_some() {
            self.message = "Finish the narrowed passage before inserting a table".into();
            return Ok(());
        }
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("focused manuscript buffer is unavailable")?
            .to_owned();
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        let original = buffer.lines().join("\n");
        let insertion_at = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
        if insertion_at > original.len() || !original.is_char_boundary(insertion_at) {
            return Err("editor cursor is not at a UTF-8 boundary".into());
        }
        let prefix = &original[..insertion_at];
        let suffix = &original[insertion_at..];
        let before_separator = if prefix.is_empty() || prefix.ends_with("\n\n") {
            ""
        } else if prefix.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        let after_separator = if suffix.is_empty() || suffix.starts_with("\n\n") {
            ""
        } else if suffix.starts_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        let header = (1..=columns)
            .map(|column| format!("Heading {column}"))
            .collect::<Vec<_>>();
        let separator = vec!["---"; columns];
        let mut table_rows = vec![format!("| {} |", header.join(" | "))];
        table_rows.push(format!("| {} |", separator.join(" | ")));
        for row in 1..rows {
            let cells = (1..=columns)
                .map(|column| format!("Cell {row}.{column}"))
                .collect::<Vec<_>>();
            table_rows.push(format!("| {} |", cells.join(" | ")));
        }
        let table = table_rows.join("\n");
        let table_start = insertion_at + before_separator.len();
        let updated = format!("{prefix}{before_separator}{table}{after_separator}{suffix}");
        self.push_undo_for_buffer(&buffer_id);
        let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.remap_pane_views_after_shared_text_change(&buffer_id, &original, &updated);
        let selection_start = table_start + 2;
        let selection_end = selection_start + "Heading 1".len();
        let anchor = editor_position_from_byte(&updated, selection_start)
            .ok_or("table heading is not at a UTF-8 boundary")?;
        let cursor = editor_position_from_byte(&updated, selection_end)
            .ok_or("table heading end is not at a UTF-8 boundary")?;
        self.editor_selection = Some(anchor);
        self.cursor = cursor;
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.editor_selection = Some(anchor);
            pane.cursor = cursor;
        }
        self.message = format!(
            "Inserted {rows}-row, {columns}-column table · edit the selected header; standard Undo available"
        );
        Ok(())
    }

    /// Move between semantic table cells without inserting a tab into the
    /// manuscript. Outside a table cell the normal editor Tab behavior is
    /// retained, so this is safe for existing prose and formatting workflows.
    pub(crate) fn move_table_cell(&mut self, forward: bool) -> bool {
        let Some(buffer_id) = self.focused_registered_buffer_identity() else {
            return false;
        };
        let Some(buffer) = self.editor.get_buffer(buffer_id) else {
            return false;
        };
        let lines = buffer.lines();
        let source = lines.join("\n");
        let caret = editor_position_byte(lines, self.cursor.0, self.cursor.1);
        let semantic = story_document::SemanticDocument::parse(source);
        let cells = semantic
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, story_document::SemanticKind::TableCell))
            .map(|node| node.source)
            .collect::<Vec<_>>();
        let Some(current) = cells
            .iter()
            .position(|range| range.start <= caret && caret <= range.end)
        else {
            return false;
        };
        let target = if forward {
            cells.get(current + 1)
        } else {
            current.checked_sub(1).and_then(|index| cells.get(index))
        };
        let Some(target) = target else {
            self.message = if forward {
                "Last table cell · Tab did not change the manuscript".into()
            } else {
                "First table cell · Shift+Tab did not change the manuscript".into()
            };
            return true;
        };
        let Some(cell_source) = semantic.source.get(target.start..target.end) else {
            return false;
        };
        let value = cell_source.trim();
        let start = target.start + cell_source.len() - cell_source.trim_start().len();
        let end = start + value.len();
        let (Some(anchor), Some(cursor)) = (
            editor_position_from_byte(&semantic.source, start),
            editor_position_from_byte(&semantic.source, end),
        ) else {
            return false;
        };
        let selection = (anchor != cursor).then_some(anchor);
        self.cursor = cursor;
        self.editor_selection = selection;
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.cursor = cursor;
            pane.editor_selection = selection;
        }
        self.message = if forward {
            "Moved to next table cell · Shift+Tab moves to previous cell".into()
        } else {
            "Moved to previous table cell · Tab moves to next cell".into()
        };
        true
    }
}
