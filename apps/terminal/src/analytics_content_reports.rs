//! POV and semantic manuscript-content report projections.
//!
//! The report layer reuses `story_document::SemanticDocument` and existing
//! manuscript projections; no parallel parser or publication model is used.

use super::*;

pub(super) fn analytics_pov_distribution_rows(
    data: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    let denominator = data.len();
    let mut pov_by_character = BTreeMap::<String, (String, usize)>::new();
    let mut no_pov = 0usize;
    for scene in data {
        let mut scene_pov = BTreeSet::new();
        for character in &scene.characters {
            if character.role == story_core::ParticipationRole::Pov
                && scene_pov.insert(character.id.as_str())
            {
                let entry = pov_by_character
                    .entry(character.id.clone())
                    .or_insert_with(|| (character.name.clone(), 0));
                entry.1 += 1;
            }
        }
        no_pov += usize::from(scene_pov.is_empty());
    }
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
        "POV distribution · denominator {denominator} manuscript scenes"
    )];
    if pov_by_character.is_empty() {
        rows.push("No scenes have a recorded POV character".into());
    }
    for (id, (name, count)) in pov_by_character {
        rows.push(format!(
            "POV · {name} · {count}/{denominator} scenes ({})",
            percent(count)
        ));
        rows.extend(
            data.iter()
                .filter(|scene| {
                    scene.characters.iter().any(|character| {
                        character.id == id && character.role == story_core::ParticipationRole::Pov
                    })
                })
                .map(|scene| format!("  Scene · {}", scene.title)),
        );
    }
    rows.push(format!(
        "No recorded POV · {no_pov}/{denominator} scenes ({})",
        percent(no_pov)
    ));
    rows.extend(
        data.iter()
            .filter(|scene| {
                scene
                    .characters
                    .iter()
                    .all(|character| character.role != story_core::ParticipationRole::Pov)
            })
            .map(|scene| format!("  Scene · {}", scene.title)),
    );
    rows
}

pub(super) fn analytics_content_composition_rows(
    state: &AppState,
    data: &[story_analysis::SceneAnalysisInput],
) -> Vec<String> {
    use story_core::{CustomFieldOwner, FieldType, FieldValue};

    let scenes = match state.app.list_scenes(false) {
        Ok(scenes) => scenes,
        Err(error) => return vec![format!("Content composition unavailable: {error}")],
    };
    let actual_words = data
        .iter()
        .map(|scene| (scene.scene_id.as_str(), scene.actual_words))
        .collect::<BTreeMap<_, _>>();
    let mut fields = BTreeMap::<
        (bool, String),
        (
            String,
            usize,
            u128,
            BTreeMap<String, (usize, u128, Vec<String>)>,
        ),
    >::new();

    for record in scenes {
        let values = match state
            .app
            .custom_field_values_for_owner(CustomFieldOwner::Scene(record.scene.id))
        {
            Ok(values) => values,
            Err(error) => return vec![format!("Content composition unavailable: {error}")],
        };
        let actual = actual_words
            .get(record.scene.id.to_string().as_str())
            .copied()
            .map(|words| state.displayed_scene_words(record.scene.id, words))
            .unwrap_or_default();
        for (definition, value) in values
            .into_iter()
            .filter(|(definition, _)| definition.field_type == FieldType::Enum)
        {
            let is_topic_or_theme = definition
                .name
                .to_ascii_lowercase()
                .split(|character: char| !character.is_ascii_alphanumeric())
                .any(|word| matches!(word, "topic" | "topics" | "theme" | "themes"));
            let group = fields
                .entry((is_topic_or_theme, definition.id.to_string()))
                .or_insert_with(|| {
                    let mut categories = definition
                        .enum_values
                        .iter()
                        .map(|value| (value.clone(), (0, 0, Vec::new())))
                        .collect::<BTreeMap<_, _>>();
                    categories.insert("(not set)".into(), (0, 0, Vec::new()));
                    (definition.name.clone(), 0, 0, categories)
                });
            group.1 += 1;
            group.2 = group.2.saturating_add(u128::from(actual));
            let category = match value {
                Some(FieldValue::Enum(value)) => value,
                None => "(not set)".into(),
                Some(other) => custom_field_display_value(state, &definition, Some(other)),
            };
            let distribution = group.3.entry(category).or_default();
            distribution.0 += 1;
            distribution.1 = distribution.1.saturating_add(u128::from(actual));
            distribution.2.push(record.scene.title.clone());
        }
    }

    if fields.is_empty() {
        return Vec::new();
    }
    let mut rows = Vec::new();
    let mut last_kind = None;
    for ((is_topic_or_theme, _), (name, total, total_words, categories)) in fields {
        if last_kind != Some(is_topic_or_theme) {
            rows.push(if is_topic_or_theme {
                "Topics and themes · author-defined scene metadata".into()
            } else {
                "Content composition · scene-level author-defined categories".into()
            });
            last_kind = Some(is_topic_or_theme);
        }
        let (field_prefix, category_prefix) = if is_topic_or_theme {
            ("Topics and themes field", "Topic/theme category")
        } else {
            ("Content composition field", "Composition category")
        };
        rows.push(format!(
            "{field_prefix} · {name} · denominator {total} applicable scenes · {total_words} actual words"
        ));
        for (category, (count, words, scene_titles)) in categories {
            rows.push(format!(
                "{category_prefix} · {name} · {category} · {count}/{total} scenes ({}) · {words}/{total_words} words ({})",
                analytics_percentage(count as u128, total as u128),
                analytics_percentage(words, total_words),
            ));
            rows.extend(
                scene_titles
                    .into_iter()
                    .map(|title| format!("  Scene · {title}")),
            );
        }
    }
    rows
}

