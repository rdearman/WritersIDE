//! Manuscript status, publication inclusion, and metadata-completeness reports.
//!
//! Report rows and stable-identity metadata drill-down share this boundary;
//! data remains sourced from the existing application services.

use super::*;

pub(super) fn analytics_scene_status_rows(app: &WriterApp) -> Vec<String> {
    let scenes = match app.list_scenes(false) {
        Ok(scenes) => scenes,
        Err(error) => return vec![format!("Scene status unavailable: {error}")],
    };
    let denominator = scenes.len();
    let mut counts = BTreeMap::<String, usize>::new();
    for scene in &scenes {
        *counts.entry(scene.scene.status.as_str()).or_default() += 1;
    }
    let labels = app
        .list_manuscript_statuses()
        .unwrap_or_default()
        .into_iter()
        .map(|definition| (definition.status.as_str(), definition.label))
        .collect::<BTreeMap<_, _>>();
    let percent = |count: usize| {
        if denominator == 0 {
            return "n/a".to_owned();
        }
        let tenths = (count as u128)
            .saturating_mul(1_000)
            .saturating_add(denominator as u128 / 2)
            / denominator as u128;
        format!("{}.{:01}%", tenths / 10, tenths % 10)
    };
    let mut rows = vec![format!(
        "Scene status · denominator {denominator} manuscript scenes"
    )];
    let mut reported = BTreeSet::new();
    for (code, label) in labels {
        let count = counts.get(&code).copied().unwrap_or_default();
        if count > 0 {
            rows.push(format!(
                "Status · {label} · {count}/{denominator} scenes ({})",
                percent(count)
            ));
            rows.extend(
                scenes
                    .iter()
                    .filter(|scene| scene.scene.status.as_str() == code)
                    .map(|scene| format!("  Scene · {}", scene.scene.title)),
            );
            reported.insert(code);
        }
    }
    for (code, count) in counts {
        if !reported.contains(&code) {
            rows.push(format!(
                "Status · {code} · {count}/{denominator} scenes ({})",
                percent(count)
            ));
            rows.extend(
                scenes
                    .iter()
                    .filter(|scene| scene.scene.status.as_str() == code)
                    .map(|scene| format!("  Scene · {}", scene.scene.title)),
            );
        }
    }
    if denominator == 0 {
        rows.push("No manuscript scenes to classify".into());
    }
    rows
}

pub(super) fn analytics_publication_inclusion_rows(
    app: &WriterApp,
    data: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let denominator = data.len() as u128;
    let total_words = data
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let mut included = Vec::new();
    let mut excluded = Vec::new();
    for scene in data {
        let Ok(uuid) = uuid::Uuid::parse_str(&scene.scene_id) else {
            return vec![format!(
                "Publication inclusion unavailable: invalid scene identity {}",
                scene.scene_id
            )];
        };
        match app.scene_is_included(SceneId(uuid)) {
            Ok(true) => included.push(scene),
            Ok(false) => excluded.push(scene),
            Err(error) => {
                return vec![format!("Publication inclusion unavailable: {error}")];
            }
        }
    }
    let included_words = included
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let excluded_words = excluded
        .iter()
        .map(|scene| u128::from(scene.actual_words))
        .sum::<u128>();
    let mut rows = vec![format!(
        "Publication inclusion · current Scene flags · denominator {denominator} active scenes · {total_words} scene words · not a profile preview"
    )];
    rows.push(format!(
        "Included scenes · {}/{} scenes ({}) · {included_words}/{total_words} words ({})",
        included.len(),
        denominator,
        analytics_percentage(included.len() as u128, denominator),
        analytics_percentage(included_words, total_words)
    ));
    rows.extend(
        included
            .into_iter()
            .map(|scene| format!("  Scene · {}", scene.title)),
    );
    rows.push(format!(
        "Excluded scenes · {}/{} scenes ({}) · {excluded_words}/{total_words} words ({})",
        excluded.len(),
        denominator,
        analytics_percentage(excluded.len() as u128, denominator),
        analytics_percentage(excluded_words, total_words)
    ));
    rows.extend(
        excluded
            .into_iter()
            .map(|scene| format!("  Scene · {}", scene.title)),
    );
    rows
}

