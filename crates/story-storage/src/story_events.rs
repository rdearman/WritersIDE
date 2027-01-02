//! Story-event chronology, participation, dependencies, and continuity rules.

use super::{
    EventSummary, ObservedTransaction, ProjectStore, Result, StorageError, now, parse_boundary,
    precision, read_time, validate_time, write_interval_boundaries,
};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use story_core::{
    CharacterId, ContinuityRuleId, EventCharacterParticipation, EventId, EventLocationAssociation,
    EventLocationRole, EventParticipationRole, IntervalBoundary, LocationId,
    LocationIncompatibilityRule, SceneId, StoryEvent, StoryEventDependency, StoryInterval,
    StoryTime,
};
use uuid::Uuid;

impl ProjectStore {
    pub fn add_event(&mut self, id: EventId, title: &str, source_time: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO story_event(id,title,source_time_text) VALUES(?1,?2,?3)",
            params![id.to_string(), title, source_time],
        )?;
        Ok(())
    }

    pub fn add_story_event(&mut self, event: &StoryEvent) -> Result<()> {
        validate_time(event.start)?;
        validate_time(event.end)?;
        self.conn.execute("INSERT INTO story_event(id,title,description,time_nominal,time_lower,time_upper,time_precision,end_nominal,end_lower,end_upper,end_precision,source_time_text) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",params![event.id.to_string(),event.title,event.description,event.start.nominal,event.start.lower,event.start.upper,precision(event.start.precision),event.end.nominal,event.end.lower,event.end.upper,precision(event.end.precision),event.source_time_text])?;
        Ok(())
    }

    pub fn update_story_event(&mut self, event: &StoryEvent) -> Result<()> {
        validate_time(event.start)?;
        validate_time(event.end)?;
        let changed = self.conn.execute("UPDATE story_event SET title=?2,description=?3,time_nominal=?4,time_lower=?5,time_upper=?6,time_precision=?7,end_nominal=?8,end_lower=?9,end_upper=?10,end_precision=?11,source_time_text=?12 WHERE id=?1", params![event.id.to_string(),event.title,event.description,event.start.nominal,event.start.lower,event.start.upper,precision(event.start.precision),event.end.nominal,event.end.lower,event.end.upper,precision(event.end.precision),event.source_time_text])?;
        if changed == 0 {
            return Err(StorageError::NotFound(event.id.to_string()));
        }
        Ok(())
    }

    pub fn update_story_event_time(
        &mut self,
        id: EventId,
        start: StoryTime,
        end: StoryTime,
        source_time_text: &str,
    ) -> Result<()> {
        validate_time(start)?;
        validate_time(end)?;
        let changed = self.conn.execute(
            "UPDATE story_event SET time_nominal=?2,time_lower=?3,time_upper=?4,time_precision=?5,end_nominal=?6,end_lower=?7,end_upper=?8,end_precision=?9,source_time_text=?10 WHERE id=?1",
            params![id.to_string(), start.nominal, start.lower, start.upper, precision(start.precision), end.nominal, end.lower, end.upper, precision(end.precision), source_time_text],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn story_event_interval_boundaries(
        &self,
        id: EventId,
    ) -> Result<(IntervalBoundary, IntervalBoundary)> {
        let row = self.conn.query_row(
            "SELECT start_boundary,end_boundary FROM story_event_interval_boundary WHERE event_id=?1",
            [id.to_string()],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        ).optional()?;
        match row {
            Some((start, end)) => Ok((parse_boundary(&start)?, parse_boundary(&end)?)),
            None => Ok((IntervalBoundary::Inclusive, IntervalBoundary::Inclusive)),
        }
    }

    pub fn update_story_event_interval(
        &mut self,
        id: EventId,
        interval: StoryInterval,
    ) -> Result<()> {
        validate_time(interval.start)?;
        validate_time(interval.end)?;
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Deferred)?;
        let changed = tx.execute(
            "UPDATE story_event SET time_nominal=?2,time_lower=?3,time_upper=?4,time_precision=?5,end_nominal=?6,end_lower=?7,end_upper=?8,end_precision=?9 WHERE id=?1",
            params![id.to_string(), interval.start.nominal, interval.start.lower, interval.start.upper, precision(interval.start.precision), interval.end.nominal, interval.end.lower, interval.end.upper, precision(interval.end.precision)],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        write_interval_boundaries(
            &tx,
            "story_event_interval_boundary",
            "event_id",
            &id.to_string(),
            interval.start_boundary,
            interval.end_boundary,
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn list_events(&self) -> Result<Vec<EventSummary>> {
        let mut q=self.conn.prepare("SELECT id,title,time_nominal,time_lower,time_upper,time_precision,end_nominal,end_lower,end_upper,end_precision,source_time_text FROM story_event ORDER BY time_nominal IS NULL,time_nominal,id")?;
        let rows = q.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, Option<i64>>(6)?,
                r.get::<_, Option<i64>>(7)?,
                r.get::<_, Option<i64>>(8)?,
                r.get::<_, String>(9)?,
                r.get::<_, String>(10)?,
            ))
        })?;
        let raw = rows.collect::<std::result::Result<Vec<_>, _>>()?;
        raw.into_iter()
            .map(|row| {
                let start = read_time(row.2, row.3, row.4, &row.5)?;
                let end = read_time(row.6, row.7, row.8, &row.9)?;
                Ok(EventSummary {
                    id: EventId(
                        Uuid::parse_str(&row.0).map_err(|e| {
                            StorageError::Invalid(format!("invalid event UUID: {e}"))
                        })?,
                    ),
                    title: row.1,
                    nominal_time: start.nominal,
                    start,
                    end,
                    source_time: row.10,
                })
            })
            .collect()
    }

    pub fn link_event(&mut self, scene: SceneId, event: EventId, kind: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO scene_event(scene_id,event_id,relationship_kind) VALUES(?1,?2,?3)",
            params![scene.to_string(), event.to_string(), kind],
        )?;
        Ok(())
    }

    pub fn set_scene_event_links(
        &mut self,
        scene: SceneId,
        links: &[(EventId, String)],
    ) -> Result<()> {
        let mut unique = std::collections::BTreeSet::new();
        for (event, relationship) in links {
            if !unique.insert((*event, relationship.as_str())) {
                return Err(StorageError::Invalid(
                    "a Scene cannot contain the same story-event relationship twice".into(),
                ));
            }
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM scene_event WHERE scene_id=?1",
            [scene.to_string()],
        )?;
        for (event, relationship) in links {
            tx.execute(
                "INSERT INTO scene_event(scene_id,event_id,relationship_kind) VALUES(?1,?2,?3)",
                params![scene.to_string(), event.to_string(), relationship],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn scene_event_links(&self, scene: SceneId) -> Result<Vec<(EventId, String)>> {
        let mut query = self.conn.prepare("SELECT event_id,relationship_kind FROM scene_event WHERE scene_id=?1 ORDER BY event_id,relationship_kind")?;
        query
            .query_map([scene.to_string()], |row| {
                let id: String = row.get(0)?;
                Ok((
                    EventId(Uuid::parse_str(&id).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            0,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?),
                    row.get(1)?,
                ))
            })?
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn set_event_characters(
        &mut self,
        event: EventId,
        participants: &[EventCharacterParticipation],
    ) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM story_event_character WHERE event_id=?1",
            [event.to_string()],
        )?;
        for participant in participants {
            tx.execute(
                "INSERT INTO story_event_character(event_id,character_id,role) VALUES(?1,?2,?3)",
                params![
                    event.to_string(),
                    participant.character_id.to_string(),
                    participant.role.as_str()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn event_characters(&self, event: EventId) -> Result<Vec<EventCharacterParticipation>> {
        let mut query = self.conn.prepare(
            "SELECT character_id,role FROM story_event_character WHERE event_id=?1 ORDER BY character_id,role",
        )?;
        let rows = query.query_map([event.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.map(|row| {
            let (id, role) = row?;
            let character_id = CharacterId(Uuid::parse_str(&id).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?);
            let role = match role.as_str() {
                "participant" => EventParticipationRole::Participant,
                "witness" => EventParticipationRole::Witness,
                "cause" => EventParticipationRole::Cause,
                "affected" => EventParticipationRole::Affected,
                _ => return Err(StorageError::Invalid(format!("unknown event role: {role}"))),
            };
            Ok(EventCharacterParticipation { character_id, role })
        })
        .collect()
    }

    pub fn set_event_locations(
        &mut self,
        event: EventId,
        locations: &[EventLocationAssociation],
    ) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "DELETE FROM story_event_location WHERE event_id=?1",
            [event.to_string()],
        )?;
        for location in locations {
            tx.execute(
                "INSERT INTO story_event_location(event_id,location_id,role) VALUES(?1,?2,?3)",
                params![
                    event.to_string(),
                    location.location_id.to_string(),
                    location.role.as_str()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn set_event_relationships(
        &mut self,
        event: EventId,
        participants: &[EventCharacterParticipation],
        locations: &[EventLocationAssociation],
    ) -> Result<()> {
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM story_event WHERE id=?1)",
            [event.to_string()],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(StorageError::NotFound(event.to_string()));
        }
        tx.execute(
            "DELETE FROM story_event_character WHERE event_id=?1",
            [event.to_string()],
        )?;
        tx.execute(
            "DELETE FROM story_event_location WHERE event_id=?1",
            [event.to_string()],
        )?;
        for participant in participants {
            tx.execute(
                "INSERT INTO story_event_character(event_id,character_id,role) VALUES(?1,?2,?3)",
                params![
                    event.to_string(),
                    participant.character_id.to_string(),
                    participant.role.as_str()
                ],
            )?;
        }
        for location in locations {
            tx.execute(
                "INSERT INTO story_event_location(event_id,location_id,role) VALUES(?1,?2,?3)",
                params![
                    event.to_string(),
                    location.location_id.to_string(),
                    location.role.as_str()
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn event_locations(&self, event: EventId) -> Result<Vec<EventLocationAssociation>> {
        let mut query = self.conn.prepare(
            "SELECT location_id,role FROM story_event_location WHERE event_id=?1 ORDER BY location_id,role",
        )?;
        let rows = query.query_map([event.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        rows.map(|row| {
            let (id, role) = row?;
            let location_id = LocationId(Uuid::parse_str(&id).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?);
            let role = match role.as_str() {
                "occurred_at" => EventLocationRole::OccurredAt,
                "starts_at" => EventLocationRole::StartsAt,
                "ends_at" => EventLocationRole::EndsAt,
                _ => {
                    return Err(StorageError::Invalid(format!(
                        "unknown event location role: {role}"
                    )));
                }
            };
            Ok(EventLocationAssociation { location_id, role })
        })
        .collect()
    }

    pub fn add_event_dependency(&mut self, dependency: &StoryEventDependency) -> Result<()> {
        if !matches!(dependency.kind.as_str(), "precedes" | "requires") {
            return Err(StorageError::Invalid(
                "event dependency kind must be precedes or requires".into(),
            ));
        }
        self.conn.execute(
            "INSERT INTO story_event_dependency(predecessor_event_id,successor_event_id,dependency_kind,notes) VALUES(?1,?2,?3,?4)",
            params![dependency.predecessor.to_string(), dependency.successor.to_string(), dependency.kind, dependency.notes],
        )?;
        Ok(())
    }

    pub fn list_event_dependencies(&self) -> Result<Vec<StoryEventDependency>> {
        let mut query = self.conn.prepare("SELECT predecessor_event_id,successor_event_id,dependency_kind,notes FROM story_event_dependency ORDER BY predecessor_event_id,successor_event_id,dependency_kind")?;
        query
            .query_map([], |row| {
                let predecessor: String = row.get(0)?;
                let successor: String = row.get(1)?;
                Ok((
                    predecessor,
                    successor,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            })?
            .map(|row| {
                let (predecessor, successor, kind, notes) = row?;
                Ok(StoryEventDependency {
                    predecessor: EventId(
                        Uuid::parse_str(&predecessor)
                            .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    ),
                    successor: EventId(
                        Uuid::parse_str(&successor)
                            .map_err(|error| StorageError::Invalid(error.to_string()))?,
                    ),
                    kind,
                    notes,
                })
            })
            .collect()
    }

    pub fn update_event_dependency(&mut self, dependency: &StoryEventDependency) -> Result<()> {
        if !matches!(dependency.kind.as_str(), "precedes" | "requires") {
            return Err(StorageError::Invalid(
                "event dependency kind must be precedes or requires".into(),
            ));
        }
        if self.conn.execute(
            "UPDATE story_event_dependency SET notes=?4 WHERE predecessor_event_id=?1 AND successor_event_id=?2 AND dependency_kind=?3",
            params![dependency.predecessor.to_string(), dependency.successor.to_string(), dependency.kind, dependency.notes],
        )? == 0 {
            return Err(StorageError::NotFound(format!(
                "event dependency {} -> {} ({})",
                dependency.predecessor, dependency.successor, dependency.kind
            )));
        }
        Ok(())
    }

    pub fn remove_event_dependency(
        &mut self,
        predecessor: EventId,
        successor: EventId,
        kind: &str,
    ) -> Result<()> {
        if self.conn.execute(
            "DELETE FROM story_event_dependency WHERE predecessor_event_id=?1 AND successor_event_id=?2 AND dependency_kind=?3",
            params![predecessor.to_string(), successor.to_string(), kind],
        )? == 0 {
            return Err(StorageError::NotFound(format!(
                "event dependency {predecessor} -> {successor} ({kind})"
            )));
        }
        Ok(())
    }

    pub fn add_location_incompatibility_rule(
        &mut self,
        rule: &LocationIncompatibilityRule,
    ) -> Result<()> {
        if rule.first_location == rule.second_location {
            return Err(StorageError::Invalid(
                "an incompatibility rule must name two different locations".into(),
            ));
        }
        let (first, second) = if rule.first_location.to_string() < rule.second_location.to_string()
        {
            (rule.first_location, rule.second_location)
        } else {
            (rule.second_location, rule.first_location)
        };
        self.conn.execute(
            "INSERT INTO location_incompatibility_rule(id,first_location_id,second_location_id,description,enabled,created_at) VALUES(?1,?2,?3,?4,?5,?6)",
            params![rule.id.to_string(), first.to_string(), second.to_string(), rule.description, rule.enabled, now()],
        )?;
        Ok(())
    }

    pub fn list_location_incompatibility_rules(&self) -> Result<Vec<LocationIncompatibilityRule>> {
        let mut statement = self.conn.prepare(
            "SELECT id,first_location_id,second_location_id,description,enabled FROM location_incompatibility_rule ORDER BY id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, bool>(4)?,
            ))
        })?;
        rows.map(|row| {
            let (id, first, second, description, enabled) = row?;
            Ok::<LocationIncompatibilityRule, rusqlite::Error>(LocationIncompatibilityRule {
                id: ContinuityRuleId(Uuid::parse_str(&id).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                first_location: LocationId(Uuid::parse_str(&first).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        1,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                second_location: LocationId(Uuid::parse_str(&second).map_err(|error| {
                    rusqlite::Error::FromSqlConversionFailure(
                        2,
                        rusqlite::types::Type::Text,
                        Box::new(error),
                    )
                })?),
                description,
                enabled,
            })
        })
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(StorageError::from)
    }

    pub fn update_location_incompatibility_rule(
        &mut self,
        rule: &LocationIncompatibilityRule,
    ) -> Result<()> {
        if rule.first_location == rule.second_location {
            return Err(StorageError::Invalid(
                "an incompatibility rule must name two different locations".into(),
            ));
        }
        let (first, second) = if rule.first_location.to_string() < rule.second_location.to_string()
        {
            (rule.first_location, rule.second_location)
        } else {
            (rule.second_location, rule.first_location)
        };
        if self.conn.execute(
            "UPDATE location_incompatibility_rule SET first_location_id=?2,second_location_id=?3,description=?4,enabled=?5 WHERE id=?1",
            params![rule.id.to_string(), first.to_string(), second.to_string(), rule.description, rule.enabled],
        )? == 0 {
            return Err(StorageError::NotFound(rule.id.to_string()));
        }
        Ok(())
    }

    pub fn remove_location_incompatibility_rule(&mut self, id: ContinuityRuleId) -> Result<()> {
        if self.conn.execute(
            "DELETE FROM location_incompatibility_rule WHERE id=?1",
            [id.to_string()],
        )? == 0
        {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }
}
