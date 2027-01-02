use super::*;

pub(super) fn workspace_selectable_count(state: &AppState) -> usize {
    if state.workspace == Workspace::Timeline
        && state
            .app
            .chronology_preferences()
            .is_ok_and(|preferences| preferences.enabled)
    {
        timeline_items(&state.app).len()
    } else {
        workspace_items(state).len()
    }
}

pub(super) fn next_list_selection(selected: usize, item_count: usize) -> usize {
    if item_count == 0 {
        0
    } else {
        selected.saturating_add(1).min(item_count - 1)
    }
}

pub(super) fn selected_scene_for_workspace(s: &AppState) -> Option<SceneId> {
    selected_scene_for_pane(s, s)
}

pub(super) fn selected_scene_for_focused_pane(s: &AppState) -> Option<SceneId> {
    s.focused_registered_pane()
        .map(|pane| selected_scene_for_pane(s, pane))
        .unwrap_or_else(|| selected_scene_for_workspace(s))
}

pub(super) fn selected_scene_for_pane(s: &AppState, pane: &PaneState) -> Option<SceneId> {
    match pane.workspace {
        Workspace::Outline => match outline_rows_for_pane(s, pane).get(pane.selected) {
            Some(OutlineRow::Scene(scene)) => Some(*scene),
            _ => None,
        },
        Workspace::Cards if pane.selected_card_chapter.is_none() => {
            scene_card_ids_for_pane(s, pane).get(pane.selected).copied()
        }
        Workspace::Cards => None,
        Workspace::Search if !s.search_hits.is_empty() => s
            .search_hits
            .get(pane.selected)
            .filter(|hit| hit.entity_kind == "scene")
            .and_then(|hit| hit.entity_id.parse::<uuid::Uuid>().ok())
            .map(SceneId),
        Workspace::Search => search_scene_rows_for_pane(s, pane)
            .ok()?
            .get(pane.selected)
            .map(|scene| scene.0),
        _ => None,
    }
}

pub(super) fn search_scene_rows_for_pane<'a>(
    state: &'a AppState,
    pane: &PaneState,
) -> Result<Vec<&'a SceneRow>, Box<dyn std::error::Error>> {
    if let Some(query) = state.query_view {
        let matches = state
            .app
            .run_scene_query(query)?
            .into_iter()
            .collect::<BTreeSet<_>>();
        return Ok(state
            .scene_projection
            .scenes()
            .iter()
            .filter(|scene| matches.contains(&scene.0))
            .collect());
    }
    let Some(ids) = pane.scene_search_ids.as_ref() else {
        return Ok(state.scene_projection.scenes().iter().collect());
    };
    let rows = state
        .scene_projection
        .scenes()
        .iter()
        .map(|row| (row.0, row))
        .collect::<BTreeMap<_, _>>();
    Ok(ids.iter().filter_map(|id| rows.get(id).copied()).collect())
}

pub(super) fn search_workspace_items_for_pane(state: &AppState, pane: &PaneState) -> Vec<String> {
    if !state.search_hits.is_empty() {
        return state
            .search_hits
            .iter()
            .map(|hit| {
                let selected = hit.entity_kind == "scene"
                    && hit
                        .entity_id
                        .parse::<uuid::Uuid>()
                        .ok()
                        .map(SceneId)
                        .is_some_and(|id| pane.selected_scenes.contains(&id));
                format!(
                    "{} {} · {} · {}",
                    if selected { "[x]" } else { "[ ]" },
                    hit.entity_kind,
                    hit.title,
                    hit.excerpt
                )
            })
            .collect();
    }
    let statuses = state.app.list_manuscript_statuses().unwrap_or_default();
    search_scene_rows_for_pane(state, pane)
        .map(|rows| {
            rows.into_iter()
                .map(|(id, title, status, words)| {
                    let words = state.displayed_scene_words(*id, *words);
                    format!(
                        "{} {title}   {}   {words} words",
                        if pane.selected_scenes.contains(id) {
                            "[x]"
                        } else {
                            "[ ]"
                        },
                        manuscript_status_label(*status, &statuses)
                    )
                })
                .collect()
        })
        .unwrap_or_else(|error| vec![format!("Search unavailable: {error}")])
}

pub(super) fn outliner_selection_key(s: &AppState) -> Option<String> {
    match s.workspace {
        Workspace::Outline => outline_rows(s)
            .get(s.selected)
            .map(outline_row_selection_key),
        Workspace::Cards => {
            if let Some((id, included)) = s.selected_card_chapter {
                Some(format!(
                    "card-chapter:{id}:{}",
                    if included { "included" } else { "excluded" }
                ))
            } else {
                scene_card_ids(s)
                    .get(s.selected)
                    .map(|id| format!("scene:{id}"))
            }
        }
        _ => None,
    }
}

pub(super) fn parse_card_chapter_selection_key(key: &str) -> Option<(NodeId, bool)> {
    let (id, collection) = key.strip_prefix("card-chapter:")?.rsplit_once(':')?;
    let included = match collection {
        "included" => true,
        "excluded" => false,
        _ => return None,
    };
    Some((NodeId(id.parse::<uuid::Uuid>().ok()?), included))
}

pub(super) fn outline_row_selection_key(row: &OutlineRow) -> String {
    match row {
        OutlineRow::Book(id) => format!("book:{id}"),
        OutlineRow::Section { id, .. } => format!("section:{id}"),
        OutlineRow::Chapter { id, .. } => format!("chapter:{id}"),
        OutlineRow::Scene(id) => format!("scene:{id}"),
        OutlineRow::ContentUnit(id) => format!("content-unit:{id}"),
    }
}

pub(super) fn toggle_scene_selection(s: &mut AppState, scene: SceneId) {
    if !s.selected_scenes.remove(&scene) {
        s.selected_scenes.insert(scene);
    }
    s.message = format!("{} selected scene(s)", s.selected_scenes.len());
}
