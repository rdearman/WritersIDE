//! Analytics workspace report assembly and overview projections.
//!
//! Detailed report families are owned by their dedicated modules; this module
//! assembles them for the existing Analytics workspace and pane context.

use super::*;

pub(super) fn analytics_report_rows(
    data: &[story_analysis::SceneAnalysisInput],
    target_words: Option<u64>,
    actual_words: u32,
    drafted_scenes: usize,
    chronology_enabled: bool,
) -> Vec<String> {
    let heatmap = story_analysis::character_heatmap(data);
    let interactions = story_analysis::character_interactions(data);
    let gaps = story_analysis::subplot_gaps(data, 3);
    let chronology = if chronology_enabled {
        story_analysis::chronology_ambiguities(data)
    } else {
        Vec::new()
    };
    let scenes_by_id = data
        .iter()
        .map(|scene| (scene.scene_id.as_str(), scene.title.as_str()))
        .collect::<BTreeMap<_, _>>();
    let character_names = data
        .iter()
        .flat_map(|scene| {
            scene
                .characters
                .iter()
                .map(|character| (character.id.as_str(), character.name.as_str()))
        })
        .collect::<BTreeMap<_, _>>();
    let plotline_names = data
        .iter()
        .flat_map(|scene| {
            scene
                .plotlines
                .iter()
                .map(|plotline| (plotline.id.as_str(), plotline.name.as_str()))
        })
        .collect::<BTreeMap<_, _>>();
    let mut rows = vec![
        format!("{} scenes", data.len()),
        format!("{actual_words} actual words · all scenes and prose documents, including excluded"),
        format!("{drafted_scenes} drafted or complete scenes"),
        format!("{} characters", character_names.len()),
        format!("{} plotlines", plotline_names.len()),
        format!("{} co-appearance pairs", interactions.len()),
        format!("{} subplot gaps of 3+ scenes", gaps.len()),
        if chronology_enabled {
            format!("{} uncertain chronology pairs", chronology.len())
        } else {
            "Chronology disabled for this book".into()
        },
        "Character appearance heatmap · P=POV · M=major · m=minor · o=off-camera · ?=mentioned"
            .into(),
    ];
    match target_words {
        Some(0) => rows.push(format!(
            "Manuscript progress · {actual_words} words · target is zero; percentage unavailable"
        )),
        Some(target) => {
            let percent = u64::from(actual_words).saturating_mul(100) / target;
            let filled = usize::try_from(percent / 5).unwrap_or(20).min(20);
            rows.push(format!(
                "Manuscript progress · {actual_words}/{target} words · {percent}% · {}{}",
                "█".repeat(filled),
                "░".repeat(20 - filled)
            ));
        }
        None => rows.push(format!(
            "Manuscript progress · {actual_words} words · target not set"
        )),
    }
    rows.extend(heatmap.into_iter().map(|row| {
        let participants = row
            .participants
            .iter()
            .map(|(_, name, role)| {
                let marker = match role {
                    story_core::ParticipationRole::Pov => "P",
                    story_core::ParticipationRole::Major => "M",
                    story_core::ParticipationRole::Minor => "m",
                    story_core::ParticipationRole::OffCamera => "o",
                    story_core::ParticipationRole::Mentioned => "?",
                };
                format!("{name}:{marker}")
            })
            .collect::<Vec<_>>()
            .join(" ");
        format!("Heatmap · {} │ {participants}", row.scene_title)
    }));
    rows.push("Character interactions · shared scene count".into());
    for pair in interactions {
        rows.push(format!(
            "Interaction · {} ↔ {} · {} scenes",
            character_names
                .get(pair.first_character.as_str())
                .copied()
                .unwrap_or(&pair.first_character),
            character_names
                .get(pair.second_character.as_str())
                .copied()
                .unwrap_or(&pair.second_character),
            pair.shared_scenes
        ));
        rows.extend(
            data.iter()
                .filter(|scene| {
                    let participants = scene
                        .characters
                        .iter()
                        .map(|character| character.id.as_str())
                        .collect::<BTreeSet<_>>();
                    participants.contains(pair.first_character.as_str())
                        && participants.contains(pair.second_character.as_str())
                })
                .map(|scene| format!("  Shared scene · {}", scene.title)),
        );
    }
    rows.push("Subplot gaps · manuscript order".into());
    for gap in gaps {
        let from_title = scenes_by_id
            .get(gap.from_scene_id.as_str())
            .copied()
            .unwrap_or(&gap.from_scene_id);
        let to_title = scenes_by_id
            .get(gap.to_scene_id.as_str())
            .copied()
            .unwrap_or(&gap.to_scene_id);
        rows.push(format!(
            "Gap · {} · {} → {} · {} intervening scenes",
            gap.plotline_name, from_title, to_title, gap.intervening_scenes
        ));
        // Keep the quantitative gap summary, but also expose both boundary
        // documents as ordinary result rows so Enter uses the same
        // duplicate-title-safe navigation path as other Analysis reports.
        rows.push(format!("  Scene · {from_title}"));
        rows.push(format!("  Scene · {to_title}"));
    }
    rows.push("Chronology · possible overlaps or indeterminate intervals".into());
    for finding in chronology {
        let first_title = scenes_by_id
            .get(finding.first_scene_id.as_str())
            .copied()
            .unwrap_or(&finding.first_scene_id);
        let second_title = scenes_by_id
            .get(finding.second_scene_id.as_str())
            .copied()
            .unwrap_or(&finding.second_scene_id);
        rows.push(format!(
            "Chronology · {first_title} ↔ {second_title} · uncertain"
        ));
        rows.push(format!("  Scene · {first_title}"));
        rows.push(format!("  Scene · {second_title}"));
    }
    if let Some(target_words) = target_words {
        let budget = story_analysis::preview_budget_redistribution(target_words, data);
        rows.push(format!(
            "Budget preview · target {} · fixed {} · remaining {} · preview only",
            budget.target_words, budget.fixed_words, budget.unallocated_words
        ));
        rows.extend(
            budget
                .suggested_scene_targets
                .into_iter()
                .map(|(id, words)| {
                    format!(
                        "Budget suggestion · {} · {words} words",
                        scenes_by_id.get(id.as_str()).copied().unwrap_or(&id)
                    )
                }),
        );
    }
    rows
}

