//! Writing-goal records, event reconciliation and calculated progress snapshots.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use story_core::SceneId;
use uuid::Uuid;

use super::{
    NewWritingActivity, NewWritingGoal, NewWritingGoalEvent, ObservedTransaction, ProjectStore,
    Result, StorageError, WritingGoalEventRecord, WritingGoalProgressPoint, WritingGoalRecord,
    hash_bytes, now,
};

impl ProjectStore {
    pub fn create_writing_goal(&mut self, goal: &NewWritingGoal) -> Result<String> {
        let start = parse_goal_date(&goal.start_date)?;
        let end = parse_goal_date(&goal.end_date)?;
        if goal.title.trim().is_empty()
            || goal.target_words <= 0
            || goal.baseline_words < 0
            || start > end
            || goal.word_count_policy.trim().is_empty()
            || !matches!(goal.success_metric.as_str(), "raw" | "real")
        {
            return Err(StorageError::Invalid(
                "invalid writing goal configuration".into(),
            ));
        }
        let offset = parse_goal_timezone_offset(&goal.time_zone)?;
        let _ = offset;
        if let Some(scene_id) = goal.scope_scene_id {
            self.conn
                .query_row(
                    "SELECT 1 FROM scene WHERE id=?1",
                    [scene_id.to_string()],
                    |_| Ok(()),
                )
                .optional()?
                .ok_or_else(|| StorageError::NotFound(format!("scene {scene_id}")))?;
        }
        let id = Uuid::new_v4().to_string();
        self.conn.execute(
            "INSERT INTO writing_goal(id,title,scope_type,scope_scene_id,start_date,end_date,target_words,baseline_words,time_zone,word_count_policy,success_metric,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                id,
                goal.title.trim(),
                if goal.scope_scene_id.is_some() { "scene" } else { "project" },
                goal.scope_scene_id.map(|scene| scene.to_string()),
                goal.start_date,
                goal.end_date,
                goal.target_words,
                goal.baseline_words,
                goal.time_zone,
                goal.word_count_policy,
                goal.success_metric,
                now()
            ],
        )?;
        let record = WritingGoalRecord {
            id: id.clone(),
            title: goal.title.trim().into(),
            scope_type: if goal.scope_scene_id.is_some() {
                "scene"
            } else {
                "project"
            }
            .into(),
            scope_scene_id: goal.scope_scene_id,
            start_date: goal.start_date.clone(),
            end_date: goal.end_date.clone(),
            target_words: goal.target_words,
            baseline_words: goal.baseline_words,
            time_zone: goal.time_zone.clone(),
            word_count_policy: goal.word_count_policy.clone(),
            success_metric: goal.success_metric.clone(),
            archived: false,
        };
        refresh_writing_goal_snapshots(&self.conn, &record, unix_now())?;
        Ok(id)
    }
    pub fn update_writing_goal(
        &mut self,
        id: &str,
        title: &str,
        target_words: i64,
        baseline_words: i64,
        success_metric: &str,
    ) -> Result<()> {
        if title.trim().is_empty()
            || target_words <= 0
            || baseline_words < 0
            || !matches!(success_metric, "raw" | "real")
        {
            return Err(StorageError::Invalid(
                "invalid writing goal settings".into(),
            ));
        }
        let changed = self.conn.execute(
            "UPDATE writing_goal SET title=?2,target_words=?3,baseline_words=?4,success_metric=?5 WHERE id=?1 AND archived=0",
            params![id, title.trim(), target_words, baseline_words, success_metric],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(format!("active writing goal {id}")));
        }
        let goal = self.get_writing_goal(id)?;
        refresh_writing_goal_snapshots(&self.conn, &goal, unix_now())?;
        Ok(())
    }
    pub fn archive_writing_goal(&mut self, id: &str) -> Result<()> {
        let changed = self.conn.execute(
            "UPDATE writing_goal SET archived=1 WHERE id=?1 AND archived=0",
            [id],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(format!("active writing goal {id}")));
        }
        Ok(())
    }
    pub fn list_writing_goals(&self, include_archived: bool) -> Result<Vec<WritingGoalRecord>> {
        let mut query = self.conn.prepare("SELECT id,title,scope_type,scope_scene_id,start_date,end_date,target_words,baseline_words,time_zone,word_count_policy,success_metric,archived FROM writing_goal WHERE (?1=1 OR archived=0) ORDER BY start_date,id")?;
        let rows = query.query_map([include_archived], writing_goal_from_row)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn record_writing_goal_event(&mut self, event: &NewWritingGoalEvent) -> Result<String> {
        if !matches!(
            event.origin.as_str(),
            "editor" | "write-or-die" | "dictation" | "import" | "manual" | "reconciliation"
        ) || event.source_identifier.trim().is_empty()
            || event.source_fingerprint.trim().is_empty()
            || event.raw_delta < 0
        {
            return Err(StorageError::Invalid("invalid writing goal event".into()));
        }
        let goal = self.get_writing_goal(&event.goal_id)?;
        if goal.archived {
            return Err(StorageError::Invalid(
                "cannot add activity to an archived writing goal".into(),
            ));
        }
        if let Some(required_scene) = goal.scope_scene_id
            && event.scene_id != Some(required_scene)
        {
            return Err(StorageError::Invalid(
                "event scene is outside the writing goal scope".into(),
            ));
        }
        let offset = parse_goal_timezone_offset(&goal.time_zone)?;
        let local_date = goal_timestamp_date(event.occurred_at, offset)?;
        if local_date < goal.start_date || local_date > goal.end_date {
            return Err(StorageError::Invalid(
                "event timestamp falls outside the inclusive writing goal dates".into(),
            ));
        }
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let id = insert_writing_goal_event(&tx, &goal, event)?;
        tx.commit()?;
        Ok(id)
    }
    pub fn record_writing_activity_for_goals(
        &mut self,
        activity: &NewWritingActivity,
    ) -> Result<usize> {
        let goals = self.list_writing_goals(false)?;
        let mut recorded = 0;
        for goal in goals {
            if goal
                .scope_scene_id
                .is_some_and(|required| Some(required) != activity.scene_id)
            {
                continue;
            }
            let offset = parse_goal_timezone_offset(&goal.time_zone)?;
            let local_date = goal_timestamp_date(activity.occurred_at, offset)?;
            if local_date < goal.start_date || local_date > goal.end_date {
                continue;
            }
            self.record_writing_goal_event(&NewWritingGoalEvent {
                goal_id: goal.id,
                occurred_at: activity.occurred_at,
                origin: activity.origin.clone(),
                source_identifier: activity.source_identifier.clone(),
                source_fingerprint: activity.source_fingerprint.clone(),
                scene_id: activity.scene_id,
                raw_delta: activity.raw_delta,
                real_delta: activity.real_delta,
                detail: activity.detail.clone(),
            })?;
            recorded += 1;
        }
        Ok(recorded)
    }
    pub fn list_writing_goal_events(&self, goal_id: &str) -> Result<Vec<WritingGoalEventRecord>> {
        let mut query = self.conn.prepare("SELECT id,goal_id,occurred_at,origin,source_identifier,source_fingerprint,scene_id,raw_delta,real_delta,reconciliation_state,detail FROM writing_goal_event WHERE goal_id=?1 ORDER BY occurred_at,id")?;
        let rows = query.query_map([goal_id], writing_goal_event_from_row)?;
        rows.collect::<std::result::Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }
    pub fn reconcile_writing_goal_event(
        &mut self,
        event_id: &str,
        expected_fingerprint: &str,
        corrected_raw_delta: i64,
        corrected_real_delta: i64,
        reason: &str,
    ) -> Result<String> {
        if expected_fingerprint.trim().is_empty()
            || corrected_raw_delta < 0
            || reason.trim().is_empty()
        {
            return Err(StorageError::Invalid(
                "event reconciliation requires an expected fingerprint, non-negative raw count, and reason".into(),
            ));
        }
        let original: WritingGoalEventRecord = self.conn.query_row(
            "SELECT id,goal_id,occurred_at,origin,source_identifier,source_fingerprint,scene_id,raw_delta,real_delta,reconciliation_state,detail FROM writing_goal_event WHERE id=?1",
            [event_id], writing_goal_event_from_row,
        ).optional()?.ok_or_else(|| StorageError::NotFound(format!("writing goal event {event_id}")))?;
        if original.source_fingerprint != expected_fingerprint
            || original.reconciliation_state != "current"
        {
            return Err(StorageError::Conflict(
                "writing goal event changed since it was inspected; reload before reconciliation"
                    .into(),
            ));
        }
        let goal = self.get_writing_goal(&original.goal_id)?;
        let corrected_fingerprint = hash_bytes(
            format!(
                "{}:{}:{}:{}:{}",
                original.source_fingerprint,
                corrected_raw_delta,
                corrected_real_delta,
                reason,
                original.id
            )
            .as_bytes(),
        );
        let replacement_id = Uuid::new_v4().to_string();
        let tx = ObservedTransaction::begin(&mut self.conn, TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE writing_goal_event SET reconciliation_state='superseded' WHERE id=?1 AND source_fingerprint=?2 AND reconciliation_state='current'",
            params![event_id, expected_fingerprint],
        )?;
        if changed != 1 {
            return Err(StorageError::Conflict(
                "writing goal event changed during reconciliation".into(),
            ));
        }
        tx.execute(
            "INSERT INTO writing_goal_event(id,goal_id,occurred_at,origin,source_identifier,source_fingerprint,scene_id,raw_delta,real_delta,reconciliation_state,detail,created_at) VALUES(?1,?2,?3,'reconciliation',?4,?5,?6,?7,?8,'current',?9,?10)",
            params![replacement_id,original.goal_id,original.occurred_at,original.id,corrected_fingerprint,original.scene_id.map(|scene| scene.to_string()),corrected_raw_delta,corrected_real_delta,reason.trim(),now()],
        )?;
        refresh_writing_goal_snapshots(&tx, &goal, original.occurred_at)?;
        tx.commit()?;
        Ok(replacement_id)
    }
    pub fn writing_goal_progress(
        &self,
        goal_id: &str,
        as_of_timestamp: i64,
    ) -> Result<Vec<WritingGoalProgressPoint>> {
        let goal = self.get_writing_goal(goal_id)?;
        let offset = parse_goal_timezone_offset(&goal.time_zone)?;
        let as_of = goal_timestamp_date(as_of_timestamp, offset)?;
        let start = parse_goal_date(&goal.start_date)?;
        let end = parse_goal_date(&goal.end_date)?;
        let total_days = i64::from(end.to_julian_day() - start.to_julian_day() + 1);
        let mut points = Vec::new();
        let mut date = start;
        loop {
            let date_text = format_goal_date(date);
            let elapsed_days = i64::from(date.to_julian_day() - start.to_julian_day() + 1);
            let target_range = goal
                .target_words
                .checked_sub(goal.baseline_words)
                .ok_or_else(|| {
                    StorageError::Invalid("writing goal target range overflow".into())
                })?;
            let target = goal
                .baseline_words
                .checked_add(
                    target_range.checked_mul(elapsed_days).ok_or_else(|| {
                        StorageError::Invalid("writing goal target overflow".into())
                    })? / total_days,
                )
                .ok_or_else(|| StorageError::Invalid("writing goal baseline overflow".into()))?;
            let projected = date_text > as_of;
            let (raw_words, real_words) = if projected {
                (None, None)
            } else {
                let end_timestamp = goal_day_start(date, offset)?
                    .checked_add(86_400)
                    .ok_or_else(|| StorageError::Invalid("writing goal day overflow".into()))?;
                let (raw, real): (i64, i64) = self.conn.query_row(
                    "SELECT COALESCE(SUM(raw_delta),0),COALESCE(SUM(real_delta),0) FROM writing_goal_event WHERE goal_id=?1 AND occurred_at < ?2 AND reconciliation_state='current'",
                    params![goal_id,end_timestamp],
                    |row| Ok((row.get(0)?,row.get(1)?)),
                )?;
                (
                    Some(goal.baseline_words.checked_add(raw).ok_or_else(|| {
                        StorageError::Invalid("writing goal raw count overflow".into())
                    })?),
                    Some(goal.baseline_words.checked_add(real).ok_or_else(|| {
                        StorageError::Invalid("writing goal real count overflow".into())
                    })?),
                )
            };
            points.push(WritingGoalProgressPoint {
                date: date_text,
                target_words: target,
                raw_words,
                real_words,
                projected,
            });
            if date >= end {
                break;
            }
            date = date
                .next_day()
                .ok_or_else(|| StorageError::Invalid("writing goal date overflow".into()))?;
        }
        Ok(points)
    }
    pub(super) fn get_writing_goal(&self, id: &str) -> Result<WritingGoalRecord> {
        self.conn.query_row(
            "SELECT id,title,scope_type,scope_scene_id,start_date,end_date,target_words,baseline_words,time_zone,word_count_policy,success_metric,archived FROM writing_goal WHERE id=?1",
            [id],
            writing_goal_from_row,
        ).optional()?.ok_or_else(|| StorageError::NotFound(format!("writing goal {id}")))
    }
}

