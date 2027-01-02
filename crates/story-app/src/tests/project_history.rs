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

#[test]
fn git_reactivates_archived_scene_with_original_identity_placement_metadata_and_links() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let original_chapter = app.create_chapter(None, "Original Chapter", 0).unwrap();
    let later_chapter = app.create_chapter(None, "Later Chapter", 1).unwrap();
    let scene = app.create_scene(original_chapter, "Lost Scene", 0).unwrap();
    let character = app.create_character("Mara").unwrap();
    app.link_character(scene, character, ParticipationRole::Major)
        .unwrap();
    let plotline = app.create_plotline("The Map").unwrap();
    app.set_scene_plotlines(
        scene,
        &[story_core::ScenePlotline {
            plotline_id: plotline,
            role: "advances".into(),
            share_basis_points: None,
        }],
        WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let event = app.add_event("The map is found", "day 1").unwrap();
    app.link_event(scene, event, "depicts").unwrap();

    let mut metadata = app.get_scene(scene).unwrap().scene;
    metadata.synopsis = "Historical synopsis".into();
    metadata.purpose = "Reveal the map".into();
    metadata.goal = "Find the route".into();
    metadata.outcome = "The route is found".into();
    metadata.target_words = Some(850);
    app.update_scene_metadata(&metadata).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The original map passage.")
        .unwrap();
    let snapshot = app
        .git_snapshot("Before accidental archive")
        .unwrap()
        .unwrap();

    app.archive_scene(scene).unwrap();
    app.move_scene(scene, later_chapter, 0).unwrap();
    let mut changed = app.get_scene(scene).unwrap().scene;
    changed.synopsis = "Changed after archive".into();
    changed.purpose = "Changed purpose".into();
    app.update_scene_metadata(&changed).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Changed prose after archive.")
        .unwrap();

    app.restore_archived_scene_from_git(&snapshot, scene)
        .unwrap();

    let restored = app.get_scene(scene).unwrap();
    assert_eq!(restored.scene.id, scene);
    assert!(!restored.scene.archived);
    assert_eq!(restored.scene.synopsis, "Historical synopsis");
    assert_eq!(restored.scene.purpose, "Reveal the map");
    assert_eq!(restored.scene.goal, "Find the route");
    assert_eq!(restored.scene.outcome, "The route is found");
    assert_eq!(restored.scene.target_words, Some(850));
    assert_eq!(restored.chapter_id, Some(original_chapter));
    assert_eq!(restored.position, Some(0));
    assert_eq!(
        app.load_scene_text(scene).unwrap().0,
        "The original map passage."
    );
    assert_eq!(
        app.store.scene_character_analytics(scene).unwrap(),
        vec![(character.to_string(), "Mara".into(), "major".into())]
    );
    assert_eq!(app.scene_plotline_links(scene).unwrap().len(), 1);
    assert_eq!(
        app.scene_plotline_links(scene).unwrap()[0].plotline_id,
        plotline
    );
    assert_eq!(
        app.scene_event_links(scene).unwrap(),
        vec![(event, "depicts".into())]
    );
    app.validate_project().unwrap();
    let history = app.git_history(10).unwrap();
    assert!(
        history[0]
            .subject
            .contains("Before restoring archived scene")
    );
    drop(app);
    let reopened = WriterApp::open_project(project).unwrap();
    assert_eq!(
        reopened.get_scene(scene).unwrap().chapter_id,
        Some(original_chapter)
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The original map passage."
    );
}

#[test]
fn git_restores_one_nonfiction_content_unit_through_its_journal() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Book");
    let mut app =
        WriterApp::create_project_with_type(&project, "Field Guide", BookType::Nonfiction).unwrap();
    let chapter = app.create_chapter(None, "Introduction", 0).unwrap();
    let body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Introduction prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "Original chapter text.")
        .unwrap();
    let original = app.git_snapshot("Original chapter body").unwrap().unwrap();
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "Current chapter revision.")
        .unwrap();

    app.restore_content_unit_from_git(&original, body).unwrap();
    assert_eq!(
        app.load_content_unit_text(body).unwrap().0,
        "Original chapter text."
    );
    let history = app.git_history(10).unwrap();
    assert_eq!(history.len(), 2);
    assert!(history[0].subject.contains("Before restoring content unit"));
    assert!(
        app.restore_content_unit_from_git("not-a-commit", body)
            .is_err()
    );
}

#[test]
fn git_snapshot_restores_complete_project_to_new_relocatable_directory() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Original"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A restored passage.")
        .unwrap();
    let commit = app.git_snapshot("Initial complete state").unwrap().unwrap();

    let restored_path = root.path().join("Restored");
    let files =
        WriterApp::restore_git_snapshot(app.store.project_root(), &commit, &restored_path).unwrap();
    assert!(files.iter().any(|path| path == Path::new("project.toml")));
    let restored = WriterApp::open_project(&restored_path).unwrap();
    assert_eq!(restored.get_project().unwrap().title, "Novel");
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "A restored passage."
    );

    let duplicate =
        WriterApp::restore_git_snapshot(app.store.project_root(), &commit, &restored_path);
    assert!(duplicate.is_err());
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "A restored passage."
    );
}

#[test]
fn git_restore_preview_is_read_only_and_in_place_restore_recovers_project_state() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut metadata = app.get_scene(scene).unwrap().scene;
    metadata.synopsis = "Historical synopsis".into();
    metadata.purpose = "Establish the mystery".into();
    app.update_scene_metadata(&metadata).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "First committed prose.")
        .unwrap();
    let first = app.git_snapshot("First draft").unwrap().unwrap();

    let second_scene = app.create_scene(chapter, "Later Scene", 1).unwrap();
    let (_, hash) = app.load_scene_text(second_scene).unwrap();
    app.save_scene_text(second_scene, Some(&hash), "Second scene prose.")
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Changed prose.")
        .unwrap();
    app.git_snapshot("Changed draft").unwrap().unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Unsnapshotted current prose.")
        .unwrap();
    std::fs::write(project.join(".gitignore"), "author-specific ignore rules\n").unwrap();

    let preview = app.preview_git_restore(&first).unwrap();
    assert!(
        preview
            .changes
            .iter()
            .any(|change| { change.status == "removed" && change.path.ends_with(".md") })
    );
    assert_eq!(app.list_scenes(false).unwrap().len(), 2);
    assert_eq!(
        app.load_scene_text(scene).unwrap().0,
        "Unsnapshotted current prose."
    );
    assert!(preview.working_tree_changes.iter().any(|change| {
        change.status == "changed" && change.path == format!("manuscript/{scene}.md")
    }));
    assert_eq!(
        std::fs::read_to_string(project.join(".gitignore")).unwrap(),
        "author-specific ignore rules\n"
    );

    let applied = app.restore_git_snapshot_in_place(&first).unwrap();
    assert_eq!(applied.commit_id, first);
    let active = app.list_scenes(false).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].scene.id, scene);
    assert_eq!(active[0].scene.synopsis, "Historical synopsis");
    assert_eq!(active[0].scene.purpose, "Establish the mystery");
    assert_eq!(active[0].chapter_id, Some(chapter));
    assert_eq!(
        app.load_scene_text(scene).unwrap().0,
        "First committed prose."
    );
    assert!(
        app.git_history(10)
            .unwrap()
            .iter()
            .any(|commit| commit.subject.contains("Safety snapshot before restore"))
    );
    app.validate_project().unwrap();
    drop(app);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 1);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "First committed prose."
    );
    reopened.validate_project().unwrap();
}
