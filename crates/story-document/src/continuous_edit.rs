//! Renderer-neutral projection and range editing across ordered manuscript
//! documents. The projection borrows the individual source texts; it is never
//! a second editable manuscript buffer.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DocumentPosition<'a> {
    pub document_id: &'a str,
    /// UTF-8 byte offset in the source document.
    pub byte_offset: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditableDocument {
    pub id: String,
    pub title: String,
    pub text: String,
}

/// Borrowed input for building a display projection directly over live
/// document buffers without cloning or concatenating their contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DocumentSource<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub text: &'a str,
}

impl<'a> From<&'a EditableDocument> for DocumentSource<'a> {
    fn from(document: &'a EditableDocument) -> Self {
        Self {
            id: &document.id,
            title: &document.title,
            text: &document.text,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProjectionRow<'a> {
    Text {
        document_id: &'a str,
        line_index: usize,
        source_range: Range<usize>,
        text: &'a str,
    },
    /// A visible, non-editable row separating source documents.
    Boundary {
        before_document_id: &'a str,
        after_document_id: &'a str,
        label: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContinuousEditError {
    DuplicateDocumentId(String),
    UnknownDocument(String),
    InvalidUtf8Boundary {
        document_id: String,
        byte_offset: usize,
    },
    ReversedRange,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DocumentEditRange<'a> {
    pub document_id: &'a str,
    pub bytes: Range<usize>,
}

/// A transient display projection over stable source documents.
///
/// Text rows borrow their source document, and document boundaries have no
/// source range. Edits therefore resolve back to individual document IDs;
/// callers persist the changed documents through their normal buffer service.
#[derive(Clone, Debug)]
pub struct ContinuousProjection<'a> {
    documents: &'a [DocumentSource<'a>],
    rows: Vec<ProjectionRow<'a>>,
}

impl<'a> ContinuousProjection<'a> {
    pub fn new(documents: &'a [DocumentSource<'a>]) -> Result<Self, ContinuousEditError> {
        let mut seen = std::collections::BTreeSet::new();
        let mut rows = Vec::new();

        for (document_index, document) in documents.iter().enumerate() {
            if !seen.insert(document.id) {
                return Err(ContinuousEditError::DuplicateDocumentId(
                    document.id.to_owned(),
                ));
            }

            let mut offset = 0;
            for (line_index, line) in document.text.split('\n').enumerate() {
                let end = offset + line.len();
                rows.push(ProjectionRow::Text {
                    document_id: document.id,
                    line_index,
                    source_range: offset..end,
                    text: line,
                });
                offset = end.saturating_add(1);
            }

            if let Some(next) = documents.get(document_index + 1) {
                rows.push(ProjectionRow::Boundary {
                    before_document_id: document.id,
                    after_document_id: next.id,
                    label: format!("── {} · {} ──", document.title, next.title),
                });
            }
        }

        Ok(Self { documents, rows })
    }

    pub fn rows(&self) -> &[ProjectionRow<'a>] {
        &self.rows
    }

    pub fn documents(&self) -> &'a [DocumentSource<'a>] {
        self.documents
    }

    /// Resolve a visible text-row coordinate to its source document. Boundary
    /// rows cannot be used as text insertion points.
    pub fn position_at(&self, row: usize, byte_column: usize) -> Option<DocumentPosition<'a>> {
        let ProjectionRow::Text {
            document_id,
            source_range,
            text,
            ..
        } = self.rows.get(row)?
        else {
            return None;
        };
        if byte_column > text.len() || !text.is_char_boundary(byte_column) {
            return None;
        }
        Some(DocumentPosition {
            document_id,
            byte_offset: source_range.start + byte_column,
        })
    }

    /// Resolve a renderer/editor coordinate whose column counts grapheme
    /// clusters rather than UTF-8 bytes. This is the coordinate convention
    /// used by the terminal editor, so combining marks and emoji remain one
    /// visible cursor step while source ranges stay byte-addressed.
    pub fn position_at_grapheme(
        &self,
        row: usize,
        grapheme_column: usize,
    ) -> Option<DocumentPosition<'a>> {
        let ProjectionRow::Text { text, .. } = self.rows.get(row)? else {
            return None;
        };
        let byte_column = text
            .grapheme_indices(true)
            .nth(grapheme_column)
            .map_or_else(
                || (grapheme_column == text.graphemes(true).count()).then_some(text.len()),
                |(byte, _)| Some(byte),
            )?;
        self.position_at(row, byte_column)
    }

    /// Map a source-local byte position back to its visible row and grapheme
    /// column. Synthetic boundary rows remain visible but are never returned
    /// as caret positions.
    pub fn view_position(&self, position: DocumentPosition<'_>) -> Option<(usize, usize)> {
        let document_index = self
            .documents
            .iter()
            .position(|document| document.id == position.document_id)?;
        validate_position(self.documents[document_index], position.byte_offset).ok()?;
        self.rows
            .iter()
            .enumerate()
            .find_map(|(row, projection_row)| {
                let ProjectionRow::Text {
                    document_id,
                    source_range,
                    text,
                    ..
                } = projection_row
                else {
                    return None;
                };
                if *document_id != position.document_id
                    || position.byte_offset < source_range.start
                    || position.byte_offset > source_range.end
                {
                    return None;
                }
                let byte_column = position.byte_offset - source_range.start;
                if byte_column != text.len()
                    && !text
                        .grapheme_indices(true)
                        .any(|(byte, _)| byte == byte_column)
                {
                    return None;
                }
                let grapheme_column = text
                    .grapheme_indices(true)
                    .take_while(|(byte, _)| *byte < byte_column)
                    .count();
                Some((row, grapheme_column))
            })
    }

    /// Split a logical cross-document selection into source-local byte ranges.
    /// The result omits structural boundary rows and never includes titles.
    pub fn selection_ranges(
        &self,
        start: DocumentPosition<'_>,
        end: DocumentPosition<'_>,
    ) -> Result<Vec<DocumentEditRange<'a>>, ContinuousEditError> {
        let start_index = self.document_index(start.document_id)?;
        let end_index = self.document_index(end.document_id)?;
        validate_position(self.documents[start_index], start.byte_offset)?;
        validate_position(self.documents[end_index], end.byte_offset)?;
        if start_index > end_index
            || (start_index == end_index && start.byte_offset > end.byte_offset)
        {
            return Err(ContinuousEditError::ReversedRange);
        }

        if start_index == end_index {
            return Ok(vec![DocumentEditRange {
                document_id: self.documents[start_index].id,
                bytes: start.byte_offset..end.byte_offset,
            }]);
        }

        Ok((start_index..=end_index)
            .map(|index| {
                let document = &self.documents[index];
                let range = if index == start_index {
                    start.byte_offset..document.text.len()
                } else if index == end_index {
                    0..end.byte_offset
                } else {
                    0..document.text.len()
                };
                DocumentEditRange {
                    document_id: document.id,
                    bytes: range,
                }
            })
            .collect())
    }

    /// Copy a selection without copying synthetic boundary labels. Document
    /// transitions become a paragraph break in clipboard text.
    pub fn selected_text(
        &self,
        start: DocumentPosition<'_>,
        end: DocumentPosition<'_>,
    ) -> Result<String, ContinuousEditError> {
        let ranges = self.selection_ranges(start, end)?;
        let selected = ranges
            .iter()
            .filter(|range| !range.bytes.is_empty())
            .collect::<Vec<_>>();
        let mut copied = String::new();
        for (index, range) in selected.iter().enumerate() {
            let document = &self.documents[self.document_index(range.document_id)?];
            if index > 0 {
                copied.push_str("\n\n");
            }
            copied.push_str(&document.text[range.bytes.clone()]);
        }
        Ok(copied)
    }

    fn document_index(&self, id: &str) -> Result<usize, ContinuousEditError> {
        self.documents
            .iter()
            .position(|document| document.id == id)
            .ok_or_else(|| ContinuousEditError::UnknownDocument(id.to_owned()))
    }
}

