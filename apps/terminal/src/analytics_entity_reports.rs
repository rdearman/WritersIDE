//! Narrative-entity report projections for plots, characters and locations.
//!
//! The application/report dispatcher remains in the composition layer; these
//! functions calculate report rows from domain/application data and are
//! exercised by the existing numerical analytics tests.

use super::*;

pub(super) fn analytics_plotline_coverage_rows(
    data: &[story_analysis::SceneAnalysisInput],
    plotlines: &[(String, String)],
) -> Vec<String> {
    let scene_count = data.len() as u128;
    let scene_words = data
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let mut coverage = BTreeMap::<&str, (usize, u128)>::new();
    let mut assigned_scenes = 0usize;
    for scene in data {
        let mut seen = BTreeSet::new();
        for plotline in &scene.plotlines {
            if seen.insert(plotline.id.as_str()) {
                let entry = coverage.entry(&plotline.id).or_default();
                entry.0 += 1;
                entry.1 = entry.1.saturating_add(u128::from(scene.actual_words));
            }
        }
        if !seen.is_empty() {
            assigned_scenes += 1;
        }
    }
    let mut rows = vec![format!(
        "Plotline coverage · denominator {scene_count} manuscript scenes, {scene_words} scene words · associations overlap"
    )];
    if plotlines.is_empty() {
        rows.push("No plotlines are defined in this project".into());
    } else {
        let mut ordered = plotlines.to_vec();
        ordered.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
        for (id, name) in ordered {
            let (scenes, words) = coverage.get(id.as_str()).copied().unwrap_or_default();
            rows.push(format!(
                "Plotline · {name} · {scenes}/{scene_count} scenes ({}) · {words} associated words ({} of scene words)",
                analytics_percentage(scenes as u128, scene_count),
                analytics_percentage(words, scene_words)
            ));
            rows.extend(
                data.iter()
                    .filter(|scene| scene.plotlines.iter().any(|plotline| plotline.id == id))
                    .map(|scene| format!("  Scene · {}", scene.title)),
            );
        }
    }
    rows.push(format!(
        "Unassigned · {}/{scene_count} scenes",
        scene_count.saturating_sub(assigned_scenes as u128)
    ));
    rows.extend(
        data.iter()
            .filter(|scene| scene.plotlines.is_empty())
            .map(|scene| format!("  Unassigned scene · {}", scene.title)),
    );
    rows.push("Associated-word totals may exceed 100% because a scene can contribute to multiple plotlines".into());
    rows
}

