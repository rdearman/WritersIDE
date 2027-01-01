//! Semantic table editing operations for manuscript buffers.
//!
//! This module owns table parsing and structural row/column transformations;
//! command dispatch remains in the terminal composition layer.

use crate::{AppState, Workspace, editor_position_byte, editor_position_from_byte};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TableEdit {
    InsertRowAbove,
    InsertRowBelow,
    InsertColumnLeft,
    InsertColumnRight,
    DeleteRow,
    DeleteColumn,
    DeleteTable,
    AlignColumnLeft,
    AlignColumnCenter,
    AlignColumnRight,
}

#[derive(Clone, Debug)]
struct TableEditContext {
    buffer_id: String,
    source: String,
    range: std::ops::Range<usize>,
    row: usize,
    column: usize,
    columns: usize,
}

fn split_markdown_table_row(line: &str) -> Option<Vec<String>> {
    if !line.contains('|') {
        return None;
    }
    let mut boundaries = Vec::new();
    let mut escaped = false;
    let mut code = false;
    for (index, character) in line.char_indices() {
        if character == '\\' {
            escaped = !escaped;
            continue;
        }
        if character == '`' && !escaped {
            code = !code;
        } else if character == '|' && !escaped && !code {
            boundaries.push(index);
        }
        escaped = false;
    }
    let mut start = 0;
    let mut cells = Vec::new();
    for boundary in boundaries {
        cells.push(line[start..boundary].trim().to_owned());
        start = boundary + 1;
    }
    cells.push(line[start..].trim().to_owned());
    if line.trim_start().starts_with('|') {
        cells.remove(0);
    }
    if line.trim_end().ends_with('|') {
        cells.pop();
    }
    (!cells.is_empty()).then_some(cells)
}

fn markdown_table_separator(line: &str) -> bool {
    split_markdown_table_row(line).is_some_and(|cells| {
        !cells.is_empty()
            && cells.iter().all(|cell| {
                let trimmed = cell.trim_matches(':');
                trimmed.len() >= 3 && trimmed.chars().all(|character| character == '-')
            })
    })
}

impl AppState {
    pub(crate) fn start_table_insertion(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self
            .focused_registered_pane()
            .is_none_or(|pane| pane.workspace != Workspace::Editor)
        {
            self.message = "Tables can be inserted from a focused manuscript editor".into();
            return Ok(());
        }
        self.mode = Some('t');
        self.prompt.clear();
        self.prompt_cursor = 0;
        self.message = "Insert table · rows × columns (default 2×2, max 50×12) · first row is headers · Enter inserts · Esc cancels".into();
        Ok(())
    }