/// Replace selected prose while preserving every document identity and
/// boundary. For a cross-document edit, replacement text belongs to the start
/// document; the end document retains its unselected suffix and intervening
/// documents remain present (with selected prose removed).
pub fn replace_selection(
    documents: &mut [EditableDocument],
    start: DocumentPosition<'_>,
    end: DocumentPosition<'_>,
    replacement: &str,
) -> Result<Vec<String>, ContinuousEditError> {
    let mut seen = std::collections::BTreeSet::new();
    for document in documents.iter() {
        if !seen.insert(document.id.as_str()) {
            return Err(ContinuousEditError::DuplicateDocumentId(
                document.id.clone(),
            ));
        }
    }
    let document_index = |id: &str| {
        documents
            .iter()
            .position(|document| document.id == id)
            .ok_or_else(|| ContinuousEditError::UnknownDocument(id.to_owned()))
    };
    let start_index = document_index(start.document_id)?;
    let end_index = document_index(end.document_id)?;
    validate_position(
        DocumentSource::from(&documents[start_index]),
        start.byte_offset,
    )?;
    validate_position(DocumentSource::from(&documents[end_index]), end.byte_offset)?;
    if start_index > end_index || (start_index == end_index && start.byte_offset > end.byte_offset)
    {
        return Err(ContinuousEditError::ReversedRange);
    }

    if start_index == end_index {
        let document = &mut documents[start_index];
        document
            .text
            .replace_range(start.byte_offset..end.byte_offset, replacement);
        return Ok(vec![document.id.clone()]);
    }

    // Build all replacement values before mutating any document so invalid
    // ranges and allocation failures cannot leave a partially edited set.
    let mut updated = Vec::with_capacity(end_index - start_index + 1);
    for (index, document) in documents
        .iter()
        .enumerate()
        .take(end_index + 1)
        .skip(start_index)
    {
        let source = &document.text;
        let text = if index == start_index {
            format!("{}{}", &source[..start.byte_offset], replacement)
        } else if index == end_index {
            source[end.byte_offset..].to_owned()
        } else {
            String::new()
        };
        updated.push((index, text));
    }

    let changed = updated
        .iter()
        .map(|(index, _)| documents[*index].id.clone())
        .collect();
    for (index, text) in updated {
        documents[index].text = text;
    }
    Ok(changed)
}