pub(super) fn analytics_plotline_timeline_lane_rows(
    app: &WriterApp,
    data: &[story_analysis::SceneAnalysisInput],
    plotlines: &[(String, String)],
) -> Vec<String> {
    if !app
        .chronology_preferences()
        .is_ok_and(|preferences| preferences.enabled)
    {
        return vec![
            "Plotline timeline lanes · unavailable · chronology is disabled for this book".into(),
        ];
    }
    let mut rows = vec![
        "Plotline timeline lanes · fictional start-time order; scenes can appear in multiple associated lanes; unknown times sort last".into(),
    ];
    let mut ordered_plotlines = plotlines.to_vec();
    ordered_plotlines
        .sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
    let sort_scenes = |scenes: &mut Vec<&story_analysis::SceneAnalysisInput>| {
        scenes.sort_by(|first, second| {
            let first_tick = first
                .start_time
                .nominal
                .or(first.start_time.lower)
                .or(first.start_time.upper);
            let second_tick = second
                .start_time
                .nominal
                .or(second.start_time.lower)
                .or(second.start_time.upper);
            (first_tick.is_none(), first_tick.unwrap_or(i64::MAX))
                .cmp(&(second_tick.is_none(), second_tick.unwrap_or(i64::MAX)))
                .then_with(|| first.title.cmp(&second.title))
                .then_with(|| first.scene_id.cmp(&second.scene_id))
        });
    };
    for (plotline_id, plotline_name) in ordered_plotlines {
        let mut scenes = data
            .iter()
            .filter(|scene| {
                scene
                    .plotlines
                    .iter()
                    .any(|plotline| plotline.id == plotline_id)
            })
            .collect::<Vec<_>>();
        if scenes.is_empty() {
            continue;
        }
        sort_scenes(&mut scenes);
        rows.push(format!(
            "Timeline lane · {plotline_name} · {} scenes",
            scenes.len()
        ));
        for scene in scenes {
            rows.push(format!(
                "  Timeline scene · {} · at {} · #{}",
                scene.title,
                calendar_story_time(app, scene.start_time),
                scene
                    .scene_id
                    .to_string()
                    .chars()
                    .take(8)
                    .collect::<String>()
            ));
        }
    }
    let mut unassigned = data
        .iter()
        .filter(|scene| scene.plotlines.is_empty())
        .collect::<Vec<_>>();
    if !unassigned.is_empty() {
        sort_scenes(&mut unassigned);
        rows.push(format!(
            "Timeline lane · No plotline association · {} scenes",
            unassigned.len()
        ));
        for scene in unassigned {
            rows.push(format!(
                "  Timeline scene · {} · at {} · #{}",
                scene.title,
                calendar_story_time(app, scene.start_time),
                scene
                    .scene_id
                    .to_string()
                    .chars()
                    .take(8)
                    .collect::<String>()
            ));
        }
    }
    if rows.len() == 1 {
        rows.push("No plotline-associated or unassigned manuscript scenes are available".into());
    }
    rows
}

pub(super) fn analytics_plotline_container_progress_rows(
    data: &[story_analysis::SceneAnalysisInput],
    plotlines: &[(String, String)],
    containers: &BTreeMap<String, (String, String)>,
    placements: &BTreeMap<String, Option<String>>,
) -> Vec<String> {
    let mut groups = Vec::<(
        Option<Option<String>>,
        Vec<&story_analysis::SceneAnalysisInput>,
    )>::new();
    for scene in data {
        let parent_id = placements.get(&scene.scene_id).cloned();
        if let Some((_, scenes)) = groups
            .iter_mut()
            .find(|(existing_id, _)| *existing_id == parent_id)
        {
            scenes.push(scene);
        } else {
            groups.push((parent_id, vec![scene]));
        }
    }

    let mut rows = vec![
        "Plotline progression · associations overlap · container-local denominators".to_owned(),
    ];
    if groups.is_empty() {
        rows.push("No manuscript scenes to group by outline placement".into());
        return rows;
    }

    let mut plotlines = plotlines.to_vec();
    plotlines.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
    for (parent_id, scenes) in groups {
        let container_label = match parent_id {
            Some(Some(id)) => containers
                .get(&id)
                .map(|(kind, title)| format!("{kind} {title}"))
                .unwrap_or_else(|| "Unresolved structural container".into()),
            Some(None) => "Book-level Scenes".into(),
            None => "Unplaced Scenes".into(),
        };
        let scene_count = scenes.len();
        let scene_label = if scene_count == 1 { "scene" } else { "scenes" };
        let container_words = scenes
            .iter()
            .map(|scene| u128::from(scene.actual_words))
            .sum::<u128>();
        let word_label = if container_words == 1 {
            "word"
        } else {
            "words"
        };
        rows.push(format!(
            "Plotline progression · {container_label} · {scene_count} {scene_label} · {container_words} {word_label}"
        ));
        for (plotline_id, plotline_name) in &plotlines {
            let matching = scenes
                .iter()
                .filter(|scene| {
                    scene
                        .plotlines
                        .iter()
                        .any(|plotline| plotline.id == *plotline_id)
                })
                .collect::<Vec<_>>();
            if matching.is_empty() {
                rows.push(format!(
                    "Plotline absent from {container_label} · {plotline_name} · 0/{scene_count} scenes"
                ));
            } else {
                let associated_words = matching
                    .iter()
                    .map(|scene| u128::from(scene.actual_words))
                    .sum::<u128>();
                let associated_word_label = if associated_words == 1 {
                    "word"
                } else {
                    "words"
                };
                rows.push(format!(
                "Plotline in {container_label} · {plotline_name} · {}/{scene_count} scenes · {associated_words} associated {associated_word_label} / {container_words} {word_label}",
                matching.len()
            ));
                rows.extend(
                    matching
                        .into_iter()
                        .map(|scene| format!("  Scene · {}", scene.title)),
                );
            }
        }
    }
    if plotlines.is_empty() {
        rows.push("No plotlines are defined in this project".into());
    }
    rows
}