pub(super) fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

pub(super) fn writing_goal_from_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<WritingGoalRecord> {
    let scene_id: Option<String> = row.get(3)?;
    Ok(WritingGoalRecord {
        id: row.get(0)?,
        title: row.get(1)?,
        scope_type: row.get(2)?,
        scope_scene_id: scene_id
            .map(|value| value.parse::<Uuid>().map(SceneId))
            .transpose()
            .map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    3,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?,
        start_date: row.get(4)?,
        end_date: row.get(5)?,
        target_words: row.get(6)?,
        baseline_words: row.get(7)?,
        time_zone: row.get(8)?,
        word_count_policy: row.get(9)?,
        success_metric: row.get(10)?,
        archived: row.get::<_, i64>(11)? != 0,
    })
}

fn writing_goal_event_from_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<WritingGoalEventRecord> {
    let scene_id: Option<String> = row.get(6)?;
    Ok(WritingGoalEventRecord {
        id: row.get(0)?,
        goal_id: row.get(1)?,
        occurred_at: row.get(2)?,
        origin: row.get(3)?,
        source_identifier: row.get(4)?,
        source_fingerprint: row.get(5)?,
        scene_id: scene_id
            .map(|value| value.parse::<Uuid>().map(SceneId))
            .transpose()
            .map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    6,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?,
        raw_delta: row.get(7)?,
        real_delta: row.get(8)?,
        reconciliation_state: row.get(9)?,
        detail: row.get(10)?,
    })
}

