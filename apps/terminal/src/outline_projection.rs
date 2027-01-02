//! Outliner and scene-card hierarchy projections.
//!
//! The routines here assemble stable presentation rows from existing
//! `AppState` and application query results; structural mutations remain in
//! the command and application-service paths.

use super::*;

pub(super) fn outline_rows(s: &AppState) -> Vec<OutlineRow> {
    outline_rows_for_pane(s, s)
}

pub(super) fn focused_outline_row(s: &AppState) -> Option<OutlineRow> {
    let pane = s.focused_registered_pane()?;
    outline_rows_for_pane(s, pane).get(pane.selected).cloned()
}

fn outline_item_depth(
    parents: &std::collections::HashMap<
        story_storage::OutlineParent,
        Option<story_storage::OutlineParent>,
    >,
    identity: story_storage::OutlineParent,
) -> usize {
    let mut depth = 0;
    let mut cursor = Some(identity);
    let mut visited = std::collections::HashSet::new();
    while let Some(current) = cursor {
        if current == story_storage::OutlineParent::Book || !visited.insert(current) {
            break;
        }
        depth += 1;
        cursor = parents.get(&current).copied().flatten();
    }
    depth
}

/// Resolve a prose buffer back to its single author-facing outline item.
/// Container-owned prose shares the Section/Chapter row; standalone prose
/// documents retain their own row.
pub(super) fn outline_row_for_content_unit(
    s: &AppState,
    id: story_core::ContentUnitId,
) -> Option<usize> {
    let rows = outline_rows(s);
    rows.iter()
        .position(|row| *row == OutlineRow::ContentUnit(id))
        .or_else(|| {
            let parent = s.app.get_content_unit(id).ok()?.parent_id?;
            rows.iter().position(|row| match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => *id == parent,
                _ => false,
            })
        })
}

pub(super) fn outline_rows_for_pane(s: &AppState, pane: &PaneState) -> Vec<OutlineRow> {
    outline_cache::rows(s, pane, || outline_rows_uncached(s, pane))
}

