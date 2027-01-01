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