pub(super) fn analytics_character_coverage_rows(
    data: &[story_analysis::SceneAnalysisInput],
    characters: &[(String, String)],
) -> Vec<String> {
    let scene_count = data.len() as u128;
    let scene_words = data
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let mut coverage = BTreeMap::<&str, (usize, u128, [usize; 5])>::new();
    let mut assigned_scenes = 0usize;
    for scene in data {
        let mut seen = BTreeSet::new();
        for character in &scene.characters {
            if seen.insert(character.id.as_str()) {
                let entry = coverage.entry(&character.id).or_default();
                entry.0 += 1;
                entry.1 = entry.1.saturating_add(u128::from(scene.actual_words));
                let role = match character.role {
                    story_core::ParticipationRole::Pov => 0,
                    story_core::ParticipationRole::Major => 1,
                    story_core::ParticipationRole::Minor => 2,
                    story_core::ParticipationRole::OffCamera => 3,
                    story_core::ParticipationRole::Mentioned => 4,
                };
                entry.2[role] += 1;
            }
        }
        assigned_scenes += usize::from(!seen.is_empty());
    }
    let mut rows = vec![format!(
        "Character coverage · {scene_count} scenes · {scene_words} scene words · associations overlap"
    )];
    if characters.is_empty() {
        rows.push("No characters are defined in this project".into());
    } else {
        let mut ordered = characters.to_vec();
        ordered.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
        for (id, name) in ordered {
            let (scenes, words, roles) = coverage.get(id.as_str()).copied().unwrap_or_default();
            let role_counts = ["POV", "major", "minor", "off-camera", "mentioned"]
                .into_iter()
                .zip(roles)
                .filter(|(_, count)| *count > 0)
                .map(|(label, count)| format!("{label} {count}"))
                .collect::<Vec<_>>()
                .join(", ");
            let role_suffix = if role_counts.is_empty() {
                String::new()
            } else {
                format!(" · {role_counts}")
            };
            rows.push(format!(
                "{name} · {scenes}/{scene_count} scenes ({}) · {words}/{scene_words} words ({} of scene words){role_suffix}",
                analytics_percentage(scenes as u128, scene_count),
                analytics_percentage(words, scene_words)
            ));
        }
    }
    rows.push(format!(
        "No-character scenes · {}/{scene_count} ({})",
        scene_count.saturating_sub(assigned_scenes as u128),
        analytics_percentage(
            scene_count.saturating_sub(assigned_scenes as u128),
            scene_count
        )
    ));
    rows.push("Character word totals overlap across multiple characters".into());
    rows
}

