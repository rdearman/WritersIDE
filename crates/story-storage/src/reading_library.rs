//! Persistent reference-library documents and their annotations.

use super::{
    AnnotationId, BookmarkId, EntityRef, LinkId, ObservedTransaction, ProjectStore,
    ReadingAnnotationDraft, ReadingAnnotationRecord, ReadingBookmarkRecord, ReadingDocumentRecord,
    ReadingDocumentRow, ReadingEntityLinkRecord, ReadingId, ReadingTermId, ReadingTermRecord,
    Result, StorageError, atomic_write, is_valid_language_tag, now, unique_contextual_occurrence,
    unique_occurrence,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uuid::Uuid;

impl ProjectStore {
    pub fn import_reading_document(
        &mut self,
        document: &story_reading::ReferenceDocument,
        source_identifier: &str,
    ) -> Result<ReadingId> {
        let expected = format!("{:x}", Sha256::digest(&document.source_bytes));
        if expected != document.sha256 {
            return Err(StorageError::Invalid(
                "reading source fingerprint does not match bytes".into(),
            ));
        }
        let id = ReadingId::new();
        let ext = match document.media_type.as_str() {
            "text/plain" => "txt",
            "text/markdown" => "md",
            "application/epub+zip" => "epub",
            _ => {
                return Err(StorageError::Invalid(
                    "unsupported reading media type".into(),
                ));
            }
        };
        let relative = format!("research/readings/{}-{expected}.{ext}", id);
        let target = self.safe_path(Path::new(&relative))?;
        atomic_write(&target, &document.source_bytes)?;
        let original_relative = if let Some(original) = &document.original_source {
            let original_hash = format!("{:x}", Sha256::digest(&original.source_bytes));
            if original_hash != original.sha256 {
                let _ = fs::remove_file(&target);
                return Err(StorageError::Invalid(
                    "original reading source fingerprint does not match bytes".into(),
                ));
            }
            let original_ext = match original.media_type.as_str() {
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => "xlsx",
                "application/vnd.oasis.opendocument.spreadsheet" => "ods",
                _ => {
                    let _ = fs::remove_file(&target);
                    return Err(StorageError::Invalid(
                        "unsupported original reading source media type".into(),
                    ));
                }
            };
            let relative = format!("research/readings/{}-source.{original_ext}", id);
            let path = self.safe_path(Path::new(&relative))?;
            if let Err(error) = atomic_write(&path, &original.source_bytes) {
                let _ = fs::remove_file(&target);
                return Err(error);
            }
            Some((relative, original.media_type.as_str(), original_hash, path))
        } else {
            None
        };
        let stamp = now();
        if document
            .language_code
            .as_deref()
            .is_some_and(|tag| !is_valid_language_tag(tag))
        {
            let _ = fs::remove_file(&target);
            if let Some((_, _, _, path)) = &original_relative {
                let _ = fs::remove_file(path);
            }
            return Err(StorageError::Invalid(
                "invalid reading document language tag".into(),
            ));
        }
        let result = (|| -> Result<()> {
            let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
            tx.execute("INSERT INTO reading_document(id,title,media_type,relative_path,source_identifier,source_sha256,extracted_text,imported_at,updated_at,language_code) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8,?9)",params![id.to_string(),document.title,document.media_type,relative,source_identifier,expected,document.extracted_text,stamp,document.language_code])?;
            if let Some((original_relative, media_type, sha256, _)) = &original_relative {
                tx.execute("INSERT INTO reading_document_original_source(document_id,media_type,relative_path,source_sha256) VALUES(?1,?2,?3,?4)", params![id.to_string(), media_type, original_relative, sha256])?;
            }
            tx.commit()?;
            Ok(())
        })();
        if let Err(error) = result {
            let _ = fs::remove_file(&target);
            if let Some((_, _, _, path)) = original_relative {
                let _ = fs::remove_file(path);
            }
            return Err(error);
        }
        Ok(id)
    }
    pub fn get_reading_document(&self, id: ReadingId) -> Result<ReadingDocumentRecord> {
        let row: ReadingDocumentRow = self.conn.query_row("SELECT d.title,d.media_type,d.relative_path,d.source_identifier,d.source_sha256,d.extracted_text,d.language_code,d.archived,o.media_type,o.relative_path,o.source_sha256 FROM reading_document d LEFT JOIN reading_document_original_source o ON o.document_id=d.id WHERE d.id=?1",[id.to_string()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?,r.get(9)?,r.get(10)?))).optional()?.ok_or_else(||StorageError::NotFound(id.to_string()))?;
        let source = fs::read(self.safe_path(Path::new(&row.2))?)?;
        if format!("{:x}", Sha256::digest(&source)) != row.4 {
            return Err(StorageError::Conflict(format!(
                "reading source {id} was modified externally"
            )));
        }
        if let (Some(relative), Some(expected)) = (&row.9, &row.10) {
            let original = fs::read(self.safe_path(Path::new(relative))?)?;
            if format!("{:x}", Sha256::digest(&original)) != *expected {
                return Err(StorageError::Conflict(format!(
                    "original reading source {id} was modified externally"
                )));
            }
        }
        Ok(ReadingDocumentRecord {
            id,
            title: row.0,
            media_type: row.1,
            relative_path: row.2,
            source_identifier: row.3,
            source_sha256: row.4,
            extracted_text: row.5,
            language_code: row.6,
            archived: row.7,
            original_source_media_type: row.8,
            original_source_relative_path: row.9,
            original_source_sha256: row.10,
        })
    }
    pub fn set_reading_document_language(
        &mut self,
        id: ReadingId,
        language_code: Option<&str>,
    ) -> Result<()> {
        if language_code.is_some_and(|tag| !is_valid_language_tag(tag)) {
            return Err(StorageError::Invalid(
                "invalid reading document language tag".into(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE reading_document SET language_code=?2,updated_at=?3 WHERE id=?1",
            params![id.to_string(), language_code, now()],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }
    pub fn list_reading_documents(&self) -> Result<Vec<ReadingDocumentRecord>> {
        self.list_reading_documents_with_archive_state(false)
    }
    pub fn list_archived_reading_documents(&self) -> Result<Vec<ReadingDocumentRecord>> {
        self.list_reading_documents_with_archive_state(true)
    }
    fn list_reading_documents_with_archive_state(
        &self,
        archived: bool,
    ) -> Result<Vec<ReadingDocumentRecord>> {
        let ids: Vec<String> = {
            let mut q = self
                .conn
                .prepare("SELECT id FROM reading_document WHERE archived=?1 ORDER BY title COLLATE NOCASE,id")?;
            q.query_map([archived], |r| r.get(0))?
                .collect::<std::result::Result<_, _>>()?
        };
        ids.into_iter()
            .map(|id| {
                let id = ReadingId(
                    Uuid::parse_str(&id).map_err(|e| StorageError::Invalid(e.to_string()))?,
                );
                self.get_reading_document(id)
            })
            .collect()
    }
    pub fn archive_reading_document(&mut self, id: ReadingId) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE reading_document SET archived=1,updated_at=?2 WHERE id=?1 AND archived=0",
            params![id.to_string(), now()],
        )?;
        if changed == 0 {
            let exists: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM reading_document WHERE id=?1)",
                [id.to_string()],
                |row| row.get(0),
            )?;
            return if exists {
                Err(StorageError::Invalid(
                    "reading document is already in Removed References".into(),
                ))
            } else {
                Err(StorageError::NotFound(id.to_string()))
            };
        }
        Ok(())
    }
    pub fn restore_reading_document(&mut self, id: ReadingId) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE reading_document SET archived=0,updated_at=?2 WHERE id=?1 AND archived=1",
            params![id.to_string(), now()],
        )?;
        if changed == 0 {
            let exists: bool = self.conn.query_row(
                "SELECT EXISTS(SELECT 1 FROM reading_document WHERE id=?1)",
                [id.to_string()],
                |row| row.get(0),
            )?;
            return if exists {
                Err(StorageError::Invalid(
                    "reading document is not in Removed References".into(),
                ))
            } else {
                Err(StorageError::NotFound(id.to_string()))
            };
        }
        Ok(())
    }
    pub fn reload_reading_document(
        &mut self,
        id: ReadingId,
        document: &story_reading::ReferenceDocument,
    ) -> Result<()> {
        let expected = format!("{:x}", Sha256::digest(&document.source_bytes));
        if expected != document.sha256 {
            return Err(StorageError::Invalid(
                "reading source fingerprint does not match bytes".into(),
            ));
        }
        let existing = self.get_reading_document(id)?;
        let ext = match document.media_type.as_str() {
            "text/plain" => "txt",
            "text/markdown" => "md",
            "application/epub+zip" => "epub",
            _ => {
                return Err(StorageError::Invalid(
                    "unsupported reading media type".into(),
                ));
            }
        };
        let relative = format!("research/readings/{}-{expected}.{ext}", id);
        let target = self.safe_path(Path::new(&relative))?;
        if existing.source_sha256 != expected {
            atomic_write(&target, &document.source_bytes)?;
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute("UPDATE reading_document SET title=?2,media_type=?3,relative_path=?4,source_sha256=?5,extracted_text=?6,language_code=?7,updated_at=?8 WHERE id=?1",params![id.to_string(),document.title,document.media_type,relative,expected,document.extracted_text,document.language_code,now()])?;
        if existing.source_sha256 != expected {
            let annotations: Vec<(String, String, String, String)> = {
                let mut q =
                    tx.prepare("SELECT id,quote,prefix_context,suffix_context FROM reading_annotation WHERE document_id=?1")?;
                q.query_map([id.to_string()], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                })?
                .collect::<std::result::Result<_, _>>()?
            };
            for (annotation, quote, prefix, suffix) in annotations {
                let found = unique_contextual_occurrence(
                    &document.extracted_text,
                    &quote,
                    &prefix,
                    &suffix,
                );
                if let Some((start, end)) = found {
                    tx.execute("UPDATE reading_annotation SET start_byte=?2,end_byte=?3,source_sha256=?4,state='current',updated_at=?5 WHERE id=?1",params![annotation,start,end,expected,now()])?;
                } else {
                    tx.execute("UPDATE reading_annotation SET source_sha256=?2,state='needs_review',updated_at=?3 WHERE id=?1",params![annotation,expected,now()])?;
                }
            }
            let bookmarks: Vec<(String, String)> = {
                let mut q =
                    tx.prepare("SELECT id,quote FROM reading_bookmark WHERE document_id=?1")?;
                q.query_map([id.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))?
                    .collect::<std::result::Result<_, _>>()?
            };
            for (bookmark, quote) in bookmarks {
                if let Some((start, _)) = unique_occurrence(&document.extracted_text, &quote) {
                    tx.execute("UPDATE reading_bookmark SET offset_byte=?2,source_sha256=?3,state='current' WHERE id=?1",params![bookmark,start,expected])?;
                } else {
                    tx.execute("UPDATE reading_bookmark SET source_sha256=?2,state='needs_review' WHERE id=?1",params![bookmark,expected])?;
                }
            }
            tx.execute("UPDATE reading_checkpoint SET state='needs_review',source_sha256=?2,updated_at=?3 WHERE document_id=?1",params![id.to_string(),expected,now()])?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn search_reading(&self, terms: &str) -> Result<Vec<(ReadingId, String, String)>> {
        if terms.trim().is_empty() {
            return Ok(Vec::new());
        }
        let mut q=self.conn.prepare("SELECT f.document_id,f.title,snippet(reading_fts,2,'[',']','…',12) FROM reading_fts f JOIN reading_document d ON d.id=f.document_id WHERE reading_fts MATCH ?1 AND d.archived=0 ORDER BY bm25(reading_fts),f.title")?;
        let rows = q.query_map([terms], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?;
        rows.map(|row| {
            let (id, title, snippet) = row?;
            Ok::<(ReadingId, String, String), rusqlite::Error>((
                ReadingId(Uuid::parse_str(&id).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                title,
                snippet,
            ))
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
    pub fn create_reading_annotation(
        &mut self,
        id: ReadingId,
        draft: &ReadingAnnotationDraft,
    ) -> Result<AnnotationId> {
        let kind = draft.kind.as_str();
        let start = draft.start_byte;
        let end = draft.end_byte;
        let quote = draft.quote.as_str();
        let body = draft.body.as_str();
        let prefix = draft.prefix_context.as_str();
        let suffix = draft.suffix_context.as_str();
        if !matches!(kind, "highlight" | "note") {
            return Err(StorageError::Invalid(
                "annotation kind must be highlight or note".into(),
            ));
        }
        let doc = self.get_reading_document(id)?;
        let a = usize::try_from(start)
            .map_err(|_| StorageError::Invalid("annotation offset overflow".into()))?;
        let b = usize::try_from(end)
            .map_err(|_| StorageError::Invalid("annotation offset overflow".into()))?;
        if a > b
            || b > doc.extracted_text.len()
            || !doc.extracted_text.is_char_boundary(a)
            || !doc.extracted_text.is_char_boundary(b)
            || doc.extracted_text.get(a..b) != Some(quote)
        {
            return Err(StorageError::Invalid(
                "annotation range must select its quoted UTF-8 passage".into(),
            ));
        }
        let aid = AnnotationId::new();
        self.conn.execute("INSERT INTO reading_annotation(id,document_id,annotation_kind,start_byte,end_byte,quote,prefix_context,suffix_context,source_sha256,body,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?11)",params![aid.to_string(),id.to_string(),kind,start,end,quote,prefix,suffix,doc.source_sha256,body,now()])?;
        Ok(aid)
    }
    pub fn list_reading_annotations(&self, id: ReadingId) -> Result<Vec<ReadingAnnotationRecord>> {
        let mut q=self.conn.prepare("SELECT id,annotation_kind,start_byte,end_byte,quote,body,state FROM reading_annotation WHERE document_id=?1 ORDER BY start_byte,id")?;
        let rows = q.query_map([id.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u64>(2)?,
                r.get::<_, u64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
            ))
        })?;
        rows.map(|row| {
            let (aid, kind, start_byte, end_byte, quote, body, state) = row?;
            Ok::<ReadingAnnotationRecord, rusqlite::Error>(ReadingAnnotationRecord {
                id: AnnotationId(Uuid::parse_str(&aid).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                document_id: id,
                kind,
                start_byte,
                end_byte,
                quote,
                body,
                state,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
    pub fn create_reading_bookmark(
        &mut self,
        id: ReadingId,
        title: &str,
        offset: u64,
    ) -> Result<BookmarkId> {
        let doc = self.get_reading_document(id)?;
        let pos = usize::try_from(offset)
            .map_err(|_| StorageError::Invalid("bookmark offset overflow".into()))?;
        if pos > doc.extracted_text.len() || !doc.extracted_text.is_char_boundary(pos) {
            return Err(StorageError::Invalid(
                "bookmark must use a valid UTF-8 text offset".into(),
            ));
        }
        let quote = doc
            .extracted_text
            .get(pos..)
            .unwrap_or("")
            .chars()
            .take(80)
            .collect::<String>();
        let bid = BookmarkId::new();
        self.conn.execute("INSERT INTO reading_bookmark(id,document_id,title,offset_byte,quote,source_sha256,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![bid.to_string(),id.to_string(),title,offset,quote,doc.source_sha256,now()])?;
        Ok(bid)
    }
    pub fn list_reading_bookmarks(&self, id: ReadingId) -> Result<Vec<ReadingBookmarkRecord>> {
        let mut q=self.conn.prepare("SELECT id,title,offset_byte,state FROM reading_bookmark WHERE document_id=?1 ORDER BY created_at,id")?;
        let rows = q.query_map([id.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u64>(2)?,
                r.get::<_, String>(3)?,
            ))
        })?;
        rows.map(|row| {
            let (bookmark, title, offset_byte, state) = row?;
            Ok::<ReadingBookmarkRecord, rusqlite::Error>(ReadingBookmarkRecord {
                id: BookmarkId(Uuid::parse_str(&bookmark).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                document_id: id,
                title,
                offset_byte,
                state,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
    pub fn set_reading_checkpoint(&mut self, id: ReadingId, progress: u64) -> Result<()> {
        let doc = self.get_reading_document(id)?;
        let offset = usize::try_from(progress)
            .map_err(|_| StorageError::Invalid("reading checkpoint overflow".into()))?;
        if offset > doc.extracted_text.len() || !doc.extracted_text.is_char_boundary(offset) {
            return Err(StorageError::Invalid(
                "checkpoint must be a valid UTF-8 byte position".into(),
            ));
        }
        self.conn.execute("INSERT INTO reading_checkpoint(document_id,progress_byte,source_sha256,updated_at) VALUES(?1,?2,?3,?4) ON CONFLICT(document_id) DO UPDATE SET progress_byte=excluded.progress_byte,source_sha256=excluded.source_sha256,state='current',updated_at=excluded.updated_at",params![id.to_string(),progress,doc.source_sha256,now()])?;
        Ok(())
    }
    pub fn reading_checkpoint(&self, id: ReadingId) -> Result<Option<u64>> {
        Ok(self.conn.query_row("SELECT progress_byte FROM reading_checkpoint WHERE document_id=?1 AND state='current'",[id.to_string()],|r|r.get(0)).optional()?)
    }
    pub fn create_reading_term(
        &mut self,
        id: ReadingId,
        kind: &str,
        name: &str,
        aliases: &str,
        description: &str,
    ) -> Result<ReadingTermId> {
        if !matches!(kind, "character" | "species" | "term") {
            return Err(StorageError::Invalid(
                "reading term kind must be character, species or term".into(),
            ));
        }
        let tid = ReadingTermId::new();
        self.conn.execute("INSERT INTO reading_term(id,document_id,term_kind,name,aliases,description) VALUES(?1,?2,?3,?4,?5,?6)",params![tid.to_string(),id.to_string(),kind,name,aliases,description])?;
        Ok(tid)
    }
    pub fn list_reading_terms(&self, id: ReadingId) -> Result<Vec<ReadingTermRecord>> {
        let mut q=self.conn.prepare("SELECT id,term_kind,name,aliases,description FROM reading_term WHERE document_id=?1 ORDER BY term_kind,name COLLATE NOCASE")?;
        let rows = q.query_map([id.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        rows.map(|row| {
            let (term, kind, name, aliases, description) = row?;
            Ok::<ReadingTermRecord, rusqlite::Error>(ReadingTermRecord {
                id: ReadingTermId(Uuid::parse_str(&term).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                kind,
                name,
                aliases,
                description,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
    pub fn link_reading_entity(
        &mut self,
        document: ReadingId,
        annotation: Option<AnnotationId>,
        target: EntityRef,
        relation: &str,
    ) -> Result<()> {
        let id = LinkId::new();
        self.conn.execute("INSERT INTO reading_entity_link(id,document_id,annotation_id,target_kind,target_id,relation) VALUES(?1,?2,?3,?4,?5,?6)",params![id.to_string(),document.to_string(),annotation.map(|a|a.to_string()),target.kind(),target.id(),relation])?;
        Ok(())
    }
    pub fn reading_entity_links(
        &self,
        document: ReadingId,
    ) -> Result<Vec<ReadingEntityLinkRecord>> {
        let mut stmt = self.conn.prepare("SELECT id,annotation_id,target_kind,target_id,relation FROM reading_entity_link WHERE document_id=?1 ORDER BY id")?;
        let rows = stmt.query_map([document.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        rows.map(|row| {
            let (id, annotation, target_kind, target_id, relation) = row?;
            let parse = |value: String| {
                Uuid::parse_str(&value).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
            };
            Ok(ReadingEntityLinkRecord {
                id: LinkId(parse(id)?),
                annotation_id: annotation.map(parse).transpose()?.map(AnnotationId),
                target_kind,
                target_id,
                relation,
            })
        })
        .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()
        .map_err(StorageError::from)
    }
}
