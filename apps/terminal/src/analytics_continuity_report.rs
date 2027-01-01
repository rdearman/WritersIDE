//! Continuity analysis report-row projection.
//!
//! Findings and stable entity identities come from the existing
//! `story_analysis` and application APIs.

use super::*;

pub(super) fn analytics_continuity_rows(state: &AppState) -> Vec<String> {
    let preferences = match state.app.chronology_preferences() {
        Ok(preferences) => preferences,
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    if !preferences.enabled {
        return vec!["Continuity · chronology is disabled; timing checks were not run".into()];
    }
    let events = match state.app.list_events() {
        Ok(events) => events,
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    let event_titles = events
        .iter()
        .map(|event| (event.id, event.title.as_str()))
        .collect::<BTreeMap<_, _>>();
    let dependencies = match state.app.inspect_event_dependencies() {
        Ok(dependencies) => dependencies,
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    let location_findings = match state.app.inspect_location_incompatibilities() {
        Ok(findings) => findings,
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    let scenes = match state.app.list_scenes(false) {
        Ok(scenes) => scenes,
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    let character_names = match state.app.list_characters() {
        Ok(characters) => characters
            .into_iter()
            .map(|character| (character.id.to_string(), character.name))
            .collect::<BTreeMap<_, _>>(),
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    let chronology_findings = match state.app.analytics_dataset() {
        Ok(dataset) => story_analysis::character_chronology_findings(&dataset),
        Err(error) => return vec![format!("Continuity unavailable · {error}")],
    };
    let scene_titles = scenes
        .iter()
        .map(|record| (record.scene.id.to_string(), record.scene.title.as_str()))
        .collect::<BTreeMap<_, _>>();
    if dependencies.is_empty() && location_findings.is_empty() && chronology_findings.is_empty() {
        return vec![
            "Continuity · no recorded event dependencies, character overlaps, or location-rule findings".into(),
        ];
    }

    let mut rows = vec![
        "Continuity · explicit event dependencies and location rules; unknown data is not a pass"
            .into(),
    ];
    for (dependency, result) in dependencies {
        use story_analysis::InspectionStatus as Status;
        let status = match result.status {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::Unknown => "UNKNOWN",
            Status::Skip => "SKIP",
        };
        let predecessor = event_titles
            .get(&dependency.predecessor)
            .copied()
            .unwrap_or("missing event");
        let successor = event_titles
            .get(&dependency.successor)
            .copied()
            .unwrap_or("missing event");
        rows.push(format!(
            "Event order · {status} · {predecessor} {} {successor}",
            dependency.kind
        ));
        rows.push(format!(
            "  Event · {} · {predecessor}",
            dependency.predecessor
        ));
        rows.push(format!("  Event · {} · {successor}", dependency.successor));
        rows.extend(
            result
                .evidence
                .into_iter()
                .map(|evidence| format!("  Evidence · {evidence}")),
        );
    }
    for finding in location_findings {
        use story_analysis::LocationRuleFindingStatus as Status;
        let status = match finding.status {
            Status::DefiniteConflict => "FAIL · definite conflict",
            Status::PossibleConflict => "POSSIBLE · overlapping intervals",
            Status::Unverified => "UNKNOWN · chronology incomplete",
        };
        rows.push(format!(
            "Location rule · {status} · {}",
            finding.description
        ));
        for id in [finding.first_scene_id, finding.second_scene_id] {
            let title = scene_titles.get(&id).copied().unwrap_or("missing scene");
            rows.push(format!("  Continuity scene · {id} · {title}"));
        }
    }
    for finding in chronology_findings {
        use story_analysis::CharacterChronologyStatus as Status;
        let status = match finding.status {
            Status::DefiniteOverlap => "FAIL · definite overlap",
            Status::PossibleOverlap => "POSSIBLE · interval may overlap",
            Status::Unverified => "UNKNOWN · chronology incomplete",
        };
        let characters = finding
            .shared_character_ids
            .iter()
            .map(|id| {
                character_names
                    .get(id)
                    .map(String::as_str)
                    .unwrap_or("missing character")
            })
            .collect::<Vec<_>>()
            .join(", ");
        rows.push(format!(
            "Character chronology · {status} · {characters} appears in overlapping scene intervals"
        ));
        for id in [finding.first_scene_id, finding.second_scene_id] {
            let title = scene_titles.get(&id).copied().unwrap_or("missing scene");
            rows.push(format!("  Continuity scene · {id} · {title}"));
        }
    }
    rows
}
