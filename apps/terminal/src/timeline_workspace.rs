//! Story chronology and Timeline workspace projections.

use super::*;

pub(super) fn format_story_tick(tick: i64) -> String {
    let day = tick.div_euclid(story_core::STORY_TICKS_PER_DAY);
    let day_seconds = tick.rem_euclid(story_core::STORY_TICKS_PER_DAY);
    let hour = day_seconds / 3_600;
    let minute = (day_seconds % 3_600) / 60;
    let second = day_seconds % 60;
    format!("D{day} {hour:02}:{minute:02}:{second:02}")
}

pub(super) fn parse_story_time_input(
    value: &str,
) -> Result<story_core::StoryTime, Box<dyn std::error::Error>> {
    use story_core::{StoryTime, TimePrecision};
    if value == "?" {
        return Ok(StoryTime::unknown());
    }
    if let Some(value) = value.strip_prefix('~') {
        let parts = value.split(',').collect::<Vec<_>>();
        if parts.len() != 3 {
            return Err("approximate time syntax is ~NOMINAL,LOWER,UPPER".into());
        }
        return Ok(StoryTime::new(
            Some(parts[0].parse()?),
            Some(parts[1].parse()?),
            Some(parts[2].parse()?),
            TimePrecision::Approximate,
        )?);
    }
    if let Some((lower, upper)) = value.split_once("..") {
        return Ok(StoryTime::new(
            None,
            Some(lower.parse()?),
            Some(upper.parse()?),
            TimePrecision::Bounded,
        )?);
    }
    Ok(StoryTime::exact(value.parse()?))
}

pub(super) fn parse_book_story_time(
    value: &str,
    origin: Option<story_core::StoryCalendarOrigin>,
) -> Result<story_core::StoryTime, Box<dyn std::error::Error>> {
    if value.trim().as_bytes().get(4) == Some(&b'-') {
        return origin
            .ok_or("set a story start date/time before entering calendar dates")?
            .parse_time(value)
            .map_err(Into::into);
    }
    parse_story_time_input(value)
}

pub(super) fn parse_interval_boundary(
    value: &str,
) -> Result<story_core::IntervalBoundary, Box<dyn std::error::Error>> {
    match value {
        "inclusive" => Ok(story_core::IntervalBoundary::Inclusive),
        "exclusive" => Ok(story_core::IntervalBoundary::Exclusive),
        _ => Err("boundary must be inclusive or exclusive".into()),
    }
}

pub(super) fn parse_event_character_specification(
    specification: &str,
) -> Result<Vec<story_core::EventCharacterParticipation>, Box<dyn std::error::Error>> {
    if specification.trim() == "none" {
        return Ok(Vec::new());
    }
    specification
        .split(',')
        .map(|entry| {
            let (id, role) = entry.split_once('=').ok_or("expected UUID=role")?;
            let role = match role {
                "participant" => story_core::EventParticipationRole::Participant,
                "witness" => story_core::EventParticipationRole::Witness,
                "cause" => story_core::EventParticipationRole::Cause,
                "affected" => story_core::EventParticipationRole::Affected,
                _ => return Err(format!("unknown event participation role: {role}").into()),
            };
            Ok(story_core::EventCharacterParticipation {
                character_id: story_core::CharacterId(id.parse()?),
                role,
            })
        })
        .collect()
}

pub(super) fn parse_event_location_specification(
    specification: &str,
) -> Result<Vec<story_core::EventLocationAssociation>, Box<dyn std::error::Error>> {
    if specification.trim() == "none" {
        return Ok(Vec::new());
    }
    specification
        .split(',')
        .map(|entry| {
            let (id, role) = entry.split_once('=').ok_or("expected UUID=role")?;
            let role = match role {
                "occurred_at" => story_core::EventLocationRole::OccurredAt,
                "starts_at" => story_core::EventLocationRole::StartsAt,
                "ends_at" => story_core::EventLocationRole::EndsAt,
                _ => return Err(format!("unknown event location role: {role}").into()),
            };
            Ok(story_core::EventLocationAssociation {
                location_id: story_core::LocationId(id.parse()?),
                role,
            })
        })
        .collect()
}

