//! Project-local Git snapshot and recovery command routing.
//!
//! Commands delegate to the existing snapshot and recovery services.

use super::*;

pub(super) fn handle(state: &mut AppState, cmd: &str) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(setting) = cmd.strip_prefix("git-auto-snapshot-exit ") {
        let enabled = match setting.trim().to_ascii_lowercase().as_str() {
            "on" | "true" => true,
            "off" | "false" => false,
            _ => return Err("use git-auto-snapshot-exit <on|off>".into()),
        };
        state.app.set_git_snapshot_on_exit(enabled)?;
        state.message = format!(
            "Automatic project snapshot on exit {}",
            if enabled { "enabled" } else { "disabled" }
        );
    } else if let Some(label) = cmd.strip_prefix("git-snapshot ") {
        state.save_all_before_transition("Git snapshot")?;
        state.message = match state.app.git_snapshot(label)? {
            Some(commit) => format!("Project snapshot created: {commit}"),
            None => "No project changes; snapshot not created".into(),
        };
    } else if cmd == "git-history" {
        state.message = state
            .app
            .git_history(20)?
            .into_iter()
            .map(|commit| {
                format!(
                    "{} {} {}",
                    &commit.id[..commit.id.len().min(10)],
                    commit.date,
                    commit.subject
                )
            })
            .collect::<Vec<_>>()
            .join(" · ");
    } else if let Some(args) = cmd.strip_prefix("git-remote-add ") {
        let mut parts = args.splitn(2, ' ');
        let name = parts.next().ok_or("use git-remote-add NAME URL")?;
        let url = parts.next().ok_or("use git-remote-add NAME URL")?.trim();
        state.app.add_git_remote(name, url)?;
        state.message = format!("Added Git remote {name}");
    } else if cmd == "git-remotes" {
        state.message = state
            .app
            .git_remotes()?
            .into_iter()
            .map(|remote| remote.name)
            .collect::<Vec<_>>()
            .join(" · ");
        if state.message.is_empty() {
            state.message = "No Git remotes configured".into();
        }
    } else if let Some(args) = cmd.strip_prefix("git-back-up ") {
        let mut parts = args.split_whitespace();
        let remote = parts.next().ok_or("use git-back-up REMOTE BRANCH")?;
        let branch = parts.next().ok_or("use git-back-up REMOTE BRANCH")?;
        if parts.next().is_some() {
            return Err("use git-back-up REMOTE BRANCH".into());
        }
        state.save_all_before_transition("Git backup")?;
        let commit = state.app.back_up_git_branch(remote, branch)?;
        state.message = format!("Backed up {branch} to {remote} at {commit}");
    } else if let Some(args) = cmd.strip_prefix("git-retrieve ") {
        let mut parts = args.split_whitespace();
        let remote = parts.next().ok_or("use git-retrieve REMOTE BRANCH")?;
        let branch = parts.next().ok_or("use git-retrieve REMOTE BRANCH")?;
        if parts.next().is_some() {
            return Err("use git-retrieve REMOTE BRANCH".into());
        }
        state.save_all_before_transition("Remote retrieval")?;
        let commit = state.app.retrieve_git_branch(remote, branch)?;
        if let Some(scene) = state.focused_scene_id()
            && state
                .app
                .list_scenes(false)?
                .iter()
                .any(|record| record.scene.id == scene)
        {
            state.refresh_saved_scene_buffer(scene)?;
        }
        state.refresh()?;
        state.message = format!("Retrieved {remote}/{branch} at {commit}");
    } else if let Some(commit) = cmd.strip_prefix("git-restore-preview ") {
        let preview = state.app.preview_git_restore(commit.trim())?;
        let mut token_hasher = std::collections::hash_map::DefaultHasher::new();
        use std::hash::{Hash, Hasher};
        serde_json::to_vec(&preview)?.hash(&mut token_hasher);
        let preview_token = format!("{:016x}", token_hasher.finish());
        let committed = preview
            .changes
            .iter()
            .map(|change| format!("{} {}", change.status, change.path))
            .collect::<Vec<_>>();
        let working = preview
            .working_tree_changes
            .iter()
            .map(|change| format!("working {}", change.path))
            .collect::<Vec<_>>();
        let mut lines = committed;
        lines.extend(working);
        state.message = if lines.is_empty() {
            format!(
                "Restore preview {} {}: no tracked file differences",
                preview.commit_id, preview_token
            )
        } else {
            format!(
                "Restore preview {} {} ({} committed changes, {} working changes): {}",
                preview.commit_id,
                preview_token,
                preview.changes.len(),
                preview.working_tree_changes.len(),
                lines.join(" · ")
            )
        };
    } else if let Some(args) = cmd.strip_prefix("git-restore-project ") {
        let mut parts = args.split_whitespace();
        let commit = parts
            .next()
            .ok_or("use git-restore-project COMMIT --confirm")?;
        if parts.next() != Some("--confirm") || parts.next().is_some() {
            return Err("review git-restore-preview first, then pass --confirm".into());
        }
        state.save_all_before_transition("Full project restore")?;
        let current_preview = state.app.preview_git_restore(commit)?;
        let mut token_hasher = std::collections::hash_map::DefaultHasher::new();
        use std::hash::{Hash, Hasher};
        serde_json::to_vec(&current_preview)?.hash(&mut token_hasher);
        let expected_preview = format!(
            "Restore preview {} {:016x}",
            current_preview.commit_id,
            token_hasher.finish()
        );
        if !state.message.starts_with(&expected_preview) {
            return Err(
                "restore preview is missing or stale; run git-restore-preview again".into(),
            );
        }
        let preview = state.app.restore_git_snapshot_in_place(commit)?;
        if let Some(scene) = state.focused_scene_id()
            && !state
                .app
                .list_scenes(false)?
                .iter()
                .any(|record| record.scene.id == scene)
        {
            state.clear_focused_manuscript_identity();
            state.workspace = Workspace::Outline;
        } else if let Some(scene) = state.focused_scene_id() {
            state.refresh_saved_scene_buffer(scene)?;
        }
        state.refresh()?;
        state.message = format!(
            "Restored project from {} ({} file changes); current state was safety-snapshotted",
            preview.commit_id,
            preview.changes.len()
        );
    } else if let Some(args) = cmd.strip_prefix("git-diff ") {
        let mut parts = args.splitn(3, ' ');
        let from = parts
            .next()
            .ok_or("use git-diff <commit-a> <commit-b> [path]")?;
        let to = parts
            .next()
            .ok_or("use git-diff <commit-a> <commit-b> [path]")?;
        let diff = state.app.git_diff(from, to, parts.next())?;
        state.message = diff.lines().take(12).collect::<Vec<_>>().join(" · ");
    } else if let Some(args) = cmd.strip_prefix("git-restore-new ") {
        let mut parts = args.splitn(2, ' ');
        let commit = parts
            .next()
            .ok_or("use git-restore-new COMMIT DESTINATION")?;
        let destination = parts
            .next()
            .ok_or("use git-restore-new COMMIT DESTINATION")?;
        let files = WriterApp::restore_git_snapshot(state.app.project_root(), commit, destination)?;
        state.message = format!(
            "Restored {commit} to {destination} ({} project files); current project unchanged",
            files.len()
        );
    } else if let Some(args) = cmd.strip_prefix("git-restore-scene ") {
        let mut parts = args.split_whitespace();
        let commit = parts
            .next()
            .ok_or("use git-restore-scene COMMIT SCENE-UUID")?;
        let scene = story_core::SceneId(
            parts
                .next()
                .ok_or("use git-restore-scene COMMIT SCENE-UUID")?
                .parse()?,
        );
        state.save_all_before_transition("Scene restore")?;
        state.app.restore_scene_from_git(commit, scene)?;
        if state.focused_scene_id() == Some(scene) {
            state.refresh_saved_scene_buffer(scene)?;
            let line_count = state
                .editor
                .get_buffer(&format!("scene:{scene}"))
                .ok_or("restored scene buffer is not loaded")?
                .len();
            state.cursor.0 = state.cursor.0.min(line_count.saturating_sub(1));
            state.cursor.1 = 0;
        }
        state.refresh()?;
        state.message =
            format!("Scene prose restored from {commit}; the prior project state was snapshotted");
    } else if let Some(args) = cmd.strip_prefix("git-restore-scene-archived ") {
        let mut parts = args.split_whitespace();
        let commit = parts
            .next()
            .ok_or("use git-restore-scene-archived COMMIT SCENE-UUID")?;
        let scene = story_core::SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
        state.save_all_before_transition("Archived scene recovery")?;
        state.app.restore_archived_scene_from_git(commit, scene)?;
        if state.focused_scene_id() == Some(scene) {
            state.refresh_saved_scene_buffer(scene)?;
            let line_count = state
                .editor
                .get_buffer(&format!("scene:{scene}"))
                .ok_or("restored scene buffer is not loaded")?
                .len();
            state.cursor.0 = state.cursor.0.min(line_count.saturating_sub(1));
            state.cursor.1 = 0;
        }
        state.refresh()?;
        state.message = format!(
            "Archived scene {scene} restored from {commit} with its original ID and historical placement"
        );
    } else if let Some(args) = cmd.strip_prefix("git-restore-scene-new ") {
        let mut parts = args.split_whitespace();
        let commit = parts
            .next()
            .ok_or("use git-restore-scene-new COMMIT SCENE-UUID CHAPTER-UUID POSITION")?;
        let scene = story_core::SceneId(
            parts
                .next()
                .ok_or("missing historical scene UUID")?
                .parse()?,
        );
        let chapter = story_core::NodeId(
            parts
                .next()
                .ok_or("missing destination chapter UUID")?
                .parse()?,
        );
        let position = parts
            .next()
            .ok_or("missing destination position")?
            .parse::<u32>()?;
        state.save_all_before_transition("Deleted scene recovery")?;
        let restored = state
            .app
            .restore_deleted_scene_as_new(commit, scene, chapter, position)?;
        state.refresh()?;
        state.message = format!(
            "Recovered as new scene {restored}; review its character, plot and event relationships"
        );
    } else {
        return Ok(false);
    }
    Ok(true)
}
