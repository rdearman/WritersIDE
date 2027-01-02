//! Persisted spatial planning-board entities and connectors.

use super::{
    PlanningBoardConnectorRecord, PlanningBoardItemRecord, PlanningBoardSummary, ProjectStore,
    Result, StorageError, now,
};
use rusqlite::params;
use story_core::{PlanningBoardConnectorId, PlanningBoardId, PlanningBoardItemId};
use uuid::Uuid;

impl ProjectStore {
    pub fn create_planning_board(&mut self, title: &str) -> Result<PlanningBoardId> {
        if title.trim().is_empty() {
            return Err(StorageError::Invalid(
                "planning board title cannot be empty".into(),
            ));
        }
        let id = PlanningBoardId::new();
        let timestamp = now();
        self.conn.execute(
            "INSERT INTO planning_board(id,title,created_at,updated_at) VALUES(?1,?2,?3,?3)",
            params![id.to_string(), title.trim(), timestamp],
        )?;
        Ok(id)
    }

    pub fn list_planning_boards(&self) -> Result<Vec<PlanningBoardSummary>> {
        let mut statement = self
            .conn
            .prepare("SELECT id,title FROM planning_board ORDER BY title COLLATE NOCASE,id")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.map(|row| {
            let (id, title) = row?;
            Ok::<_, rusqlite::Error>(PlanningBoardSummary {
                id: PlanningBoardId(Uuid::parse_str(&id).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                title,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }

    pub fn add_planning_board_item(
        &mut self,
        board: PlanningBoardId,
        kind: &str,
        entity_id: &str,
        x: f64,
        y: f64,
        note: &str,
    ) -> Result<PlanningBoardItemId> {
        const KINDS: &[&str] = &[
            "scene",
            "character",
            "plotline",
            "location",
            "event",
            "object",
        ];
        if !KINDS.contains(&kind) || !x.is_finite() || !y.is_finite() {
            return Err(StorageError::Invalid(
                "invalid board item kind or coordinates".into(),
            ));
        }
        let id = PlanningBoardItemId::new();
        self.conn.execute("INSERT INTO planning_board_item(id,board_id,entity_kind,entity_id,x,y,note) VALUES(?1,?2,?3,?4,?5,?6,?7)", params![id.to_string(), board.to_string(), kind, entity_id, x, y, note])?;
        Ok(id)
    }

    pub fn list_planning_board_items(
        &self,
        board: PlanningBoardId,
    ) -> Result<Vec<PlanningBoardItemRecord>> {
        let mut stmt = self.conn.prepare("SELECT id,entity_kind,entity_id,x,y,width,height,note FROM planning_board_item WHERE board_id=?1 ORDER BY y,x,id")?;
        let rows = stmt.query_map([board.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, f64>(3)?,
                r.get::<_, f64>(4)?,
                r.get::<_, f64>(5)?,
                r.get::<_, f64>(6)?,
                r.get::<_, String>(7)?,
            ))
        })?;
        rows.map(|row| {
            let (id, entity_kind, entity_id, x, y, width, height, note) = row?;
            Ok::<_, rusqlite::Error>(PlanningBoardItemRecord {
                id: PlanningBoardItemId(Uuid::parse_str(&id).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?),
                board_id: board,
                entity_kind,
                entity_id,
                x,
                y,
                width,
                height,
                note,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }

    pub fn list_planning_board_connectors(
        &self,
        board: PlanningBoardId,
    ) -> Result<Vec<PlanningBoardConnectorRecord>> {
        let mut stmt = self.conn.prepare("SELECT id,source_item_id,target_item_id,label FROM planning_board_connector WHERE board_id=?1 ORDER BY id")?;
        let rows = stmt.query_map([board.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        rows.map(|row| {
            let (id, source, target, label) = row?;
            let parse = |value: String| {
                Uuid::parse_str(&value).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })
            };
            Ok::<_, rusqlite::Error>(PlanningBoardConnectorRecord {
                id: PlanningBoardConnectorId(parse(id)?),
                board_id: board,
                source_item_id: PlanningBoardItemId(parse(source)?),
                target_item_id: PlanningBoardItemId(parse(target)?),
                label,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }

    pub fn move_planning_board_item(
        &mut self,
        item: PlanningBoardItemId,
        x: f64,
        y: f64,
    ) -> Result<()> {
        if !x.is_finite() || !y.is_finite() {
            return Err(StorageError::Invalid(
                "board coordinates must be finite".into(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE planning_board_item SET x=?2,y=?3 WHERE id=?1",
            params![item.to_string(), x, y],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(item.to_string()));
        }
        Ok(())
    }

    pub fn resize_planning_board_item(
        &mut self,
        item: PlanningBoardItemId,
        width: f64,
        height: f64,
    ) -> Result<()> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(StorageError::Invalid(
                "planning card width and height must be finite positive values".into(),
            ));
        }
        if self.conn.execute(
            "UPDATE planning_board_item SET width=?2,height=?3 WHERE id=?1",
            params![item.to_string(), width, height],
        )? == 0
        {
            return Err(StorageError::NotFound(item.to_string()));
        }
        Ok(())
    }

    pub fn connect_planning_board_items(
        &mut self,
        board: PlanningBoardId,
        source: PlanningBoardItemId,
        target: PlanningBoardItemId,
        label: &str,
    ) -> Result<PlanningBoardConnectorId> {
        if source == target {
            return Err(StorageError::Invalid(
                "board connectors cannot target themselves".into(),
            ));
        }
        let id = PlanningBoardConnectorId::new();
        self.conn.execute("INSERT INTO planning_board_connector(id,board_id,source_item_id,target_item_id,label) VALUES(?1,?2,?3,?4,?5)",params![id.to_string(),board.to_string(),source.to_string(),target.to_string(),label])?;
        Ok(id)
    }
}