pub(super) fn format_story_interval(time: story_core::StoryTime) -> String {
    use story_core::TimePrecision;
    match time.precision {
        TimePrecision::Unknown => "unknown".into(),
        TimePrecision::Exact => time
            .nominal
            .map(format_story_tick)
            .unwrap_or_else(|| "unknown".into()),
        TimePrecision::Approximate => {
            let nominal = time.nominal.map(format_story_tick).unwrap_or_default();
            match (time.lower, time.upper) {
                (Some(lower), Some(upper)) => format!(
                    "~{nominal} [{}–{}]",
                    format_story_tick(lower),
                    format_story_tick(upper)
                ),
                _ => format!("~{nominal}"),
            }
        }
        TimePrecision::Bounded => match (time.lower, time.upper) {
            (Some(lower), Some(upper)) => format!(
                "[{}–{}]",
                format_story_tick(lower),
                format_story_tick(upper)
            ),
            (Some(lower), None) => format!("≥{}", format_story_tick(lower)),
            (None, Some(upper)) => format!("≤{}", format_story_tick(upper)),
            (None, None) => "bounded (no limits)".into(),
        },
    }
}

pub(super) fn timeline_scene_order(app: &WriterApp) -> Vec<story_storage::SceneRecord> {
    let mut scenes = app.list_scenes(false).unwrap_or_default();
    scenes.sort_by(|first, second| {
        let first_tick = first
            .scene
            .start_time
            .nominal
            .or(first.scene.start_time.lower)
            .or(first.scene.start_time.upper);
        let second_tick = second
            .scene
            .start_time
            .nominal
            .or(second.scene.start_time.lower)
            .or(second.scene.start_time.upper);
        (first_tick.is_none(), first_tick.unwrap_or(i64::MAX))
            .cmp(&(second_tick.is_none(), second_tick.unwrap_or(i64::MAX)))
            .then_with(|| first.scene.title.cmp(&second.scene.title))
            .then_with(|| first.scene.id.cmp(&second.scene.id))
    });
    scenes
}

pub(super) fn timeline_items(app: &WriterApp) -> Vec<TimelineItem> {
    let mut items = timeline_scene_order(app)
        .into_iter()
        .map(|scene| TimelineItem::Scene(Box::new(scene)))
        .chain(
            app.list_events()
                .unwrap_or_default()
                .into_iter()
                .map(TimelineItem::Event),
        )
        .collect::<Vec<_>>();
    items.sort_by(|first, second| {
        let key = |item: &TimelineItem| match item {
            TimelineItem::Scene(scene) => (
                scene
                    .scene
                    .start_time
                    .nominal
                    .or(scene.scene.start_time.lower)
                    .or(scene.scene.start_time.upper),
                scene.scene.title.clone(),
                scene.scene.id.to_string(),
            ),
            TimelineItem::Event(event) => (
                event
                    .start
                    .nominal
                    .or(event.start.lower)
                    .or(event.start.upper),
                event.title.clone(),
                event.id.to_string(),
            ),
        };
        let first_key = key(first);
        let second_key = key(second);
        (
            first_key.0.is_none(),
            first_key.0.unwrap_or(i64::MAX),
            first_key.1,
            first_key.2,
        )
            .cmp(&(
                second_key.0.is_none(),
                second_key.0.unwrap_or(i64::MAX),
                second_key.1,
                second_key.2,
            ))
    });
    items
}

pub(super) fn calendar_story_time(app: &WriterApp, value: story_core::StoryTime) -> String {
    app.chronology_preferences()
        .ok()
        .and_then(|preferences| preferences.calendar_origin)
        .map(|origin| origin.format_time(value))
        .unwrap_or_else(|| format_story_interval(value))
}

pub(super) fn scene_duration_label(scene: &story_core::Scene) -> String {
    if scene.start_time.precision != story_core::TimePrecision::Exact
        || scene.end_time.precision != story_core::TimePrecision::Exact
    {
        return "duration unknown (date/time is approximate or missing)".into();
    }
    let Some(seconds) = scene
        .start_time
        .nominal
        .zip(scene.end_time.nominal)
        .and_then(|(start, end)| end.checked_sub(start))
    else {
        return "duration unknown".into();
    };
    if seconds < 0 {
        return "invalid interval (end before start)".into();
    }
    let days = seconds / 86_400;
    let hours = seconds % 86_400 / 3_600;
    let minutes = seconds % 3_600 / 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else {
        format!("{minutes}m")
    }
}