fn parse_goal_date(value: &str) -> Result<time::Date> {
    let mut parts = value.split('-');
    let year = parts
        .next()
        .and_then(|part| part.parse::<i32>().ok())
        .ok_or_else(|| StorageError::Invalid("dates must use YYYY-MM-DD".into()))?;
    let month = parts
        .next()
        .and_then(|part| part.parse::<u8>().ok())
        .and_then(|month| time::Month::try_from(month).ok())
        .ok_or_else(|| StorageError::Invalid("invalid month in date".into()))?;
    let day = parts
        .next()
        .and_then(|part| part.parse::<u8>().ok())
        .ok_or_else(|| StorageError::Invalid("invalid day in date".into()))?;
    if parts.next().is_some() {
        return Err(StorageError::Invalid("dates must use YYYY-MM-DD".into()));
    }
    let date = time::Date::from_calendar_date(year, month, day)
        .map_err(|error| StorageError::Invalid(error.to_string()))?;
    if format_goal_date(date) != value {
        return Err(StorageError::Invalid(
            "dates must use zero-padded YYYY-MM-DD".into(),
        ));
    }
    Ok(date)
}

fn format_goal_date(date: time::Date) -> String {
    format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        u8::from(date.month()),
        date.day()
    )
}

pub(super) fn parse_goal_timezone_offset(value: &str) -> Result<i64> {
    if matches!(value, "UTC" | "Z") {
        return Ok(0);
    }
    let (sign, value) = if let Some(rest) = value.strip_prefix('+') {
        (1i64, rest)
    } else if let Some(rest) = value.strip_prefix('-') {
        (-1i64, rest)
    } else {
        return Err(StorageError::Invalid(
            "time zone must be UTC or a fixed offset such as +01:30".into(),
        ));
    };
    let (hours, minutes) = value
        .split_once(':')
        .ok_or_else(|| StorageError::Invalid("fixed time zone offsets use ±HH:MM".into()))?;
    let hours = hours
        .parse::<i64>()
        .map_err(|_| StorageError::Invalid("invalid time zone hours".into()))?;
    let minutes = minutes
        .parse::<i64>()
        .map_err(|_| StorageError::Invalid("invalid time zone minutes".into()))?;
    if hours > 14 || minutes > 59 || (hours == 14 && minutes != 0) {
        return Err(StorageError::Invalid(
            "time zone offset is out of range".into(),
        ));
    }
    Ok(sign * (hours * 3600 + minutes * 60))
}