pub(super) fn analytics_prose_documents(
    state: &AppState,
) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let mut documents = Vec::<(String, String)>::new();
    for record in state.app.list_scenes(false)? {
        let key = format!("scene:{}", record.scene.id);
        let text = if let Some(buffer) = state.editor.get_buffer(&key) {
            buffer.lines().join("\n")
        } else {
            state.app.load_scene_text(record.scene.id)?.0
        };
        documents.push((format!("Scene · {}", record.scene.title), text));
    }
    for unit in state.app.list_content_units(false)? {
        let key = format!("content-unit:{}", unit.id);
        let text = if let Some(buffer) = state.editor.get_buffer(&key) {
            buffer.lines().join("\n")
        } else {
            state.app.load_content_unit_text(unit.id)?.0
        };
        documents.push((format!("Prose document · {}", unit.title), text));
    }
    Ok(documents)
}

pub(super) fn analytics_figures_and_tables_rows(documents: &[(String, String)]) -> Vec<String> {
    let mut images = 0usize;
    let mut images_with_alt_text = 0usize;
    let mut tables = 0usize;
    let mut rows = vec!["Figures and objects · semantic manuscript inventory".to_owned()];
    for (label, source) in documents {
        let (image_count, table_count) = analytics_semantic_media_counts(source);
        images += image_count;
        tables += table_count;
        let image_alt_text = analytics_semantic_image_alt_text(source);
        images_with_alt_text += image_alt_text.iter().filter(|has_text| **has_text).count();
        for (index, has_text) in image_alt_text.iter().enumerate() {
            if !has_text {
                rows.push(format!(
                    "Missing image alt text · {label} · image {}",
                    index + 1
                ));
            }
        }
        if image_count > 0 {
            rows.push(format!(
                "{label} · {image_count} embedded image reference(s)"
            ));
        }
        if table_count > 0 {
            rows.push(format!("{label} · {table_count} Markdown table(s)"));
        }
    }
    rows.insert(
        1,
        format!(
            "Embedded images · {images} references across {} manuscript prose documents",
            documents.len()
        ),
    );
    rows.insert(
        2,
        format!(
            "Markdown tables · {tables} across {} manuscript prose documents",
            documents.len()
        ),
    );
    rows.insert(
        3,
        format!(
            "Image alt text · {images_with_alt_text}/{images} images have non-empty alternative text"
        ),
    );
    rows.push(
        "Equation analysis unavailable · the semantic Markdown model does not classify equations"
            .into(),
    );
    rows
}