pub(super) fn analytics_character_timeline_rows(
    data: &[story_analysis::SceneAnalysisInput],
    characters: &[(String, String)],
) -> Vec<String> {
    let denominator = data.len();
    let mut appearances = BTreeMap::<&str, Vec<usize>>::new();
    for (scene_index, scene) in data.iter().enumerate() {
        let present = scene
            .characters
            .iter()
            .filter(|character| character.role != story_core::ParticipationRole::Mentioned)
            .map(|character| character.id.as_str())
            .collect::<BTreeSet<_>>();
        for character_id in present {
            appearances
                .entry(character_id)
                .or_default()
                .push(scene_index);
        }
    }

    let mut rows = vec![format!(
        "Character timeline · {denominator} manuscript scenes"
    )];
    rows.push("Mentioned-only links are not presence".into());
    let mut ordered = characters.to_vec();
    ordered.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
    for (id, name) in ordered {
        let scenes = appearances.get(id.as_str()).cloned().unwrap_or_default();
        let Some(first_index) = scenes.first().copied() else {
            let mentioned = data.iter().any(|scene| {
                scene.characters.iter().any(|character| {
                    character.id == id && character.role == story_core::ParticipationRole::Mentioned
                })
            });
            rows.push(format!(
                "{} · {name} · 0/{denominator}",
                if mentioned {
                    "Mentioned only"
                } else {
                    "No presence"
                }
            ));
            continue;
        };
        let last_index = *scenes.last().unwrap_or(&first_index);
        let first_title = data
            .get(first_index)
            .map_or("Unknown scene", |scene| scene.title.as_str());
        let last_title = data
            .get(last_index)
            .map_or("Unknown scene", |scene| scene.title.as_str());
        rows.push(format!(
            "Appearance · {name} · {}/{} scenes",
            scenes.len(),
            denominator
        ));
        rows.push(format!("  First: {first_title}"));
        rows.push(format!("  Last: {last_title}"));

        let mut longest: Option<(usize, usize, usize)> = None;
        for pair in scenes.windows(2) {
            let intervening = pair[1].saturating_sub(pair[0]).saturating_sub(1);
            if longest.is_none_or(|(_, _, current)| intervening > current) {
                longest = Some((pair[0], pair[1], intervening));
            }
        }
        if let Some((from, to, intervening)) = longest.filter(|(_, _, gap)| *gap > 0) {
            rows.push(format!(
                "Longest gap · {name} · {intervening} {}",
                if intervening == 1 { "scene" } else { "scenes" }
            ));
            rows.push(format!(
                "Between: {} → {}",
                data.get(from)
                    .map_or("Unknown scene", |scene| scene.title.as_str()),
                data.get(to)
                    .map_or("Unknown scene", |scene| scene.title.as_str())
            ));
            rows.push(format!(
                "  Scene · {}",
                data.get(from)
                    .map_or("Unknown scene", |scene| scene.title.as_str())
            ));
            rows.push(format!(
                "  Scene · {}",
                data.get(to)
                    .map_or("Unknown scene", |scene| scene.title.as_str())
            ));
        }
    }
    rows
}

