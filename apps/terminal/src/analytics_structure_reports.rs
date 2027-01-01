//! Structural progress, scene-length, scene-purpose and word-budget reports.
//!
//! These report projections reuse the existing hierarchy and analytics data
//! sources; allocation and denominator behaviour is unchanged.

use super::*;

pub(super) fn analytics_chapter_progress_rows(
    data: &[story_analysis::SceneAnalysisInput],
    prose: &[(String, u32, Option<u64>)],
    names: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut chapters = BTreeMap::<String, (usize, u64, usize, u64)>::new();
    let documents = data
        .iter()
        .filter_map(|scene| {
            scene
                .chapter_id
                .as_ref()
                .map(|chapter| (chapter.as_str(), scene.actual_words, scene.target_words))
        })
        .chain(
            prose
                .iter()
                .map(|(chapter, words, target)| (chapter.as_str(), *words, *target)),
        );
    for (chapter, words, target) in documents {
        let progress = chapters.entry(chapter.to_owned()).or_default();
        progress.0 += 1;
        progress.1 = progress.1.saturating_add(u64::from(words));
        if let Some(target) = target {
            progress.2 += 1;
            progress.3 = progress.3.saturating_add(target);
        }
    }
    chapters
        .into_iter()
        .map(|(id, (documents, words, targets_set, target))| {
            let name = names.get(&id).map(String::as_str).unwrap_or("Unknown chapter");
            let prefix = format!("Chapter progress · {name} · {documents} documents · ");
            if targets_set != documents {
                format!("{prefix}{words} words · target incomplete ({targets_set}/{documents} documents set)")
            } else if let Some(percent) = words.saturating_mul(100).checked_div(target) {
                let filled = usize::try_from(percent / 5).unwrap_or(20).min(20);
                format!("{prefix}{words}/{target} words · {percent}% · {}{}", "█".repeat(filled), "░".repeat(20 - filled))
            } else {
                format!("{prefix}{words} words · target is zero; percentage unavailable")
            }
        })
        .collect()
}

pub(super) fn analytics_scene_length_rows(
    data: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let count = data.len();
    let total = data
        .iter()
        .map(|scene| u64::from(scene.actual_words))
        .sum::<u64>();
    let mut rows = vec![format!(
        "Scene length statistics · {count} manuscript scenes · actual words"
    )];
    if data.is_empty() {
        rows.push("No manuscript scenes to measure".into());
        return rows;
    }
    let mean_tenths = (u128::from(total) * 10 + count as u128 / 2) / count as u128;
    rows.push(format!(
        "Mean · {}.{:01} words",
        mean_tenths / 10,
        mean_tenths % 10
    ));
    let mut lengths = data
        .iter()
        .map(|scene| u64::from(scene.actual_words))
        .collect::<Vec<_>>();
    lengths.sort_unstable();
    let middle = count / 2;
    let median_twice = if count.is_multiple_of(2) {
        lengths[middle - 1] + lengths[middle]
    } else {
        lengths[middle] * 2
    };
    rows.push(format!(
        "Median · {}{} words",
        median_twice / 2,
        if median_twice.is_multiple_of(2) {
            ".0"
        } else {
            ".5"
        }
    ));
    if let Some(shortest) = data.iter().min_by_key(|scene| scene.actual_words) {
        rows.push(format!(
            "Shortest scene · {} · {} words",
            shortest.title, shortest.actual_words
        ));
    }
    if let Some(longest) = data.iter().max_by_key(|scene| scene.actual_words) {
        rows.push(format!(
            "Longest scene · {} · {} words",
            longest.title, longest.actual_words
        ));
    }
    rows.push(format!(
        "Empty scenes · {}/{}",
        data.iter().filter(|scene| scene.actual_words == 0).count(),
        count
    ));
    rows
}

