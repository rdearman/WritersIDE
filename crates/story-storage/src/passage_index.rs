//! Stable passage anchors, language tags and semantic index entries.

use super::{
    ObservedTransaction, PassageAnchorRecord, PassageLanguageRecord, ProjectStore, Result,
    SemanticIndexEntryRecord, StorageError, now,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use std::{fs, path::Path};
use story_core::*;
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

impl ProjectStore {
    pub fn create_anchor(
        &mut self,
        scene: SceneId,
        start_byte: u64,
        end_byte: u64,
        quote: &str,
        prefix: &str,
        suffix: &str,
    ) -> Result<AnchorId> {
        let (text, hash) = self.load_text(scene)?;
        let start = usize::try_from(start_byte)
            .map_err(|_| StorageError::Invalid("anchor offset overflow".into()))?;
        let end = usize::try_from(end_byte)
            .map_err(|_| StorageError::Invalid("anchor offset overflow".into()))?;
        if quote.is_empty()
            || start > end
            || end > text.len()
            || !text.is_char_boundary(start)
            || !text.is_char_boundary(end)
            || text.get(start..end) != Some(quote)
        {
            return Err(StorageError::Invalid(
                "anchor offsets must select the supplied UTF-8 passage".into(),
            ));
        }
        let id = AnchorId::new();
        self.conn.execute("INSERT INTO passage_anchor(id,scene_id,start_byte,end_byte,quote,prefix_context,suffix_context,source_sha256,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?9)", params![id.to_string(),scene.to_string(),start_byte,end_byte,quote,prefix,suffix,hash,now()])?;
        Ok(id)
    }
    pub fn list_scene_anchors(&self, scene: SceneId) -> Result<Vec<PassageAnchorRecord>> {
        let mut query = self.conn.prepare("SELECT id,start_byte,end_byte,quote,state,source_sha256 FROM passage_anchor WHERE scene_id=?1 ORDER BY start_byte,id")?;
        Ok(query
            .query_map([scene.to_string()], |row| {
                let id: String = row.get(0)?;
                Ok(PassageAnchorRecord {
                    id: AnchorId(Uuid::parse_str(&id).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            0,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?),
                    scene_id: scene,
                    start_byte: row.get(1)?,
                    end_byte: row.get(2)?,
                    quote: row.get(3)?,
                    state: row.get(4)?,
                    source_hash: row.get(5)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?)
    }
    pub fn create_semantic_index_entry(
        &mut self,
        scene: SceneId,
        start_byte: u64,
        end_byte: u64,
        quote: &str,
        prefix: &str,
        suffix: &str,
        term: &str,
        subentry: Option<&str>,
        sort_as: Option<&str>,
        see: Option<&str>,
        see_also: Option<&str>,
    ) -> Result<IndexEntryId> {
        let term = term.trim();
        if term.is_empty() {
            return Err(StorageError::Invalid("index term cannot be empty".into()));
        }
        fn clean_optional(value: Option<&str>) -> Option<&str> {
            value.map(str::trim).filter(|value| !value.is_empty())
        }
        let (source, hash) = self.load_text(scene)?;
        let start = usize::try_from(start_byte)
            .map_err(|_| StorageError::Invalid("index passage offset overflow".into()))?;
        let end = usize::try_from(end_byte)
            .map_err(|_| StorageError::Invalid("index passage offset overflow".into()))?;
        if start >= end
            || end > source.len()
            || !source.is_char_boundary(start)
            || !source.is_char_boundary(end)
            || source.get(start..end) != Some(quote)
        {
            return Err(StorageError::Invalid(
                "index passage must match the current saved UTF-8 manuscript range".into(),
            ));
        }
        let id = IndexEntryId::new();
        let anchor = AnchorId::new();
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO passage_anchor(id,scene_id,start_byte,end_byte,quote,prefix_context,suffix_context,source_sha256,state,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'current',?9,?9)",
            params![anchor.to_string(),scene.to_string(),start_byte,end_byte,quote,prefix,suffix,hash,now()],
        )?;
        tx.execute(
            "INSERT INTO semantic_index_entry(id,anchor_id,term,subentry,sort_as,see,see_also,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?8)",
            params![id.to_string(),anchor.to_string(),term,clean_optional(subentry),clean_optional(sort_as),clean_optional(see),clean_optional(see_also),now()],
        )?;
        tx.commit()?;
        Ok(id)
    }
    pub fn list_semantic_index_entries(&self) -> Result<Vec<SemanticIndexEntryRecord>> {
        let mut query = self.conn.prepare(
            "SELECT i.id,i.anchor_id,i.term,i.subentry,i.sort_as,i.see,i.see_also,a.scene_id,a.start_byte,a.end_byte,a.quote,a.state FROM semantic_index_entry i JOIN passage_anchor a ON a.id=i.anchor_id ORDER BY i.term COLLATE NOCASE,i.subentry COLLATE NOCASE,a.scene_id,a.start_byte,i.id",
        )?;
        query
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let anchor_id: String = row.get(1)?;
                let scene_id: String = row.get(7)?;
                Ok((
                    id,
                    anchor_id,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    scene_id,
                    row.get::<_, u64>(8)?,
                    row.get::<_, u64>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, String>(11)?,
                ))
            })?
            .map(|row| {
                let (
                    id,
                    anchor_id,
                    term,
                    subentry,
                    sort_as,
                    see,
                    see_also,
                    scene_id,
                    start_byte,
                    end_byte,
                    quote,
                    anchor_state,
                ) = row?;
                let parse_id = |value: String| {
                    Uuid::parse_str(&value)
                        .map_err(|error| StorageError::Invalid(error.to_string()))
                };
                Ok(SemanticIndexEntryRecord {
                    entry: SemanticIndexEntry {
                        id: IndexEntryId(parse_id(id)?),
                        anchor_id: AnchorId(parse_id(anchor_id)?),
                        term,
                        subentry,
                        sort_as,
                        see,
                        see_also,
                    },
                    scene_id: SceneId(parse_id(scene_id)?),
                    start_byte,
                    end_byte,
                    quote,
                    anchor_state,
                })
            })
            .collect()
    }
    pub fn delete_semantic_index_entry(&mut self, id: IndexEntryId) -> Result<()> {
        let deleted = self.conn.execute(
            "DELETE FROM semantic_index_entry WHERE id=?1",
            [id.to_string()],
        )?;
        if deleted == 0 {
            return Err(StorageError::Invalid(format!(
                "unknown semantic index entry {id}"
            )));
        }
        Ok(())
    }
    pub fn update_semantic_index_entry(
        &mut self,
        id: IndexEntryId,
        term: &str,
        subentry: Option<&str>,
        sort_as: Option<&str>,
        see: Option<&str>,
        see_also: Option<&str>,
    ) -> Result<()> {
        let term = term.trim();
        if term.is_empty() {
            return Err(StorageError::Invalid("index term cannot be empty".into()));
        }
        fn clean_optional(value: Option<&str>) -> Option<&str> {
            value.map(str::trim).filter(|value| !value.is_empty())
        }
        let updated = self.conn.execute(
            "UPDATE semantic_index_entry SET term=?2,subentry=?3,sort_as=?4,see=?5,see_also=?6,updated_at=?7 WHERE id=?1",
            params![id.to_string(), term, clean_optional(subentry), clean_optional(sort_as), clean_optional(see), clean_optional(see_also), now()],
        )?;
        if updated == 0 {
            return Err(StorageError::Invalid(format!(
                "unknown semantic index entry {id}"
            )));
        }
        Ok(())
    }
    pub fn tag_passage_language(
        &mut self,
        scene: SceneId,
        start_byte: u64,
        end_byte: u64,
        language_code: &str,
    ) -> Result<AnchorId> {
        if !is_valid_language_tag(language_code) {
            return Err(StorageError::Invalid("invalid passage language tag".into()));
        }
        let (text, hash) = self.load_text(scene)?;
        let start = usize::try_from(start_byte)
            .map_err(|_| StorageError::Invalid("passage offset overflow".into()))?;
        let end = usize::try_from(end_byte)
            .map_err(|_| StorageError::Invalid("passage offset overflow".into()))?;
        if start >= end
            || end > text.len()
            || !text.is_char_boundary(start)
            || !text.is_char_boundary(end)
        {
            return Err(StorageError::Invalid(
                "passage range must select non-empty UTF-8 text".into(),
            ));
        }
        let quote = &text[start..end];
        let prefix = text[..start]
            .graphemes(true)
            .rev()
            .take(3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<String>();
        let suffix = text[end..].graphemes(true).take(3).collect::<String>();
        let anchor = AnchorId::new();
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO passage_anchor(id,scene_id,start_byte,end_byte,quote,prefix_context,suffix_context,source_sha256,state,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'current',?9,?9)",
            params![anchor.to_string(),scene.to_string(),start_byte,end_byte,quote,prefix,suffix,hash,now()],
        )?;
        tx.execute(
            "INSERT INTO passage_language_tag(anchor_id,language_code,created_at) VALUES(?1,?2,?3)",
            params![anchor.to_string(), language_code, now()],
        )?;
        tx.commit()?;
        Ok(anchor)
    }
    pub fn list_passage_language_tags(&self, scene: SceneId) -> Result<Vec<PassageLanguageRecord>> {
        let mut query = self.conn.prepare(
            "SELECT a.id,a.start_byte,a.end_byte,a.quote,a.state,a.source_sha256,t.language_code FROM passage_language_tag t JOIN passage_anchor a ON a.id=t.anchor_id WHERE a.scene_id=?1 ORDER BY a.start_byte,a.id",
        )?;
        query
            .query_map([scene.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, u64>(1)?,
                    row.get::<_, u64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })?
            .map(|row| {
                let (id, start_byte, end_byte, quote, state, source_hash, language_code) = row?;
                Ok(PassageLanguageRecord {
                    anchor: PassageAnchorRecord {
                        id: AnchorId(
                            Uuid::parse_str(&id)
                                .map_err(|error| StorageError::Invalid(error.to_string()))?,
                        ),
                        scene_id: scene,
                        start_byte,
                        end_byte,
                        quote,
                        state,
                        source_hash,
                    },
                    language_code,
                })
            })
            .collect()
    }
    pub fn remove_passage_language_tag(&mut self, anchor: AnchorId) -> Result<()> {
        let removed = self.conn.execute(
            "DELETE FROM passage_language_tag WHERE anchor_id=?1",
            [anchor.to_string()],
        )?;
        if removed == 0 {
            return Err(StorageError::NotFound(format!(
                "passage language tag {anchor}"
            )));
        }
        Ok(())
    }
    pub fn reanchor_passage(
        &mut self,
        anchor: AnchorId,
        start_byte: u64,
        end_byte: u64,
    ) -> Result<()> {
        let scene_text: (String, String) = self.conn.query_row(
            "SELECT c.relative_path,c.sha256 FROM passage_anchor a JOIN scene_content c ON c.scene_id=a.scene_id WHERE a.id=?1",
            [anchor.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).optional()?.ok_or_else(|| StorageError::NotFound(anchor.to_string()))?;
        let text = fs::read_to_string(self.safe_path(Path::new(&scene_text.0))?)?;
        let start = usize::try_from(start_byte)
            .map_err(|_| StorageError::Invalid("anchor offset overflow".into()))?;
        let end = usize::try_from(end_byte)
            .map_err(|_| StorageError::Invalid("anchor offset overflow".into()))?;
        let quote: String = self.conn.query_row(
            "SELECT quote FROM passage_anchor WHERE id=?1",
            [anchor.to_string()],
            |row| row.get(0),
        )?;
        if start >= end
            || end > text.len()
            || !text.is_char_boundary(start)
            || !text.is_char_boundary(end)
            || text.get(start..end) != Some(quote.as_str())
        {
            return Err(StorageError::Invalid(
                "reanchor range must select the anchor's exact UTF-8 passage".into(),
            ));
        }
        self.conn.execute("UPDATE passage_anchor SET start_byte=?2,end_byte=?3,source_sha256=?4,state='current',updated_at=?5 WHERE id=?1", params![anchor.to_string(),start_byte,end_byte,scene_text.1,now()])?;
        Ok(())
    }
}