pub(super) fn analytics_parallel_character_event_rows(
    app: &WriterApp,
    characters: &[(String, String)],
) -> Vec<String> {
    let events = match app.list_events() {
        Ok(events) => events,
        Err(error) => return vec![format!("Parallel character events unavailable: {error}")],
    };
    if events.is_empty() {
        return Vec::new();
    }

    let mut event_scenes = BTreeMap::<String, Vec<(SceneId, String)>>::new();
    match app.list_scenes(false) {
        Ok(scenes) => {
            for record in scenes {
                match app.scene_event_links(record.scene.id) {
                    Ok(links) => {
                        for (event, _) in links {
                            event_scenes
                                .entry(event.to_string())
                                .or_default()
                                .push((record.scene.id, record.scene.title.clone()));
                        }
                    }
                    Err(error) => {
                        return vec![format!("Parallel character events unavailable: {error}")];
                    }
                }
            }
        }
        Err(error) => return vec![format!("Parallel character events unavailable: {error}")],
    }

    let event_count = events.len();
    let character_names = characters
        .iter()
        .map(|(id, name)| (id.as_str(), name.as_str()))
        .collect::<BTreeMap<_, _>>();
    type CharacterEventRow = (
        story_core::EventId,
        String,
        String,
        String,
        i64,
        Vec<(SceneId, String)>,
    );
    let mut lanes = BTreeMap::<String, (String, Vec<CharacterEventRow>)>::new();
    let mut unassigned = Vec::<CharacterEventRow>::new();
    for event in events {
        let interval = match app.story_event_interval(event.id) {
            Ok(interval) => interval,
            Err(error) => {
                return vec![format!("Parallel character events unavailable: {error}")];
            }
        };
        let mut scenes = event_scenes
            .remove(&event.id.to_string())
            .unwrap_or_default();
        scenes.sort_by_key(|(id, _)| *id);
        scenes.dedup_by_key(|(id, _)| *id);
        let start_order = interval
            .start
            .lower
            .or(interval.start.nominal)
            .unwrap_or(i64::MAX);
        let event_row = (
            event.id,
            event.title.clone(),
            event.source_time.clone(),
            format!(
                "{}{} .. {}{}",
                if interval.start_boundary == story_core::IntervalBoundary::Inclusive {
                    '['
                } else {
                    '('
                },
                format_story_interval(interval.start),
                format_story_interval(interval.end),
                if interval.end_boundary == story_core::IntervalBoundary::Inclusive {
                    ']'
                } else {
                    ')'
                }
            ),
            start_order,
        );
        let participants = match app.event_characters(event.id) {
            Ok(participants) => participants,
            Err(error) => {
                return vec![format!("Parallel character events unavailable: {error}")];
            }
        };
        if participants.is_empty() {
            unassigned.push((
                event_row.0,
                event_row.1,
                event_row.2,
                event_row.3,
                event_row.4,
                scenes,
            ));
            continue;
        }
        for participant in participants {
            let participant_id = participant.character_id.to_string();
            let name = character_names
                .get(participant_id.as_str())
                .copied()
                .unwrap_or("Unknown character");
            lanes
                .entry(participant_id)
                .or_insert_with(|| (name.to_owned(), Vec::new()))
                .1
                .push((
                    event_row.0,
                    event_row.1.clone(),
                    format!("{} · {}", participant.role.as_str(), event_row.2),
                    event_row.3.clone(),
                    event_row.4,
                    scenes.clone(),
                ));
        }
    }

    let mut rows = vec![format!(
        "Parallel character events · {event_count} story events · lanes can overlap · known start times first",
    )];
    rows.push(
        "Event lanes use story-time order; linked manuscript scenes retain manuscript order".into(),
    );
    for (name, lane) in lanes.values_mut() {
        lane.sort_by(|left, right| left.4.cmp(&right.4).then_with(|| left.0.cmp(&right.0)));
        rows.push(format!(
            "Character event lane · {name} · {} event associations",
            lane.len()
        ));
        for (id, title, role_source, interval, _, scenes) in lane.iter() {
            rows.push(format!("  Event · {id} · {title} · {role_source}"));
            rows.push(format!("    Interval · {interval}"));
            if scenes.is_empty() {
                rows.push("    No linked manuscript scene".into());
            } else {
                rows.extend(scenes.iter().map(|(scene_id, scene)| {
                    format!("    Character timeline scene · {scene_id} · {scene}")
                }));
            }
        }
    }
    if !unassigned.is_empty() {
        unassigned.sort_by(|left, right| left.4.cmp(&right.4).then_with(|| left.0.cmp(&right.0)));
        rows.push(format!(
            "Unassigned character events · {}",
            unassigned.len()
        ));
        for (id, title, source, interval, _, scenes) in unassigned {
            rows.push(format!("  Event · {id} · {title} · {source}"));
            rows.push(format!("    Interval · {interval}"));
            if scenes.is_empty() {
                rows.push("    No linked manuscript scene".into());
            } else {
                rows.extend(scenes.iter().map(|(scene_id, scene)| {
                    format!("    Character timeline scene · {scene_id} · {scene}")
                }));
            }
        }
    }
    rows
}

