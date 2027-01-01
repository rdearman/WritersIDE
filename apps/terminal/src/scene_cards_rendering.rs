//! Rendering for the Scene Cards outline workspace.

use super::*;

pub(super) fn format_scene_card(app: &WriterApp, record: &story_storage::SceneRecord) -> String {
    let statuses = app.list_manuscript_statuses().unwrap_or_default();
    let status = manuscript_status_label(record.scene.status, &statuses);
    let pov = record
        .scene
        .pov_character
        .and_then(|id| {
            app.get_character(id).ok().map(|character| {
                if character.preferred_name.trim().is_empty() {
                    character.full_name
                } else {
                    character.preferred_name
                }
            })
        })
        .unwrap_or_else(|| "—".into());
    format!(
        "Scene: {}\nStatus: {}\nWords: {}{}\nPOV: {}\n\nSynopsis\n{}\n\nPurpose\n{}\n\nGoal\n{}\n\nOutcome\n{}",
        record.scene.title,
        status,
        record.actual_words,
        record
            .scene
            .target_words
            .map(|target| format!(" / {target} target"))
            .unwrap_or_default(),
        pov,
        record.scene.synopsis,
        record.scene.purpose,
        record.scene.goal,
        record.scene.outcome,
    )
}

fn draw_scene_card_collection(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    title: &str,
    rows: &[(Option<SceneId>, Option<story_core::NodeId>, String)],
    selected_scene: Option<SceneId>,
    selected_chapter: Option<story_core::NodeId>,
) {
    let selected = selected_chapter
        .and_then(|chapter| rows.iter().position(|row| row.1 == Some(chapter)))
        .or_else(|| {
            selected_scene.and_then(|scene| {
                rows.iter()
                    .position(|row| row.0.is_some_and(|row_scene| row_scene == scene))
            })
        });
    let items = if rows.is_empty() {
        let empty_state = if title.starts_with("Removed Scenes") {
            "No removed scenes · Outline > Return to Outline"
        } else {
            "No scenes yet · Outline > New Scene"
        };
        vec![ListItem::new(empty_state)]
    } else {
        rows.iter()
            .map(|(_, _, card)| ListItem::new(card.clone()))
            .collect()
    };
    let mut state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().fg(Color::White).bg(Color::Blue))
            .block(
                Block::default()
                    .title(format!(
                        "{title} · {}",
                        rows.iter().filter(|row| row.0.is_some()).count()
                    ))
                    .borders(Borders::ALL),
            ),
        area,
        &mut state,
    );
}

pub(super) fn draw_scene_cards_workspace(
    frame: &mut ratatui::Frame<'_>,
    state: &AppState,
    pane: &PaneState,
    area: Rect,
) {
    if pane.removed_scenes_list {
        let rows = scene_card_rows_for_pane(state, pane, true);
        draw_scene_card_collection(
            frame,
            area,
            "Removed Scenes · Restore from Outline menu",
            &rows,
            selected_scene_for_pane(state, pane),
            None,
        );
        return;
    }
    let rows = all_scene_card_rows_for_pane(state, pane);
    let selected = selected_scene_for_pane(state, pane);
    let selected_chapter = pane.selected_card_chapter;
    draw_scene_card_collection(
        frame,
        area,
        "Scene Cards",
        &rows,
        selected,
        selected_chapter.map(|(id, _)| id),
    );
}