pub(super) fn story_clock_text(app: &WriterApp, scene_id: Option<SceneId>) -> String {
    let Ok(preferences) = app.chronology_preferences() else {
        return "Story clock unavailable".into();
    };
    if !preferences.enabled {
        return "Story clock off".into();
    }
    let Some(origin) = preferences.calendar_origin else {
        return "Story clock: set a story start date/time".into();
    };
    let Some(scene_id) = scene_id else {
        return "Story clock: select a dated scene".into();
    };
    let Ok(scene) = app.get_scene(scene_id) else {
        return "Story clock: selected scene unavailable".into();
    };
    if scene.scene.start_time.precision != story_core::TimePrecision::Exact {
        return format!("Story clock · {} · elapsed time unknown", scene.scene.title);
    }
    let Some(elapsed) = scene.scene.start_time.nominal else {
        return format!("Story clock · {} · elapsed time unknown", scene.scene.title);
    };
    let elapsed_text = if elapsed < 0 {
        format!(
            "{} before story start",
            origin.format_time(scene.scene.start_time)
        )
    } else {
        format!("elapsed {}", story_duration_compact(elapsed))
    };
    let Some(deadline_name) = preferences.active_deadline else {
        return format!("Story clock · {elapsed_text} · no active deadline");
    };
    let Some(deadline) = preferences
        .deadlines
        .iter()
        .find(|item| item.name == deadline_name)
    else {
        return format!("Story clock · {elapsed_text} · active deadline unavailable");
    };
    let Ok(deadline_time) = origin.parse_time(&deadline.calendar_time) else {
        return format!(
            "Story clock · {elapsed_text} · {} deadline is invalid",
            deadline.name
        );
    };
    if deadline_time.precision != story_core::TimePrecision::Exact {
        return format!(
            "Story clock · {elapsed_text} · {} remaining time unknown",
            deadline.name
        );
    }
    let Some(deadline_tick) = deadline_time.nominal else {
        return format!(
            "Story clock · {elapsed_text} · {} remaining time unknown",
            deadline.name
        );
    };
    let Some(difference) = deadline_tick.checked_sub(elapsed) else {
        return format!(
            "Story clock · {elapsed_text} · {} remaining time outside supported range",
            deadline.name
        );
    };
    if difference < 0 {
        format!(
            "Story clock · {elapsed_text} · {} expired {} ago",
            deadline.name,
            story_duration_compact(-difference)
        )
    } else {
        format!(
            "Story clock · {elapsed_text} · {} remaining {}",
            deadline.name,
            story_duration_compact(difference)
        )
    }
}

pub(super) fn story_duration_compact(seconds: i64) -> String {
    let hours = seconds / 3_600;
    let minutes = seconds % 3_600 / 60;
    if hours == 0 {
        format!("{minutes}m")
    } else if minutes == 0 {
        format!("{hours}h")
    } else {
        format!("{hours}h {minutes}m")
    }
}

#[cfg(test)]
pub(super) fn timeline_workspace_rows(app: &WriterApp, selected: usize) -> Vec<String> {
    let items = timeline_items(app);
    let active_scene = match items.get(selected) {
        Some(TimelineItem::Scene(scene)) => Some(scene.scene.id),
        _ => None,
    };
    timeline_workspace_rows_with_scene(app, items, active_scene)
}

pub(super) fn timeline_workspace_rows_for_state(state: &AppState, selected: usize) -> Vec<String> {
    let items = timeline_items(&state.app);
    let editor_scene = state
        .pane_states
        .get(state.pane_states.focused_id())
        .filter(|pane| pane.workspace == Workspace::Editor)
        .and_then(|pane| state.scene_id_for_pane(pane.pane_id))
        .or_else(|| {
            state
                .pane_states
                .preferred_other_pane_id
                .and_then(|pane_id| state.pane_states.get(pane_id))
                .filter(|pane| pane.workspace == Workspace::Editor)
                .and_then(|pane| state.scene_id_for_pane(pane.pane_id))
        })
        .or_else(|| {
            state
                .pane_states
                .panes
                .iter()
                .filter(|pane| pane.workspace == Workspace::Editor)
                .find_map(|pane| state.scene_id_for_pane(pane.pane_id))
        });
    let selected_scene = match items.get(selected) {
        Some(TimelineItem::Scene(scene)) => Some(scene.scene.id),
        _ => None,
    };
    timeline_workspace_rows_with_scene(&state.app, items, selected_scene.or(editor_scene))
}

pub(super) fn timeline_workspace_rows_with_scene(
    app: &WriterApp,
    items: Vec<TimelineItem>,
    active_scene: Option<SceneId>,
) -> Vec<String> {
    let mut rows = vec![story_clock_text(app, active_scene)];
    rows.extend(items.into_iter().map(|item| match item {
        TimelineItem::Scene(scene) => format!(
            "Scene · {} → {} · duration {} · {}",
            calendar_story_time(app, scene.scene.start_time),
            calendar_story_time(app, scene.scene.end_time),
            scene_duration_label(&scene.scene),
            scene.scene.title
        ),
        TimelineItem::Event(event) => format!(
            "Event · {} → {} · {} · {}",
            calendar_story_time(app, event.start),
            calendar_story_time(app, event.end),
            event.title,
            event.source_time
        ),
    }));
    rows
}