pub(super) fn analytics_character_conflict_rows(
    app: &WriterApp,
    data: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let characters = match app.list_characters() {
        Ok(characters) => characters,
        Err(error) => return vec![format!("Character conflict analysis unavailable: {error}")],
    };
    let denominator = characters.len();
    if denominator == 0 {
        return Vec::new();
    }
    let mut profiles = Vec::with_capacity(denominator);
    for summary in characters {
        match app.get_character(summary.id) {
            Ok(character) => profiles.push((summary, character)),
            Err(error) => {
                return vec![format!("Character conflict analysis unavailable: {error}")];
            }
        }
    }
    let internal_count = profiles
        .iter()
        .filter(|(_, character)| !character.internal_conflict.trim().is_empty())
        .count();
    let external_count = profiles
        .iter()
        .filter(|(_, character)| !character.external_conflict.trim().is_empty())
        .count();
    let without_conflict_count = profiles
        .iter()
        .filter(|(_, character)| {
            character.internal_conflict.trim().is_empty()
                && character.external_conflict.trim().is_empty()
        })
        .count();
    if internal_count == 0 && external_count == 0 {
        return Vec::new();
    }

    let mut rows = vec![format!(
        "Character conflict analysis · {denominator} defined characters · internal recorded {internal_count}/{denominator} · external recorded {external_count}/{denominator} · author-entered text, not inferred classifications"
    )];
    for (summary, character) in profiles {
        let internal = character.internal_conflict.trim();
        let external = character.external_conflict.trim();
        rows.push(format!(
            "Character conflict · {} · internal {} · external {}",
            summary.name,
            if internal.is_empty() {
                "not recorded"
            } else {
                "recorded"
            },
            if external.is_empty() {
                "not recorded"
            } else {
                "recorded"
            }
        ));
        for (label, value) in [
            ("Internal conflict", internal),
            ("External conflict", external),
        ] {
            if value.is_empty() {
                continue;
            }
            rows.push(format!("{label} · {} · {value}", summary.name));
            rows.extend(
                data.iter()
                    .filter(|scene| {
                        scene
                            .characters
                            .iter()
                            .any(|association| association.id == summary.id.to_string())
                    })
                    .map(|scene| format!("  Scene · {}", scene.title)),
            );
        }
    }
    rows.push(format!(
        "Characters without recorded conflict text · {}/{}",
        without_conflict_count, denominator
    ));
    rows
}

pub(super) fn analytics_location_coverage_rows(
    data: &[story_analysis::SceneAnalysisInput],
    locations: &[(String, String)],
) -> Vec<String> {
    let scene_count = data.len() as u128;
    let scene_words = data
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let mut coverage = BTreeMap::<&str, (usize, u128)>::new();
    let mut assigned_scenes = 0usize;
    for scene in data {
        let mut seen = BTreeSet::new();
        for location in &scene.locations {
            if seen.insert(location.id.as_str()) {
                let entry = coverage.entry(location.id.as_str()).or_default();
                entry.0 += 1;
                entry.1 = entry.1.saturating_add(u128::from(scene.actual_words));
            }
        }
        assigned_scenes += usize::from(!seen.is_empty());
    }
    let mut rows = vec![format!(
        "Location coverage · denominator {scene_count} scenes"
    )];
    rows.push(format!("Word denominator · {scene_words} scene words"));
    if locations.is_empty() {
        rows.push("No locations are defined in this project".into());
    } else {
        let mut ordered = locations.to_vec();
        ordered.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(&right.0)));
        for (id, name) in ordered {
            let (scenes, words) = coverage.get(id.as_str()).copied().unwrap_or_default();
            rows.push(format!(
                "Location · {name} · {scenes}/{scene_count} scenes ({}) · {words} associated words ({} of scene words)",
                analytics_percentage(scenes as u128, scene_count),
                analytics_percentage(words, scene_words)
            ));
            rows.extend(
                data.iter()
                    .filter(|scene| scene.locations.iter().any(|location| location.id == id))
                    .map(|scene| format!("  Scene · {}", scene.title)),
            );
        }
    }
    rows.push(format!(
        "No-location scenes · {}/{scene_count}",
        scene_count.saturating_sub(assigned_scenes as u128)
    ));
    rows.extend(
        data.iter()
            .filter(|scene| scene.locations.is_empty())
            .map(|scene| format!("  Unassigned scene · {}", scene.title)),
    );
    rows
}