pub(super) fn custom_analytics_report_rows(
    state: &AppState,
    definition: &story_analysis::report_builder::ReportDefinition,
) -> Vec<String> {
    let data = match state.analysis_data_for_report(definition) {
        Ok(data) => data,
        Err(error) => return vec![format!("Custom report unavailable: {error}")],
    };
    let reports = match story_analysis::report_builder::run_report(definition, &data) {
        Ok(rows) => rows,
        Err(error) => return vec![format!("Custom report unavailable: {error}")],
    };
    let titles = state
        .app
        .list_scenes(false)
        .unwrap_or_default()
        .into_iter()
        .map(|record| (record.scene.id.to_string(), record.scene.title))
        .collect::<BTreeMap<_, _>>();
    let measure = report_measure_label(definition.measure);
    let grouping = definition.cross_tab_by.map_or_else(
        || report_dimension_label(definition.group_by).to_owned(),
        |cross_tab_by| {
            format!(
                "{} × {}",
                report_dimension_label(definition.group_by),
                report_dimension_label(cross_tab_by)
            )
        },
    );
    let mut rows = vec![
        format!("Custom report · {}", definition.name),
        format!("Group by · {grouping}"),
        format!("Measure · {measure}"),
    ];
    for result in reports {
        let percent = result
            .percent
            .map(|value| format!(" · {value}%"))
            .unwrap_or_else(|| " · percentage unavailable (zero denominator)".into());
        let overlap = if result.overlapping {
            " · associations overlap; totals may exceed 100%"
        } else {
            ""
        };
        let label = result.cross_tab_label.as_ref().map_or_else(
            || result.label.clone(),
            |cross_label| format!("{} × {cross_label}", result.label),
        );
        rows.push(format!(
            "{} · {}/{} {measure}{percent}{overlap}",
            label, result.value, result.denominator
        ));
        for scene_id in result.scene_ids {
            let title = titles
                .get(&scene_id)
                .map(String::as_str)
                .unwrap_or("Missing scene");
            rows.push(format!("Custom report Scene · {scene_id} · {title}"));
        }
    }
    rows
}

