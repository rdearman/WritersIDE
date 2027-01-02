//! Project Git history, snapshots, restore and recovery use cases.

use super::{AppError, ProjectStore, Result, WriterApp};
use std::path::Path;
use story_core::{ContentUnitId, NodeId, SceneId, SnapshotId, SnapshotRestoreSelection};

impl WriterApp {
    pub fn restore_git_snapshot(
        project: impl AsRef<Path>,
        commit: &str,
        destination: impl AsRef<Path>,
    ) -> Result<Vec<std::path::PathBuf>> {
        let destination = destination.as_ref();
        if destination.exists() {
            return Err(AppError::Domain(
                "Git restore destination already exists".into(),
            ));
        }
        let stage =
            destination.with_extension(format!("writers-ide-stage-{}", uuid::Uuid::new_v4()));
        let result = (|| {
            let files = story_git::GitHistory::open_existing(project)?
                .restore_files_to_new_directory(commit, &stage)?;
            ProjectStore::restore_metadata_snapshot(&stage)?;
            std::fs::rename(&stage, destination).map_err(story_storage::StorageError::from)?;
            if let Some(parent) = destination.parent() {
                std::fs::File::open(parent)
                    .and_then(|directory| directory.sync_all())
                    .map_err(story_storage::StorageError::from)?;
            }
            Ok(files)
        })();
        if result.is_err() {
            let _ = std::fs::remove_dir_all(&stage);
        }
        result
    }

