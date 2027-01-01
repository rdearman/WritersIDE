//! Issue and research-reference coverage report projections.
//!
//! These row builders consume existing project services and preserve their
//! current denominators and stable entity navigation targets.

use super::*;

pub(super) fn analytics_issue_rows(app: &WriterApp) -> Vec<String> {
    let issues = match app.list_issues() {
        Ok(issues) => issues,
        Err(error) => return vec![format!("Issue analysis unavailable: {error}")],
    };
    let denominator = issues.len();
    if denominator == 0 {
        return Vec::new();
    }
    let mut by_status = BTreeMap::<String, usize>::new();
    for issue in &issues {
        *by_status.entry(issue.status.clone()).or_default() += 1;
    }
    let mut rows = vec![format!(
        "Issue tracking · denominator {denominator} recorded issues"
    )];
    for status in ["open", "in_progress", "deferred", "resolved", "closed"] {
        let count = by_status.get(status).copied().unwrap_or_default();
        if count > 0 {
            rows.push(format!(
                "Issue status · {status} · {count}/{denominator} issues ({})",
                analytics_percentage(count as u128, denominator as u128)
            ));
        }
    }
    for issue in issues {
        rows.push(format!(
            "Issue · {} · {} · {} linked scenes",
            issue.title, issue.status, issue.scene_count
        ));
        match app.list_issue_scenes(issue.id) {
            Ok(scenes) if scenes.is_empty() => {
                rows.push(format!("Unlinked issue · {}", issue.title));
            }
            Ok(scenes) => rows.extend(
                scenes
                    .into_iter()
                    .map(|scene| format!("  Scene · {}", scene.title)),
            ),
            Err(error) => rows.push(format!("Issue scene links unavailable: {error}")),
        }
    }
    rows
}

pub(super) fn analytics_research_coverage_rows(app: &WriterApp) -> Vec<String> {
    let research = match app.list_research_items() {
        Ok(research) => research,
        Err(error) => return vec![format!("Research coverage unavailable: {error}")],
    };
    if research.is_empty() {
        return Vec::new();
    }
    let scenes = match app.list_scenes(false) {
        Ok(scenes) => scenes,
        Err(error) => return vec![format!("Research coverage unavailable: {error}")],
    };
    let mut citing_scenes = BTreeSet::<String>::new();
    let mut source_scenes = BTreeMap::<String, BTreeSet<String>>::new();
    for scene in &scenes {
        let links = match app.outgoing_links(story_core::EntityRef::Scene(scene.scene.id)) {
            Ok(links) => links,
            Err(error) => return vec![format!("Research coverage unavailable: {error}")],
        };
        for link in links {
            let story_core::EntityRef::Research(research_id) = link.target else {
                continue;
            };
            if link.kind != story_core::LinkKind::Cites {
                continue;
            }
            let source_key = research_id.to_string();
            if research.iter().any(|item| item.id == research_id) {
                citing_scenes.insert(scene.scene.id.to_string());
                source_scenes
                    .entry(source_key)
                    .or_default()
                    .insert(scene.scene.id.to_string());
            }
        }
    }
    let denominator = scenes.len();
    let uncited = denominator.saturating_sub(citing_scenes.len());
    let mut rows = vec![format!(
        "Research coverage · explicit Cites links · denominator {denominator} active scenes · source associations overlap"
    )];
    rows.push(format!(
        "Evidence citation coverage · {}/{} scenes cite at least one research source ({})",
        citing_scenes.len(),
        denominator,
        analytics_percentage(citing_scenes.len() as u128, denominator as u128)
    ));
    rows.push(format!(
        "Uncited scenes · {uncited}/{denominator} active scenes ({})",
        analytics_percentage(uncited as u128, denominator as u128)
    ));
    for scene in scenes
        .iter()
        .filter(|scene| !citing_scenes.contains(&scene.scene.id.to_string()))
    {
        rows.push(format!("  Scene · {}", scene.scene.title));
    }
    for item in research {
        let key = item.id.to_string();
        let linked = source_scenes.get(&key);
        let count = linked.map_or(0, BTreeSet::len);
        rows.push(format!(
            "Research item · {} · {count}/{} citing scenes",
            item.title, denominator
        ));
        if let Some(linked) = linked {
            rows.extend(
                scenes
                    .iter()
                    .filter(|scene| linked.contains(&scene.scene.id.to_string()))
                    .map(|scene| format!("  Scene · {}", scene.scene.title)),
            );
        } else {
            rows.push(format!("Unused research · {}", item.title));
        }
    }
    rows
}