pub(super) fn analytics_scene_purpose_rows(
    app: &WriterApp,
    data: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let scenes = match app.list_scenes(false) {
        Ok(scenes) => scenes,
        Err(error) => return vec![format!("Scene purpose analysis unavailable: {error}")],
    };
    let actual_words = data
        .iter()
        .map(|scene| (scene.scene_id.as_str(), scene.actual_words))
        .collect::<BTreeMap<_, _>>();
    let denominator = scenes.len();
    let word_denominator = data
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let mut purposes = BTreeMap::<String, (usize, u128, Vec<String>)>::new();
    let mut unspecified = Vec::new();
    for record in scenes {
        let words = u128::from(
            actual_words
                .get(record.scene.id.to_string().as_str())
                .copied()
                .unwrap_or(record.actual_words),
        );
        let purpose = record.scene.purpose.trim();
        if purpose.is_empty() {
            unspecified.push(record.scene.title);
        } else {
            let entry = purposes.entry(purpose.to_owned()).or_default();
            entry.0 += 1;
            entry.1 = entry.1.saturating_add(words);
            entry.2.push(record.scene.title);
        }
    }
    let mut rows = vec![format!(
        "Scene purpose coverage · {denominator} active manuscript scenes · {word_denominator} scene words · one purpose per scene"
    )];
    for (purpose, (count, words, titles)) in purposes {
        rows.push(format!(
            "Scene purpose · {purpose} · {count}/{denominator} scenes ({}) · {words}/{word_denominator} words ({})",
            analytics_percentage(count as u128, denominator as u128),
            analytics_percentage(words, word_denominator)
        ));
        rows.extend(titles.into_iter().map(|title| format!("  Scene · {title}")));
    }
    rows.push(format!(
        "Unspecified scene purpose · {}/{denominator} scenes ({})",
        unspecified.len(),
        analytics_percentage(unspecified.len() as u128, denominator as u128)
    ));
    rows.extend(
        unspecified
            .into_iter()
            .map(|title| format!("  Scene · {title}")),
    );
    rows
}