pub(super) fn analytics_location_transition_rows(app: &WriterApp) -> Vec<String> {
    let scenes = match app.list_scenes(false) {
        Ok(scenes) => scenes,
        Err(error) => return vec![format!("Location transitions unavailable: {error}")],
    };
    let names = match app.list_locations() {
        Ok(locations) => locations
            .into_iter()
            .map(|location| (location.id, location.name))
            .collect::<BTreeMap<_, _>>(),
        Err(error) => return vec![format!("Location transitions unavailable: {error}")],
    };
    let display = |id: Option<story_core::LocationId>| {
        id.and_then(|id| names.get(&id).cloned())
            .unwrap_or_else(|| "Unassigned".into())
    };
    let mut transitions =
        BTreeMap::<(&'static str, String, String), (usize, BTreeSet<String>)>::new();
    let mut within_changes = 0usize;
    let mut unassigned_boundaries = 0usize;
    for record in &scenes {
        match (record.scene.start_location, record.scene.end_location) {
            (Some(start), Some(end)) => {
                if start != end {
                    within_changes += 1;
                    let transition = transitions
                        .entry(("Within", display(Some(start)), display(Some(end))))
                        .or_default();
                    transition.0 += 1;
                    transition.1.insert(record.scene.title.clone());
                }
            }
            _ => unassigned_boundaries += 1,
        }
    }
    let mut between_changes = 0usize;
    for pair in scenes.windows(2) {
        match (pair[0].scene.end_location, pair[1].scene.start_location) {
            (Some(from), Some(to)) => {
                if from != to {
                    between_changes += 1;
                    let transition = transitions
                        .entry(("Between", display(Some(from)), display(Some(to))))
                        .or_default();
                    transition.0 += 1;
                    transition.1.insert(pair[0].scene.title.clone());
                    transition.1.insert(pair[1].scene.title.clone());
                }
            }
            _ => unassigned_boundaries += 1,
        }
    }
    let mut rows = vec!["Location transitions · manuscript order".into()];
    rows.push(format!(
        "Within-scene · {within_changes}/{} changes",
        scenes.len()
    ));
    rows.push(format!(
        "Between scenes · {between_changes}/{} changes",
        scenes.len().saturating_sub(1)
    ));
    rows.push(format!(
        "Unassigned endpoints · {unassigned_boundaries} boundaries"
    ));
    for ((scope, from, to), (count, scenes)) in transitions {
        rows.push(format!("{scope} · {from} → {to} · {count}"));
        rows.extend(scenes.into_iter().map(|title| format!("  Scene · {title}")));
    }
    rows
}

pub(super) fn plot_grid_rows(s: &AppState) -> Vec<String> {
    let data = match s.app.analytics_dataset() {
        Ok(data) => data,
        Err(_) => return vec!["Unable to load plot data".into()],
    };
    let mut plotlines = BTreeMap::<String, String>::new();
    for scene in &data {
        for plot in &scene.plotlines {
            plotlines.insert(plot.id.to_string(), plot.name.clone());
        }
    }
    let plotlines = plotlines.into_iter().collect::<Vec<_>>();
    let nodes = s
        .app
        .list_structural_nodes()
        .unwrap_or_default()
        .into_iter()
        .map(|n| (n.id.to_string(), n.title))
        .collect::<BTreeMap<_, _>>();
    let mut rows = vec![format!(
        "Scene / Plotline | {}",
        plotlines
            .iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>()
            .join(" | ")
    )];
    for scene in data {
        let chapter = scene
            .chapter_id
            .as_ref()
            .and_then(|id| nodes.get(id))
            .map(String::as_str)
            .unwrap_or("Unplaced");
        let active = scene
            .plotlines
            .iter()
            .map(|p| p.id.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        let cells = plotlines
            .iter()
            .map(|(id, _)| if active.contains(id) { "●" } else { "·" })
            .collect::<Vec<_>>()
            .join("   ");
        rows.push(format!("{chapter} / {} | {cells}", scene.title));
    }
    rows
}