pub(super) fn coverage_config_path(root: &Path) -> std::path::PathBuf {
    root.join(".writers-ide/coverage.toml")
}

pub(super) fn load_coverage_config(
    root: &Path,
) -> Result<CoverageConfig, Box<dyn std::error::Error>> {
    let path = coverage_config_path(root);
    match fs::read_to_string(path) {
        Ok(source) => {
            let config: CoverageConfig = toml::from_str(&source)?;
            if config.version != 1 {
                return Err(
                    format!("unsupported coverage config version {}", config.version).into(),
                );
            }
            let mut ids = BTreeSet::new();
            for entry in &config.requirements {
                if entry.id.trim().is_empty()
                    || entry.label.trim().is_empty()
                    || entry.entity_id.trim().is_empty()
                    || !matches!(
                        entry.dimension.as_str(),
                        "character" | "plotline" | "pov" | "location" | "event"
                    )
                    || !ids.insert(&entry.id)
                {
                    return Err(
                        format!("invalid or duplicate coverage requirement {}", entry.id).into(),
                    );
                }
            }
            Ok(config)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(CoverageConfig {
            version: 1,
            requirements: Vec::new(),
        }),
        Err(error) => Err(error.into()),
    }
}

pub(super) fn save_coverage_config(
    root: &Path,
    config: &CoverageConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = root.join(".writers-ide");
    fs::create_dir_all(&directory)?;
    let bytes = toml::to_string_pretty(config)?;
    let path = coverage_config_path(root);
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(bytes.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

pub(super) fn coverage_report_rows(
    root: &Path,
    scenes: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let config = match load_coverage_config(root) {
        Ok(config) => config,
        Err(error) => return vec![format!("Coverage config error: {error}")],
    };
    if config.requirements.is_empty() {
        return vec!["No configured coverage requirements".into()];
    }
    let requirements = config
        .requirements
        .iter()
        .map(|entry| {
            Ok(story_analysis::CoverageRequirement {
                id: entry.id.clone(),
                label: entry.label.clone(),
                entity_id: entry.entity_id.clone(),
                dimension: match entry.dimension.as_str() {
                    "character" => story_analysis::CoverageDimension::Character,
                    "plotline" => story_analysis::CoverageDimension::Plotline,
                    "pov" => story_analysis::CoverageDimension::Pov,
                    "location" => story_analysis::CoverageDimension::Location,
                    "event" => story_analysis::CoverageDimension::Event,
                    _ => return Err(format!("unsupported dimension {}", entry.dimension)),
                },
                minimum_scenes: entry.minimum_scenes,
            })
        })
        .collect::<Result<Vec<_>, String>>();
    match requirements {
        Ok(requirements) => {
            let titles = scenes
                .iter()
                .map(|scene| (scene.scene_id.as_str(), scene.title.as_str()))
                .collect::<BTreeMap<_, _>>();
            let mut rows = Vec::new();
            for result in story_analysis::evaluate_coverage(scenes, &requirements) {
                rows.push(format!(
                    "Coverage {} · {} · {}/{} scenes · {}",
                    if result.coverage_met { "PASS" } else { "GAP" },
                    result.label,
                    result.matching_scene_ids.len(),
                    result.minimum_scenes,
                    result.requirement_id
                ));
                rows.extend(result.matching_scene_ids.into_iter().filter_map(|id| {
                    titles
                        .get(id.as_str())
                        .map(|title| format!("  Scene · {title}"))
                }));
            }
            rows
        }
        Err(error) => vec![format!("Coverage config error: {error}")],
    }
}