pub(super) fn analytics_hierarchical_word_budget_rows(
    app: &WriterApp,
    scenes: &[story_analysis::SceneAnalysisInput],
    units: &[story_storage::ContentUnitRecord],
) -> Vec<String> {
    let Ok(project) = app.get_project() else {
        return vec!["Word budgets unavailable: project could not be read".into()];
    };
    let (Ok(nodes), Ok(placements)) = (
        app.list_structural_nodes(),
        app.list_scene_placement_summaries(false),
    ) else {
        return vec!["Word budgets unavailable: manuscript hierarchy could not be read".into()];
    };

    use story_storage::OutlineParent;

    let mut parents = std::collections::HashMap::<OutlineParent, Option<OutlineParent>>::new();
    parents.insert(OutlineParent::Book, None);
    let nodes_by_id = nodes
        .iter()
        .map(|node| (node.id, node))
        .collect::<std::collections::HashMap<_, _>>();
    let mut children = std::collections::HashMap::<OutlineParent, Vec<(u32, OutlineParent)>>::new();
    for node in &nodes {
        let owner = OutlineParent::Structural(node.id);
        let parent = node
            .parent_scene_id
            .map(OutlineParent::Scene)
            .or_else(|| node.parent_id.map(OutlineParent::Structural))
            .unwrap_or(OutlineParent::Book);
        parents.insert(owner, Some(parent));
        children
            .entry(parent)
            .or_default()
            .push((node.position, owner));
    }
    let scenes_by_id = scenes
        .iter()
        .filter_map(|scene| {
            uuid::Uuid::parse_str(&scene.scene_id)
                .ok()
                .map(|id| (story_core::SceneId(id), scene))
        })
        .collect::<std::collections::HashMap<_, _>>();
    let mut scene_parents = std::collections::HashMap::<story_core::SceneId, OutlineParent>::new();
    for placement in &placements {
        let owner = OutlineParent::Scene(placement.scene_id);
        let parent = placement
            .parent_scene_id
            .map(OutlineParent::Scene)
            .or_else(|| placement.parent_id.map(OutlineParent::Structural))
            .unwrap_or(OutlineParent::Book);
        scene_parents.insert(placement.scene_id, parent);
        parents.insert(owner, Some(parent));
        children
            .entry(parent)
            .or_default()
            .push((placement.position, owner));
    }

    let mut totals = std::collections::HashMap::<OutlineParent, u64>::new();
    // Walk each document's owning node chain so every structural ancestor
    // receives its descendants' actual manuscript words exactly once.
    fn add_document_words(
        totals: &mut std::collections::HashMap<OutlineParent, u64>,
        parents: &std::collections::HashMap<OutlineParent, Option<OutlineParent>>,
        start: OutlineParent,
        words: u64,
    ) {
        let mut cursor = Some(start);
        let mut seen = std::collections::HashSet::new();
        while let Some(owner) = cursor {
            if !seen.insert(owner) {
                break;
            }
            let entry = totals.entry(owner).or_default();
            *entry = entry.saturating_add(words);
            cursor = parents.get(&owner).copied().flatten();
        }
    }
    let placed_scene_ids = scene_parents
        .keys()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    let mut unplaced_scenes = Vec::new();
    for scene in scenes {
        let Ok(scene_id) = uuid::Uuid::parse_str(&scene.scene_id).map(story_core::SceneId) else {
            continue;
        };
        if !placed_scene_ids.contains(&scene_id) {
            unplaced_scenes.push(scene);
            continue;
        }
        add_document_words(
            &mut totals,
            &parents,
            OutlineParent::Scene(scene_id),
            u64::from(scene.actual_words),
        );
    }
    for unit in units {
        let owner = unit
            .parent_id
            .map(OutlineParent::Structural)
            .unwrap_or(OutlineParent::Book);
        add_document_words(&mut totals, &parents, owner, u64::from(unit.actual_words));
    }
    let mut rows =
        vec!["Hierarchical word budget · actual words include descendant prose".to_owned()];
    let book_target = app
        .word_budget_allocation(story_core::WordBudgetOwner::Book(project.id))
        .ok();
    rows.push(format_budget_row(
        "Book",
        totals
            .get(&OutlineParent::Book)
            .copied()
            .unwrap_or_default(),
        book_target,
    ));

    fn outline_child_sort_key(owner: OutlineParent) -> (u8, String) {
        match owner {
            OutlineParent::Book => (0, String::new()),
            OutlineParent::Structural(id) => (1, id.to_string()),
            OutlineParent::Scene(id) => (2, id.to_string()),
        }
    }
    for siblings in children.values_mut() {
        siblings.sort_by(|left, right| {
            left.0
                .cmp(&right.0)
                .then_with(|| outline_child_sort_key(left.1).cmp(&outline_child_sort_key(right.1)))
        });
    }
    struct BudgetOutline<'a> {
        app: &'a WriterApp,
        children: &'a std::collections::HashMap<OutlineParent, Vec<(u32, OutlineParent)>>,
        nodes: &'a std::collections::HashMap<
            story_core::NodeId,
            &'a story_storage::StructuralNodeSummary,
        >,
        scenes: &'a std::collections::HashMap<
            story_core::SceneId,
            &'a story_analysis::SceneAnalysisInput,
        >,
        totals: &'a std::collections::HashMap<OutlineParent, u64>,
    }
    impl BudgetOutline<'_> {
        fn append(&self, parent: OutlineParent, depth: usize, rows: &mut Vec<String>) {
            if let Some(siblings) = self.children.get(&parent) {
                for (_, owner) in siblings {
                    let (label, budget_owner) = match owner {
                        OutlineParent::Structural(id) => {
                            let Some(node) = self.nodes.get(id) else {
                                continue;
                            };
                            let budget_owner = match node.kind.as_str() {
                                "section" => Some(story_core::WordBudgetOwner::Section(node.id)),
                                "chapter" => Some(story_core::WordBudgetOwner::Chapter(node.id)),
                                _ => None,
                            };
                            (node.title.clone(), budget_owner)
                        }
                        OutlineParent::Scene(id) => {
                            let Some(scene) = self.scenes.get(id) else {
                                continue;
                            };
                            (
                                format!("Scene · {}", scene.title),
                                Some(story_core::WordBudgetOwner::Scene(*id)),
                            )
                        }
                        OutlineParent::Book => continue,
                    };
                    rows.push(format_budget_row(
                        &format!("{}{}", "  ".repeat(depth + 1), label),
                        self.totals.get(owner).copied().unwrap_or_default(),
                        budget_owner.and_then(|owner| self.app.word_budget_allocation(owner).ok()),
                    ));
                    self.append(*owner, depth + 1, rows);
                }
            }
        }
    }
    BudgetOutline {
        app,
        children: &children,
        nodes: &nodes_by_id,
        scenes: &scenes_by_id,
        totals: &totals,
    }
    .append(OutlineParent::Book, 0, &mut rows);
    if !unplaced_scenes.is_empty() {
        rows.push("Unplaced scenes · excluded from Book totals".into());
        for scene in unplaced_scenes {
            let Ok(id) = uuid::Uuid::parse_str(&scene.scene_id).map(story_core::SceneId) else {
                continue;
            };
            rows.push(format_budget_row(
                &format!("  Scene · {}", scene.title),
                u64::from(scene.actual_words),
                app.word_budget_allocation(story_core::WordBudgetOwner::Scene(id))
                    .ok(),
            ));
        }
    }
    rows
}

fn format_budget_row(
    label: &str,
    actual: u64,
    allocation: Option<story_core::WordBudgetAllocation>,
) -> String {
    let target = allocation.and_then(|allocation| {
        allocation.target_words.map(|words| {
            let mode = match allocation.mode {
                story_core::WordBudgetMode::Manual => "manual",
                story_core::WordBudgetMode::Calculated => "calculated",
                story_core::WordBudgetMode::Unallocated => "unallocated",
            };
            (words, mode)
        })
    });
    match target {
        Some((target, mode)) if target > 0 => format!(
            "{label} · {actual}/{target} words ({:.1}%) · {mode}",
            actual as f64 * 100.0 / target as f64
        ),
        Some((0, mode)) => {
            format!("{label} · {actual} words · target is zero; percentage unavailable · {mode}")
        }
        Some((target, mode)) => format!("{label} · {actual}/{target} words · {mode}"),
        None => format!("{label} · {actual} words · target not set"),
    }
}