pub(super) fn goal_timestamp_date(timestamp: i64, offset: i64) -> Result<String> {
    let local = timestamp
        .checked_add(offset)
        .and_then(|timestamp| time::OffsetDateTime::from_unix_timestamp(timestamp).ok())
        .ok_or_else(|| StorageError::Invalid("writing goal timestamp overflow".into()))?;
    Ok(format_goal_date(local.date()))
}

fn goal_day_start(date: time::Date, offset: i64) -> Result<i64> {
    date.midnight()
        .assume_utc()
        .unix_timestamp()
        .checked_sub(offset)
        .ok_or_else(|| StorageError::Invalid("writing goal day boundary overflow".into()))
}

pub(super) fn insert_writing_goal_event(
    conn: &Connection,
    goal: &WritingGoalRecord,
    event: &NewWritingGoalEvent,
) -> Result<String> {
    if let Some((existing_id, existing_fingerprint)) = conn
        .query_row(
            "SELECT id,source_fingerprint FROM writing_goal_event WHERE goal_id=?1 AND origin=?2 AND source_identifier=?3",
            params![event.goal_id, event.origin, event.source_identifier],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?
    {
        if existing_fingerprint == event.source_fingerprint {
            return Ok(existing_id);
        }
        return Err(StorageError::Conflict(format!(
            "source {:?} changed fingerprint; reconcile it explicitly",
            event.source_identifier
        )));
    }
    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO writing_goal_event(id,goal_id,occurred_at,origin,source_identifier,source_fingerprint,scene_id,raw_delta,real_delta,detail,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
        params![id,event.goal_id,event.occurred_at,event.origin,event.source_identifier,event.source_fingerprint,event.scene_id.map(|scene| scene.to_string()),event.raw_delta,event.real_delta,event.detail,now()],
    )?;
    refresh_writing_goal_snapshots(conn, goal, event.occurred_at)?;
    Ok(id)
}

fn refresh_writing_goal_snapshots(
    conn: &Connection,
    goal: &WritingGoalRecord,
    recorded_at: i64,
) -> Result<()> {
    let offset = parse_goal_timezone_offset(&goal.time_zone)?;
    let timestamps = {
        let mut query = conn.prepare(
            "SELECT occurred_at FROM writing_goal_event WHERE goal_id=?1 AND reconciliation_state='current' ORDER BY occurred_at",
        )?;
        query
            .query_map([&goal.id], |row| row.get::<_, i64>(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?
    };
    let mut dates = timestamps
        .into_iter()
        .map(|timestamp| goal_timestamp_date(timestamp, offset))
        .collect::<Result<std::collections::BTreeSet<_>>>()?;
    if dates.is_empty() {
        dates.insert(goal.start_date.clone());
    }
    conn.execute(
        "DELETE FROM writing_goal_snapshot WHERE goal_id=?1",
        [&goal.id],
    )?;
    for date in dates {
        upsert_writing_goal_snapshot(conn, goal, &date, recorded_at)?;
    }
    Ok(())
}

fn upsert_writing_goal_snapshot(
    conn: &Connection,
    goal: &WritingGoalRecord,
    snapshot_date: &str,
    recorded_at: i64,
) -> Result<()> {
    let offset = parse_goal_timezone_offset(&goal.time_zone)?;
    let start = parse_goal_date(&goal.start_date)?;
    let end = parse_goal_date(&goal.end_date)?;
    let date = parse_goal_date(snapshot_date)?;
    if date < start || date > end {
        return Ok(());
    }
    let total_days = i64::from(end.to_julian_day() - start.to_julian_day() + 1);
    let day_index = i64::from(date.to_julian_day() - start.to_julian_day() + 1);
    let target_range = goal
        .target_words
        .checked_sub(goal.baseline_words)
        .ok_or_else(|| StorageError::Invalid("writing goal target range overflow".into()))?;
    let target = goal
        .baseline_words
        .checked_add(
            target_range
                .checked_mul(day_index)
                .ok_or_else(|| StorageError::Invalid("writing goal target overflow".into()))?
                / total_days,
        )
        .ok_or_else(|| StorageError::Invalid("writing goal baseline overflow".into()))?;
    let boundary = goal_day_start(date, offset)?
        .checked_add(86_400)
        .ok_or_else(|| StorageError::Invalid("writing goal day boundary overflow".into()))?;
    let (raw, real): (i64, i64) = conn.query_row(
        "SELECT COALESCE(SUM(raw_delta),0),COALESCE(SUM(real_delta),0) FROM writing_goal_event WHERE goal_id=?1 AND occurred_at < ?2 AND reconciliation_state='current'",
        params![goal.id,boundary],
        |row| Ok((row.get(0)?,row.get(1)?)),
    )?;
    conn.execute(
        "INSERT INTO writing_goal_snapshot(id,goal_id,snapshot_date,recorded_at,target_words,raw_words,real_words,success_metric) VALUES(?1,?2,?3,?4,?5,?6,?7,?8) ON CONFLICT(goal_id,snapshot_date) DO UPDATE SET recorded_at=excluded.recorded_at,target_words=excluded.target_words,raw_words=excluded.raw_words,real_words=excluded.real_words,success_metric=excluded.success_metric",
        params![Uuid::new_v4().to_string(),goal.id,format_goal_date(date),recorded_at,target,goal.baseline_words.checked_add(raw).ok_or_else(|| StorageError::Invalid("writing goal raw count overflow".into()))?,goal.baseline_words.checked_add(real).ok_or_else(|| StorageError::Invalid("writing goal real count overflow".into()))?,goal.success_metric],
    )?;
    Ok(())
}
