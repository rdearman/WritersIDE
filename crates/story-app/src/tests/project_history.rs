use super::*;

#[test]
fn git_snapshots_pair_manuscript_and_metadata_and_skip_unchanged_projects() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "First draft.")
        .unwrap();
    let first = app.git_snapshot("First draft").unwrap().unwrap();
    assert!(app.git_snapshot("No changes").unwrap().is_none());
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Revised draft.")
        .unwrap();
    let second = app.git_snapshot("Revision").unwrap().unwrap();
    assert_ne!(first, second);
    assert_eq!(app.git_history(10).unwrap().len(), 2);
    assert!(
        app.git_diff(&first, &second, Some(&format!("manuscript/{scene}.md")))
            .unwrap()
            .contains("Revised draft")
    );
    assert!(project.join("snapshots/database.sql").exists());
    assert!(app.git_diff(&first, &second, Some("story.db")).is_err());
}

#[test]
fn git_remote_backup_and_fast_forward_retrieval_reconcile_manuscript_and_metadata() {
    use std::process::Command;

    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let bare = dir.path().join("backup.git");
    let remote_work = dir.path().join("RemoteWork");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, expected) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&expected), "Local draft.")
        .unwrap();
    app.git_snapshot("Initial shared version").unwrap();
    let branch = story_git::GitHistory::open_existing(&project)
        .unwrap()
        .current_branch()
        .unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--bare", bare.to_str().unwrap()])
            .output()
            .unwrap()
            .status
            .success()
    );
    app.add_git_remote("backup", bare.to_str().unwrap())
        .unwrap();
    app.back_up_git_branch("backup", &branch).unwrap();
    drop(app);

    let cloned = Command::new("git")
        .args([
            "clone",
            "--quiet",
            "--branch",
            &branch,
            bare.to_str().unwrap(),
            remote_work.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        cloned.status.success(),
        "{}",
        String::from_utf8_lossy(&cloned.stderr)
    );
    ProjectStore::restore_metadata_snapshot(&remote_work).unwrap();
    let mut remote_app = WriterApp::open_project(&remote_work).unwrap();
    let (_, expected) = remote_app.load_scene_text(scene).unwrap();
    remote_app
        .save_scene_text(scene, Some(&expected), "Remote revision.")
        .unwrap();
    remote_app.back_up_git_branch("origin", &branch).unwrap();
    drop(remote_app);

    let mut local_app = WriterApp::open_project(&project).unwrap();
    let retrieved = local_app.retrieve_git_branch("backup", &branch).unwrap();
    assert_eq!(
        local_app.load_scene_text(scene).unwrap().0,
        "Remote revision."
    );
    assert_eq!(local_app.git_history(1).unwrap()[0].id, retrieved);
    assert_eq!(local_app.get_scene(scene).unwrap().scene.title, "Opening");
    local_app.validate_project().unwrap();
}

#[test]
fn git_remote_retrieval_reports_divergence_without_replacing_local_content() {
    use std::process::Command;

    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let bare = dir.path().join("backup.git");
    let remote_work = dir.path().join("RemoteWork");
    let mut local = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = local.create_chapter(None, "Chapter", 0).unwrap();
    let scene = local.create_scene(chapter, "Opening", 0).unwrap();
    let (_, expected) = local.load_scene_text(scene).unwrap();
    local
        .save_scene_text(scene, Some(&expected), "Shared base.")
        .unwrap();
    local.git_snapshot("Shared base").unwrap();
    let branch = story_git::GitHistory::open_existing(&project)
        .unwrap()
        .current_branch()
        .unwrap();
    assert!(
        Command::new("git")
            .args(["init", "--bare", bare.to_str().unwrap()])
            .output()
            .unwrap()
            .status
            .success()
    );
    local
        .add_git_remote("backup", bare.to_str().unwrap())
        .unwrap();
    local.back_up_git_branch("backup", &branch).unwrap();

    let cloned = Command::new("git")
        .args([
            "clone",
            "--quiet",
            "--branch",
            &branch,
            bare.to_str().unwrap(),
            remote_work.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        cloned.status.success(),
        "{}",
        String::from_utf8_lossy(&cloned.stderr)
    );
    ProjectStore::restore_metadata_snapshot(&remote_work).unwrap();
    let mut remote = WriterApp::open_project(&remote_work).unwrap();
    let (_, expected) = remote.load_scene_text(scene).unwrap();
    remote
        .save_scene_text(scene, Some(&expected), "Remote branch.")
        .unwrap();
    remote.back_up_git_branch("origin", &branch).unwrap();
    drop(remote);

    let (_, expected) = local.load_scene_text(scene).unwrap();
    local
        .save_scene_text(scene, Some(&expected), "Local branch.")
        .unwrap();
    local.git_snapshot("Local branch").unwrap();
    let error = local.retrieve_git_branch("backup", &branch).unwrap_err();
    assert!(error.to_string().contains("diverges from local history"));
    assert_eq!(local.load_scene_text(scene).unwrap().0, "Local branch.");
    local.validate_project().unwrap();
}

#[test]
fn automatic_git_snapshots_run_only_when_due_and_skip_unchanged_projects() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    app.set_git_auto_snapshot_interval(Some(1)).unwrap();
    assert!(app.git_auto_snapshot_if_due(1_000).unwrap().is_some());
    assert!(app.git_auto_snapshot_if_due(1_059).unwrap().is_none());
    assert!(app.git_auto_snapshot_if_due(1_060).unwrap().is_none());
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Changed prose.")
        .unwrap();
    assert!(app.git_auto_snapshot_if_due(1_119).unwrap().is_none());
    assert!(app.git_auto_snapshot_if_due(1_120).unwrap().is_some());
    app.set_git_auto_snapshot_interval(None).unwrap();
    assert!(app.git_auto_snapshot_if_due(10_000).unwrap().is_none());
}