fn outline_rows_uncached(s: &AppState, pane: &PaneState) -> Vec<OutlineRow> {
    if pane.removed_structural_nodes_list {
        return s
            .app
            .list_archived_structural_nodes()
            .unwrap_or_default()
            .into_iter()
            .map(|node| {
                if matches!(node.kind.as_str(), "section" | "group") {
                    OutlineRow::Section {
                        id: node.id,
                        title: node.title,
                        collapsed: false,
                    }
                } else {
                    OutlineRow::Chapter {
                        id: node.id,
                        title: node.title,
                        scene_count: 0,
                        collapsed: false,
                    }
                }
            })
            .collect();
    }
    let content_units = s.app.list_content_units(true).unwrap_or_default();
    let content_units = content_units
        .into_iter()
        .filter(|unit| unit.archived == pane.removed_content_units_list)
        .collect::<Vec<_>>();
    if pane.removed_content_units_list {
        return content_units
            .into_iter()
            .map(|unit| OutlineRow::ContentUnit(unit.id))
            .collect();
    }
    let mut nodes = s.app.list_structural_nodes().unwrap_or_default();
    let placements = s
        .app
        .list_scene_placement_summaries(false)
        .unwrap_or_default()
        .into_iter()
        .map(|placement| {
            (
                placement.scene_id,
                (
                    placement.parent_id,
                    placement.parent_scene_id,
                    Some(placement.position),
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let filter_matches = pane.outline_filter_query.map(|query| {
        s.app
            .run_scene_query(query)
            .unwrap_or_default()
            .into_iter()
            .collect::<BTreeSet<_>>()
    });
    let mut scenes = s
        .scene_projection
        .scenes()
        .iter()
        .map(|row| {
            let (parent_node, parent_scene, position) = placements
                .get(&row.0)
                .copied()
                .unwrap_or((None, None, None));
            (row.0, parent_node, parent_scene, position)
        })
        .collect::<Vec<_>>();
    // The refreshed scene catalogue already contains unplaced records. Add
    // any identity missing from that cache, but never render one Scene twice.
    let mut seen_scene_ids = scenes.iter().map(|scene| scene.0).collect::<BTreeSet<_>>();
    scenes.extend(
        s.app
            .list_unplaced_scene_ids(false)
            .unwrap_or_default()
            .into_iter()
            .filter(|id| seen_scene_ids.insert(*id))
            .map(|id| (id, None, None, None)),
    );
    if let Some(matches) = filter_matches.as_ref() {
        let node_parents = nodes
            .iter()
            .map(|node| (node.id, (node.parent_id, node.parent_scene_id)))
            .collect::<BTreeMap<_, _>>();
        let mut visible_nodes = BTreeSet::new();
        let mut visible_scenes = matches.clone();
        for scene_id in matches {
            let mut parent = placements.get(scene_id).and_then(|(node, scene, _)| {
                node.map(story_storage::OutlineParent::Structural)
                    .or_else(|| scene.map(story_storage::OutlineParent::Scene))
            });
            let mut visited = std::collections::HashSet::new();
            while let Some(ancestor) = parent {
                if !visited.insert(ancestor) {
                    break;
                }
                parent = match ancestor {
                    story_storage::OutlineParent::Book => None,
                    story_storage::OutlineParent::Structural(id) => {
                        visible_nodes.insert(id);
                        node_parents.get(&id).and_then(|(node, scene)| {
                            node.map(story_storage::OutlineParent::Structural)
                                .or_else(|| scene.map(story_storage::OutlineParent::Scene))
                        })
                    }
                    story_storage::OutlineParent::Scene(id) => {
                        visible_scenes.insert(id);
                        placements.get(&id).and_then(|(node, scene, _)| {
                            node.map(story_storage::OutlineParent::Structural)
                                .or_else(|| scene.map(story_storage::OutlineParent::Scene))
                        })
                    }
                };
            }
        }
        nodes.retain(|node| visible_nodes.contains(&node.id));
        scenes.retain(|(id, _, _, _)| visible_scenes.contains(id));
    }
    let mut rows = Vec::new();
    #[derive(Clone, Copy)]
    enum TreeChild<'a> {
        Scene(SceneId),
        Structural(&'a story_storage::StructuralNodeSummary),
    }
    struct OutlineTreeContext<'a> {
        state: &'a AppState,
        sort: ScenePresentationSort,
        nodes: &'a [story_storage::StructuralNodeSummary],
        scenes: &'a [OutlineScenePlacement],
        collapsed_nodes: &'a BTreeSet<story_core::NodeId>,
        collapsed_scenes: &'a BTreeSet<SceneId>,
    }
    fn append_node(
        node: &story_storage::StructuralNodeSummary,
        context: &OutlineTreeContext<'_>,
        rows: &mut Vec<OutlineRow>,
    ) {
        let collapsed = context.collapsed_nodes.contains(&node.id);
        match node.kind.as_str() {
            "section" | "group" => rows.push(OutlineRow::Section {
                id: node.id,
                title: node.title.clone(),
                collapsed,
            }),
            "chapter" => rows.push(OutlineRow::Chapter {
                id: node.id,
                title: node.title.clone(),
                scene_count: context
                    .scenes
                    .iter()
                    .filter(|(_, chapter, scene, _)| *chapter == Some(node.id) && scene.is_none())
                    .count(),
                collapsed,
            }),
            _ => return,
        }
        if collapsed {
            return;
        }
        // A structural container owns its body prose. Showing that body as a
        // second outline row made one author-facing item appear twice (for
        // example, "The Circus" and "The Circus prose"). Keep the stable
        // ContentUnit identity in storage and buffers, but expose it through
        // the owning Section/Chapter row and its Open action.
        let mut children = context
            .scenes
            .iter()
            .filter(|(_, parent, scene_parent, _)| {
                *parent == Some(node.id) && scene_parent.is_none()
            })
            .map(|(id, _, _, position)| {
                (
                    position.unwrap_or(u32::MAX),
                    0u8,
                    id.to_string(),
                    TreeChild::Scene(*id),
                )
            })
            .chain(
                context
                    .nodes
                    .iter()
                    .filter(|child| child.parent_id == Some(node.id))
                    .map(|child| {
                        (
                            child.position,
                            1u8,
                            child.id.to_string(),
                            TreeChild::Structural(child),
                        )
                    }),
            )
            .collect::<Vec<_>>();
        children.sort_by(|left, right| {
            (&left.0, &left.1, &left.2).cmp(&(&right.0, &right.1, &right.2))
        });
        // Presentation sorting changes the order of scene siblings without
        // changing canonical positions or moving them across structural
        // children. Keep mixed hierarchy slots stable and sort scene IDs only.
        if context.sort != ScenePresentationSort::ManuscriptOrder {
            let scene_slots = children
                .iter()
                .enumerate()
                .filter_map(|(index, (_, _, _, child))| {
                    matches!(child, TreeChild::Scene(_)).then_some(index)
                })
                .collect::<Vec<_>>();
            let mut scene_ids = scene_slots
                .iter()
                .filter_map(|index| match &children[*index].3 {
                    TreeChild::Scene(id) => Some(*id),
                    TreeChild::Structural(_) => None,
                })
                .collect::<Vec<_>>();
            sort_scene_ids_for_presentation(context.state, context.sort, &mut scene_ids);
            for (slot, id) in scene_slots.into_iter().zip(scene_ids) {
                children[slot].3 = TreeChild::Scene(id);
            }
        }
        for (_, _, _, child) in children {
            match child {
                TreeChild::Scene(id) => append_scene(id, context, rows),
                TreeChild::Structural(child) => append_node(child, context, rows),
            }
        }
    }
    fn append_scene(id: SceneId, context: &OutlineTreeContext<'_>, rows: &mut Vec<OutlineRow>) {
        rows.push(OutlineRow::Scene(id));
        if context.collapsed_scenes.contains(&id) {
            return;
        }
        let mut children = context
            .scenes
            .iter()
            .filter(|(_, _, parent_scene, _)| *parent_scene == Some(id))
            .map(|(child, _, _, position)| {
                (
                    position.unwrap_or(u32::MAX),
                    0u8,
                    child.to_string(),
                    TreeChild::Scene(*child),
                )
            })
            .chain(
                context
                    .nodes
                    .iter()
                    .filter(|node| node.parent_scene_id == Some(id))
                    .map(|node| {
                        (
                            node.position,
                            1u8,
                            node.id.to_string(),
                            TreeChild::Structural(node),
                        )
                    }),
            )
            .collect::<Vec<_>>();
        children.sort_by(|left, right| {
            (&left.0, &left.1, &left.2).cmp(&(&right.0, &right.1, &right.2))
        });
        for (_, _, _, child) in children {
            match child {
                TreeChild::Scene(child) => append_scene(child, context, rows),
                TreeChild::Structural(child) => append_node(child, context, rows),
            }
        }
    }
    let tree_context = OutlineTreeContext {
        state: s,
        sort: pane.scene_presentation_sort,
        nodes: &nodes,
        scenes: &scenes,
        collapsed_nodes: &pane.collapsed_outline_nodes,
        collapsed_scenes: &pane.collapsed_outline_scenes,
    };
    if pane.outline_root.is_none() {
        if let Ok(project) = s.app.get_project() {
            rows.push(OutlineRow::Book(project.id));
        }
        if !pane.outline_book_collapsed {
            let mut root_children = scenes
                .iter()
                .filter(|(_, parent, scene_parent, position)| {
                    parent.is_none() && scene_parent.is_none() && position.is_some()
                })
                .map(|(id, _, _, position)| {
                    (
                        position.unwrap_or_default(),
                        0u8,
                        id.to_string(),
                        TreeChild::Scene(*id),
                    )
                })
                .chain(
                    nodes
                        .iter()
                        .filter(|node| node.parent_id.is_none() && node.parent_scene_id.is_none())
                        .map(|node| {
                            (
                                node.position,
                                1u8,
                                node.id.to_string(),
                                TreeChild::Structural(node),
                            )
                        }),
                )
                .collect::<Vec<_>>();
            root_children.sort_by(|left, right| {
                (&left.0, &left.1, &left.2).cmp(&(&right.0, &right.1, &right.2))
            });
            for (_, _, _, child) in root_children {
                match child {
                    TreeChild::Scene(id) => append_scene(id, &tree_context, &mut rows),
                    TreeChild::Structural(node) => append_node(node, &tree_context, &mut rows),
                }
            }
        }
    } else {
        let mut roots = nodes
            .iter()
            .filter(|node| node.id == pane.outline_root.unwrap())
            .collect::<Vec<_>>();
        roots.sort_by_key(|node| node.position);
        for node in roots {
            append_node(node, &tree_context, &mut rows);
        }
    }
    if pane.outline_root.is_none() && !pane.outline_book_collapsed {
        rows.extend(
            content_units
                .iter()
                .filter(|unit| unit.parent_id.is_none())
                .map(|unit| OutlineRow::ContentUnit(unit.id)),
        );
        let mut unplaced = scenes
            .iter()
            // Positioned scene placements at the Book level are already
            // included in `root_children` above. Only show legacy/unplaced
            // scenes here so a Book-owned scene has one visible row.
            .filter(|(_, chapter, scene_parent, position)| {
                chapter.is_none() && scene_parent.is_none() && position.is_none()
            })
            .map(|(id, _, _, _)| *id)
            .collect::<Vec<_>>();
        sort_scene_ids_for_presentation(s, pane.scene_presentation_sort, &mut unplaced);
        rows.extend(unplaced.into_iter().map(OutlineRow::Scene));
    }
    rows
}

pub(super) fn scene_presentation_sort_choices(
    app: &WriterApp,
) -> Vec<(ScenePresentationSort, String)> {
    let mut choices = ScenePresentationSort::ALL
        .into_iter()
        .map(|sort| (sort, sort.label()))
        .collect::<Vec<_>>();
    if let Ok(definitions) = app.list_custom_field_definitions() {
        choices.extend(
            definitions
                .into_iter()
                .filter(|definition| {
                    matches!(
                        definition.field_type,
                        story_core::FieldType::Text
                            | story_core::FieldType::LongText
                            | story_core::FieldType::Integer
                            | story_core::FieldType::Decimal
                            | story_core::FieldType::Boolean
                            | story_core::FieldType::DateTime
                            | story_core::FieldType::Enum
                    )
                })
                .map(|definition| {
                    (
                        ScenePresentationSort::CustomMetadata(definition.id),
                        format!("Custom: {}", definition.name),
                    )
                }),
        );
    }
    choices
}

pub(super) fn outliner_column_choices(app: &WriterApp) -> Vec<(OutlinerColumn, String)> {
    let mut choices = OutlinerColumn::ALL
        .into_iter()
        .map(|column| (column, column.label()))
        .collect::<Vec<_>>();
    if let Ok(definitions) = app.list_custom_field_definitions() {
        choices.extend(definitions.into_iter().map(|definition| {
            (
                OutlinerColumn::CustomMetadataField(definition.id),
                format!("{} (custom field)", definition.name),
            )
        }));
    }
    choices
}

pub(super) fn outliner_column_label(app: &WriterApp, column: OutlinerColumn) -> String {
    match column {
        OutlinerColumn::CustomMetadataField(field) => app
            .list_custom_field_definitions()
            .ok()
            .and_then(|definitions| {
                definitions
                    .into_iter()
                    .find(|definition| definition.id == field)
            })
            .map(|definition| format!("{} (custom field)", definition.name))
            .unwrap_or_else(|| "Unavailable custom field".into()),
        _ => column.label(),
    }
}

pub(super) fn compare_custom_field_sort_values(
    first: Option<&story_core::FieldValue>,
    second: Option<&story_core::FieldValue>,
    definition: &story_core::CustomFieldDefinition,
) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    use story_core::FieldValue;

    match (first, second) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Less,
        (Some(_), None) => Ordering::Greater,
        (Some(FieldValue::Text(a)), Some(FieldValue::Text(b))) => {
            a.to_lowercase().cmp(&b.to_lowercase())
        }
        (Some(FieldValue::Integer(a)), Some(FieldValue::Integer(b))) => a.cmp(b),
        (Some(FieldValue::Decimal(a)), Some(FieldValue::Decimal(b))) => a
            .parse::<f64>()
            .ok()
            .zip(b.parse::<f64>().ok())
            .and_then(|(a, b)| a.partial_cmp(&b))
            .unwrap_or_else(|| a.cmp(b)),
        (Some(FieldValue::Boolean(a)), Some(FieldValue::Boolean(b))) => a.cmp(b),
        (Some(FieldValue::DateTime(a)), Some(FieldValue::DateTime(b))) => a.cmp(b),
        (Some(FieldValue::Enum(a)), Some(FieldValue::Enum(b))) => {
            let a_order = definition.enum_values.iter().position(|value| value == a);
            let b_order = definition.enum_values.iter().position(|value| value == b);
            a_order.cmp(&b_order).then_with(|| a.cmp(b))
        }
        _ => format!("{first:?}").cmp(&format!("{second:?}")),
    }
}

struct CustomSceneSortData {
    definition: story_core::CustomFieldDefinition,
    values: BTreeMap<SceneId, story_core::FieldValue>,
}

fn custom_scene_sort_data(
    state: &AppState,
    sort: ScenePresentationSort,
) -> Option<CustomSceneSortData> {
    let ScenePresentationSort::CustomMetadata(field) = sort else {
        return None;
    };
    let definition = state
        .app
        .list_custom_field_definitions()
        .ok()?
        .into_iter()
        .find(|definition| definition.id == field)?;
    let values = state
        .app
        .list_scene_custom_field_sort_values(field)
        .ok()?
        .into_iter()
        .filter_map(|(scene, value)| value.map(|value| (scene, value)))
        .collect();
    Some(CustomSceneSortData { definition, values })
}

fn sort_scene_ids_for_presentation(
    state: &AppState,
    sort: ScenePresentationSort,
    scene_ids: &mut [SceneId],
) {
    let custom_sort = custom_scene_sort_data(state, sort);
    sort_scene_ids_for_presentation_with_custom(state, sort, scene_ids, custom_sort.as_ref());
}

fn sort_scene_ids_for_presentation_with_custom(
    state: &AppState,
    sort: ScenePresentationSort,
    scene_ids: &mut [SceneId],
    custom_sort: Option<&CustomSceneSortData>,
) {
    if sort != ScenePresentationSort::ManuscriptOrder {
        let sort_metadata = if matches!(
            sort,
            ScenePresentationSort::PlannedWords
                | ScenePresentationSort::Synopsis
                | ScenePresentationSort::PovCharacter
        ) {
            state
                .app
                .list_scene_outliner_sort_metadata()
                .unwrap_or_default()
                .into_iter()
                .map(|metadata| (metadata.scene_id, metadata))
                .collect::<BTreeMap<_, _>>()
        } else {
            BTreeMap::new()
        };
        let character_names = if sort == ScenePresentationSort::PovCharacter {
            state
                .app
                .list_characters()
                .unwrap_or_default()
                .into_iter()
                .map(|character| (character.id, character.name.to_lowercase()))
                .collect::<BTreeMap<_, _>>()
        } else {
            BTreeMap::new()
        };
        let keys = state
            .scene_projection
            .scenes()
            .iter()
            .map(|(id, title, status, stored_words)| {
                let metadata = sort_metadata.get(id);
                let pov = metadata
                    .and_then(|scene| scene.pov_character)
                    .and_then(|character_id| character_names.get(&character_id).cloned())
                    .unwrap_or_default();
                (
                    *id,
                    (
                        title.to_lowercase(),
                        status.as_str().to_owned(),
                        state.displayed_scene_words(*id, *stored_words),
                        metadata.and_then(|scene| scene.target_words),
                        metadata
                            .map(|scene| scene.synopsis.to_lowercase())
                            .unwrap_or_default(),
                        pov,
                    ),
                )
            })
            .collect::<BTreeMap<_, _>>();
        scene_ids.sort_by(|first, second| {
            let first_key = keys.get(first);
            let second_key = keys.get(second);
            match (first_key, second_key) {
                (Some(first_key), Some(second_key)) => match sort {
                    ScenePresentationSort::ManuscriptOrder => std::cmp::Ordering::Equal,
                    ScenePresentationSort::Title => first_key.0.cmp(&second_key.0),
                    ScenePresentationSort::Status => first_key.1.cmp(&second_key.1),
                    ScenePresentationSort::ActualWords => first_key.2.cmp(&second_key.2),
                    ScenePresentationSort::PlannedWords => first_key.3.cmp(&second_key.3),
                    ScenePresentationSort::Synopsis => first_key.4.cmp(&second_key.4),
                    ScenePresentationSort::PovCharacter => first_key.5.cmp(&second_key.5),
                    ScenePresentationSort::CustomMetadata(_) => custom_sort
                        .as_ref()
                        .map(|definition| {
                            compare_custom_field_sort_values(
                                custom_sort.and_then(|sort| sort.values.get(first)),
                                custom_sort.and_then(|sort| sort.values.get(second)),
                                &definition.definition,
                            )
                        })
                        .unwrap_or(std::cmp::Ordering::Equal),
                },
                _ => std::cmp::Ordering::Equal,
            }
        });
    }
}

fn sort_scene_ids_within_chapters(
    state: &AppState,
    pane: &PaneState,
    scene_ids: &mut Vec<SceneId>,
) {
    if pane.scene_presentation_sort == ScenePresentationSort::ManuscriptOrder {
        return;
    }
    let placements = state
        .app
        .list_scene_placements(false)
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    let mut groups = Vec::<(Option<NodeId>, Vec<SceneId>)>::new();
    for scene in scene_ids.iter().copied() {
        let parent = placements.get(&scene).copied().flatten();
        if let Some((_, group)) = groups
            .iter_mut()
            .find(|(candidate, _)| *candidate == parent)
        {
            group.push(scene);
        } else {
            groups.push((parent, vec![scene]));
        }
    }
    scene_ids.clear();
    let custom_sort = custom_scene_sort_data(state, pane.scene_presentation_sort);
    for (_, mut group) in groups {
        sort_scene_ids_for_presentation_with_custom(
            state,
            pane.scene_presentation_sort,
            &mut group,
            custom_sort.as_ref(),
        );
        scene_ids.extend(group);
    }
}

pub(super) fn scene_card_ids(s: &AppState) -> Vec<SceneId> {
    scene_card_ids_for_pane(s, s)
}

pub(super) fn scene_card_ids_for_pane(s: &AppState, pane: &PaneState) -> Vec<SceneId> {
    if pane.removed_scenes_list {
        return s
            .scene_projection
            .removed()
            .iter()
            .map(|(id, _, _, _)| *id)
            .collect();
    }
    let excluded = s
        .app
        .list_excluded_scene_ids()
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>();
    let scope = pane
        .outline_root
        .map(|root| {
            let nodes = s.app.list_structural_nodes()?;
            let descendants = structural_subtree_ids(&nodes, root);
            Ok::<_, Box<dyn std::error::Error>>(
                s.app
                    .list_scene_placements(false)?
                    .into_iter()
                    .filter(|(_, chapter)| chapter.is_some_and(|id| descendants.contains(&id)))
                    .map(|(id, _)| id)
                    .collect::<BTreeSet<_>>(),
            )
        })
        .transpose();
    let scope = match scope {
        Ok(scope) => scope,
        Err(_) => {
            // The common Cards renderer reports the underlying storage error.
            diagnostics::rejected("scene-card-scope-unavailable");
            return Vec::new();
        }
    };
    let filter_matches = match pane
        .outline_filter_query
        .map(|query| s.app.run_scene_query(query))
        .transpose()
    {
        Ok(matches) => matches.map(|ids| ids.into_iter().collect::<BTreeSet<_>>()),
        Err(error) => {
            diagnostics::rejected("outline-query-filter-unavailable");
            let _ = error;
            return Vec::new();
        }
    };
    let scenes = s
        .scene_projection
        .scenes()
        .iter()
        .filter(|scene| {
            filter_matches
                .as_ref()
                .is_none_or(|ids| ids.contains(&scene.0))
                && scope.as_ref().is_none_or(|ids| ids.contains(&scene.0))
        })
        .collect::<Vec<_>>();
    let rows_by_id = scenes
        .iter()
        .map(|scene| (scene.0, *scene))
        .collect::<BTreeMap<_, _>>();
    let mut ordered_ids = scenes.iter().map(|scene| scene.0).collect::<Vec<_>>();
    sort_scene_ids_within_chapters(s, pane, &mut ordered_ids);
    let ordered_scenes = ordered_ids
        .iter()
        .filter_map(|scene| rows_by_id.get(scene).copied())
        .collect::<Vec<_>>();
    ordered_scenes
        .iter()
        .filter(|(id, _, _, _)| !excluded.contains(id))
        .chain(
            ordered_scenes
                .iter()
                .filter(|(id, _, _, _)| excluded.contains(id)),
        )
        .map(|(id, _, _, _)| *id)
        .collect()
}

pub(super) fn scene_selection_index(s: &AppState, scene: SceneId) -> Option<usize> {
    match s.workspace {
        Workspace::Outline => outline_rows(s)
            .iter()
            .position(|row| *row == OutlineRow::Scene(scene)),
        Workspace::Cards => scene_card_ids(s).iter().position(|id| *id == scene),
        _ => None,
    }
}

pub(super) fn scene_card_ids_for_inclusion(s: &AppState, included: bool) -> Vec<SceneId> {
    if s.removed_scenes_list {
        return scene_card_ids(s);
    }
    let excluded = s
        .app
        .list_excluded_scene_ids()
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>();
    s.scene_projection
        .scenes()
        .iter()
        .filter(|(id, _, _, _)| excluded.contains(id) != included)
        .map(|(id, _, _, _)| *id)
        .collect()
}

pub(super) fn selected_card_collection_is_included(s: &AppState) -> bool {
    if let Some((_, included)) = s.selected_card_chapter {
        return included;
    }
    selected_scene_for_workspace(s)
        .and_then(|scene| s.app.scene_is_included(scene).ok())
        .unwrap_or(true)
}

pub(super) fn outline_workspace_items(s: &AppState) -> Vec<String> {
    outline_workspace_items_for_pane(s, s)
}

pub(super) fn outline_workspace_items_for_pane(s: &AppState, pane: &PaneState) -> Vec<String> {
    outline_cache::items(s, pane, || outline_workspace_items_uncached(s, pane))
}

pub(super) fn outline_structural_column_suffix(
    state: &AppState,
    node: &story_storage::StructuralNodeSummary,
    owner: story_core::CustomFieldOwner,
    columns: &[OutlinerColumn],
    widths: &[(OutlinerColumn, u16)],
) -> String {
    let mut values: Vec<(OutlinerColumn, String)> = Vec::new();
    if columns.contains(&OutlinerColumn::PlannedWords) {
        values.push((
            OutlinerColumn::PlannedWords,
            format!(
                "Planned {} words",
                node.target_words
                    .map_or_else(|| "—".into(), |words| words.to_string())
            ),
        ));
    }
    if columns.contains(&OutlinerColumn::Synopsis) {
        values.push((
            OutlinerColumn::Synopsis,
            format!(
                "Synopsis {}",
                if node.synopsis.trim().is_empty() {
                    "—".into()
                } else {
                    node.synopsis
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                }
            ),
        ));
    }
    values.extend(outline_custom_metadata_column_values(state, owner, columns));
    values.sort_by_key(|(column, _)| {
        columns
            .iter()
            .position(|candidate| candidate == column)
            .unwrap_or(usize::MAX)
    });
    format_outliner_column_values(values, widths)
}

pub(super) fn outline_book_column_suffix(
    state: &AppState,
    book_id: story_core::ProjectId,
    columns: &[OutlinerColumn],
    widths: &[(OutlinerColumn, u16)],
) -> String {
    let mut values = Vec::new();
    if columns.contains(&OutlinerColumn::PlannedWords) {
        values.push((
            OutlinerColumn::PlannedWords,
            format!(
                "Planned {} words",
                state
                    .app
                    .get_project()
                    .ok()
                    .and_then(|project| project.target_words)
                    .map_or_else(|| "—".into(), |words| words.to_string())
            ),
        ));
    }
    values.extend(outline_custom_metadata_column_values(
        state,
        story_core::CustomFieldOwner::Book(book_id),
        columns,
    ));
    values.sort_by_key(|(column, _)| {
        columns
            .iter()
            .position(|candidate| candidate == column)
            .unwrap_or(usize::MAX)
    });
    format_outliner_column_values(values, widths)
}

fn outline_custom_metadata_column_values(
    state: &AppState,
    owner: story_core::CustomFieldOwner,
    columns: &[OutlinerColumn],
) -> Vec<(OutlinerColumn, String)> {
    if !columns.contains(&OutlinerColumn::CustomMetadata)
        && !columns
            .iter()
            .any(|column| matches!(column, OutlinerColumn::CustomMetadataField(_)))
    {
        return Vec::new();
    }
    let fields = state
        .app
        .custom_field_values_for_owner(owner)
        .unwrap_or_default();
    let mut values = Vec::new();
    if columns.contains(&OutlinerColumn::CustomMetadata) {
        let populated = fields
            .iter()
            .filter_map(|(definition, value)| {
                value.as_ref().map(|value| {
                    format!(
                        "{}: {}",
                        definition.name,
                        custom_field_display_value(state, definition, Some(value.clone()))
                    )
                })
            })
            .collect::<Vec<_>>()
            .join(", ");
        values.push((
            OutlinerColumn::CustomMetadata,
            format!(
                "Custom {}",
                if populated.is_empty() {
                    "—"
                } else {
                    populated.as_str()
                }
            ),
        ));
    }
    values.extend(fields.into_iter().filter_map(|(definition, value)| {
        let column = OutlinerColumn::CustomMetadataField(definition.id);
        columns.contains(&column).then(|| {
            (
                column,
                format!(
                    "{} {}",
                    definition.name,
                    custom_field_display_value(state, &definition, value),
                ),
            )
        })
    }));
    values
}

fn format_outliner_column_values(
    values: Vec<(OutlinerColumn, String)>,
    widths: &[(OutlinerColumn, u16)],
) -> String {
    if values.is_empty() {
        return String::new();
    }
    let values = values
        .into_iter()
        .map(|(column, value)| {
            let width = widths
                .iter()
                .find(|(candidate, _)| *candidate == column)
                .map(|(_, width)| usize::from(*width));
            width.map_or(value.clone(), |width| {
                truncate_outliner_value(&value, width)
            })
        })
        .collect::<Vec<_>>();
    format!(" · {}", values.join(" · "))
}

fn truncate_outliner_value(value: &str, width: usize) -> String {
    if UnicodeWidthStr::width(value) <= width {
        return value.to_owned();
    }
    let mut output = String::new();
    let mut used = 0;
    for grapheme in value.graphemes(true) {
        let grapheme_width = UnicodeWidthStr::width(grapheme);
        if used + grapheme_width > width.saturating_sub(1) {
            break;
        }
        output.push_str(grapheme);
        used += grapheme_width;
    }
    if width > 0 {
        output.push('…');
    }
    output
}

pub(super) fn outline_scene_column_suffix(
    state: &AppState,
    scene_id: SceneId,
    columns: &[OutlinerColumn],
    widths: &[(OutlinerColumn, u16)],
) -> String {
    if !columns.iter().any(|column| {
        matches!(
            column,
            OutlinerColumn::PlannedWords
                | OutlinerColumn::Synopsis
                | OutlinerColumn::PovCharacter
                | OutlinerColumn::Characters
                | OutlinerColumn::Plotlines
                | OutlinerColumn::Locations
                | OutlinerColumn::StoryTime
                | OutlinerColumn::StoryDuration
                | OutlinerColumn::DeadlineRemaining
                | OutlinerColumn::CustomMetadata
                | OutlinerColumn::CustomMetadataField(_)
        )
    }) {
        return String::new();
    }
    let Ok(scene) = state.app.get_scene_metadata(scene_id) else {
        return " · Metadata unavailable".into();
    };
    let mut values: Vec<(OutlinerColumn, String)> = Vec::new();
    if columns.contains(&OutlinerColumn::PlannedWords) {
        values.push((
            OutlinerColumn::PlannedWords,
            format!(
                "Planned {} words",
                scene
                    .target_words
                    .map_or_else(|| "—".into(), |words| words.to_string())
            ),
        ));
    }
    if columns.contains(&OutlinerColumn::Synopsis) {
        values.push((
            OutlinerColumn::Synopsis,
            format!(
                "Synopsis {}",
                if scene.synopsis.trim().is_empty() {
                    "—".into()
                } else {
                    scene
                        .synopsis
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                }
            ),
        ));
    }
    if columns.contains(&OutlinerColumn::PovCharacter) {
        let name = scene.pov_character.and_then(|id| {
            state
                .app
                .list_characters()
                .ok()?
                .into_iter()
                .find(|character| character.id == id)
                .map(|character| character.name)
        });
        values.push((
            OutlinerColumn::PovCharacter,
            format!("POV {}", name.as_deref().unwrap_or("—")),
        ));
    }
    if columns.contains(&OutlinerColumn::Characters) {
        let names = state
            .app
            .scene_character_analytics(scene_id)
            .map(|items| {
                items
                    .into_iter()
                    .map(|(_, name, _)| name)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        values.push((
            OutlinerColumn::Characters,
            format!("Characters {}", if names.is_empty() { "—" } else { &names }),
        ));
    }
    if columns.contains(&OutlinerColumn::Plotlines) {
        let names = state
            .app
            .scene_plotline_links(scene_id)
            .ok()
            .and_then(|links| {
                let plotlines = state.app.list_plotlines().ok()?;
                Some(
                    links
                        .into_iter()
                        .filter_map(|link| {
                            plotlines
                                .iter()
                                .find(|plotline| plotline.id == link.plotline_id)
                                .map(|plotline| plotline.name.clone())
                        })
                        .collect::<Vec<_>>()
                        .join(", "),
                )
            })
            .unwrap_or_default();
        values.push((
            OutlinerColumn::Plotlines,
            format!("Plotlines {}", if names.is_empty() { "—" } else { &names }),
        ));
    }
    if columns.contains(&OutlinerColumn::Locations) {
        let locations = state.app.list_locations().unwrap_or_default();
        let start = scene
            .start_location
            .and_then(|id| locations.iter().find(|location| location.id == id))
            .map(|location| location.name.as_str())
            .unwrap_or("—");
        let end = scene
            .end_location
            .and_then(|id| locations.iter().find(|location| location.id == id))
            .map(|location| location.name.as_str())
            .unwrap_or("—");
        values.push((
            OutlinerColumn::Locations,
            format!("Locations {start} → {end}"),
        ));
    }
    if columns.contains(&OutlinerColumn::StoryTime) {
        values.push((
            OutlinerColumn::StoryTime,
            format!(
                "Story time {} → {}",
                calendar_story_time(&state.app, scene.start_time),
                calendar_story_time(&state.app, scene.end_time)
            ),
        ));
    }
    if columns.contains(&OutlinerColumn::StoryDuration) {
        values.push((
            OutlinerColumn::StoryDuration,
            format!("Duration {}", scene_duration_label(&scene)),
        ));
    }
    if columns.contains(&OutlinerColumn::DeadlineRemaining) {
        let summary = story_clock_text(&state.app, Some(scene_id));
        let remaining = summary
            .split(" · ")
            .find(|part| {
                part.contains("remaining") || part.contains("expired") || part.contains("unknown")
            })
            .unwrap_or("deadline unavailable");
        values.push((
            OutlinerColumn::DeadlineRemaining,
            format!("Deadline {remaining}"),
        ));
    }
    if columns.contains(&OutlinerColumn::CustomMetadata)
        || columns
            .iter()
            .any(|column| matches!(column, OutlinerColumn::CustomMetadataField(_)))
    {
        let fields = state
            .app
            .scene_custom_field_values(scene_id)
            .unwrap_or_default();
        if columns.contains(&OutlinerColumn::CustomMetadata) {
            let all_fields = fields
                .iter()
                .filter_map(|(definition, value)| {
                    value.as_ref().map(|value| {
                        format!(
                            "{}: {}",
                            definition.name,
                            custom_field_display_value(state, definition, Some(value.clone()))
                        )
                    })
                })
                .collect::<Vec<_>>()
                .join(", ");
            values.push((
                OutlinerColumn::CustomMetadata,
                format!(
                    "Custom {}",
                    if all_fields.is_empty() {
                        "—"
                    } else {
                        &all_fields
                    }
                ),
            ));
        }
        for (definition, value) in fields {
            let column = OutlinerColumn::CustomMetadataField(definition.id);
            if columns.contains(&column) {
                values.push((
                    column,
                    format!(
                        "{} {}",
                        definition.name,
                        custom_field_display_value(state, &definition, value),
                    ),
                ));
            }
        }
    }
    values.sort_by_key(|(column, _)| {
        columns
            .iter()
            .position(|candidate| candidate == column)
            .unwrap_or(usize::MAX)
    });
    format_outliner_column_values(values, widths)
}

fn outline_workspace_items_uncached(s: &AppState, pane: &PaneState) -> Vec<String> {
    let status_definitions = s.app.list_manuscript_statuses().unwrap_or_default();
    let content_units = s
        .app
        .list_content_units(pane.removed_content_units_list)
        .unwrap_or_default();
    let placement_summaries = s
        .app
        .list_scene_placement_summaries(false)
        .unwrap_or_default()
        .into_iter()
        .map(|placement| (placement.scene_id, placement))
        .collect::<BTreeMap<_, _>>();
    let structural_nodes = match s.app.list_structural_nodes() {
        Ok(nodes) => nodes,
        Err(error) => return vec![format!("Outline counts unavailable: {error}")],
    };
    let scene_container_ids = structural_nodes
        .iter()
        .filter_map(|node| node.parent_scene_id)
        .chain(
            s.app
                .list_scene_placement_summaries(false)
                .unwrap_or_default()
                .into_iter()
                .filter_map(|placement| placement.parent_scene_id),
        )
        .collect::<BTreeSet<_>>();
    let mut parent_by_identity = std::collections::HashMap::new();
    for node in &structural_nodes {
        let parent = node
            .parent_id
            .map(story_storage::OutlineParent::Structural)
            .or_else(|| {
                node.parent_scene_id
                    .map(story_storage::OutlineParent::Scene)
            })
            .or(Some(story_storage::OutlineParent::Book));
        parent_by_identity.insert(story_storage::OutlineParent::Structural(node.id), parent);
    }
    for (scene_id, placement) in &placement_summaries {
        let parent = placement
            .parent_id
            .map(story_storage::OutlineParent::Structural)
            .or_else(|| {
                placement
                    .parent_scene_id
                    .map(story_storage::OutlineParent::Scene)
            })
            .or(Some(story_storage::OutlineParent::Book));
        parent_by_identity.insert(story_storage::OutlineParent::Scene(*scene_id), parent);
    }
    let mut node_words = BTreeMap::<NodeId, u64>::new();
    let mut scene_words = BTreeMap::<SceneId, u64>::new();
    let filter_matches = match pane
        .outline_filter_query
        .map(|query| s.app.run_scene_query(query))
        .transpose()
    {
        Ok(matches) => matches.map(|ids| ids.into_iter().collect::<BTreeSet<_>>()),
        Err(error) => return vec![format!("Outline filter unavailable: {error}")],
    };
    let mut add_words = |mut parent: Option<story_storage::OutlineParent>, words: u64| {
        let mut visited = std::collections::HashSet::new();
        while let Some(identity) = parent {
            if identity == story_storage::OutlineParent::Book {
                break;
            }
            if !visited.insert(identity) {
                return Err(());
            }
            match identity {
                story_storage::OutlineParent::Structural(id) => {
                    *node_words.entry(id).or_default() += words;
                }
                story_storage::OutlineParent::Scene(id) => {
                    *scene_words.entry(id).or_default() += words;
                }
                story_storage::OutlineParent::Book => unreachable!(),
            }
            parent = parent_by_identity.get(&identity).copied().flatten();
        }
        Ok(())
    };
    for scene in s.scene_projection.scenes() {
        if filter_matches
            .as_ref()
            .is_some_and(|matches| !matches.contains(&scene.0))
        {
            continue;
        }
        if placement_summaries.contains_key(&scene.0)
            && add_words(
                Some(story_storage::OutlineParent::Scene(scene.0)),
                u64::from(s.displayed_scene_words(scene.0, scene.3)),
            )
            .is_err()
        {
            diagnostics::rejected("outline-count-parent-cycle");
            return vec!["Outline counts unavailable: manuscript parent cycle".into()];
        }
    }
    for unit in &content_units {
        if let Some(parent) = unit.parent_id
            && add_words(
                Some(story_storage::OutlineParent::Structural(parent)),
                u64::from(s.displayed_content_unit_words(unit)),
            )
            .is_err()
        {
            diagnostics::rejected("outline-count-parent-cycle");
            return vec!["Outline counts unavailable: manuscript parent cycle".into()];
        }
    }
    let excluded_scenes = s
        .app
        .list_excluded_scene_ids()
        .unwrap_or_default()
        .into_iter()
        .collect::<BTreeSet<_>>();
    outline_rows_for_pane(s, pane)
        .into_iter()
        .map(|row| match row {
            OutlineRow::Book(id) => {
                let title = s
                    .app
                    .get_project()
                    .map(|project| project.title)
                    .unwrap_or_else(|_| "Book".into());
                let actual = s
                    .scene_projection
                    .scenes()
                    .iter()
                    .map(|scene| u64::from(s.displayed_scene_words(scene.0, scene.3)))
                    .sum::<u64>()
                    + content_units
                        .iter()
                        .map(|unit| u64::from(s.displayed_content_unit_words(unit)))
                        .sum::<u64>();
                let mut line = format!(
                    "{} {title} · Book {}",
                    if pane.outline_book_collapsed {
                        "▸"
                    } else {
                        "▾"
                    },
                    outline_word_budget_badge(
                        &s.app,
                        story_core::WordBudgetOwner::Book(id),
                        actual
                    )
                );
                line.push_str(&outline_book_column_suffix(
                    s,
                    id,
                    &pane.outliner_columns,
                    &pane.outliner_column_widths,
                ));
                line
            }
            OutlineRow::Section {
                id,
                title,
                collapsed,
            } => {
                let metadata = structural_nodes.iter().find(|node| node.id == id);
                let own_prose = content_units.iter().find(|unit| {
                    unit.kind == story_core::ContentUnitKind::SectionBody
                        && unit.parent_id == Some(id)
                });
                let display_title = if metadata.is_some_and(|node| node.kind == "group") {
                    format!("Group · {title}")
                } else {
                    title.clone()
                };
                let prefix = "  ".repeat(outline_item_depth(
                    &parent_by_identity,
                    story_storage::OutlineParent::Structural(id),
                ));
                let mut line = format!(
                    "{prefix}{}{} {}{}{} · {}",
                    if pane.selected_structural_nodes.contains(&id) {
                        "[x] "
                    } else {
                        "[ ] "
                    },
                    if collapsed { "▸" } else { "▾" },
                    display_title,
                    if own_prose.is_some_and(|unit| !unit.included) {
                        " [own prose excluded]"
                    } else {
                        ""
                    },
                    if own_prose.is_some() {
                        " · own prose"
                    } else {
                        ""
                    },
                    outline_word_budget_badge(
                        &s.app,
                        story_core::WordBudgetOwner::Section(id),
                        node_words.get(&id).copied().unwrap_or(0)
                    ),
                );
                if let Some(metadata) = metadata {
                    line.push_str(&outline_structural_column_suffix(
                        s,
                        metadata,
                        story_core::CustomFieldOwner::Section(id),
                        &pane.outliner_columns,
                        &pane.outliner_column_widths,
                    ));
                }
                line
            }
            OutlineRow::Chapter {
                id,
                title,
                scene_count,
                collapsed,
            } => {
                let words = node_words.get(&id).copied().unwrap_or(0);
                let metadata = structural_nodes.iter().find(|node| node.id == id);
                let own_prose = content_units.iter().find(|unit| {
                    unit.kind == story_core::ContentUnitKind::ChapterBody
                        && unit.parent_id == Some(id)
                });
                let prefix = "  ".repeat(outline_item_depth(
                    &parent_by_identity,
                    story_storage::OutlineParent::Structural(id),
                ));
                let mut line = format!(
                    "{prefix}{}{} {}{}{} · {} scene(s) · {}",
                    if pane.selected_structural_nodes.contains(&id) {
                        "[x] "
                    } else {
                        "[ ] "
                    },
                    if collapsed { "▸" } else { "▾" },
                    title,
                    if own_prose.is_some_and(|unit| !unit.included) {
                        " [own prose excluded]"
                    } else {
                        ""
                    },
                    if own_prose.is_some() {
                        " · own prose"
                    } else {
                        ""
                    },
                    scene_count,
                    outline_word_budget_badge(
                        &s.app,
                        story_core::WordBudgetOwner::Chapter(id),
                        words
                    ),
                );
                if let Some(metadata) = metadata {
                    line.push_str(&outline_structural_column_suffix(
                        s,
                        metadata,
                        story_core::CustomFieldOwner::Chapter(id),
                        &pane.outliner_columns,
                        &pane.outliner_column_widths,
                    ));
                }
                line
            }
            OutlineRow::Scene(id) => s
                .scene_projection
                .scenes()
                .iter()
                .find(|scene| scene.0 == id)
                .map_or_else(
                    || format!("  <missing scene {id}>"),
                    |scene| {
                        let excluded = excluded_scenes.contains(&id);
                        let exclusion = if excluded { " [excluded]" } else { "" };
                        let inclusion =
                            if pane.outliner_columns.contains(&OutlinerColumn::Inclusion) {
                                if excluded { " ×" } else { " ✓" }
                            } else {
                                ""
                            };
                        let placement =
                            if s.app.get_scene(id).is_ok_and(|record| record.is_unplaced()) {
                                Some("Unplaced".to_owned())
                            } else {
                                None
                            };
                        let mut fields = vec![format!("{}{}{inclusion}{exclusion}", scene.1, "")];
                        if pane.outliner_columns.contains(&OutlinerColumn::Status) {
                            fields.push(manuscript_status_label(scene.2, &status_definitions));
                        }
                        if pane.outliner_columns.contains(&OutlinerColumn::ActualWords) {
                            fields.push(format!(
                                "{} words",
                                scene_words.get(&id).copied().unwrap_or_else(|| u64::from(
                                    s.displayed_scene_words(id, scene.3)
                                ))
                            ));
                        }
                        if let Some(placement) = placement {
                            fields.push(placement);
                        }
                        let scene_expansion = if scene_container_ids.contains(&id) {
                            if pane.collapsed_outline_scenes.contains(&id) {
                                "▸"
                            } else {
                                "▾"
                            }
                        } else {
                            " "
                        };
                        let actual = u64::from(s.displayed_scene_words(id, scene.3));
                        let budget = outline_word_budget_badge(
                            &s.app,
                            story_core::WordBudgetOwner::Scene(id),
                            actual,
                        );
                        let prefix = "  ".repeat(outline_item_depth(
                            &parent_by_identity,
                            story_storage::OutlineParent::Scene(id),
                        ));
                        let mut line = format!(
                            "{prefix}{scene_expansion} {}{} {budget}",
                            if pane.selected_scenes.contains(&id) {
                                "[x] "
                            } else {
                                "[ ] "
                            },
                            fields.join("   ")
                        );
                        line.push_str(&outline_scene_column_suffix(
                            s,
                            id,
                            &pane.outliner_columns,
                            &pane.outliner_column_widths,
                        ));
                        line
                    },
                ),
            OutlineRow::ContentUnit(id) => {
                content_units.iter().find(|unit| unit.id == id).map_or_else(
                    || format!("  <missing content unit {id}>"),
                    |unit| {
                        format!(
                            "  {}{}{} · {} · {} words",
                            if unit.archived { "Removed · " } else { "" },
                            unit.title,
                            if unit.included { "" } else { " [excluded]" },
                            unit.kind.as_str(),
                            s.displayed_content_unit_words(unit)
                        )
                    },
                )
            }
        })
        .collect()
}

// Scene Cards collection rows share the canonical outline and manuscript order.
#[cfg(test)]
pub(super) fn scene_card_rows(s: &AppState, included: bool) -> Vec<SceneCardRow> {
    scene_card_rows_for_pane(s, s, included)
}

pub(super) fn scene_card_rows_for_pane(
    s: &AppState,
    pane: &PaneState,
    included: bool,
) -> Vec<SceneCardRow> {
    scene_card_rows_result(s, pane, Some(included))
        .unwrap_or_else(|error| vec![(None, None, format!("Scene Cards unavailable: {error}"))])
}

pub(super) fn all_scene_card_rows_for_pane(s: &AppState, pane: &PaneState) -> Vec<SceneCardRow> {
    scene_card_rows_result(s, pane, None)
        .unwrap_or_else(|error| vec![(None, None, format!("Scene Cards unavailable: {error}"))])
}

fn scene_card_rows_result(
    s: &AppState,
    pane: &PaneState,
    included_filter: Option<bool>,
) -> Result<Vec<SceneCardRow>, Box<dyn std::error::Error>> {
    let placements = s
        .app
        .list_scene_placement_summaries(pane.removed_scenes_list)?
        .into_iter()
        .map(|placement| (placement.scene_id, placement))
        .collect::<BTreeMap<_, _>>();
    let filter_matches = pane
        .outline_filter_query
        .map(|query| s.app.run_scene_query(query))
        .transpose()?
        .map(|ids| ids.into_iter().collect::<BTreeSet<_>>());
    let nodes = s.app.list_structural_nodes()?;
    let status_definitions = s.app.list_manuscript_statuses()?;
    if pane.removed_scenes_list {
        return Ok(s
            .scene_projection
            .removed()
            .iter()
            .map(|(id, title, status, words)| {
                let placement = placements.get(id);
                let chapter = placement
                    .and_then(|placement| placement.parent_id)
                    .and_then(|chapter| nodes.iter().find(|node| node.id == chapter));
                let location = chapter.map_or_else(
                    || {
                        if placement.is_some() {
                            "Book"
                        } else {
                            "Unplaced"
                        }
                    },
                    |node| node.title.as_str(),
                );
                (
                    Some(*id),
                    chapter.map(|node| node.id),
                    format!(
                        "{title}\n{} · {} · {words} words",
                        location,
                        manuscript_status_label(*status, &status_definitions),
                    ),
                )
            })
            .collect());
    }
    let excluded = s
        .app
        .list_excluded_scene_ids()?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let scope = pane
        .outline_root
        .map(|root| structural_subtree_ids(&nodes, root));
    let mut nodes = nodes;
    nodes.retain(|node| scope.as_ref().is_none_or(|ids| ids.contains(&node.id)));
    let synopses = s
        .app
        .list_scene_synopses(false)?
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    let node_positions = nodes
        .iter()
        .map(|node| (node.id, (node.parent_id, node.position)))
        .collect::<BTreeMap<_, _>>();
    nodes.sort_by_key(|node| structural_node_order_path(node, &node_positions));
    let scenes = s
        .scene_projection
        .scenes()
        .iter()
        .filter(|(id, ..)| {
            filter_matches.as_ref().is_none_or(|ids| ids.contains(id))
                && scope.as_ref().is_none_or(|ids| {
                    placements
                        .get(id)
                        .and_then(|placement| placement.parent_id)
                        .is_some_and(|chapter| ids.contains(&chapter))
                })
        })
        .filter(|(id, _, _, _)| {
            included_filter.is_none_or(|included| excluded.contains(id) != included)
        })
        .map(|(id, title, status, words)| {
            let synopsis = synopses
                .get(id)
                .ok_or_else(|| format!("Scene metadata is unavailable for “{title}”"))?;
            let chapter = placements
                .get(id)
                .and_then(|placement| placement.parent_id)
                .and_then(|chapter| nodes.iter().find(|node| node.id == chapter))
                .map(|node| (node.id, node.title.clone()));
            Ok((
                *id,
                chapter,
                title,
                manuscript_status_label(*status, &status_definitions),
                s.displayed_scene_words(*id, *words),
                synopsis.clone(),
            ))
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    let unplaced_ids = s
        .app
        .list_unplaced_scene_ids(pane.removed_scenes_list)?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut rows = Vec::new();
    let mut counters = BTreeMap::<Option<NodeId>, usize>::new();
    let mut unplaced_heading_shown = false;
    let rows_in_outline = outline_rows_for_pane(s, pane);
    let has_scene_in_branch = |node_id: NodeId| {
        scenes.iter().any(|(_, scene_parent, ..)| {
            scene_parent.as_ref().is_some_and(|(parent, _)| {
                *parent == node_id || structural_node_is_descendant(*parent, node_id, &nodes)
            })
        })
    };
    let has_book_scenes = scenes.iter().any(|(id, parent, ..)| {
        parent.is_none()
            && placements
                .get(id)
                .is_some_and(|placement| placement.parent_id.is_none())
    });
    for row in rows_in_outline {
        match row {
            OutlineRow::Book(id) => {
                if included_filter.is_none() || included_filter == Some(true) || has_book_scenes {
                    rows.push((
                        None,
                        None,
                        format!(
                            "── Book: {} ──{}",
                            s.app.get_project()?.title,
                            outline_book_column_suffix(
                                s,
                                id,
                                &pane.outliner_columns,
                                &pane.outliner_column_widths,
                            )
                        ),
                    ));
                }
            }
            OutlineRow::Section { id, title, .. } => {
                let Some(node) = nodes.iter().find(|node| node.id == id) else {
                    continue;
                };
                if included_filter.is_none()
                    || included_filter == Some(true)
                    || has_scene_in_branch(id)
                {
                    rows.push((
                        None,
                        None,
                        format!(
                            "── Section: {title} ──{}",
                            outline_structural_column_suffix(
                                s,
                                node,
                                story_core::CustomFieldOwner::Section(id),
                                &pane.outliner_columns,
                                &pane.outliner_column_widths,
                            )
                        ),
                    ));
                }
            }
            OutlineRow::Chapter { id, title, .. } => {
                let Some(node) = nodes.iter().find(|node| node.id == id) else {
                    continue;
                };
                if included_filter.is_none()
                    || included_filter == Some(true)
                    || has_scene_in_branch(id)
                {
                    let indentation = if node.parent_id.is_some() { "   " } else { "" };
                    rows.push((
                        None,
                        Some(id),
                        format!(
                            "{indentation}── {title} ──{}",
                            outline_structural_column_suffix(
                                s,
                                node,
                                story_core::CustomFieldOwner::Chapter(id),
                                &pane.outliner_columns,
                                &pane.outliner_column_widths,
                            )
                        ),
                    ));
                }
            }
            OutlineRow::Scene(id) => {
                let Some((_, parent, title, status, words, synopsis)) =
                    scenes.iter().find(|scene| scene.0 == id)
                else {
                    continue;
                };
                if unplaced_ids.contains(&id) && !unplaced_heading_shown {
                    rows.push((None, None, "── Unplaced ──".to_owned()));
                    unplaced_heading_shown = true;
                }
                let parent_id = parent.as_ref().map(|(parent, _)| *parent);
                let number = counters.entry(parent_id).or_default();
                *number += 1;
                let optional_columns = pane
                    .outliner_columns
                    .iter()
                    .copied()
                    .filter(|column| {
                        !matches!(
                            column,
                            OutlinerColumn::Inclusion
                                | OutlinerColumn::Status
                                | OutlinerColumn::ActualWords
                                | OutlinerColumn::Synopsis
                        )
                    })
                    .collect::<Vec<_>>();
                let extra = outline_scene_column_suffix(
                    s,
                    id,
                    &optional_columns,
                    &pane.outliner_column_widths,
                );
                let is_included = s.app.scene_is_included(id)?;
                let mut card =
                    scene_card_text(*number, title, status, *words, synopsis, is_included);
                if !extra.is_empty() {
                    card.push_str("\n│ ");
                    card.push_str(extra.trim_start_matches(" · "));
                }
                rows.push((Some(id), None, card));
            }
            OutlineRow::ContentUnit(_) => {}
        }
    }
    Ok(rows)
}

pub(super) fn manuscript_status_label(
    status: SceneStatus,
    definitions: &[story_core::ManuscriptStatusDefinition],
) -> String {
    definitions
        .iter()
        .find(|definition| definition.status == status)
        .map(|definition| definition.label.clone())
        .unwrap_or_else(|| match status {
            SceneStatus::Imported => "Imported".into(),
            SceneStatus::Archived => "Archived".into(),
            _ => status.as_str(),
        })
}

fn structural_node_order_path(
    node: &story_storage::StructuralNodeSummary,
    positions: &BTreeMap<story_core::NodeId, (Option<story_core::NodeId>, u32)>,
) -> Vec<u32> {
    let mut path = Vec::new();
    let mut current = Some(node.id);
    while let Some(id) = current {
        let Some((parent, position)) = positions.get(&id).copied() else {
            break;
        };
        path.push(position);
        current = parent;
    }
    path.reverse();
    path
}

fn scene_card_text(
    number: usize,
    title: &str,
    status: &str,
    words: u32,
    synopsis: &str,
    included: bool,
) -> String {
    let inclusion = if included { "Included" } else { "Excluded" };
    let preview = synopsis.trim();
    if preview.is_empty() {
        format!(
            "┌─ {number}  {title}\n│ {inclusion} · {status} · {words} words\n└────────────────────────────"
        )
    } else {
        format!(
            "┌─ {number}  {title}\n│ {inclusion} · {status} · {words} words\n│ {preview}\n└────────────────────────────"
        )
    }
}
