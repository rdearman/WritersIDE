//! External editorial review and tracked-change merge command routing.
//!
//! Review application and conflict resolution continue through the existing app services.

use super::*;

pub(super) fn handle(state: &mut AppState, cmd: &str) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(arguments) = cmd.strip_prefix("review-merge ") {
        let mut parts = arguments.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let base_path = parts.next().ok_or("missing base manuscript file")?;
        let reviewed_path = parts.next().ok_or("missing reviewed manuscript file")?;
        let base = fs::read_to_string(base_path)?;
        let reviewed = fs::read_to_string(reviewed_path)?;
        let result = state.app.merge_review_text(scene, &base, &reviewed)?;
        state.message = if result.merged_text.is_some() {
            if state.focused_scene_id() == Some(scene) {
                state.refresh_saved_scene_buffer(scene)?;
                state.cursor = (0, 0);
            }
            "Editorial merge applied through the manuscript write journal".into()
        } else {
            if state.focused_pane_buffer_is_dirty() {
                return Err(
                    "save the open scene buffer before reviewing an editorial merge".into(),
                );
            }
            state.open_scene(scene)?;
            let content = format_conflict_review(&result.conflicts, state.width);
            state.open_temporary_activity_buffer(
                "review-conflict",
                format!("review-conflict:{scene}"),
                None,
                "Editorial conflict review".into(),
                content,
            );
            state.focus_editor_pane();
            format!(
                "{} conflict(s) shown beside the canonical scene; prose unchanged",
                result.conflicts.len()
            )
        };
    } else if let Some(arguments) = cmd.strip_prefix("review-resolve ") {
        let mut parts = arguments.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let base_path = parts.next().ok_or("missing base manuscript file")?;
        let reviewed_path = parts.next().ok_or("missing reviewed manuscript file")?;
        let raw_choices = parts
            .next()
            .ok_or("missing comma-separated conflict choices")?;
        let choices = raw_choices
            .split(',')
            .map(|choice| match choice {
                "base" => Ok(story_import::MergeConflictChoice::Base),
                "local" => Ok(story_import::MergeConflictChoice::Local),
                "external" => Ok(story_import::MergeConflictChoice::External),
                _ => Err("choices must be base, local, or external"),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let base = fs::read_to_string(base_path)?;
        let reviewed = fs::read_to_string(reviewed_path)?;
        state
            .app
            .resolve_review_text(scene, &base, &reviewed, &choices)?;
        if state.focused_scene_id() == Some(scene) {
            state.refresh_saved_scene_buffer(scene)?;
            state.cursor = (0, 0);
        }
        state.message = format!(
            "Resolved {} conflict(s) and saved through the manuscript write journal",
            choices.len()
        );
    } else if let Some(path) = cmd.strip_prefix("review-inspect ") {
        state.message = state
            .app
            .inspect_docx_review(path.trim())?
            .into_iter()
            .map(|item| {
                format!(
                    "{} p{} {}{}: {}",
                    item.kind,
                    item.paragraph_index
                        .map(|index| (index + 1).to_string())
                        .unwrap_or_else(|| "?".into()),
                    item.author.unwrap_or_else(|| "unknown author".into()),
                    item.date
                        .map(|date| format!(" · {date}"))
                        .unwrap_or_default(),
                    item.text
                ) + &item
                    .anchor_text
                    .map(|text| {
                        format!(
                            " · on: {text}{}",
                            if item.anchor_complete == Some(false) {
                                " (partial anchor)"
                            } else {
                                ""
                            }
                        )
                    })
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" | ");
    } else if let Some(arguments) = cmd.strip_prefix("review-docx ") {
        let mut parts = arguments.split_whitespace();
        let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        let base_path = parts.next().ok_or("missing base manuscript file")?;
        let review_path = parts.next().ok_or("missing reviewed DOCX file")?;
        let accept_changes = match parts.next().ok_or("choose accept or reject")? {
            "accept" => true,
            "reject" => false,
            _ => return Err("review disposition must be accept or reject".into()),
        };
        if parts.next().is_some() {
            return Err("usage: review-docx SCENE BASE_FILE REVIEW.docx accept|reject".into());
        }
        let base = fs::read_to_string(base_path)?;
        let result = state
            .app
            .merge_docx_review(scene, &base, review_path, accept_changes)?;
        state.message = if result.merged_text.is_some() {
            if state.focused_scene_id() == Some(scene) {
                state.refresh_saved_scene_buffer(scene)?;
                state.cursor = (0, 0);
            }
            format!(
                "DOCX review changes {} and merged through the durable save journal",
                if accept_changes {
                    "accepted"
                } else {
                    "rejected"
                }
            )
        } else {
            format!(
                "{} overlapping review conflict(s); manuscript left unchanged",
                result.conflicts.len()
            )
        };
    } else {
        return Ok(false);
    }
    Ok(true)
}
