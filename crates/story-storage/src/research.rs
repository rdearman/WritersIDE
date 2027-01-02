//! Persistent research-document records and source content.

use rusqlite::{OptionalExtension, params};
use story_core::ResearchId;
use uuid::Uuid;

use super::{ProjectStore, ResearchSummary, Result, StorageError, now};

impl ProjectStore {
    pub fn create_research_item(
        &mut self,
        title: &str,
        body: &str,
        media_type: &str,
        source_path: Option<&str>,
        source_sha256: Option<&str>,
    ) -> Result<ResearchId> {
        let id = ResearchId::new();
        self.conn.execute(
            "INSERT INTO research_item(id,title,body,media_type,source_path,source_sha256,created_at,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?7)",
            params![id.to_string(), title, body, media_type, source_path, source_sha256, now()],
        )?;
        Ok(id)
    }

    pub fn load_research_text(&self, id: ResearchId) -> Result<String> {
        self.conn
            .query_row(
                "SELECT body FROM research_item WHERE id=?1",
                [id.to_string()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(id.to_string()))
    }

    pub fn list_research_items(&self) -> Result<Vec<ResearchSummary>> {
        let mut query = self.conn.prepare(
            "SELECT id,title,media_type,source_path FROM research_item ORDER BY title COLLATE NOCASE,id",
        )?;
        let rows = query.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?;
        rows.map(|row| {
            let (id, title, media_type, source_path) = row?;
            Ok::<ResearchSummary, rusqlite::Error>(ResearchSummary {
                id: ResearchId(Uuid::parse_str(&id).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                title,
                media_type,
                source_path,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }
}