    /// Builds an isolated, validated restore candidate and reports the tracked
    /// file changes without mutating the current project or Git history.
    pub fn preview_git_restore(&self, commit: &str) -> Result<story_git::GitRestorePreview> {
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        let preview = history.restore_preview(commit)?;
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create Git restore preview workspace: {error}"))
        })?;
        let restored_path = temporary.path().join("restored-project");
        Self::restore_git_snapshot(
            self.store.project_root(),
            &preview.commit_id,
            &restored_path,
        )?;
        let restored = Self::open_project(&restored_path)?;
        if restored.get_project()?.id != self.get_project()?.id {
            return Err(AppError::Domain(
                "selected Git snapshot belongs to a different project".into(),
            ));
        }
        Ok(preview)
    }

    /// Restores committed project files in place with an optimistic, recoverable
    /// file-set transaction. A current-state safety snapshot is taken first.
    pub fn restore_git_snapshot_in_place(
        &mut self,
        commit: &str,
    ) -> Result<story_git::GitRestorePreview> {
        let project_id = self.get_project()?.id;
        let preview = self.preview_git_restore(commit)?;
        self.git_snapshot(&format!("Safety snapshot before restore {commit}"))?;
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create Git restore staging workspace: {error}"))
        })?;
        let restored_path = temporary.path().join("restored-project");
        Self::restore_git_snapshot(
            self.store.project_root(),
            &preview.commit_id,
            &restored_path,
        )?;
        let restored = Self::open_project(&restored_path)?;
        if restored.get_project()?.id != project_id {
            return Err(AppError::Domain(
                "selected Git snapshot belongs to a different project".into(),
            ));
        }
        let historical_paths = history.tracked_paths(&preview.commit_id)?;
        let current_head = history
            .history(1)?
            .into_iter()
            .next()
            .ok_or_else(|| AppError::Domain("project has no Git history to restore".into()))?;
        let current_paths = history.tracked_paths(&current_head.id)?;
        let mut paths = std::collections::BTreeSet::new();
        paths.extend(historical_paths.iter().cloned());
        paths.extend(current_paths);
        let mut changes = Vec::new();
        for relative in paths {
            let contents = if historical_paths.binary_search(&relative).is_ok() {
                Some(
                    std::fs::read(restored_path.join(&relative)).map_err(|error| {
                        AppError::Domain(format!(
                            "read staged Git restore file {relative:?}: {error}"
                        ))
                    })?,
                )
            } else {
                None
            };
            changes.push(story_storage::GitRestoreFile {
                relative_path: relative,
                contents,
            });
        }
        changes.push(story_storage::GitRestoreFile {
            relative_path: "story.db".into(),
            contents: Some(
                std::fs::read(restored_path.join("story.db")).map_err(|error| {
                    AppError::Domain(format!("read staged historical SQLite database: {error}"))
                })?,
            ),
        });
        self.store.restore_git_files(&changes)?;
        self.validate_project()?;
        if self.get_project()?.id != project_id {
            return Err(AppError::Domain(
                "restored project identity changed unexpectedly".into(),
            ));
        }
        Ok(preview)
    }

    /// Recreate an archived or deleted scene from a committed project
    /// snapshot. A fresh ID prevents stale links or ID collisions from being
    /// silently reattached to the restored document.
    pub fn restore_deleted_scene_as_new(
        &mut self,
        commit: &str,
        historical_scene: SceneId,
        destination_parent: NodeId,
        position: u32,
    ) -> Result<SceneId> {
        if self
            .store
            .list_scenes(false)?
            .iter()
            .any(|record| record.scene.id == historical_scene)
        {
            return Err(AppError::Domain("an active scene with this identity still exists; use the existing scene restore workflow".into()));
        }
        if !self
            .store
            .list_structural_nodes()?
            .iter()
            .any(|node| node.id == destination_parent && !node.archived)
        {
            return Err(AppError::Domain(
                "deleted-scene restore destination must be an active outline item".into(),
            ));
        }
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create historical restore workspace: {error}"))
        })?;
        let historical_path = temporary.path().join("historical-project");
        Self::restore_git_snapshot(self.store.project_root(), commit, &historical_path)?;
        let historical = Self::open_project(&historical_path)?;
        let source = historical.get_scene(historical_scene)?;
        let (text, _) = historical.load_scene_text(historical_scene)?;
        self.git_snapshot(&format!(
            "Before recovering deleted scene {}",
            source.scene.title
        ))?;
        let restored = self.create_scene(destination_parent, &source.scene.title, position)?;
        let mut metadata = source.scene;
        metadata.id = restored;
        metadata.archived = false;
        if metadata
            .pov_character
            .is_some_and(|id| self.get_character(id).is_err())
        {
            metadata.pov_character = None;
        }
        if metadata
            .start_location
            .is_some_and(|id| self.get_location(id).is_err())
        {
            metadata.start_location = None;
        }
        if metadata
            .end_location
            .is_some_and(|id| self.get_location(id).is_err())
        {
            metadata.end_location = None;
        }
        let result = (|| {
            self.update_scene_metadata(&metadata)?;
            let (_, expected) = self.load_scene_text(restored)?;
            self.save_scene_text(restored, Some(&expected), &text)?;
            Ok::<(), AppError>(())
        })();
        if let Err(error) = result {
            let _ = self.archive_scene(restored);
            return Err(error);
        }
        Ok(restored)
    }

    /// Reactivates an archived scene under its original UUID when the historical
    /// chapter still exists. Prose is restored through the normal durable write
    /// journal and current state is snapshotted first.
    pub fn restore_archived_scene_from_git(
        &mut self,
        commit: &str,
        scene_id: SceneId,
    ) -> Result<()> {
        let current = self.get_scene(scene_id)?;
        if !current.scene.archived {
            return Err(AppError::Domain(
                "selected scene is not archived; use the scene revision restore workflow".into(),
            ));
        }
        let project_id = self.get_project()?.id;
        let temporary = tempfile::tempdir().map_err(|error| {
            AppError::Domain(format!("create historical restore workspace: {error}"))
        })?;
        let historical_path = temporary.path().join("historical-project");
        Self::restore_git_snapshot(self.store.project_root(), commit, &historical_path)?;
        let historical = Self::open_project(&historical_path)?;
        if historical.get_project()?.id != project_id {
            return Err(AppError::Domain(
                "historical snapshot belongs to a different project".into(),
            ));
        }
        let source = historical.get_scene(scene_id)?;
        if source.scene.archived {
            return Err(AppError::Domain(
                "selected snapshot contains the scene only in archived state".into(),
            ));
        }
        let parent = source.chapter_id.ok_or_else(|| {
            AppError::Domain("historical scene has no outline parent to restore".into())
        })?;
        let position = source.position.ok_or_else(|| {
            AppError::Domain("historical scene has no manuscript position to restore".into())
        })?;
        if !self
            .list_structural_nodes()?
            .iter()
            .any(|node| node.id == parent && !node.archived)
        {
            return Err(AppError::Domain(
                "historical scene parent no longer exists; use Recover Deleted Scene as New and choose an active outline item".into(),
            ));
        }
        let (text, _) = historical.load_scene_text(scene_id)?;
        let (current_text, current_hash) = self.load_scene_text(scene_id)?;
        self.git_snapshot(&format!(
            "Before restoring archived scene {}",
            source.scene.title
        ))?;
        let restored_hash = self.save_scene_text(scene_id, Some(&current_hash), &text)?;
        let result = (|| {
            self.move_scene(scene_id, parent, position)?;
            let mut metadata = source.scene;
            metadata.archived = false;
            self.update_scene_metadata(&metadata)?;
            Ok::<(), AppError>(())
        })();
        if let Err(error) = result {
            if current_text != text
                && let Err(rollback) =
                    self.save_scene_text(scene_id, Some(&restored_hash), &current_text)
            {
                return Err(AppError::Domain(format!(
                    "scene restore failed ({error}); prose rollback also needs attention ({rollback})"
                )));
            }
            if let (Some(old_chapter), Some(old_position)) = (current.chapter_id, current.position)
                && let Err(rollback) = self.move_scene(scene_id, old_chapter, old_position)
            {
                return Err(AppError::Domain(format!(
                    "scene restore failed ({error}); placement rollback also needs attention ({rollback})"
                )));
            }
            if let Err(rollback) = self.update_scene_metadata(&current.scene) {
                return Err(AppError::Domain(format!(
                    "scene restore failed ({error}); metadata rollback also needs attention ({rollback})"
                )));
            }
            return Err(error);
        }
        Ok(())
    }

    pub fn git_snapshot(&mut self, label: &str) -> Result<Option<String>> {
        let author = self.get_project()?.author;
        Ok(self.store.with_git_snapshot_barrier(|root| {
            story_git::GitHistory::open(root)
                .and_then(|git| git.snapshot(label, &author))
                .map_err(|e| e.to_string())
        })?)
    }

    pub fn add_git_remote(&self, name: &str, url: &str) -> Result<()> {
        story_git::GitHistory::open_existing(self.store.project_root())?.add_remote(name, url)?;
        Ok(())
    }

    pub fn git_remotes(&self) -> Result<Vec<story_git::GitRemote>> {
        Ok(story_git::GitHistory::open_existing(self.store.project_root())?.remotes()?)
    }

    /// Snapshot current canonical files, then push the selected branch using
    /// Git's normal non-forced push semantics. Existing credentials are
    /// delegated to Git; credentials in remote URLs are rejected by story-git.
    pub fn back_up_git_branch(&mut self, remote: &str, branch: &str) -> Result<String> {
        self.git_snapshot("Before explicit remote backup")?;
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        if history.current_branch()? != branch {
            return Err(AppError::Domain(format!(
                "current branch is not {branch}; refusing to push a different branch"
            )));
        }
        let commit = history.head_commit()?;
        history.push_branch(remote, branch)?;
        Ok(commit)
    }

    /// Fetch and apply a remote branch only when it is a fast-forward of the
    /// current branch. Divergent histories are left fetched but unapplied for
    /// explicit conflict inspection. The local safety snapshot is committed
    /// before contacting the remote.
    pub fn retrieve_git_branch(&mut self, remote: &str, branch: &str) -> Result<String> {
        self.git_snapshot("Safety snapshot before remote retrieval")?;
        let history = story_git::GitHistory::open_existing(self.store.project_root())?;
        let current_branch = history.current_branch()?;
        if current_branch != branch {
            return Err(AppError::Domain(format!(
                "current branch is {current_branch}; switch to {branch} before retrieving"
            )));
        }
        let current = history.head_commit()?;
        let fetched = history.fetch_branch(remote, branch)?;
        if fetched == current {
            return Ok(fetched);
        }
        if !history.is_ancestor(&current, &fetched)? {
            return Err(AppError::Domain(format!(
                "remote branch {remote}/{branch} diverges from local history; it was fetched but not applied"
            )));
        }

        self.restore_git_snapshot_in_place(&fetched)?;
        history.fast_forward_ref_to(&fetched, &current)?;
        Ok(fetched)
    }

    pub fn set_git_auto_snapshot_interval(&self, minutes: Option<u32>) -> Result<()> {
        let mut policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        policy.set_interval(minutes)?;
        story_git::save_auto_snapshot_policy(self.store.project_root(), &policy)?;
        Ok(())
    }
    pub fn set_git_snapshot_on_exit(&self, enabled: bool) -> Result<()> {
        let mut policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        policy.snapshot_on_exit = enabled;
        story_git::save_auto_snapshot_policy(self.store.project_root(), &policy)?;
        Ok(())
    }
    /// Create an interval snapshot when due. `now_unix` is injectable for deterministic tests.
    pub fn git_auto_snapshot_if_due(&mut self, now_unix: i64) -> Result<Option<String>> {
        let mut policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        if !policy.due(now_unix) {
            return Ok(None);
        }
        let result = self.git_snapshot("Automatic project snapshot")?;
        policy.record_check(now_unix);
        story_git::save_auto_snapshot_policy(self.store.project_root(), &policy)?;
        Ok(result)
    }
    /// Snapshot persisted project state on orderly application exit when enabled.
    pub fn git_auto_snapshot_on_exit(&mut self) -> Result<Option<String>> {
        let policy = story_git::load_auto_snapshot_policy(self.store.project_root())?;
        if !policy.snapshot_on_exit {
            return Ok(None);
        }
        self.git_snapshot("Automatic project snapshot on exit")
    }
    /// Restore one scene's prose from a local Git commit through the normal
    /// optimistic write journal. Current project state is snapshotted first.
    pub fn restore_scene_from_git(&mut self, commit: &str, scene: SceneId) -> Result<String> {
        let relative_path = self.store.scene_content_relative_path(scene)?;
        let relative_path = relative_path
            .to_str()
            .ok_or_else(|| AppError::Domain("scene manuscript path is not UTF-8".into()))?;
        let historical = story_git::GitHistory::open_existing(self.store.project_root())?
            .read_file_at(commit, relative_path)?;
        let historical = String::from_utf8(historical)
            .map_err(|_| AppError::Domain("historical scene text is not UTF-8".into()))?;
        let (current, expected_hash) = self.load_scene_text(scene)?;
        if current == historical {
            return Ok(expected_hash);
        }
        let title = self.get_scene(scene)?.scene.title;
        self.git_snapshot(&format!("Before restoring scene {title} from {commit}"))?;
        self.save_scene_text(scene, Some(&expected_hash), &historical)
    }
    /// Restore one chapter/front/section content unit from a local Git commit
    /// through its optimistic write journal after snapshotting current state.
    pub fn restore_content_unit_from_git(
        &mut self,
        commit: &str,
        content_unit: ContentUnitId,
    ) -> Result<String> {
        let relative_path = self
            .store
            .content_unit_content_relative_path(content_unit)?;
        let relative_path = relative_path
            .to_str()
            .ok_or_else(|| AppError::Domain("content-unit path is not UTF-8".into()))?;
        let historical = story_git::GitHistory::open_existing(self.store.project_root())?
            .read_file_at(commit, relative_path)?;
        let historical = String::from_utf8(historical)
            .map_err(|_| AppError::Domain("historical content-unit text is not UTF-8".into()))?;
        let (current, expected_hash) = self.load_content_unit_text(content_unit)?;
        if current == historical {
            return Ok(expected_hash);
        }
        let title = self.get_content_unit(content_unit)?.title;
        self.git_snapshot(&format!(
            "Before restoring content unit {title} from {commit}"
        ))?;
        self.save_content_unit_text(content_unit, Some(&expected_hash), &historical)
    }
    pub fn git_history(&self, limit: usize) -> Result<Vec<story_git::GitCommit>> {
        Ok(story_git::GitHistory::open_existing(self.store.project_root())?.history(limit)?)
    }
    pub fn git_diff(&self, from: &str, to: &str, path: Option<&str>) -> Result<String> {
        Ok(
            story_git::GitHistory::open_existing(self.store.project_root())?
                .diff(from, to, path)?,
        )
    }
    pub fn git_search_history(
        &self,
        text: &str,
        path: Option<&str>,
        limit: usize,
    ) -> Result<Vec<story_git::HistoricalTextChange>> {
        Ok(
            story_git::GitHistory::open_existing(self.store.project_root())?
                .search_text_history(text, path, limit)?,
        )
    }
    pub fn git_blame(
        &self,
        path: &str,
        first_line: usize,
        last_line: usize,
    ) -> Result<Vec<story_git::BlamedLine>> {
        Ok(
            story_git::GitHistory::open_existing(self.store.project_root())?
                .blame(path, first_line, last_line)?,
        )
    }
    pub fn create_snapshot(&mut self, scene: SceneId, label: &str) -> Result<SnapshotId> {
        Ok(self.store.create_snapshot(scene, label)?)
    }
    pub fn create_snapshot_from_text(
        &mut self,
        scene: SceneId,
        label: &str,
        text: &str,
        expected_hash: &str,
    ) -> Result<SnapshotId> {
        Ok(self
            .store
            .create_snapshot_from_text(scene, label, text, expected_hash)?)
    }
    pub fn list_snapshots(&self, scene: SceneId) -> Result<Vec<story_storage::SnapshotRecord>> {
        Ok(self.store.list_snapshots(scene)?)
    }
    pub fn load_snapshot(
        &self,
        snapshot: SnapshotId,
    ) -> Result<(story_storage::SnapshotRecord, String)> {
        Ok(self.store.load_snapshot(snapshot)?)
    }
    pub fn diff_snapshot(
        &self,
        scene: SceneId,
        snapshot: SnapshotId,
    ) -> Result<Vec<story_storage::SnapshotDiffLine>> {
        Ok(self.store.diff_snapshot(scene, snapshot)?)
    }
    pub fn restore_snapshot(
        &mut self,
        scene: SceneId,
        snapshot: SnapshotId,
        expected_hash: &str,
    ) -> Result<String> {
        Ok(self
            .store
            .restore_snapshot(scene, snapshot, expected_hash)?)
    }
    pub fn restore_snapshot_lines(
        &mut self,
        scene: SceneId,
        snapshot: SnapshotId,
        expected_hash: &str,
        selection: SnapshotRestoreSelection,
    ) -> Result<String> {
        Ok(self
            .store
            .restore_snapshot_lines(scene, snapshot, expected_hash, selection)?)
    }
}