pub(super) fn analytics_workspace_items(s: &AppState, pane: Option<&PaneState>) -> Vec<String> {
    if let Some(report) = pane.and_then(|pane| pane.custom_analytics_report.as_ref()) {
        return custom_analytics_report_rows(s, &report.definition);
    }
    let mut data = match s.app.analytics_dataset() {
        Ok(data) => data,
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    for scene in &mut data {
        let id = match uuid::Uuid::parse_str(&scene.scene_id) {
            Ok(id) => SceneId(id),
            Err(error) => return vec![format!("Analysis unavailable: {error}")],
        };
        scene.actual_words = s.displayed_scene_words(id, scene.actual_words);
    }
    let units = match s.app.list_content_units(false) {
        Ok(units) => units,
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    let structural_nodes = match s.app.list_structural_nodes() {
        Ok(nodes) => nodes,
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    let names = structural_nodes
        .iter()
        .filter(|node| node.kind == "chapter")
        .map(|node| (node.id.to_string(), node.title.clone()))
        .collect::<BTreeMap<_, _>>();
    let containers = structural_nodes
        .iter()
        .filter(|node| matches!(node.kind.as_str(), "section" | "group" | "chapter"))
        .map(|node| {
            let kind = if matches!(node.kind.as_str(), "section" | "group") {
                "Section"
            } else {
                "Chapter"
            };
            (node.id.to_string(), (kind.to_owned(), node.title.clone()))
        })
        .collect::<BTreeMap<_, _>>();
    let scene_containers = match s.app.list_scenes(false) {
        Ok(scenes) => scenes
            .into_iter()
            .map(|scene| {
                (
                    scene.scene.id.to_string(),
                    ("Scene".to_owned(), scene.scene.title),
                )
            })
            .collect::<Vec<_>>(),
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    let containers = containers
        .into_iter()
        .chain(scene_containers)
        .collect::<BTreeMap<_, _>>();
    let total = data
        .iter()
        .map(|scene| u64::from(scene.actual_words))
        .chain(
            units
                .iter()
                .map(|unit| u64::from(s.displayed_content_unit_words(unit))),
        )
        .sum::<u64>()
        .min(u64::from(u32::MAX)) as u32;
    let draft = s
        .scene_projection
        .scenes()
        .iter()
        .filter(|x| matches!(x.2, SceneStatus::DraftComplete | SceneStatus::Complete))
        .count();
    let target = s.app.get_project().ok().and_then(|p| p.target_words);
    let chronology_enabled = s
        .app
        .chronology_preferences()
        .map(|preferences| preferences.enabled)
        .unwrap_or(false);
    let mut rows = analytics_report_rows(&data, target, total, draft, chronology_enabled);
    rows.extend(analytics_continuity_rows(s));
    let mut status_rows = analytics_scene_status_rows(&s.app);
    status_rows.extend(analytics_publication_inclusion_rows(&s.app, &data));
    status_rows.extend(analytics_prose_inclusion_rows(
        &s.app,
        &units
            .iter()
            .map(|unit| {
                (
                    unit.id,
                    unit.title.clone(),
                    s.displayed_content_unit_words(unit),
                )
            })
            .collect::<Vec<_>>(),
    ));
    status_rows.extend(analytics_pov_distribution_rows(&data));
    if let Some(index) = rows
        .iter()
        .position(|row| row.starts_with("Character appearance heatmap"))
    {
        rows.splice(index..index, status_rows);
    }
    let plotlines = match s.app.list_plotlines() {
        Ok(plotlines) => plotlines
            .into_iter()
            .map(|plotline| (plotline.id.to_string(), plotline.name))
            .collect::<Vec<_>>(),
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    rows.extend(analytics_plotline_coverage_rows(&data, &plotlines));
    rows.extend(analytics_plotline_timeline_lane_rows(
        &s.app, &data, &plotlines,
    ));
    let placements = match s.app.list_scene_placement_summaries(false) {
        Ok(placements) => placements
            .into_iter()
            .map(|placement| {
                let parent_id = placement
                    .parent_id
                    .map(|id| id.to_string())
                    .or_else(|| placement.parent_scene_id.map(|id| id.to_string()));
                (placement.scene_id.to_string(), parent_id)
            })
            .collect::<BTreeMap<_, _>>(),
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    rows.extend(analytics_plotline_container_progress_rows(
        &data,
        &plotlines,
        &containers,
        &placements,
    ));
    let characters = match s.app.list_characters() {
        Ok(characters) => characters
            .into_iter()
            .map(|character| (character.id.to_string(), character.name))
            .collect::<Vec<_>>(),
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    let character_coverage = analytics_character_coverage_rows(&data, &characters);
    // Put the complete character summary near the top of the report so
    // it remains immediately visible in the ordinary split layout.
    if let Some(index) = rows
        .iter()
        .position(|row| row.starts_with("Character appearance heatmap"))
    {
        rows.splice(index..index, character_coverage);
    }
    let character_timeline = analytics_character_timeline_rows(&data, &characters);
    if let Some(index) = rows
        .iter()
        .position(|row| row.starts_with("Subplot gaps ·"))
    {
        rows.splice(index..index, character_timeline);
    }
    rows.extend(analytics_parallel_character_event_rows(&s.app, &characters));
    rows.extend(analytics_character_conflict_rows(&s.app, &data));
    let locations = match s.app.list_locations() {
        Ok(locations) => locations
            .into_iter()
            .map(|location| (location.id.to_string(), location.name))
            .collect::<Vec<_>>(),
        Err(error) => return vec![format!("Analysis unavailable: {error}")],
    };
    rows.extend(analytics_location_coverage_rows(&data, &locations));
    rows.extend(analytics_location_transition_rows(&s.app));
    let chapter_prose = units
        .iter()
        .filter(|unit| unit.kind == story_core::ContentUnitKind::ChapterBody)
        .filter_map(|unit| {
            unit.parent_id.map(|parent| {
                (
                    parent.to_string(),
                    s.displayed_content_unit_words(unit),
                    unit.target_words,
                )
            })
        })
        .collect::<Vec<_>>();
    rows.extend(analytics_chapter_progress_rows(
        &data,
        &chapter_prose,
        &names,
    ));
    rows.extend(analytics_scene_length_rows(&data));
    rows.extend(analytics_scene_purpose_rows(&s.app, &data));
    let project = match s.app.get_project() {
        Ok(project) => project,
        Err(error) => return vec![format!("Linguistic analysis unavailable: {error}")],
    };
    let mut manuscript_by_language = BTreeMap::<String, Vec<String>>::new();
    let mut document_readability = Vec::new();
    let mut readability_documents = Vec::new();
    for scene in &data {
        let Ok(uuid) = uuid::Uuid::parse_str(&scene.scene_id) else {
            return vec![format!(
                "Linguistic analysis unavailable: invalid scene identity {}",
                scene.scene_id
            )];
        };
        let scene_id = SceneId(uuid);
        let language = match s.app.get_scene(scene_id) {
            Ok(scene) => scene.scene.effective_language_code(&project).to_owned(),
            Err(error) => {
                return vec![format!(
                    "Linguistic analysis unavailable: could not read language for scene {}: {error}",
                    scene.title
                )];
            }
        };
        let buffer_key = format!("scene:{scene_id}");
        let text = if let Some(buffer) = s.editor.get_buffer(&buffer_key) {
            buffer.lines().join("\n")
        } else {
            match s.app.load_scene_text(scene_id) {
                Ok((text, _)) => text,
                Err(error) => {
                    return vec![format!(
                        "Linguistic analysis unavailable: could not read scene {}: {error}",
                        scene.title
                    )];
                }
            }
        };
        document_readability.extend(analytics_document_readability_rows(
            &format!("Scene · {}", scene.title),
            &language,
            &text,
        ));
        let parent = match scene.chapter_id.as_deref() {
            Some(parent) => match uuid::Uuid::parse_str(parent) {
                Ok(parent) => Some(story_core::NodeId(parent)),
                Err(error) => {
                    return vec![format!(
                        "Linguistic analysis unavailable: invalid parent identity for scene {}: {error}",
                        scene.title
                    )];
                }
            },
            None => None,
        };
        readability_documents.push(AnalyticsReadabilityDocument {
            title: scene.title.clone(),
            kind: "Scene",
            parent,
            language: language.clone(),
            text: text.clone(),
        });
        manuscript_by_language
            .entry(language)
            .or_default()
            .push(text);
    }
    for unit in &units {
        let language = unit.effective_language_code(&project).to_owned();
        let buffer_key = format!("content-unit:{}", unit.id);
        let text = if let Some(buffer) = s.editor.get_buffer(&buffer_key) {
            buffer.lines().join("\n")
        } else {
            match s.app.load_content_unit_text(unit.id) {
                Ok((text, _)) => text,
                Err(error) => {
                    return vec![format!(
                        "Linguistic analysis unavailable: could not read prose document {}: {error}",
                        unit.title
                    )];
                }
            }
        };
        document_readability.extend(analytics_document_readability_rows(
            &format!("Prose document · {}", unit.title),
            &language,
            &text,
        ));
        readability_documents.push(AnalyticsReadabilityDocument {
            title: unit.title.clone(),
            kind: "Prose document",
            parent: unit.parent_id,
            language: language.clone(),
            text: text.clone(),
        });
        manuscript_by_language
            .entry(language)
            .or_default()
            .push(text);
    }
    for (language, documents) in manuscript_by_language {
        rows.extend(analytics_readability_rows(
            &language,
            &documents.join("\n\n"),
        ));
    }
    let structural_nodes = match s.app.list_structural_nodes() {
        Ok(nodes) => nodes,
        Err(error) => return vec![format!("Linguistic analysis unavailable: {error}")],
    };
    rows.extend(analytics_chapter_readability_rows(
        &structural_nodes,
        &readability_documents,
    ));
    if let Some(snapshot) = pane.and_then(|pane| pane.analytics_selection_snapshot.as_ref()) {
        rows.extend(analytics_selection_readability_rows(snapshot));
    }
    rows.extend(document_readability);
    let budget_units = units
        .iter()
        .cloned()
        .map(|mut unit| {
            unit.actual_words = s.displayed_content_unit_words(&unit);
            unit
        })
        .collect::<Vec<_>>();
    rows.extend(analytics_hierarchical_word_budget_rows(
        &s.app,
        &data,
        &budget_units,
    ));
    rows.extend(analytics_structural_custom_metadata_rows(s));
    rows.extend(analytics_required_metadata_completeness_rows(s));
    rows.extend(analytics_content_composition_rows(s, &data));
    rows.extend(analytics_issue_rows(&s.app));
    rows.extend(analytics_research_coverage_rows(&s.app));
    let prose_documents = match analytics_prose_documents(s) {
        Ok(documents) => documents,
        Err(error) => {
            return vec![format!("Manuscript document analysis unavailable: {error}")];
        }
    };
    rows.extend(analytics_figures_and_tables_rows(&prose_documents));
    rows.extend(analytics_heading_hierarchy_rows(&prose_documents));
    rows.extend(writing_goal_graph_rows(&s.app));
    rows.extend(challenge_progress_rows(
        &s.app.list_writing_challenges().unwrap_or_default(),
    ));
    rows.extend(challenge_hall_rows(
        &s.app.list_writing_challenges().unwrap_or_default(),
    ));
    rows.extend(daily_writing_rows(
        &s.app.list_writing_challenges().unwrap_or_default(),
    ));
    rows.extend(challenge_streak_rows(
        &s.app.list_writing_challenges().unwrap_or_default(),
        time::OffsetDateTime::now_utc()
            .unix_timestamp()
            .div_euclid(86_400),
    ));
    let sessions = s.app.list_writing_sessions().unwrap_or_default();
    rows.extend(daily_session_rows(&sessions));
    rows.extend(writing_streak_rows(
        &sessions,
        time::OffsetDateTime::now_utc()
            .unix_timestamp()
            .div_euclid(86_400),
    ));
    rows.extend(scene_writing_rows(&sessions, &data));
    rows.extend(coverage_report_rows(s.app.project_root(), &data));
    rows
}