    fn table_edit_context(&self) -> Option<TableEditContext> {
        let pane = self.focused_registered_pane()?;
        if pane.workspace != Workspace::Editor {
            return None;
        }
        let buffer_id = self.focused_registered_buffer_identity()?.to_owned();
        let buffer = self.editor.get_buffer(&buffer_id)?;
        let source = buffer.lines().join("\n");
        let caret = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
        let document = story_document::SemanticDocument::parse(source.clone());
        let (cell_index, cell) = document.nodes.iter().enumerate().find(|(_, node)| {
            matches!(node.kind, story_document::SemanticKind::TableCell)
                && node.source.start <= caret
                && caret <= node.source.end
        })?;
        let row_parent = cell.parent?;
        let mut ancestor = Some(row_parent);
        let mut table = None;
        while let Some(index) = ancestor {
            let node = document.nodes.get(index)?;
            if matches!(node.kind, story_document::SemanticKind::Table) {
                table = Some(node);
                break;
            }
            ancestor = node.parent;
        }
        let table = table?;
        let table_start = source[..table.source.start]
            .rfind('\n')
            .map_or(0, |newline| newline + 1);
        let table_end = table.source.end
            + source[table.source.end..]
                .find('\n')
                .unwrap_or(source.len().saturating_sub(table.source.end));
        if table_start > table_end || table_end > source.len() {
            return None;
        }
        let table_text = source.get(table_start..table_end)?;
        let rows = table_text.split('\n').collect::<Vec<_>>();
        if rows.len() < 2 {
            return None;
        }
        let columns = split_markdown_table_row(rows.first().copied()?)?.len();
        if columns == 0
            || rows
                .iter()
                .any(|row| split_markdown_table_row(row).is_none_or(|cells| cells.len() != columns))
        {
            return None;
        }
        let row = source[table_start..cell.source.start]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        let cells = document
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| {
                matches!(node.kind, story_document::SemanticKind::TableCell)
                    && node.parent == Some(row_parent)
            })
            .collect::<Vec<_>>();
        let column = cells.iter().position(|(index, _)| *index == cell_index)?;
        Some(TableEditContext {
            buffer_id,
            source,
            range: table_start..table_end,
            row,
            column,
            columns,
        })
    }

    pub(crate) fn cursor_is_table_row(&self) -> bool {
        let Some(buffer) = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Editor)
            .and_then(|_| self.focused_registered_buffer_identity())
            .and_then(|buffer_id| self.editor.get_buffer(buffer_id))
        else {
            return false;
        };
        let lines = buffer.lines();
        let Some(current) = lines.get(self.cursor.0) else {
            return false;
        };
        if split_markdown_table_row(current).is_none() {
            return false;
        }
        let low = self.cursor.0.saturating_sub(50);
        let high = (self.cursor.0 + 50).min(lines.len());
        (low..high).any(|divider| {
            markdown_table_separator(&lines[divider])
                && (divider..=self.cursor.0).all(|row| !lines[row].trim().is_empty())
        })
    }

    pub(crate) fn edit_table(&mut self, edit: TableEdit) {
        let Some(context) = self.table_edit_context() else {
            self.message = "Place the manuscript cursor inside a table cell first".into();
            return;
        };
        let table_text = &context.source[context.range.clone()];
        let mut rows = table_text
            .split('\n')
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if context.row >= rows.len() {
            self.message = "The table changed before the operation could be applied".into();
            return;
        }
        let mut next_cursor_row = context.row;
        match edit {
            TableEdit::InsertRowAbove => {
                let insertion = context.row.max(2).min(rows.len());
                let blank = format!("| {} |", vec![String::new(); context.columns].join(" | "));
                rows.insert(insertion, blank);
                next_cursor_row = insertion;
            }
            TableEdit::InsertRowBelow => {
                let insertion = context.row.saturating_add(1).max(2).min(rows.len());
                let blank = format!("| {} |", vec![String::new(); context.columns].join(" | "));
                rows.insert(insertion, blank);
                next_cursor_row = insertion;
            }
            TableEdit::InsertColumnLeft | TableEdit::InsertColumnRight => {
                if context.columns >= 50 {
                    self.message = "A table can contain at most 50 columns".into();
                    return;
                }
                for (row_index, row) in rows.iter_mut().enumerate() {
                    let Some(mut cells) = split_markdown_table_row(row) else {
                        self.message =
                            "This table row uses syntax WIDE cannot safely restructure".into();
                        return;
                    };
                    let value = if row_index == 1 { "---" } else { "" };
                    let insertion = if edit == TableEdit::InsertColumnLeft {
                        context.column.min(cells.len())
                    } else {
                        (context.column + 1).min(cells.len())
                    };
                    cells.insert(insertion, value.to_owned());
                    *row = format!("| {} |", cells.join(" | "));
                }
                self.message = "Inserted table column · Undo available".into();
            }
            TableEdit::DeleteRow => {
                if context.row < 2 {
                    self.message =
                        "The header and divider rows cannot be deleted as body rows".into();
                    return;
                }
                rows.remove(context.row);
                next_cursor_row = context
                    .row
                    .saturating_sub(1)
                    .max(2)
                    .min(rows.len().saturating_sub(1));
            }
            TableEdit::DeleteColumn => {
                if context.columns <= 1 {
                    self.message = "A table must retain at least one column".into();
                    return;
                }
                for row in &mut rows {
                    let Some(mut cells) = split_markdown_table_row(row) else {
                        self.message =
                            "This table row uses syntax WIDE cannot safely restructure".into();
                        return;
                    };
                    cells.remove(context.column);
                    *row = format!("| {} |", cells.join(" | "));
                }
                self.message = "Deleted table column · Undo available".into();
            }
            TableEdit::DeleteTable => {
                self.apply_table_replacement(&context, String::new(), context.range.start);
                self.message = "Deleted table · Undo restores it".into();
                return;
            }
            TableEdit::AlignColumnLeft
            | TableEdit::AlignColumnCenter
            | TableEdit::AlignColumnRight => {
                let Some(separator) = rows.get_mut(1) else {
                    self.message = "This table has no alignment row to update".into();
                    return;
                };
                let Some(mut cells) = split_markdown_table_row(separator) else {
                    self.message = "This table's alignment row cannot be safely edited".into();
                    return;
                };
                if cells.len() != context.columns || context.column >= cells.len() {
                    self.message =
                        "This table changed before its alignment could be applied".into();
                    return;
                }
                cells[context.column] = match edit {
                    TableEdit::AlignColumnLeft => ":---".into(),
                    TableEdit::AlignColumnCenter => ":---:".into(),
                    TableEdit::AlignColumnRight => "---:".into(),
                    _ => unreachable!(),
                };
                *separator = format!("| {} |", cells.join(" | "));
            }
        }
        let replacement = rows.join("\n");
        let cursor = context.range.start
            + rows
                .iter()
                .take(next_cursor_row)
                .map(|row| row.len() + 1)
                .sum::<usize>()
            + 2;
        self.apply_table_replacement(&context, replacement, cursor);
        self.message = match edit {
            TableEdit::InsertRowAbove => "Inserted table row · Undo available".into(),
            TableEdit::InsertRowBelow => "Inserted table row · Undo available".into(),
            TableEdit::InsertColumnLeft => "Inserted table column · Undo available".into(),
            TableEdit::InsertColumnRight => "Inserted table column · Undo available".into(),
            TableEdit::DeleteRow => "Deleted table row · Undo available".into(),
            TableEdit::DeleteColumn => "Deleted table column · Undo available".into(),
            TableEdit::AlignColumnLeft => {
                "Aligned current table column left · Undo available".into()
            }
            TableEdit::AlignColumnCenter => {
                "Aligned current table column centre · Undo available".into()
            }
            TableEdit::AlignColumnRight => {
                "Aligned current table column right · Undo available".into()
            }
            TableEdit::DeleteTable => unreachable!(),
        };
    }

    fn apply_table_replacement(
        &mut self,
        context: &TableEditContext,
        replacement: String,
        cursor: usize,
    ) {
        let before = context.source.clone();
        let mut updated = before.clone();
        updated.replace_range(context.range.clone(), &replacement);
        self.push_undo_for_buffer(&context.buffer_id);
        if let Some(buffer) = self.editor.get_buffer_mut(&context.buffer_id) {
            buffer.replace_lines(updated.split('\n').map(str::to_owned).collect());
            buffer.dirty = true;
        } else {
            self.message = "The table's manuscript buffer is no longer available".into();
            return;
        }
        self.remap_pane_views_after_shared_text_change(&context.buffer_id, &before, &updated);
        self.cursor =
            editor_position_from_byte(&updated, cursor.min(updated.len())).unwrap_or((0, 0));
        self.editor_selection = None;
        let editor_cursor = self.cursor;
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.cursor = editor_cursor;
            pane.editor_selection = None;
        }
    }
}