pub(super) fn analytics_prose_inclusion_rows(
    app: &WriterApp,
    documents: &[(story_core::ContentUnitId, String, u32)],
) -> Vec<String> {
    let denominator = documents.len() as u128;
    let total_words = documents
        .iter()
        .map(|(_, _, words)| u128::from(*words))
        .sum::<u128>();
    let mut included = Vec::new();
    let mut excluded = Vec::new();
    for document in documents {
        match app.content_unit_is_included(document.0) {
            Ok(true) => included.push(document),
            Ok(false) => excluded.push(document),
            Err(error) => {
                return vec![format!("Prose-document inclusion unavailable: {error}")];
            }
        }
    }
    let included_words = included
        .iter()
        .map(|(_, _, words)| u128::from(*words))
        .sum::<u128>();
    let excluded_words = excluded
        .iter()
        .map(|(_, _, words)| u128::from(*words))
        .sum::<u128>();
    let mut rows = vec![format!(
        "Prose-document inclusion · current flags · denominator {denominator} active prose documents · {total_words} document words · not a profile preview"
    )];
    rows.push(format!(
        "Included prose documents · {}/{} documents ({}) · {included_words}/{total_words} words ({})",
        included.len(),
        denominator,
        analytics_percentage(included.len() as u128, denominator),
        analytics_percentage(included_words, total_words)
    ));
    rows.extend(
        included
            .into_iter()
            .map(|(_, title, _)| format!("  Document source · Prose document · {title}")),
    );
    rows.push(format!(
        "Excluded prose documents · {}/{} documents ({}) · {excluded_words}/{total_words} words ({})",
        excluded.len(),
        denominator,
        analytics_percentage(excluded.len() as u128, denominator),
        analytics_percentage(excluded_words, total_words)
    ));
    rows.extend(
        excluded
            .into_iter()
            .map(|(_, title, _)| format!("  Document source · Prose document · {title}")),
    );
    rows
}

