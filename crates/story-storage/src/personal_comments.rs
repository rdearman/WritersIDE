//! Anchored personal comments attached to manuscript passages.

use super::{ObservedTransaction, PersonalCommentRecord, ProjectStore, Result, StorageError, now};
use rusqlite::{TransactionBehavior, params};
use story_core::{AnchorId, PersonalCommentId, SceneId};
use uuid::Uuid;

impl ProjectStore {
    pub fn create_personal_comment(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        body: &str,
    ) -> Result<PersonalCommentId> {
        if body.trim().is_empty() {
            return Err(StorageError::Invalid("comment text cannot be empty".into()));
        }
        let (text, hash) = self.load_text(scene)?;
        let start_usize = usize::try_from(start)
            .map_err(|_| StorageError::Invalid("comment offset overflow".into()))?;
        let end_usize = usize::try_from(end)
            .map_err(|_| StorageError::Invalid("comment offset overflow".into()))?;
        if quote.is_empty()
            || start_usize > end_usize
            || end_usize > text.len()
            || !text.is_char_boundary(start_usize)
            || !text.is_char_boundary(end_usize)
            || text.get(start_usize..end_usize) != Some(quote)
        {
            return Err(StorageError::Invalid(
                "comment offsets must select the supplied UTF-8 passage".into(),
            ));
        }
        let prefix = &text[..start_usize];
        let suffix = &text[end_usize..];
        let prefix = prefix
            .chars()
            .rev()
            .take(32)
            .collect::<String>()
            .chars()
            .rev()
            .collect::<String>();
        let suffix = suffix.chars().take(32).collect::<String>();
        let anchor_id = AnchorId::new();
        let comment_id = PersonalCommentId::new();
        let transaction =
            ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        transaction.execute(
            "INSERT INTO passage_anchor(id,scene_id,start_byte,end_byte,quote,prefix_context,suffix_context,source_sha256,state,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'current',?9,?9)",
            params![anchor_id.to_string(), scene.to_string(), start, end, quote, prefix, suffix, hash, now()],
        )?;
        transaction.execute(
            "INSERT INTO personal_comment(id,scene_id,anchor_id,body,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?5)",
            params![comment_id.to_string(), scene.to_string(), anchor_id.to_string(), body.trim(), now()],
        )?;
        transaction.commit()?;
        Ok(comment_id)
    }

    pub fn list_scene_comments(&self, scene: SceneId) -> Result<Vec<PersonalCommentRecord>> {
        let mut query = self.conn.prepare(
            "SELECT c.id,c.anchor_id,c.body,c.state,a.quote,a.start_byte,a.end_byte,a.state FROM personal_comment c LEFT JOIN passage_anchor a ON a.id=c.anchor_id WHERE c.scene_id=?1 ORDER BY COALESCE(a.start_byte,0),c.created_at,c.id",
        )?;
        let rows = query.query_map([scene.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<u64>>(5)?,
                row.get::<_, Option<u64>>(6)?,
                row.get::<_, Option<String>>(7)?,
            ))
        })?;
        rows.map(|row| {
            let (id, anchor, body, state, quote, start_byte, end_byte, anchor_state) = row?;
            Ok(PersonalCommentRecord {
                id: PersonalCommentId(Uuid::parse_str(&id).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                scene_id: scene,
                anchor_id: anchor
                    .map(|value| {
                        Uuid::parse_str(&value).map(AnchorId).map_err(|error| {
                            rusqlite::Error::FromSqlConversionFailure(
                                1,
                                rusqlite::types::Type::Text,
                                Box::new(error),
                            )
                        })
                    })
                    .transpose()?,
                quote,
                start_byte,
                end_byte,
                anchor_state,
                body,
                state,
            })
        })
        .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()
        .map_err(StorageError::from)
    }

    pub fn set_personal_comment_state(
        &mut self,
        comment: PersonalCommentId,
        state: &str,
    ) -> Result<()> {
        if !matches!(state, "open" | "resolved") {
            return Err(StorageError::Invalid(
                "comment state must be open or resolved".into(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE personal_comment SET state=?2,updated_at=?3 WHERE id=?1",
            params![comment.to_string(), state, now()],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(comment.to_string()));
        }
        Ok(())
    }
}