fn validate_position(
    document: DocumentSource<'_>,
    byte_offset: usize,
) -> Result<(), ContinuousEditError> {
    if byte_offset > document.text.len() || !document.text.is_char_boundary(byte_offset) {
        return Err(ContinuousEditError::InvalidUtf8Boundary {
            document_id: document.id.to_owned(),
            byte_offset,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document(id: &str, title: &str, text: &str) -> EditableDocument {
        EditableDocument {
            id: id.into(),
            title: title.into(),
            text: text.into(),
        }
    }

    fn sources(documents: &[EditableDocument]) -> Vec<DocumentSource<'_>> {
        documents.iter().map(DocumentSource::from).collect()
    }

    #[test]
    fn projection_borrows_text_and_boundaries_are_not_editable() {
        let documents = vec![
            document("a", "Chapter One", "First\nSecond"),
            document("b", "Chapter Two", "Third"),
        ];
        let source_documents = sources(&documents);
        let projection = ContinuousProjection::new(&source_documents).unwrap();
        assert_eq!(projection.rows().len(), 4);
        let ProjectionRow::Text { text, .. } = projection.rows()[0] else {
            panic!("the first projection row should contain source text");
        };
        assert_eq!(text.as_ptr(), documents[0].text.as_ptr());
        assert_eq!(projection.position_at(0, 3).unwrap().document_id, "a");
        assert_eq!(projection.position_at(1, 2).unwrap().byte_offset, 8);
        assert!(matches!(
            projection.rows()[2],
            ProjectionRow::Boundary { .. }
        ));
        assert!(projection.position_at(2, 0).is_none());
        assert_eq!(projection.position_at(3, 0).unwrap().document_id, "b");
    }

    #[test]
    fn terminal_grapheme_coordinates_round_trip_through_utf8_source_offsets() {
        let documents = vec![
            document("a", "One", "e\u{301}🙂x"),
            document("b", "Two", "z"),
        ];
        let source_documents = sources(&documents);
        let projection = ContinuousProjection::new(&source_documents).unwrap();

        for grapheme_column in 0..=3 {
            let source = projection.position_at_grapheme(0, grapheme_column).unwrap();
            assert_eq!(source.document_id, "a");
            assert_eq!(projection.view_position(source), Some((0, grapheme_column)));
        }
        assert!(projection.position_at_grapheme(1, 0).is_none());
        assert_eq!(
            projection.position_at_grapheme(2, 1).unwrap().byte_offset,
            1
        );
        assert_eq!(
            projection.view_position(DocumentPosition {
                document_id: "a",
                byte_offset: 1,
            }),
            None,
            "a character boundary inside a grapheme is not a visible caret position"
        );
        assert_eq!(
            projection.view_position(DocumentPosition {
                document_id: "a",
                byte_offset: 2,
            }),
            None,
            "a byte inside the combining grapheme is not a valid source position"
        );
    }

    #[test]
    fn cross_document_selection_maps_to_individual_source_ranges() {
        let documents = vec![
            document("a", "One", "alpha"),
            document("b", "Two", "middle"),
            document("c", "Three", "omega"),
        ];
        let source_documents = sources(&documents);
        let projection = ContinuousProjection::new(&source_documents).unwrap();
        let ranges = projection
            .selection_ranges(
                DocumentPosition {
                    document_id: "a",
                    byte_offset: 2,
                },
                DocumentPosition {
                    document_id: "c",
                    byte_offset: 2,
                },
            )
            .unwrap();
        assert_eq!(
            ranges,
            vec![
                DocumentEditRange {
                    document_id: "a",
                    bytes: 2..5
                },
                DocumentEditRange {
                    document_id: "b",
                    bytes: 0..6
                },
                DocumentEditRange {
                    document_id: "c",
                    bytes: 0..2
                },
            ]
        );
        assert_eq!(
            projection
                .selected_text(
                    DocumentPosition {
                        document_id: "a",
                        byte_offset: 2,
                    },
                    DocumentPosition {
                        document_id: "c",
                        byte_offset: 2,
                    },
                )
                .unwrap(),
            "pha\n\nmiddle\n\nom"
        );
        assert_eq!(
            projection
                .selected_text(
                    DocumentPosition {
                        document_id: "a",
                        byte_offset: 5,
                    },
                    DocumentPosition {
                        document_id: "b",
                        byte_offset: 0,
                    },
                )
                .unwrap(),
            ""
        );
    }

    #[test]
    fn cross_document_replacement_preserves_ids_and_unselected_text() {
        let mut documents = vec![
            document("a", "One", "alpha"),
            document("b", "Two", "middle"),
            document("c", "Three", "omega"),
        ];
        let changed = replace_selection(
            &mut documents,
            DocumentPosition {
                document_id: "a",
                byte_offset: 2,
            },
            DocumentPosition {
                document_id: "c",
                byte_offset: 2,
            },
            "X",
        )
        .unwrap();
        assert_eq!(changed, ["a", "b", "c"]);
        assert_eq!(documents[0].text, "alX");
        assert_eq!(documents[1].text, "");
        assert_eq!(documents[2].text, "ega");
        assert_eq!(
            documents
                .iter()
                .map(|doc| doc.id.as_str())
                .collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
    }

    #[test]
    fn invalid_utf8_or_reversed_ranges_leave_sources_unchanged() {
        let original = vec![document("a", "One", "café"), document("b", "Two", "text")];
        let mut documents = original.clone();
        let invalid = replace_selection(
            &mut documents,
            DocumentPosition {
                document_id: "a",
                byte_offset: 4,
            },
            DocumentPosition {
                document_id: "b",
                byte_offset: 1,
            },
            "x",
        );
        assert!(matches!(
            invalid,
            Err(ContinuousEditError::InvalidUtf8Boundary { .. })
        ));
        assert_eq!(documents, original);

        let reversed = replace_selection(
            &mut documents,
            DocumentPosition {
                document_id: "b",
                byte_offset: 1,
            },
            DocumentPosition {
                document_id: "a",
                byte_offset: 1,
            },
            "x",
        );
        assert_eq!(reversed, Err(ContinuousEditError::ReversedRange));
        assert_eq!(documents, original);
    }

    #[test]
    fn duplicate_document_identity_rejects_projection_before_editing() {
        let original = vec![
            document("same", "One", "one"),
            document("same", "Two", "two"),
        ];
        let source_documents = sources(&original);
        assert_eq!(
            ContinuousProjection::new(&source_documents).unwrap_err(),
            ContinuousEditError::DuplicateDocumentId("same".into())
        );
        let mut documents = original.clone();
        assert_eq!(
            replace_selection(
                &mut documents,
                DocumentPosition {
                    document_id: "same",
                    byte_offset: 0,
                },
                DocumentPosition {
                    document_id: "same",
                    byte_offset: 1,
                },
                "x",
            ),
            Err(ContinuousEditError::DuplicateDocumentId("same".into()))
        );
        assert_eq!(documents, original);
    }
}