#[test]
fn exit_snapshots_are_opt_in_and_interval_changes_preserve_the_setting() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
    app.set_git_snapshot_on_exit(true).unwrap();
    assert!(app.git_auto_snapshot_on_exit().unwrap().is_some());
    assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
    app.set_git_auto_snapshot_interval(Some(30)).unwrap();
    assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
    app.set_git_snapshot_on_exit(false).unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    app.create_scene(chapter, "Scene", 0).unwrap();
    assert!(app.git_auto_snapshot_on_exit().unwrap().is_none());
}

#[test]
fn git_restores_one_scene_through_journal_and_snapshots_current_prose() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original version.")
        .unwrap();
    let original = app.git_snapshot("Original prose").unwrap().unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Current revision.")
        .unwrap();

    app.restore_scene_from_git(&original, scene).unwrap();
    assert_eq!(app.load_scene_text(scene).unwrap().0, "Original version.");
    let history = app.git_history(10).unwrap();
    assert_eq!(history.len(), 2);
    assert!(
        history[0]
            .subject
            .contains("Before restoring scene Opening")
    );
    assert!(
        app.git_diff(
            &history[1].id,
            &history[0].id,
            Some(&format!("manuscript/{scene}.md"))
        )
        .unwrap()
        .contains("Current revision.")
    );
    assert!(app.restore_scene_from_git("not-a-commit", scene).is_err());
}

#[test]
fn git_recovers_archived_scene_as_new_identity_with_core_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let original = app.create_scene(chapter, "Lost scene", 0).unwrap();
    let mut metadata = app.get_scene(original).unwrap().scene;
    metadata.synopsis = "An important turn".into();
    metadata.purpose = "Reveal the map".into();
    metadata.goal = "Find the route".into();
    metadata.outcome = "The route is found".into();
    app.update_scene_metadata(&metadata).unwrap();
    let (_, expected) = app.load_scene_text(original).unwrap();
    app.save_scene_text(original, Some(&expected), "The map opened.")
        .unwrap();
    let commit = app
        .git_snapshot("Before accidental deletion")
        .unwrap()
        .unwrap();
    app.archive_scene(original).unwrap();

    let restored = app
        .restore_deleted_scene_as_new(&commit, original, chapter, 0)
        .unwrap();
    assert_ne!(restored, original);
    let restored_record = app.get_scene(restored).unwrap();
    assert_eq!(restored_record.scene.title, "Lost scene");
    assert_eq!(restored_record.scene.synopsis, "An important turn");
    assert_eq!(restored_record.scene.purpose, "Reveal the map");
    assert_eq!(restored_record.chapter_id, Some(chapter));
    assert_eq!(app.load_scene_text(restored).unwrap().0, "The map opened.");
    assert!(
        app.list_scenes(false)
            .unwrap()
            .iter()
            .any(|item| item.scene.id == restored)
    );
}
