//! Writing-session statistics and goal command workflows.
//!
//! These commands retain the existing persistence services and project time semantics.

use super::*;

pub(super) fn handle(state: &mut AppState, cmd: &str) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(value) = cmd.strip_prefix("writing-stats ") {
        match value.trim() {
            "on" => {
                if state.writing_session.is_none() {
                    let scene_id = if state
                        .focused_registered_buffer_identity()
                        .is_some_and(|id| id.starts_with("content-unit:"))
                    {
                        None
                    } else {
                        state.focused_scene_id().or_else(|| state.active_scene())
                    };
                    let initial_words = state.current_writing_words(scene_id)?;
                    let id = state.app.start_writing_session(scene_id, initial_words)?;
                    state.writing_session = Some(ActiveWritingSession { id, scene_id });
                }
                state.writing_stats_enabled = true;
                state.message =
                    "Local writing session started; manuscript text is never logged".into();
            }
            "off" => {
                if let Some(session) = state.writing_session.as_ref() {
                    let end_words = state.current_writing_words(session.scene_id)?;
                    state
                        .app
                        .finish_writing_session(&session.id, end_words, false)?;
                    state.writing_session = None;
                }
                state.writing_stats_enabled = false;
                state.message = "Writing statistics disabled; session words recorded".into();
            }
            "report" => {
                state.message = format!(
                    "{} · {} typed chars · {} pasted chars · {} saves",
                    if state.writing_stats_enabled {
                        "enabled"
                    } else {
                        "disabled"
                    },
                    state.typed_characters,
                    state.pasted_characters,
                    state.successful_saves
                );
            }
            "reset" => {
                state.typed_characters = 0;
                state.pasted_characters = 0;
                state.successful_saves = 0;
                state.message = "Local aggregate writing counts reset".into();
            }
            _ => return Err("use writing-stats on|off|report|reset".into()),
        }
    } else if let Some(rest) = cmd.strip_prefix("goal-create ") {
        let mut parts = rest
            .splitn(8, char::is_whitespace)
            .filter(|part| !part.is_empty());
        let start = parts.next().ok_or("goal-create requires start date")?;
        let end = parts.next().ok_or("goal-create requires end date")?;
        let target = parts
            .next()
            .ok_or("goal-create requires target words")?
            .parse::<i64>()?;
        let baseline = parts
            .next()
            .ok_or("goal-create requires baseline words")?
            .parse::<i64>()?;
        let time_zone = parts
            .next()
            .ok_or("goal-create requires UTC or a fixed offset")?;
        let success_metric = parts.next().ok_or("goal-create requires raw or real")?;
        let scope = parts
            .next()
            .ok_or("goal-create requires project or a scene UUID")?;
        let title = parts.next().ok_or("goal-create requires a title")?.trim();
        if title.is_empty() {
            return Err("goal title cannot be empty".into());
        }
        let scope_scene_id = if scope == "project" {
            None
        } else {
            Some(SceneId(scope.parse()?))
        };
        let id = state
            .app
            .create_writing_goal(&story_storage::NewWritingGoal {
                title: title.into(),
                scope_scene_id,
                start_date: start.into(),
                end_date: end.into(),
                target_words: target,
                baseline_words: baseline,
                time_zone: time_zone.into(),
                word_count_policy: "unicode-word-boundaries".into(),
                success_metric: success_metric.into(),
            })?;
        state.message = format!("Created writing goal {id}");
    } else if cmd == "goal-list" {
        state.message = state
            .app
            .list_writing_goals(false)?
            .into_iter()
            .map(|goal| {
                format!(
                    "{} · {} · {}–{} · target {} · baseline {} · {} metric",
                    goal.id,
                    goal.title,
                    goal.start_date,
                    goal.end_date,
                    goal.target_words,
                    goal.baseline_words,
                    goal.success_metric
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
    } else if let Some(rest) = cmd.strip_prefix("goal-events ") {
        let goal_id = rest.trim();
        state.message = state
            .app
            .list_writing_goal_events(goal_id)?
            .into_iter()
            .map(|event| {
                format!(
                    "{} · {} · source {} · fingerprint {} · raw {} · real {} · {} · {}",
                    event.id,
                    event.origin,
                    event.source_identifier,
                    event.source_fingerprint,
                    event.raw_delta,
                    event.real_delta,
                    event.reconciliation_state,
                    event.detail
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
    } else if let Some(rest) = cmd.strip_prefix("goal-record ") {
        let mut parts = rest
            .splitn(9, char::is_whitespace)
            .filter(|part| !part.is_empty());
        let goal_id = parts.next().ok_or("goal-record requires a goal UUID")?;
        let occurred_at = parts
            .next()
            .ok_or("goal-record requires a Unix timestamp")?
            .parse::<i64>()?;
        let origin = parts.next().ok_or("goal-record requires an origin")?;
        let source_identifier = parts
            .next()
            .ok_or("goal-record requires a source identifier")?;
        let source_fingerprint = parts.next().ok_or("goal-record requires a fingerprint")?;
        let scene = parts
            .next()
            .ok_or("goal-record requires a scene UUID or none")?;
        let scene_id = if scene == "none" {
            None
        } else {
            Some(SceneId(scene.parse()?))
        };
        let raw_delta = parts
            .next()
            .ok_or("goal-record requires a raw word delta")?
            .parse::<i64>()?;
        let real_delta = parts
            .next()
            .ok_or("goal-record requires a real word delta")?
            .parse::<i64>()?;
        let detail = parts.next().unwrap_or("").trim();
        let id = state
            .app
            .record_writing_goal_event(&story_storage::NewWritingGoalEvent {
                goal_id: goal_id.into(),
                occurred_at,
                origin: origin.into(),
                source_identifier: source_identifier.into(),
                source_fingerprint: source_fingerprint.into(),
                scene_id,
                raw_delta,
                real_delta,
                detail: detail.into(),
            })?;
        state.message = format!("Recorded writing event {id}");
    } else if let Some(rest) = cmd.strip_prefix("goal-progress ") {
        let goal_id = rest.trim();
        let as_of = time::OffsetDateTime::now_utc().unix_timestamp();
        state.message = state
            .app
            .writing_goal_progress(goal_id, as_of)?
            .into_iter()
            .map(|point| {
                format!(
                    "{} target={} raw={} real={}{}",
                    point.date,
                    point.target_words,
                    point
                        .raw_words
                        .map_or_else(|| "future".into(), |value| value.to_string()),
                    point
                        .real_words
                        .map_or_else(|| "future".into(), |value| value.to_string()),
                    if point.projected { " projected" } else { "" }
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
    } else if let Some(rest) = cmd.strip_prefix("goal-weekly ") {
        let goal_id = rest.trim();
        state.message = writing_goal_weekly_rows(&state.app, goal_id)?.join(" | ");
    } else if let Some(rest) = cmd.strip_prefix("goal-archive ") {
        state.app.archive_writing_goal(rest.trim())?;
        state.message = format!("Archived writing goal {}", rest.trim());
    } else if let Some(rest) = cmd.strip_prefix("goal-reconcile ") {
        let mut parts = rest
            .splitn(5, char::is_whitespace)
            .filter(|part| !part.is_empty());
        let event_id = parts
            .next()
            .ok_or("goal-reconcile requires an event UUID")?;
        let expected_hash = parts
            .next()
            .ok_or("goal-reconcile requires the inspected fingerprint")?;
        let raw = parts
            .next()
            .ok_or("goal-reconcile requires corrected raw words")?
            .parse::<i64>()?;
        let real = parts
            .next()
            .ok_or("goal-reconcile requires corrected real words")?
            .parse::<i64>()?;
        let reason = parts
            .next()
            .ok_or("goal-reconcile requires a reason")?
            .trim();
        let new_id =
            state
                .app
                .reconcile_writing_goal_event(event_id, expected_hash, raw, real, reason)?;
        state.message = format!("Recorded correction as event {new_id}");
    } else {
        return Ok(false);
    }
    Ok(true)
}
