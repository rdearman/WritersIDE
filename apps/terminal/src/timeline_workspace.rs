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
                .panes()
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

impl AppState {
    pub(super) fn handle_chronology_legacy_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if let Some(rest) = cmd.strip_prefix("story-clock-origin ") {
            let fields = rest.split_whitespace().collect::<Vec<_>>();
            if fields.len() != 2 {
                return Err("use story-clock-origin YYYY-MM-DD HH:MM".into());
            }
            let date = fields[0].split('-').collect::<Vec<_>>();
            let clock = fields[1].split(':').collect::<Vec<_>>();
            if date.len() != 3 || clock.len() != 2 {
                return Err("use story-clock-origin YYYY-MM-DD HH:MM".into());
            }
            let origin = story_core::StoryCalendarOrigin::new(
                date[0].parse()?,
                date[1].parse()?,
                date[2].parse()?,
                clock[0].parse()?,
                clock[1].parse()?,
            )?;
            self.app.set_story_calendar_origin(origin)?;
            self.message = format!(
                "Story calendar starts at {}",
                origin.format_time(story_core::StoryTime::exact(0))
            );
        } else if let Some(rest) = cmd.strip_prefix("story-clock-deadline ") {
            let (name, calendar_time) = rest
                .split_once('|')
                .ok_or("use story-clock-deadline NAME | YYYY-MM-DD HH:MM")?;
            let name = name.trim();
            let calendar_time = calendar_time.trim();
            if name.is_empty() {
                return Err("deadline name cannot be empty".into());
            }
            let preferences = self.app.chronology_preferences()?;
            let origin = preferences
                .calendar_origin
                .ok_or("set the story start date/time first")?;
            if origin.parse_time(calendar_time)?.precision != story_core::TimePrecision::Exact {
                return Err("deadlines require an exact YYYY-MM-DD HH:MM value".into());
            }
            self.app.set_story_deadline(story_app::StoryDeadline {
                name: name.into(),
                calendar_time: calendar_time.into(),
            })?;
            self.message = format!("Saved story deadline “{name}” at {calendar_time}");
        } else if let Some(name) = cmd.strip_prefix("story-clock-active ") {
            let mut preferences = self.app.chronology_preferences()?;
            let name = name.trim();
            if !preferences
                .deadlines
                .iter()
                .any(|deadline| deadline.name == name)
            {
                return Err(format!("no configured story deadline named {name:?}").into());
            }
            preferences.active_deadline = Some(name.into());
            self.app.set_chronology_preferences(preferences)?;
            self.message = format!("Active story deadline: {name}");
        } else if let Some(rest) = cmd.strip_prefix("chronology ") {
            let mut preferences = self.app.chronology_preferences()?;
            match rest.trim() {
                "show" => {
                    self.message = format!(
                        "Chronology {} · missing-date prompt {}{}",
                        if preferences.enabled { "on" } else { "off" },
                        if preferences.prompt_for_missing_scene_time {
                            "on"
                        } else {
                            "off"
                        },
                        if preferences.missing_scene_time_prompt_dismissed {
                            " · prompt dismissed"
                        } else {
                            ""
                        }
                    );
                }
                "on" => {
                    preferences.enabled = true;
                    self.app.set_chronology_preferences(preferences)?;
                    self.message = "Chronology enabled for this book".into();
                }
                "off" => {
                    preferences.enabled = false;
                    self.app.set_chronology_preferences(preferences)?;
                    self.message =
                        "Chronology disabled; recorded story times were preserved".into();
                }
                "prompt-on" => {
                    preferences.prompt_for_missing_scene_time = true;
                    preferences.missing_scene_time_prompt_dismissed = false;
                    self.app.set_chronology_preferences(preferences)?;
                    self.message = "Optional missing-date reminders enabled".into();
                }
                "prompt-off" => {
                    preferences.prompt_for_missing_scene_time = false;
                    self.app.set_chronology_preferences(preferences)?;
                    self.message = "Optional missing-date reminders disabled".into();
                }
                "never" => {
                    preferences.prompt_for_missing_scene_time = false;
                    preferences.missing_scene_time_prompt_dismissed = true;
                    self.app.set_chronology_preferences(preferences)?;
                    self.message =
                        "Missing-date reminders dismissed permanently for this book".into();
                }
                _ => return Err("use chronology show|on|off|prompt-on|prompt-off|never".into()),
            }
        } else if let Some(rest) = cmd.strip_prefix("scene-time-set ") {
            let fields = rest.split('|').map(str::trim).collect::<Vec<_>>();
            let (id, start, end) = match fields.as_slice() {
                [start, end] => (
                    self.focused_scene_id()
                        .or_else(|| self.active_scene())
                        .or_else(|| match timeline_items(&self.app).get(self.selected) {
                            Some(TimelineItem::Scene(scene))
                                if self.workspace == Workspace::Timeline =>
                            {
                                Some(scene.scene.id)
                            }
                            _ => None,
                        })
                        .ok_or("open or select a scene first")?,
                    *start,
                    *end,
                ),
                [id, start, end] if !id.is_empty() => (SceneId(id.parse()?), *start, *end),
                _ => return Err("use scene-time-set START | END for the selected scene".into()),
            };
            let origin = self.app.chronology_preferences()?.calendar_origin;
            self.app.update_scene_story_time(
                id,
                parse_book_story_time(start, origin)?,
                parse_book_story_time(end, origin)?,
            )?;
            self.refresh()?;
            self.message = format!("Updated story-time bounds for scene {id}");
        } else if let Some(rest) = cmd.strip_prefix("scene-time-boundaries ") {
            let fields = rest.split_whitespace().collect::<Vec<_>>();
            if fields.len() != 3 {
                return Err(
                    "use scene-time-boundaries SCENE-UUID inclusive|exclusive inclusive|exclusive"
                        .into(),
                );
            }
            let id = SceneId(fields[0].parse()?);
            let interval = self.app.scene_story_interval(id)?;
            self.app.update_scene_story_interval(
                id,
                story_core::StoryInterval {
                    start_boundary: parse_interval_boundary(fields[1])?,
                    end_boundary: parse_interval_boundary(fields[2])?,
                    ..interval
                },
            )?;
            self.message = format!("Updated story-time boundaries for scene {id}");
        } else if let Some(rest) = cmd.strip_prefix("event-time-boundaries ") {
            let fields = rest.split_whitespace().collect::<Vec<_>>();
            if fields.len() != 3 {
                return Err(
                    "use event-time-boundaries EVENT-UUID inclusive|exclusive inclusive|exclusive"
                        .into(),
                );
            }
            let id = story_core::EventId(fields[0].parse()?);
            let interval = self.app.story_event_interval(id)?;
            self.app.update_story_event_interval(
                id,
                story_core::StoryInterval {
                    start_boundary: parse_interval_boundary(fields[1])?,
                    end_boundary: parse_interval_boundary(fields[2])?,
                    ..interval
                },
            )?;
            self.message = format!("Updated story-time boundaries for event {id}");
        } else if let Some(rest) = cmd.strip_prefix("event-time ") {
            let fields = rest.split('|').map(str::trim).collect::<Vec<_>>();
            if fields.len() != 4 || fields[0].is_empty() {
                return Err("use event-time TITLE | START | END | SOURCE-TIME".into());
            }
            let event = story_core::StoryEvent {
                id: story_core::EventId::new(),
                title: fields[0].into(),
                description: String::new(),
                start: parse_story_time_input(fields[1])?,
                end: parse_story_time_input(fields[2])?,
                source_time_text: fields[3].into(),
            };
            self.app.add_story_event(&event)?;
            self.selected = self.app.list_characters()?.len()
                + self.app.list_locations()?.len()
                + self.app.list_plotlines()?.len()
                + self
                    .app
                    .list_events()?
                    .iter()
                    .position(|candidate| candidate.id == event.id)
                    .ok_or("created event was not listed")?;
            self.switch(Workspace::StoryBible);
            self.message = format!("Created timed story event {}", event.id);
        } else if let Some(rest) = cmd.strip_prefix("event-time-set ") {
            let fields = rest.split('|').map(str::trim).collect::<Vec<_>>();
            if fields.len() != 4 || fields[0].is_empty() {
                return Err("use event-time-set EVENT-UUID | START | END | SOURCE-TIME".into());
            }
            let id = story_core::EventId(fields[0].parse()?);
            self.app.update_story_event_time(
                id,
                parse_story_time_input(fields[1])?,
                parse_story_time_input(fields[2])?,
                fields[3],
            )?;
            self.message = format!("Updated story-time bounds for event {id}");
        } else if let Some(rest) = cmd.strip_prefix("event ") {
            let (title, source_time) = rest.split_once('|').unwrap_or((rest, ""));
            let id = self.app.add_event(title.trim(), source_time.trim())?;
            self.selected = self.app.list_characters()?.len()
                + self.app.list_locations()?.len()
                + self.app.list_plotlines()?.len()
                + self
                    .app
                    .list_events()?
                    .iter()
                    .position(|event| event.id == id)
                    .ok_or("created event was not listed")?;
            self.switch(Workspace::StoryBible);
            self.message = format!("Created story event {id}");
        } else if let Some(rest) = cmd.strip_prefix("event-link ") {
            let mut parts = rest.split_whitespace();
            let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
            let event = story_core::EventId(parts.next().ok_or("missing event UUID")?.parse()?);
            let kind = parts.next().unwrap_or("depicts");
            self.app.link_event(scene, event, kind)?;
            self.message = format!("Linked event {event} to scene {scene}");
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