pub(super) fn analytics_structural_custom_metadata_rows(state: &AppState) -> Vec<String> {
    use story_core::{CustomFieldOwner, CustomFieldOwnerKind};

    let mut owners = Vec::new();
    match state.app.get_project() {
        Ok(project) => owners.push((
            CustomFieldOwnerKind::Book,
            CustomFieldOwner::Book(project.id),
            project.title,
        )),
        Err(error) => return vec![format!("Custom metadata analysis unavailable: {error}")],
    }
    match state.app.list_structural_nodes() {
        Ok(nodes) => owners.extend(nodes.into_iter().filter_map(|node| {
            let kind = match node.kind.as_str() {
                "section" => CustomFieldOwnerKind::Section,
                "chapter" => CustomFieldOwnerKind::Chapter,
                _ => return None,
            };
            let owner = match kind {
                CustomFieldOwnerKind::Section => CustomFieldOwner::Section(node.id),
                CustomFieldOwnerKind::Chapter => CustomFieldOwner::Chapter(node.id),
                _ => return None,
            };
            Some((kind, owner, node.title))
        })),
        Err(error) => return vec![format!("Custom metadata analysis unavailable: {error}")],
    }
    match state.app.list_scenes(false) {
        Ok(scenes) => owners.extend(scenes.into_iter().map(|record| {
            (
                CustomFieldOwnerKind::Scene,
                CustomFieldOwner::Scene(record.scene.id),
                record.scene.title,
            )
        })),
        Err(error) => return vec![format!("Custom metadata analysis unavailable: {error}")],
    }

    let mut groups = BTreeMap::<
        (String, &'static str),
        (String, usize, usize, BTreeMap<String, (usize, Vec<String>)>),
    >::new();
    for (kind, owner, owner_title) in owners {
        let values = match state.app.custom_field_values_for_owner(owner) {
            Ok(values) => values,
            Err(error) => {
                return vec![format!("Custom metadata analysis unavailable: {error}")];
            }
        };
        for (definition, value) in values {
            let key = (definition.id.to_string(), custom_field_owner_label(kind));
            let group = groups
                .entry(key)
                .or_insert_with(|| (definition.name.clone(), 0, 0, BTreeMap::new()));
            group.1 += 1;
            if analytics_custom_field_value_is_set(value.as_ref()) {
                group.2 += 1;
            }
            let display = custom_field_display_value(state, &definition, value);
            let distribution = group.3.entry(display).or_default();
            distribution.0 += 1;
            let owner_id = match owner {
                CustomFieldOwner::Book(id) => id.to_string(),
                CustomFieldOwner::Section(id) | CustomFieldOwner::Chapter(id) => id.to_string(),
                CustomFieldOwner::Scene(id) => id.to_string(),
                CustomFieldOwner::Character(_) => continue,
            };
            distribution.1.push(format!(
                "Metadata owner · {} · {owner_id} · {owner_title}",
                custom_field_owner_label(kind)
            ));
            if let CustomFieldOwner::Scene(_) = owner {
                distribution.1.push(format!("Scene · {owner_title}"));
            }
        }
    }
    if groups.is_empty() {
        return vec![
            "Custom metadata · denominator is applicable owners".into(),
            "No custom metadata fields are defined".into(),
        ];
    }
    let mut rows = vec!["Custom metadata · denominator is applicable owners".into()];
    for ((_, owner), (name, total, set, values)) in groups {
        rows.push(format!(
            "{name} · {owner} · set {set}/{total} · unset {}/{}",
            total - set,
            total
        ));
        rows.extend(values.into_iter().flat_map(|(value, (count, owners))| {
            std::iter::once(format!("  {name} · {owner} · {value} · {count}/{total}")).chain(
                owners
                    .into_iter()
                    .map(|owner_row| format!("    {owner_row}")),
            )
        }));
    }
    rows
}

pub(super) fn analytics_result_custom_metadata_owner(
    row: &str,
) -> Result<Option<story_core::CustomFieldOwner>, Box<dyn std::error::Error>> {
    let Some(rest) = row.trim_start().strip_prefix("Metadata owner · ") else {
        return Ok(None);
    };
    let (kind, rest) = rest
        .split_once(" · ")
        .ok_or("custom metadata result is missing its owner type")?;
    let (identity, _) = rest
        .split_once(" · ")
        .ok_or("custom metadata result is missing its owner title")?;
    let id = uuid::Uuid::parse_str(identity)?;
    let owner = match kind {
        "Book" => story_core::CustomFieldOwner::Book(story_core::ProjectId(id)),
        "Section" => story_core::CustomFieldOwner::Section(story_core::NodeId(id)),
        "Chapter" => story_core::CustomFieldOwner::Chapter(story_core::NodeId(id)),
        "Scene" => story_core::CustomFieldOwner::Scene(SceneId(id)),
        _ => return Err(format!("unknown custom metadata owner type '{kind}'").into()),
    };
    Ok(Some(owner))
}

pub(super) fn open_analytics_custom_metadata_owner(
    state: &mut AppState,
    owner: story_core::CustomFieldOwner,
) -> Result<String, Box<dyn std::error::Error>> {
    use story_core::CustomFieldOwner;

    match owner {
        CustomFieldOwner::Book(id) => {
            let project = state.app.get_project()?;
            if project.id != id {
                return Err(std::io::Error::other("Book metadata result is stale").into());
            }
            state.switch(Workspace::Outline);
            state.select_outline_item(OutlineRow::Book(id));
            Ok(format!("Opened {} in the Outline", project.title))
        }
        CustomFieldOwner::Section(id) | CustomFieldOwner::Chapter(id) => {
            let node = state
                .app
                .list_structural_nodes()?
                .into_iter()
                .find(|node| node.id == id)
                .ok_or_else(|| std::io::Error::other("Outline metadata result is stale"))?;
            let row = match (owner, node.kind.as_str()) {
                (CustomFieldOwner::Section(_), "section") => OutlineRow::Section {
                    id,
                    title: node.title.clone(),
                    collapsed: false,
                },
                (CustomFieldOwner::Chapter(_), "chapter") => OutlineRow::Chapter {
                    id,
                    title: node.title.clone(),
                    scene_count: 0,
                    collapsed: false,
                },
                _ => {
                    return Err(std::io::Error::other(
                        "Outline metadata result no longer matches its structural type",
                    )
                    .into());
                }
            };
            state.switch(Workspace::Outline);
            state.reveal_outline_ancestors(node.parent_id)?;
            state.refresh()?;
            state.select_outline_item(row);
            Ok(format!("Selected {} in the Outline", node.title))
        }
        CustomFieldOwner::Scene(id) => {
            let title = state.app.get_scene(id)?.scene.title;
            state.open_scene(id)?;
            Ok(format!("Opened {title} from its metadata result"))
        }
        CustomFieldOwner::Character(_) => Err(std::io::Error::other(
            "Character metadata is not included in this structural report",
        )
        .into()),
    }
}

pub(super) fn analytics_custom_field_value_is_set(value: Option<&story_core::FieldValue>) -> bool {
    use story_core::FieldValue;

    match value {
        Some(
            FieldValue::Text(value)
            | FieldValue::Decimal(value)
            | FieldValue::DateTime(value)
            | FieldValue::Enum(value)
            | FieldValue::EntityRef(value),
        ) => !value.trim().is_empty(),
        Some(FieldValue::EntityRefs(values)) => !values.is_empty(),
        Some(FieldValue::Integer(_) | FieldValue::Boolean(_)) => true,
        None => false,
    }
}

pub(super) fn analytics_required_metadata_completeness_rows(state: &AppState) -> Vec<String> {
    use story_core::{CustomFieldOwner, CustomFieldOwnerKind};

    let mut owners = Vec::new();
    match state.app.get_project() {
        Ok(project) => owners.push((
            CustomFieldOwnerKind::Book,
            CustomFieldOwner::Book(project.id),
            project.title,
        )),
        Err(error) => return vec![format!("Required metadata analysis unavailable: {error}")],
    }
    match state.app.list_structural_nodes() {
        Ok(nodes) => owners.extend(nodes.into_iter().filter_map(|node| {
            let (kind, owner) = match node.kind.as_str() {
                "section" => (
                    CustomFieldOwnerKind::Section,
                    CustomFieldOwner::Section(node.id),
                ),
                "chapter" => (
                    CustomFieldOwnerKind::Chapter,
                    CustomFieldOwner::Chapter(node.id),
                ),
                _ => return None,
            };
            Some((kind, owner, node.title))
        })),
        Err(error) => return vec![format!("Required metadata analysis unavailable: {error}")],
    }
    match state.app.list_scenes(false) {
        Ok(scenes) => owners.extend(scenes.into_iter().map(|record| {
            (
                CustomFieldOwnerKind::Scene,
                CustomFieldOwner::Scene(record.scene.id),
                record.scene.title,
            )
        })),
        Err(error) => return vec![format!("Required metadata analysis unavailable: {error}")],
    }

    let mut groups = BTreeMap::<(String, &'static str), (String, usize, usize, Vec<String>)>::new();
    for (kind, owner, title) in owners {
        let values = match state.app.custom_field_values_for_owner(owner) {
            Ok(values) => values,
            Err(error) => {
                return vec![format!("Required metadata analysis unavailable: {error}")];
            }
        };
        for (definition, value) in values
            .into_iter()
            .filter(|(definition, _)| definition.required)
        {
            let group = groups
                .entry((definition.id.to_string(), custom_field_owner_label(kind)))
                .or_insert_with(|| (definition.name.clone(), 0, 0, Vec::new()));
            group.1 += 1;
            if analytics_custom_field_value_is_set(value.as_ref()) {
                group.2 += 1;
            } else {
                group.3.push(title.clone());
            }
        }
    }
    if groups.is_empty() {
        return Vec::new();
    }
    let mut rows = vec![
        "Required metadata completeness · required custom fields only · each denominator is the applicable owner count"
            .into(),
    ];
    for ((_, owner), (name, total, set, missing)) in groups {
        rows.push(format!(
            "Required field · {owner} · {name} · {set}/{total} set ({}) · {} missing",
            analytics_percentage(set as u128, total as u128),
            missing.len()
        ));
        rows.extend(
            missing
                .into_iter()
                .map(|title| format!("Missing required metadata · {owner} · {title} · {name}")),
        );
    }
    rows
}