fn semantic_heading_text(
    semantic: &story_document::SemanticDocument,
    heading_index: usize,
) -> String {
    let heading = &semantic.nodes[heading_index];
    semantic
        .nodes
        .iter()
        .filter(|node| {
            node.source.start >= heading.source.start
                && node.source.end <= heading.source.end
                && semantic_node_has_ancestor(&semantic.nodes, node, heading_index)
        })
        .filter_map(|node| match &node.kind {
            story_document::SemanticKind::Text { value }
            | story_document::SemanticKind::InlineCode { value } => Some(value.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn analytics_heading_hierarchy_rows(documents: &[(String, String)]) -> Vec<String> {
    let mut rows = Vec::new();
    let mut heading_count = 0usize;
    let mut level_counts = [0usize; 6];
    for (label, source) in documents {
        let semantic = story_document::SemanticDocument::parse(source);
        let mut previous_level: Option<u8> = None;
        let mut document_headings = Vec::new();
        for (heading_index, heading) in semantic.nodes.iter().enumerate() {
            let story_document::SemanticKind::Heading { level } = &heading.kind else {
                continue;
            };
            let level = *level;
            let title = semantic_heading_text(&semantic, heading_index);
            let title = if title.is_empty() {
                "(empty heading)".to_owned()
            } else {
                title
            };
            if let Some(previous) = previous_level
                && level > previous.saturating_add(1)
            {
                rows.push(format!(
                    "Potential heading level skip · {label} · H{previous} to H{level}"
                ));
            }
            previous_level = Some(level);
            heading_count += 1;
            level_counts[usize::from(level.saturating_sub(1)).min(5)] += 1;
            document_headings.push(format!("Heading · H{level} · {title}"));
            document_headings.push(format!("Heading document · {label}"));
        }
        if document_headings.is_empty() {
            rows.push(format!("No heading markup · {label}"));
        } else {
            rows.extend(document_headings);
        }
    }
    if heading_count == 0 {
        return Vec::new();
    }
    let distribution = level_counts
        .iter()
        .enumerate()
        .filter(|(_, count)| **count > 0)
        .map(|(index, count)| format!("H{} {count}", index + 1))
        .collect::<Vec<_>>()
        .join(" · ");
    rows.insert(
        0,
        format!(
            "Manuscript heading hierarchy · {heading_count} headings across {} prose documents · {distribution}",
            documents.len()
        ),
    );
    rows
}

pub(super) fn analytics_semantic_media_counts(source: &str) -> (usize, usize) {
    let semantic = story_document::SemanticDocument::parse(source);
    let images = semantic
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, story_document::SemanticKind::Image { .. }))
        .count();
    let tables = semantic
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, story_document::SemanticKind::Table))
        .count();
    (images, tables)
}

pub(super) fn analytics_semantic_image_alt_text(source: &str) -> Vec<bool> {
    let semantic = story_document::SemanticDocument::parse(source);
    semantic
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(image_index, image)| {
            if !matches!(image.kind, story_document::SemanticKind::Image { .. }) {
                return None;
            }
            let alt_text = semantic
                .nodes
                .iter()
                .skip(image_index + 1)
                .filter(|node| {
                    node.source.start >= image.source.start
                        && node.source.end <= image.source.end
                        && semantic_node_has_ancestor(&semantic.nodes, node, image_index)
                })
                .filter_map(|node| match &node.kind {
                    story_document::SemanticKind::Text { value }
                    | story_document::SemanticKind::InlineCode { value } => Some(value.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("");
            Some(!alt_text.trim().is_empty())
        })
        .collect()
}

fn semantic_node_has_ancestor(
    nodes: &[story_document::SemanticNode],
    node: &story_document::SemanticNode,
    ancestor: usize,
) -> bool {
    let mut parent = node.parent;
    while let Some(index) = parent {
        if index == ancestor {
            return true;
        }
        parent = nodes.get(index).and_then(|node| node.parent);
    }
    false
}
