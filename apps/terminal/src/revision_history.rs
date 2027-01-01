use super::*;

pub(super) fn revision_hunks(diff: &[story_storage::SnapshotDiffLine]) -> Vec<RevisionHunk> {
    let mut hunks = Vec::new();
    let (mut snapshot_line, mut current_line, mut index) = (0usize, 0usize, 0usize);
    while index < diff.len() {
        if diff[index].kind == story_storage::SnapshotLineKind::Equal {
            snapshot_line += 1;
            current_line += 1;
            index += 1;
            continue;
        }
        let start = index;
        let snapshot_start = snapshot_line;
        let current_start = current_line;
        while index < diff.len() && diff[index].kind != story_storage::SnapshotLineKind::Equal {
            match diff[index].kind {
                story_storage::SnapshotLineKind::Equal => unreachable!(),
                story_storage::SnapshotLineKind::Removed => snapshot_line += 1,
                story_storage::SnapshotLineKind::Added => current_line += 1,
            }
            index += 1;
        }
        hunks.push(RevisionHunk {
            diff_lines: start..index,
            selection: story_core::SnapshotRestoreSelection {
                current_start,
                current_end: current_line,
                snapshot_start,
                snapshot_end: snapshot_line,
            },
        });
    }
    hunks
}

pub(super) fn revision_items(s: &AppState) -> Vec<(SceneId, story_storage::SnapshotRecord)> {
    s.scenes
        .iter()
        .flat_map(|(scene, _, _, _)| {
            s.app
                .list_snapshots(*scene)
                .unwrap_or_default()
                .into_iter()
                .map(|snapshot| (*scene, snapshot))
                .collect::<Vec<_>>()
        })
        .collect()
}

impl AppState {
    pub(super) fn request_revision_hunk_restore(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let diff = self.app.diff_snapshot(scene, snapshot)?;
        let hunks = revision_hunks(&diff);
        if self.revision_hunk >= hunks.len() {
            return Err("the selected snapshot has no changed hunk".into());
        }
        let snapshot_label = self
            .app
            .list_snapshots(scene)?
            .into_iter()
            .find(|entry| entry.id == snapshot)
            .map(|entry| entry.label)
            .unwrap_or_else(|| "selected snapshot".into());
        self.mode = Some('V');
        self.prompt = format!(
            "Restore hunk {}/{} from ‘{}’? Enter/y confirms · Esc cancels",
            self.revision_hunk + 1,
            hunks.len(),
            snapshot_label
        );
        self.message =
            "Only the highlighted hunk will be replaced; current text is preserved in a new snapshot"
                .into();
        Ok(())
    }

    pub(super) fn confirm_revision_hunk_restore(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let diff = self.app.diff_snapshot(scene, snapshot)?;
        let hunk = revision_hunks(&diff)
            .get(self.revision_hunk)
            .cloned()
            .ok_or("the selected snapshot has no changed hunk")?;
        let (_, expected_hash) = self.app.load_scene_text(scene)?;
        self.app
            .restore_snapshot_lines(scene, snapshot, &expected_hash, hunk.selection)?;
        if self.editor.get_buffer(&format!("scene:{scene}")).is_some() {
            self.refresh_saved_scene_buffer(scene)?;
        }
        if self.focused_scene_id() == Some(scene) {
            self.cursor = (0, 0);
            self.editor_selection = None;
        }
        self.mode = None;
        self.prompt.clear();
        self.revision_diff = None;
        self.revision_hunk = 0;
        self.refresh()?;
        self.message = "Selected revision hunk restored; previous text was snapshotted".into();
        Ok(())
    }

    pub(super) fn request_revision_document_restore(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let record = self
            .app
            .list_snapshots(scene)?
            .into_iter()
            .find(|entry| entry.id == snapshot)
            .ok_or("the selected snapshot is no longer available")?;
        let (_, current) = self.app.load_scene_text(scene)?;
        let (_, snapshot_text) = self.app.load_snapshot(snapshot)?;
        self.mode = Some('W');
        self.prompt = format!(
            "Replace the entire document with ‘{}’? Enter/y confirms · Esc cancels",
            record.label
        );
        self.message = format!(
            "This replaces {} current characters with {} snapshot characters; current text will be saved as a new snapshot",
            current.chars().count(),
            snapshot_text.chars().count()
        );
        Ok(())
    }

    pub(super) fn confirm_revision_document_restore(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let (_, expected_hash) = self.app.load_scene_text(scene)?;
        self.app.restore_snapshot(scene, snapshot, &expected_hash)?;
        if self.editor.get_buffer(&format!("scene:{scene}")).is_some() {
            self.refresh_saved_scene_buffer(scene)?;
        }
        if self.focused_scene_id() == Some(scene) {
            self.cursor = (0, 0);
            self.editor_selection = None;
        }
        self.mode = None;
        self.prompt.clear();
        self.revision_diff = None;
        self.revision_hunk = 0;
        self.refresh()?;
        self.message =
            "Entire document restored from snapshot; previous text was snapshotted".into();
        Ok(())
    }
}
