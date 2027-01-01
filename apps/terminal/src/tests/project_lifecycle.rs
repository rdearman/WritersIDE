use super::*;

#[test]
fn recent_project_history_is_deduplicated_bounded_and_most_recent_first() {
    let root = tempfile::tempdir().unwrap();
    let store_path = root.path().join("prefs/recent-projects.json");
    let mut projects = Vec::new();
    for index in 0..14 {
        let path = root.path().join(format!("Novel-{index}"));
        WriterApp::create_project(&path, &format!("Novel {index}")).unwrap();
        remember_recent_project(&store_path, &path).unwrap();
        projects.push(path.canonicalize().unwrap());
    }

    let recent = load_recent_projects(&store_path).unwrap();
    assert_eq!(recent.len(), 12);
    assert_eq!(recent[0], projects[13]);
    assert_eq!(recent[11], projects[2]);

    remember_recent_project(&store_path, &projects[7]).unwrap();
    let recent = load_recent_projects(&store_path).unwrap();
    assert_eq!(recent[0], projects[7]);
    assert_eq!(recent.len(), 12);
    assert_eq!(
        recent.iter().filter(|path| *path == &projects[7]).count(),
        1
    );
}

#[test]
fn staged_discard_cleanup_removes_recent_entry_before_removing_project() {
    let root = tempfile::tempdir().unwrap();
    let staging = root.path().join("staging");
    let project = staging.join(format!("{}-Discarded", uuid::Uuid::new_v4()));
    let recent_path = root.path().join("prefs/recent-projects.json");
    fs::create_dir_all(&staging).unwrap();
    WriterApp::create_project(&project, "Discarded").unwrap();
    write_staged_project_marker(&project).unwrap();
    mark_staged_project_for_discard(&project).unwrap();
    remember_recent_project(&recent_path, &project).unwrap();

    assert!(cleanup_staged_project_discards_from(&staging, &recent_path).is_empty());

    assert!(!project.exists());
    assert!(load_recent_projects(&recent_path).unwrap().is_empty());
}

#[test]
fn staged_discard_cleanup_preserves_project_when_recent_history_cannot_be_updated() {
    let root = tempfile::tempdir().unwrap();
    let staging = root.path().join("staging");
    let project = staging.join(format!("{}-Discarded", uuid::Uuid::new_v4()));
    let recent_path = root.path().join("prefs/recent-projects.json");
    fs::create_dir_all(&staging).unwrap();
    WriterApp::create_project(&project, "Discarded").unwrap();
    write_staged_project_marker(&project).unwrap();
    mark_staged_project_for_discard(&project).unwrap();
    fs::create_dir_all(&recent_path).unwrap();

    let failures = cleanup_staged_project_discards_from(&staging, &recent_path);

    assert_eq!(failures.len(), 1);
    assert!(failures[0].contains("left untouched"));
    assert!(project.join("project.toml").is_file());
    assert!(project.join(".writers-ide/discard-on-exit").is_file());
}

#[test]
fn recent_project_picker_opens_selected_project_and_updates_history() {
    let root = tempfile::tempdir().unwrap();
    let current_path = root.path().join("Current");
    let older_path = root.path().join("Older Novel");
    let newer_path = root.path().join("Newer Novel");
    let current = WriterApp::create_project(&current_path, "Current").unwrap();
    WriterApp::create_project(&older_path, "Older Novel").unwrap();
    WriterApp::create_project(&newer_path, "Newer Novel").unwrap();
    let store_path = root.path().join("config/recent-projects.json");
    remember_recent_project(&store_path, &older_path).unwrap();
    remember_recent_project(&store_path, &newer_path).unwrap();
    let mut state = AppState::new(current, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.recent_projects_path = Some(store_path.clone());

    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    state.menu = Some(MenuState {
        top: file_menu,
        selected: 0,
    });
    state.menu.as_mut().unwrap().selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "file.recent-projects")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.recent_project_picker.as_ref().unwrap().paths,
        vec![
            newer_path.canonicalize().unwrap(),
            older_path.canonicalize().unwrap()
        ]
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert!(state.recent_project_picker.is_none());
    assert_eq!(state.app.get_project().unwrap().title, "Older Novel");
    assert_eq!(
        load_recent_projects(&store_path).unwrap()[0],
        older_path.canonicalize().unwrap()
    );
}

#[test]
fn project_save_status_and_identity_follow_the_baseline_across_views_and_dialogues() {
    fn render(state: &mut AppState) -> String {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(180, 40)).unwrap();
        terminal.draw(|frame| draw(frame, state)).unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Status Project");
    let mut app = WriterApp::create_project(&project_path, "Status Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.save_project().unwrap();
    state.insert('X');
    state.save_all_dirty_buffers().unwrap();
    assert!(!state.editor.has_dirty_manuscript_buffers());
    assert!(state.project_has_unsaved_changes());
    state.message = "Autosaved".into();
    let screen = render(&mut state);
    assert!(screen.contains("[UNSAVED]"), "{screen}");
    assert!(screen.contains("[AUTOSAVED]"), "{screen}");
    assert!(!screen.contains("[SAVED]"), "{screen}");
    for help in [false, true] {
        state.editor_preferences.contextual_help = help;
        for workspace in [Workspace::Editor, Workspace::Outline, Workspace::Cards] {
            state.switch_view_in_focused_window(workspace).unwrap();
            for modal in [false, true] {
                if modal {
                    state.request_close_project().unwrap();
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                    while state.pending_project_close_check.is_some()
                        && std::time::Instant::now() < deadline
                    {
                        state.poll_pending_project_close_check();
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    assert!(state.pending_project_close_check.is_none());
                    assert_eq!(state.mode, Some('X'));
                }
                let screen = render(&mut state);
                assert!(screen.contains("Project: Status Project"), "{screen}");
                assert!(
                    screen.contains(&project_path.display().to_string()),
                    "{screen}"
                );
                assert!(screen.contains("[UNSAVED]"), "{screen}");
                assert!(!screen.contains("[SAVED]"), "{screen}");
                if modal {
                    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
                }
            }
        }
    }
    state.save_project().unwrap();
    let screen = render(&mut state);
    assert!(screen.contains("[SAVED]"), "{screen}");
    assert!(!screen.contains("[UNSAVED]"), "{screen}");

    let attachment_directory = project_path.join("attachments");
    fs::create_dir_all(&attachment_directory).unwrap();
    fs::write(
        attachment_directory.join("cover.bin"),
        b"externally changed",
    )
    .unwrap();
    state
        .discard_project_changes_with_scratch(ScratchDiscardPolicy::Discard)
        .unwrap();
    let screen = render(&mut state);
    assert!(screen.contains("[FILES CHANGED]"), "{screen}");
    assert!(!screen.contains("[SAVED]"), "{screen}");
    state.save_project().unwrap();
    let screen = render(&mut state);
    assert!(screen.contains("[SAVED]"), "{screen}");
    assert!(!screen.contains("[FILES CHANGED]"), "{screen}");

    state
        .start_file_browser(FileBrowserPurpose::SaveProjectAs)
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = root.path().to_owned();
    browser.entries = file_browser_entries(root.path()).unwrap();
    let screen = render(&mut state);
    assert!(screen.contains("Save Project As"), "{screen}");
    assert!(screen.contains("Project: Status Project"), "{screen}");
    assert!(
        screen.contains(&project_path.display().to_string()),
        "{screen}"
    );
    assert!(screen.contains("[SAVED]"), "{screen}");
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    state.insert('S');
    assert!(!state.project_has_unsaved_changes());
    let screen = render(&mut state);
    assert!(screen.contains("[SAVED]"), "{screen}");
    assert!(screen.contains("buffers UNSAVED"), "{screen}");

    let assembly = state.app.create_assembly("Reading order").unwrap();
    state.app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = state.app.create_assembly_draft(assembly).unwrap();
    state.open_assembly_draft(draft.id).unwrap();
    state.save_project().unwrap();
    assert!(!state.project_has_unsaved_changes());
    state.insert('X');
    assert!(!state.app.project_has_unsaved_changes().unwrap());
    assert!(!state.editor.has_dirty_manuscript_buffers());
    assert!(state.project_has_unsaved_changes());
    assert!(render(&mut state).contains("[UNSAVED]"));
    state.project_persistence_failed = true;
    assert!(render(&mut state).contains("[SAVE FAILED]"));
}

#[test]
fn recent_project_confirmation_accepts_its_first_response_without_an_extra_escape() {
    for temporary in [false, true] {
        for response in [KeyCode::Esc, KeyCode::Char('s'), KeyCode::Char('d')] {
            let root = tempfile::tempdir().unwrap();
            let current_path = root.path().join("Current");
            let target_path = root.path().join("Target");
            let mut current = WriterApp::create_project(&current_path, "Current").unwrap();
            let chapter = current.create_chapter(None, "Chapter", 0).unwrap();
            let scene = current.create_scene(chapter, "Draft", 0).unwrap();
            let (_, hash) = current.load_scene_text(scene).unwrap();
            current
                .save_scene_text(scene, Some(&hash), "Original")
                .unwrap();
            drop(WriterApp::create_project(&target_path, "Target").unwrap());
            let history = root.path().join("recent-projects.json");
            remember_recent_project(&history, &target_path).unwrap();
            let mut state = AppState::new(current, default_bindings());
            disable_close_backup_for_unit_test(&mut state);
            state.recent_projects_path = Some(history);
            state.temporary_project = temporary;
            state.open_scene(scene).unwrap();
            state.save_project().unwrap();
            state.insert('X');
            state.open_recent_project_picker();
            handle(
                &mut state,
                KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            )
            .unwrap();
            assert!(state.recent_project_picker.is_none());
            assert_eq!(state.mode, Some('X'));
            assert_eq!(
                state.pending_project_open.as_deref(),
                Some(target_path.as_path())
            );
            handle(&mut state, KeyEvent::new(response, KeyModifiers::NONE)).unwrap();
            assert!(state.recent_project_picker.is_none());
            if response == KeyCode::Esc {
                assert_eq!(state.app.get_project().unwrap().title, "Current");
                assert_eq!(state.mode, None);
                assert!(state.pending_project_open.is_none());
                assert_eq!(state.focused_registered_buffer_text().unwrap(), "XOriginal");
            } else if temporary && response == KeyCode::Char('s') {
                assert_eq!(state.app.get_project().unwrap().title, "Current");
                assert_eq!(
                    state.file_browser.as_ref().unwrap().purpose,
                    FileBrowserPurpose::SaveProjectAs
                );
                assert_eq!(
                    state.pending_project_open.as_deref(),
                    Some(target_path.as_path())
                );
            } else {
                assert_eq!(state.app.get_project().unwrap().title, "Target");
                assert_eq!(state.mode, None);
                let reopened = WriterApp::open_project(&current_path).unwrap();
                assert_eq!(
                    reopened.load_scene_text(scene).unwrap().0,
                    if response == KeyCode::Char('s') {
                        "XOriginal"
                    } else {
                        "Original"
                    }
                );
            }
        }
    }
}

#[test]
fn failed_pending_project_open_keeps_the_current_project_after_save_or_discard() {
    for (temporary, response) in [(false, 's'), (false, 'd'), (true, 'd')] {
        let root = tempfile::tempdir().unwrap();
        let current_path = root.path().join("Current");
        let target_path = root.path().join("Target");
        let mut current = WriterApp::create_project(&current_path, "Current").unwrap();
        let chapter = current.create_chapter(None, "Chapter", 0).unwrap();
        let scene = current.create_scene(chapter, "Draft", 0).unwrap();
        let (_, hash) = current.load_scene_text(scene).unwrap();
        current
            .save_scene_text(scene, Some(&hash), "Original")
            .unwrap();
        drop(WriterApp::create_project(&target_path, "Target").unwrap());
        let mut state = AppState::new(current, default_bindings());
        disable_close_backup_for_unit_test(&mut state);
        state.open_scene(scene).unwrap();
        state.save_project().unwrap();
        if temporary {
            write_staged_project_marker(&current_path).unwrap();
            state.temporary_project = true;
        }
        state.insert('X');
        state.request_open_project(target_path.clone()).unwrap();
        fs::rename(&target_path, root.path().join("Unavailable")).unwrap();
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(response), KeyModifiers::NONE),
        )
        .unwrap();
        assert_eq!(state.app.get_project().unwrap().title, "Current");
        assert_eq!(state.app.project_root(), current_path.as_path());
        assert_eq!(state.temporary_project, temporary);
        assert_eq!(is_staged_project(&current_path), temporary);
        assert_eq!(
            state.app.load_scene_text(scene).unwrap().0,
            if response == 's' {
                "XOriginal"
            } else {
                "Original"
            }
        );
        assert!(
            state.message.contains("could not be opened"),
            "{}",
            state.message
        );
    }
}

#[test]
fn recent_project_picker_keeps_missing_entries_visible_without_switching() {
    let root = tempfile::tempdir().unwrap();
    let current = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let missing = root.path().join("Relocated Novel");
    let store_path = root.path().join("config/recent-projects.json");
    write_json_atomically(
        &store_path,
        &serde_json::to_value(RecentProjectsFile {
            version: 1,
            paths: vec![missing.clone()],
        })
        .unwrap(),
    )
    .unwrap();
    let mut state = AppState::new(current, default_bindings());
    state.recent_projects_path = Some(store_path);
    state.open_recent_project_picker();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(state.app.get_project().unwrap().title, "Current");
    assert!(state.recent_project_picker.is_some());
    assert!(state.message.contains("unavailable"));
}

#[test]
fn file_menu_opens_an_existing_project_by_path() {
    let current_root = tempfile::tempdir().unwrap();
    let target_root = tempfile::tempdir().unwrap();
    let target_path = target_root.path().join("A Project With Spaces");
    let target = WriterApp::create_project(&target_path, "Target Novel").unwrap();
    drop(target);
    let current =
        WriterApp::create_project(current_root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(current, default_bindings());
    disable_close_backup_for_unit_test(&mut state);

    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "File")
        .unwrap();
    state.menu = Some(MenuState {
        top: file_menu,
        selected: 0,
    });
    let open_project_index = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "file.open-project")
        .expect("Open Project should be a common File action");
    state.menu.as_mut().unwrap().selected = open_project_index;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.file_browser.is_some());
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.current_dir = target_root.path().to_owned();
        browser.entries = file_browser_entries(target_root.path()).unwrap();
        browser.selected = browser
            .entries
            .iter()
            .position(|entry| entry.0 == "A Project With Spaces")
            .unwrap();
    }
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.get_project().unwrap().title, "Target Novel");
    assert_eq!(state.app.project_root(), target_path);
    assert!(state.message.contains("Opened project"));
}

#[test]
fn cancelling_save_as_during_open_keeps_the_open_target_and_temporary_work() {
    let current_root = tempfile::tempdir().unwrap();
    let target_root = tempfile::tempdir().unwrap();
    let current =
        WriterApp::create_project(current_root.path().join("Current"), "Current").unwrap();
    let target_path = target_root.path().join("Target");
    drop(WriterApp::create_project(&target_path, "Target").unwrap());
    let mut state = AppState::new(current, default_bindings());
    state.temporary_project = true;
    state.request_open_project(target_path.clone()).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::SaveProjectAs
    );

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.get_project().unwrap().title, "Current");
    assert!(state.temporary_project);
    assert_eq!(state.mode, Some('X'));
    assert!(state.prompt.contains("Save Project and Open Selected"));
    assert_eq!(
        state.pending_project_open.as_deref(),
        Some(target_path.as_path())
    );
}

#[test]
fn close_project_safely_returns_to_start_and_preserves_the_closed_project() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript remains here.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.save_project().unwrap();
    let file = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    state.open_menu_category(file);
    let close_index = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "file.close-project")
        .unwrap();
    state.menu.as_mut().unwrap().selected = close_index;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    wait_for_project_close(&mut state);
    assert!(state.temporary_project);
    assert!(state.help_panel.is_some());
    assert!(state.message.contains("Project closed"));
    assert_eq!(
        state.app.get_project().unwrap().title,
        "Temporary Start Project"
    );
    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().scene.title, "Opening");
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The manuscript remains here."
    );
}

#[test]
fn close_project_cancel_and_discard_are_explicit_for_dirty_text() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved prose.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor.dirty);

    state
        .dispatch_registered_command_id("file.close-project")
        .unwrap();
    assert_eq!(state.mode, Some('X'));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.editor.dirty);
    assert_eq!(state.app.get_project().unwrap().title, "Novel");

    state
        .dispatch_registered_command_id("file.close-project")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();
    wait_for_project_close(&mut state);
    assert!(state.temporary_project);
    assert!(!state.editor.dirty);
    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "Saved prose.");
}

#[test]
fn close_project_saves_dirty_text_before_returning_to_start() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Before editing.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.open_scene(scene).unwrap();
    state.cursor = (0, state.editor[0].graphemes(true).count());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    state
        .dispatch_registered_command_id("file.close-project")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();

    wait_for_project_close(&mut state);
    assert!(state.temporary_project);
    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Before editing.!"
    );
}

#[test]
fn closing_temporary_project_saves_a_permanent_copy_before_returning_to_start() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Temporary"), "Temporary").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Keep this temporary draft.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.temporary_project = true;

    state
        .dispatch_registered_command_id("file.close-project")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    let destination = root.path().join("Saved Novel");
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.current_dir = root.path().to_owned();
        browser.entries = file_browser_entries(root.path()).unwrap();
        browser.name = "Saved Novel".into();
        browser.focus = 2;
    }
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    // Saving the temporary draft as a permanent copy changes the active
    // project to that copy. Its normal close-backup gate then starts before
    // returning to the temporary start project. Model the successful
    // backup-worker completion here; the production PTY separately covers
    // creation and verification of that backup.
    assert_eq!(state.app.project_root(), destination.as_path());
    assert_eq!(state.mode, Some('z'));
    assert!(state.prompt.contains("Verifying project backup"));
    state.complete_project_close_transition().unwrap();
    let close_deadline = Instant::now() + Duration::from_secs(10);
    while state.pending_close_start_screen.is_some() && Instant::now() < close_deadline {
        state.poll_pending_close_start_screen();
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        state.pending_close_start_screen.is_none(),
        "{}",
        state.message
    );
    assert!(state.temporary_project);
    assert!(state.file_browser.is_none(), "{}", state.message);
    let reopened = WriterApp::open_project(destination).unwrap();
    assert_eq!(reopened.get_project().unwrap().title, "Temporary");
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Keep this temporary draft."
    );
}

#[test]
fn project_close_start_screen_preparation_can_be_cancelled_without_switching_projects() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.complete_project_close_transition().unwrap();
    assert!(state.pending_close_start_screen.is_some());

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    assert!(state.pending_close_start_screen.is_none());
    assert_eq!(state.app.project_root(), project.as_path());
    assert!(state.message.contains("current project remains open"));
    assert!(!state.quit_requested);
}

#[test]
fn file_menu_creates_a_new_project_without_reusing_an_existing_directory() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "File")
        .unwrap();
    state.menu = Some(MenuState {
        top: file_menu,
        selected: 0,
    });
    assert_eq!(state.menu_commands()[0].id, "file.new-project");

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.file_browser.is_some());
    state.file_browser.as_mut().unwrap().name = "A New Project".into();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.get_project().unwrap().title, "A New Project");
    assert!(state.app.project_root().starts_with(staged_projects_root()));
    assert!(is_staged_project(state.app.project_root()));
    assert!(state.temporary_project);
    assert_eq!(
        state.app.get_project().unwrap().book_type,
        story_core::BookType::Fiction
    );
    assert_eq!(state.workspace, Workspace::Outline);
}

#[test]
fn ctrl_n_opens_the_registered_new_project_browser() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
    )
    .unwrap();

    assert!(state.file_browser.is_some());
}

#[test]
fn file_menu_new_project_mnemonic_and_shortcut_do_not_route_to_navigate() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();

    state.open_menu_category(file_menu);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.file_browser.is_some());
    assert!(state.menu.is_none());
    assert!(matches!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::NewProject
    ));

    state.file_browser = None;
    state.open_menu_category(file_menu);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.file_browser.is_some());
    assert!(state.menu.is_none());
    assert!(matches!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::NewProject
    ));
}

#[test]
fn command_palette_dispatches_new_project_through_the_same_browser() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.command_palette = Some(CommandPaletteState {
        query: "New Project".into(),
        selected: 0,
        recent_commands: Vec::new(),
        exclude_command_id: None,
        view_only: false,
        buffer_only: false,
        buffer_choices: Vec::new(),
    });

    handle_command_palette_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.command_palette.is_none());
    assert!(state.file_browser.is_some());
}

#[test]
fn new_project_does_not_overwrite_an_existing_directory() {
    let root = tempfile::tempdir().unwrap();
    let current = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let target_path = root.path().join("Existing");
    drop(WriterApp::create_project(&target_path, "Keep Existing").unwrap());
    let mut state = AppState::new(current, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.name = "Existing".into();
        browser.new_project_book_type = Some(story_core::BookType::Fiction);
        browser.focus = 5;
    }
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.get_project().unwrap().title, "Existing");
    assert!(state.app.project_root().starts_with(staged_projects_root()));
    assert_ne!(state.app.project_root(), target_path);
    assert_eq!(
        WriterApp::open_project(&target_path)
            .unwrap()
            .get_project()
            .unwrap()
            .title,
        "Keep Existing"
    );
}

#[test]
fn git_recovery_command_restores_archived_scene_as_new_and_is_registered() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let chapter = state.app.create_chapter(None, "Chapter", 0).unwrap();
    let original = state.app.create_scene(chapter, "Missing", 0).unwrap();
    let (_, hash) = state.app.load_scene_text(original).unwrap();
    state
        .app
        .save_scene_text(original, Some(&hash), "Recovered prose.")
        .unwrap();
    let commit = state.app.git_snapshot("Before archive").unwrap().unwrap();
    state.app.archive_scene(original).unwrap();
    assert!(
        command_registry()
            .iter()
            .any(|command| command.id == "git.restore-deleted-scene" && command.category == "File")
    );
    state
        .execute_legacy_palette_command(&format!(
            "git-restore-scene-new {commit} {original} {chapter} 0"
        ))
        .unwrap();
    let active = state.app.list_scenes(false).unwrap();
    assert_eq!(active.len(), 1);
    assert_ne!(active[0].scene.id, original);
    assert_eq!(
        state.app.load_scene_text(active[0].scene.id).unwrap().0,
        "Recovered prose."
    );
    assert!(
        state
            .message
            .contains("review its character, plot and event relationships")
    );
}

#[test]
fn git_archived_scene_restore_command_reuses_original_identity() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let chapter = state.app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "Original prose.")
        .unwrap();
    let commit = state.app.git_snapshot("Before archive").unwrap().unwrap();
    state.app.archive_scene(scene).unwrap();
    assert!(command_registry().iter().any(|command| {
        command.id == "git.restore-archived-scene" && command.category == "File"
    }));

    state
        .execute_legacy_palette_command(&format!("git-restore-scene-archived {commit} {scene}"))
        .unwrap();

    let active = state.app.list_scenes(false).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].scene.id, scene);
    assert_eq!(active[0].chapter_id, Some(chapter));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Original prose."
    );
}

#[test]
fn full_project_restore_requires_preview_and_confirmation_command() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let chapter = state.app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "Original prose.")
        .unwrap();
    let commit = state.app.git_snapshot("First draft").unwrap().unwrap();
    let later_scene = state.app.create_scene(chapter, "Later", 1).unwrap();
    state.app.git_snapshot("Second draft").unwrap().unwrap();
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let later_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(later_pane));
    state.open_scene(later_scene).unwrap();
    let unrelated_buffer_id = "scratch-buffer:904";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);

    assert!(
        command_registry()
            .iter()
            .any(|command| { command.id == "git.restore-preview" && command.category == "File" })
    );
    assert!(
        command_registry()
            .iter()
            .any(|command| { command.id == "git.restore-project" && command.category == "File" })
    );
    assert!(
        state
            .execute_legacy_palette_command(&format!("git-restore-project {commit} --confirm"))
            .is_err()
    );
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 2);
    state
        .execute_legacy_palette_command(&format!("git-restore-preview {commit}"))
        .unwrap();
    assert!(state.message.to_ascii_lowercase().contains("preview"));
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 2);

    assert!(
        state
            .execute_legacy_palette_command(&format!("git-restore-project {commit}"))
            .is_err()
    );
    state
        .execute_legacy_palette_command(&format!("git-restore-project {commit} --confirm"))
        .unwrap();
    let active = state.app.list_scenes(false).unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].scene.id, scene);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Original prose."
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "Original prose."
    );
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .source_key
            .starts_with("scratch-buffer:")
    );
}

#[test]
fn removing_a_series_book_keeps_project_and_can_be_restored_from_file_menu() {
    let root = tempfile::tempdir().unwrap();
    let initial = WriterApp::create_project(root.path().join("Initial"), "Initial").unwrap();
    let mut state = AppState::new(initial, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    let series_root = root.path().join("Series");
    state
        .execute_legacy_palette_command(&format!(
            "series-create {} | Example Series",
            series_root.display()
        ))
        .unwrap();
    state
        .execute_legacy_palette_command("series-new-book Book-One | Book One")
        .unwrap();
    let book_path = series_root.join("Book-One");
    let project_id = state.app.get_project().unwrap().id;
    let chapter = state.app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "The opening remains safe.")
        .unwrap();
    let active = story_series::SeriesStore::open(&series_root)
        .unwrap()
        .list_books()
        .unwrap();
    assert_eq!(active.len(), 1);

    state.selected_series_root = Some(series_root.clone());
    state.workspace = Workspace::Series;
    state.selected = 0;
    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    state.menu = Some(MenuState {
        top: file_menu,
        selected: 0,
    });
    let file_actions = state
        .menu_visible_entries()
        .into_iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(file_actions.contains(&"series.remove-selected-book"));
    assert!(file_actions.contains(&"series.removed-books"));
    assert!(!file_actions.contains(&"series.restore-selected-book"));
    state.menu = None;
    state
        .execute_legacy_palette_command("series-remove-selected-book")
        .unwrap();
    assert!(state.pending_series_book_removal.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let series = story_series::SeriesStore::open(&series_root).unwrap();
    assert!(series.list_books().unwrap().is_empty());
    assert_eq!(series.list_removed_books().unwrap().len(), 1);
    assert!(book_path.is_dir());
    let reopened = WriterApp::open_project(&book_path).unwrap();
    assert_eq!(reopened.get_project().unwrap().id, project_id);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The opening remains safe."
    );
    assert!(workspace_items(&state)[0].contains("project retained"));
    state.menu = Some(MenuState {
        top: file_menu,
        selected: 0,
    });
    let removed_file_actions = state
        .menu_visible_entries()
        .into_iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(!removed_file_actions.contains(&"series.remove-selected-book"));
    assert!(removed_file_actions.contains(&"series.restore-selected-book"));
    state.menu = None;

    state
        .execute_legacy_palette_command("series-restore-selected-book")
        .unwrap();
    let series = story_series::SeriesStore::open(&series_root).unwrap();
    assert_eq!(series.list_books().unwrap()[0].project_id, project_id);
    assert!(series.list_removed_books().unwrap().is_empty());
    assert_eq!(series.list_books().unwrap()[0].position, 0);
}

#[test]
fn cancelling_series_menu_form_does_not_create_any_project_files() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Initial"), "Initial").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let series_path = root.path().join("Cancelled Series");
    select_series_menu_action(&mut state, "series.create").unwrap();
    for character in series_path.to_string_lossy().chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.series_form.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.series_form.is_none());
    assert!(!series_path.exists());
}

#[test]
fn creating_series_book_saves_registered_documents_before_side_effects() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Book One");
    let series_root = root.path().join("Series");
    let series = story_series::SeriesStore::create(&series_root, "Series").unwrap();
    let mut app = WriterApp::create_project(&project_path, "Book One").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved prose.")
        .unwrap();
    let saved_hash = app.load_scene_text(scene).unwrap().1;
    let project_id = app.get_project().unwrap().id;
    let mut state = AppState::new(app, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.selected_series_root = Some(series.root().to_owned());
    state.set_focused_scene_identity(scene);

    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer(scene_buffer.clone(), vec!["Edited prose.".into()]);
    {
        let buffer = state.editor.get_buffer_mut(&scene_buffer).unwrap();
        buffer.saved_hash = saved_hash;
        buffer.dirty = true;
    }
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unattached", vec!["Temporary text.".into()]);
    state
        .editor
        .get_buffer_mut("scratch-buffer:unattached")
        .unwrap()
        .dirty = true;
    state.editor.activate("scratch-buffer:unattached");

    state.create_series_book("Book Two", "Book Two").unwrap();
    assert!(series_root.join("Book Two").exists());
    assert_eq!(state.app.get_project().unwrap().id, project_id);
    assert_eq!(state.mode, Some('X'));
    assert_eq!(
        WriterApp::open_project(&project_path)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        "Edited prose."
    );
    let scratch = state
        .editor
        .get_buffer("scratch-buffer:unattached")
        .unwrap();
    assert!(scratch.dirty);
    assert_eq!(scratch.join("\n"), "Temporary text.");

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.app.project_root(), series_root.join("Book Two"));
    let mut original = AppState::new(
        WriterApp::open_project(project_path).unwrap(),
        default_bindings(),
    );
    original.restore_session().unwrap();
    assert!(
        original
            .editor
            .get_buffer("scratch-buffer:unattached")
            .unwrap()
            .dirty
    );
}

#[test]
fn per_user_keymap_is_overridden_by_project_and_invalid_config_does_not_block_startup() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let user_path = root.path().join("config/writers-ide/keybindings.toml");
    fs::create_dir_all(user_path.parent().unwrap()).unwrap();
    fs::write(
        &user_path,
        r#"[commands]
"Ctrl+Alt+A" = "view.analytics"
"Ctrl+Alt+B" = "view.outline"
"Alt+F" = "menu.file"
"#,
    )
    .unwrap();
    let project_path = project.project_root().join(".writers-ide/keybindings.toml");
    fs::write(
        &project_path,
        r#"[commands]
"Ctrl+Alt+A" = "view.timeline"
"#,
    )
    .unwrap();
    let effective = load_command_bindings_from(&user_path, project.project_root()).unwrap();
    assert_eq!(effective.len(), 3);
    assert!(
        effective
            .iter()
            .any(|(key, id)| key.code == KeyCode::Char('a') && id == "view.timeline")
    );
    assert!(
        effective
            .iter()
            .any(|(key, id)| key.code == KeyCode::Char('b') && id == "view.outline")
    );
    assert!(effective.iter().any(|(key, id)| {
        key.code == KeyCode::Char('f') && key.modifiers == KeyModifiers::ALT && id == "menu.file"
    }));

    fs::write(&user_path, "[unknown]\nvalue = true\n").unwrap();
    let (fallback, warning) =
        load_command_bindings_or_default_from(&user_path, project.project_root());
    assert!(fallback.is_empty());
    assert!(warning.unwrap().contains("ignored"));
    let (function_fallback, warning) =
        load_bindings_or_default_from(&user_path, project.project_root());
    assert_eq!(function_fallback, default_bindings());
    assert!(warning.is_some());
}

#[test]
fn context_sequences_dispatch_and_project_scope_overrides_user_scope() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let user_path = root.path().join("config/writers-ide/keybindings.toml");
    fs::create_dir_all(user_path.parent().unwrap()).unwrap();
    fs::write(
            &user_path,
            "[contexts.editor]\n\"Ctrl+X Ctrl+T\" = \"view.analytics\"\n[contexts.navigation]\n\"Ctrl+X Ctrl+T\" = \"view.outline\"\n",
        )
        .unwrap();
    let project_path = project.project_root().join(".writers-ide/keybindings.toml");
    fs::write(
        &project_path,
        "[contexts.editor]\n\"Ctrl+X Ctrl+T\" = \"view.timeline\"\n",
    )
    .unwrap();
    let effective = load_context_command_bindings_from(&user_path, project.project_root()).unwrap();
    assert_eq!(effective.len(), 2);
    assert!(
        effective.iter().any(|binding| {
            binding.context == "editor" && binding.command_id == "view.timeline"
        })
    );
    assert!(effective.iter().any(|binding| {
        binding.context == "navigation" && binding.command_id == "view.outline"
    }));

    let mut state = AppState::new(project, default_bindings());
    state.context_command_bindings = effective;
    state.workspace = Workspace::Editor;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.pending_command_sequence.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('t'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Timeline);
    assert!(state.pending_command_sequence.is_none());
}

#[test]
fn keybinding_manager_discloses_menu_routes_separately_from_direct_bindings() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let state = AppState::new(project, default_bindings());
    let compile = command_by_id("compile.format").unwrap();
    assert_eq!(
        command_menu_route(&state, compile).as_deref(),
        Some("Menu route: Publish · Alt+P, e")
    );
    let show_source = command_by_id("view.rendered-markdown").unwrap();
    assert_eq!(
        command_menu_route(&state, show_source).as_deref(),
        Some("Menu route: View · Alt+V, s")
    );
    let compile_configuration = command_by_id("compile.configuration").unwrap();
    assert_eq!(
        command_menu_route(&state, compile_configuration).as_deref(),
        Some("Menu route: Publish · Alt+P, select with arrows, then Enter")
    );
    let analytics = command_by_id("view.analytics").unwrap();
    assert_eq!(
        command_menu_route(&state, analytics).as_deref(),
        Some("Menu routes: Navigate · Alt+N, a / Analysis · Alt+Y, a")
    );
}

#[test]
fn project_keybinding_commands_validate_persist_and_reload_immediately() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .execute_legacy_palette_command("keybinding-set Ctrl+Alt+K view.analytics")
        .unwrap();
    assert_eq!(state.command_bindings.len(), 1);
    handle(
        &mut state,
        KeyEvent::new(
            KeyCode::Char('k'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);
    state
        .execute_legacy_palette_command("keybinding-set Ctrl+/ view.editor")
        .unwrap();
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("menu.main").unwrap()),
        vec!["Alt+M", "F10"]
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert!(state.menu.is_none());
    state
        .execute_legacy_palette_command("keybinding-remove Ctrl+/")
        .unwrap();
    state
        .execute_legacy_palette_command("keybinding-set Ctrl+Alt+J compile.selected")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(
            KeyCode::Char('j'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ),
    )
    .unwrap();
    assert_eq!(state.mode, Some(':'));
    assert_eq!(state.prompt, "process-only ");
    state
        .execute_legacy_palette_command("keybinding-remove Ctrl+Alt+J")
        .unwrap();
    state
        .execute_legacy_palette_command("keybinding-remove Ctrl+Alt+K")
        .unwrap();
    assert!(state.command_bindings.is_empty());
    let config: KeymapFile = toml::from_str(
        &fs::read_to_string(
            state
                .app
                .project_root()
                .join(".writers-ide/keybindings.toml"),
        )
        .unwrap(),
    )
    .unwrap();
    assert!(config.commands.is_empty());
}

#[test]
fn terminal_can_toggle_automatic_exit_snapshots_through_registry_command() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("git-auto-snapshot-exit on")
        .unwrap();
    assert!(state.app.git_auto_snapshot_on_exit().unwrap().is_some());
    state
        .execute_legacy_palette_command("git-auto-snapshot-exit off")
        .unwrap();
    assert!(state.app.git_auto_snapshot_on_exit().unwrap().is_none());
}

#[test]
fn project_lifecycle_commands_do_not_add_a_synchronous_history_write() {
    let root = tempfile::tempdir().unwrap();
    let project_root = root.path().join("Novel");
    let app = WriterApp::create_project(&project_root, "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.record_recent_command("view.timeline");
    let original = load_command_history(&project_root).unwrap();
    assert_eq!(original, ["view.timeline"]);

    for command in [
        "file.open-project",
        "file.close-project",
        "file.save",
        "file.save-as",
        "file.backup-archive",
        "file.restore-backup",
        "file.quit",
    ] {
        state.record_recent_command(command);
        assert_eq!(
            load_command_history(&project_root).unwrap(),
            original,
            "{command} must not trigger a secondary synchronous history write"
        );
    }
}

#[test]
fn terminal_saves_project_structure_as_a_new_portable_template() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Private title").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "PRIVATE MANUSCRIPT TEXT")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    let output = root.path().join("novel-template.toml");
    state
        .execute_legacy_palette_command(&format!(
            "project-template-save novel {}",
            output.display()
        ))
        .unwrap();
    let source = fs::read_to_string(&output).unwrap();
    let template: story_core::ProjectTemplate = toml::from_str(&source).unwrap();
    assert_eq!(template.id, "novel");
    assert_eq!(template.name, "novel");
    assert_eq!(template.nodes.len(), 1);
    assert_eq!(template.scenes.len(), 1);
    assert!(!source.contains("PRIVATE MANUSCRIPT TEXT"));
    assert!(!source.contains("Private title"));
    assert!(state.message.contains("excluded"));
    assert!(
        state
            .execute_legacy_palette_command(&format!(
                "project-template-save novel {}",
                output.display()
            ))
            .is_err()
    );
}

#[test]
fn terminal_timed_challenge_records_session_and_never_deletes_steady_prose() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let (_, original_hash) = project.load_scene_text(scene).unwrap();
    project
        .save_scene_text(scene, Some(&original_hash), "existing manuscript prose")
        .unwrap();
    let today = time::OffsetDateTime::now_utc().date();
    project
        .create_writing_goal(&story_storage::NewWritingGoal {
            title: "Challenge ledger".into(),
            scope_scene_id: Some(scene),
            start_date: format!(
                "{:04}-{:02}-{:02}",
                today.year(),
                u8::from(today.month()),
                today.day()
            ),
            end_date: format!(
                "{:04}-{:02}-{:02}",
                today.year(),
                u8::from(today.month()),
                today.day()
            ),
            target_words: 100,
            baseline_words: 0,
            time_zone: "UTC".into(),
            word_count_policy: "unicode-word-boundaries".into(),
            success_metric: "raw".into(),
        })
        .unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let challenge_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(challenge_pane));
    state.open_scene(scene).unwrap();
    let scene_buffer_id = format!("scene:{scene}");
    let original_buffer = state.editor.get_buffer(&scene_buffer_id).unwrap().clone();
    if let Some(pane) = state.pane_states.get_mut(state.focused_pane_id()) {
        pane.insertion_format = pane_registry::InlineFormatState {
            armed: true,
            italic: true,
            ..pane_registry::InlineFormatState::default()
        };
    }
    state.prompt = format!("challenge-start 10 60 steady scene={scene}");
    state.command().unwrap();
    assert_eq!(state.active_challenge.as_ref().unwrap().mode, "steady");
    let challenge_buffer_id = state.active_challenge.as_ref().unwrap().buffer_id.clone();
    assert_eq!(
        state.focused_registered_buffer_identity(),
        Some(challenge_buffer_id.as_str())
    );
    assert_eq!(active_insertion_format_label(&state), None);
    assert_eq!(
        state.count_words_for_project("<em>styled</em> plain alpha beta gamma delta"),
        6,
        "challenge word counts ignore semantic formatting tags"
    );
    assert!(state.renders_manuscript_markdown());
    state.editor[0] = "<em>challenge formatting</em>".into();
    let (challenge_source, challenge_projection) = state
        .editor
        .render_data(&challenge_buffer_id, state.renders_manuscript_markdown())
        .unwrap();
    assert_eq!(challenge_source.as_ref(), "<em>challenge formatting</em>");
    assert_eq!(challenge_projection.unwrap().text, "challenge formatting");
    let mut challenge_terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    challenge_terminal
        .draw(|frame| draw(frame, &mut state))
        .unwrap();
    let challenge_cells = challenge_terminal.backend().buffer().content();
    let challenge_screen = challenge_cells
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(challenge_screen.contains("challenge formatting"));
    assert!(!challenge_screen.contains("<em>") && !challenge_screen.contains("</em>"));
    assert!(
        challenge_cells
            .iter()
            .any(|cell| { cell.symbol() == "c" && cell.modifier.contains(Modifier::ITALIC) })
    );
    assert_eq!(
        state.editor.get_buffer(&scene_buffer_id).unwrap().lines(),
        original_buffer.lines()
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer_id)
            .unwrap()
            .saved_hash,
        original_buffer.saved_hash
    );
    state.save_session().unwrap();
    let session: SessionSnapshot =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert_eq!(
        session
            .pane_view_states
            .iter()
            .find(|pane| pane.pane_id == challenge_pane)
            .unwrap()
            .source_key,
        scene_buffer_id
    );
    assert!(!state.focus_manual_pane(1));
    assert!(state.close_focused_window().is_err());
    assert_eq!(state.focused_pane_id(), challenge_pane);
    state.editor[0] = "three four".into();
    state.prompt = "challenge-finish".into();
    state.command().unwrap();
    assert_eq!(
        active_insertion_format_label(&state).as_deref(),
        Some("[I]")
    );
    assert_eq!(state.editor[0], "existing manuscript prose");
    assert!(state.editor.get_buffer(&challenge_buffer_id).is_none());
    let restored_buffer = state.editor.get_buffer(&scene_buffer_id).unwrap();
    assert_eq!(restored_buffer.lines(), original_buffer.lines());
    assert_eq!(restored_buffer.saved_hash, original_buffer.saved_hash);
    assert_eq!(restored_buffer.dirty, original_buffer.dirty);
    assert_eq!(
        restored_buffer.undo_stack.len(),
        original_buffer.undo_stack.len()
    );
    assert_eq!(state.focused_pane_id(), challenge_pane);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "existing manuscript prose"
    );
    let challenges = state.app.list_writing_challenges().unwrap();
    assert_eq!(challenges[0].words_written, Some(2));
    assert_eq!(challenges[0].status, "abandoned");
    assert_eq!(challenges[0].outcome, "quit");
    let goal = state.app.list_writing_goals(false).unwrap().remove(0);
    let ledger = state.app.list_writing_goal_events(&goal.id).unwrap();
    assert_eq!(ledger.len(), 1);
    assert_eq!(ledger[0].origin, "write-or-die");
    assert_eq!(ledger[0].raw_delta, 2);
    assert_eq!(ledger[0].real_delta, 0);
    let draft_id = &challenges[0].id;
    let recovery_notice = list_challenge_drafts(state.app.project_root(), |_| {
        state.app.get_project().unwrap().word_count_policy
    })
    .unwrap();
    assert!(recovery_notice.contains("Tools → Review Challenge Drafts"));
    assert!(!recovery_notice.contains(draft_id));
    state.prompt = format!("challenge-save-new {draft_id} {chapter} Challenge draft");
    state.command().unwrap();
    let saved_id = state
        .scenes
        .iter()
        .find(|(_, title, _, _)| title == "Challenge draft")
        .unwrap()
        .0;
    assert_eq!(state.app.load_scene_text(saved_id).unwrap().0, "three four");
}

#[test]
fn isolated_challenge_draft_is_recoverable_after_project_reopen() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Book");
    let mut project = WriterApp::create_project(&project_path, "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Korean", 0).unwrap();
    let mut metadata = project.get_scene(scene).unwrap().scene;
    metadata.word_count_policy = Some(story_core::WordCountPolicy::UnspacedScriptGraphemes);
    project.update_scene_metadata(&metadata).unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.prompt = format!("challenge-start 100 600 pressure scene={scene}");
    state.command().unwrap();
    state.editor.replace_active(vec!["한국어".into()]);
    state.persist_challenge_draft().unwrap();
    let challenge_id = state.active_challenge.as_ref().unwrap().id.clone();
    drop(state);

    let mut reopened = WriterApp::open_project(&project_path).unwrap();
    reopened.recover_interrupted_writing_challenges().unwrap();
    let recovered = read_challenge_draft(reopened.project_root(), &challenge_id).unwrap();
    assert_eq!(recovered.text, "한국어");
    let interrupted = reopened
        .list_writing_challenges()
        .unwrap()
        .into_iter()
        .find(|challenge| challenge.id == challenge_id)
        .unwrap();
    assert_eq!(interrupted.status, "abandoned");
    assert_eq!(interrupted.outcome, "quit");
    let notice = list_challenge_drafts(reopened.project_root(), |scene_id| {
        scene_id
            .and_then(|scene| reopened.get_scene(scene).ok())
            .map(|record| {
                record
                    .scene
                    .effective_word_count_policy(&reopened.get_project().unwrap())
            })
            .unwrap_or_else(|| reopened.get_project().unwrap().word_count_policy)
    })
    .unwrap();
    assert!(notice.contains("3 words"));
    assert!(notice.contains("Tools → Review Challenge Drafts"));
    assert!(!notice.contains(&challenge_id));
}

#[test]
fn challenge_success_is_recorded_and_early_quit_offers_save_or_discard() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.prompt = "challenge-start 2 600 pressure".into();
    state.command().unwrap();
    state.editor[0] = "two words".into();
    state.prompt = "challenge-finish".into();
    state.command().unwrap();
    let completed = state.app.list_writing_challenges().unwrap();
    assert_eq!(completed[0].outcome, "success");
    assert!(state.message.contains("Success: 2/2 words"));
    state.prompt = format!("challenge-discard {}", completed[0].id);
    state.command().unwrap();

    state.prompt = "challenge-start 100 600 kamikaze".into();
    state.command().unwrap();
    let quit_id = state.active_challenge.as_ref().unwrap().id.clone();
    let quit = handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(!quit);
    assert_eq!(state.mode, Some('c'));
    assert!(state.prompt.contains("Discard and quit"));
    let quit = handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(quit);
    let quit_record = state
        .app
        .list_writing_challenges()
        .unwrap()
        .into_iter()
        .find(|challenge| challenge.id == quit_id);
    assert!(
        quit_record.is_none(),
        "project Discard must restore the saved challenge state"
    );
    assert_eq!(
        list_challenge_drafts(state.app.project_root(), |_| state
            .app
            .get_project()
            .unwrap()
            .word_count_policy,)
        .unwrap(),
        "No recoverable challenge drafts"
    );

    state.prompt = "challenge-start 100 600 pressure".into();
    state.command().unwrap();
    state.editor[0] = "save this draft".into();
    let quit_id = state.active_challenge.as_ref().unwrap().id.clone();
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        )
        .unwrap()
    );
    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
        )
        .unwrap()
    );
    assert_eq!(
        read_challenge_draft(state.app.project_root(), &quit_id)
            .unwrap()
            .text,
        "save this draft"
    );
}

#[test]
fn user_snippets_round_trip_and_project_names_take_precedence() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("config/writers-ide/snippets.toml");
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.user_snippets_path = path.clone();
    state
        .execute_legacy_palette_command("snippet-user-set greeting Personal: ${name}!${cursor}")
        .unwrap();
    state
        .execute_legacy_palette_command("snippet-user-set signature Yours,\nA. Writer")
        .unwrap();
    assert_eq!(
        load_user_snippets_file(&path).unwrap()["signature"],
        "Yours,\nA. Writer"
    );

    state
        .execute_legacy_palette_command("snippet greeting Project: ${name}!${cursor}")
        .unwrap();
    state.open_scene(scene).unwrap();
    state
        .execute_legacy_palette_command("snippet-list")
        .unwrap();
    assert!(state.message.contains("greeting [project]"));
    assert!(state.message.contains("signature [personal]"));

    state
        .execute_legacy_palette_command("snippet-insert greeting name=Hana")
        .unwrap();
    assert_eq!(state.editor.join("\n"), "Project: Hana!");
    assert_eq!(state.cursor, (0, "Project: Hana!".graphemes(true).count()));
    state.undo_edit();
    state
        .execute_legacy_palette_command("snippet-user-insert greeting name=Hana")
        .unwrap();
    assert_eq!(state.editor.join("\n"), "Personal: Hana!");
    assert!(state.message.contains("personal snippet"));

    state
        .execute_legacy_palette_command("snippet-user-remove signature")
        .unwrap();
    assert!(
        !load_user_snippets_file(&path)
            .unwrap()
            .contains_key("signature")
    );
    let mut invalid = BTreeMap::new();
    invalid.insert("bad name".into(), "text".into());
    assert!(validate_user_snippets(&invalid).is_err());
}

#[test]
fn personal_text_expansion_toml_is_portable_and_project_mappings_win() {
    let directory = tempfile::tempdir().unwrap();
    let user_path = directory
        .path()
        .join("config/writers-ide/text-expansion.toml");
    let project_path = directory
        .path()
        .join("project/.writers-ide/text-expansion.toml");
    let mut user = TextExpansionConfig::default();
    user.mappings
        .insert("%DWAP%".into(), "personal value".into());
    user.mappings
        .insert("%USER%".into(), "personal-only value".into());
    save_text_expansion_file(&user_path, &user).unwrap();
    let loaded_user = load_text_expansion_file(&user_path).unwrap();

    let mut project = TextExpansionConfig::default();
    project
        .mappings
        .insert("%DWAP%".into(), "project value".into());
    project
        .mappings
        .insert("%PROJECT%".into(), "project-only value".into());
    save_text_expansion_file(&project_path, &project).unwrap();
    let loaded_project = load_text_expansion_file(&project_path).unwrap();

    let effective = merge_text_expansion_mappings(&loaded_user, &loaded_project);
    assert_eq!(effective["%DWAP%"], "project value");
    assert_eq!(effective["%USER%"], "personal-only value");
    assert_eq!(effective["%PROJECT%"], "project-only value");
    assert_eq!(load_text_expansion_file(&user_path).unwrap(), loaded_user);
}

#[test]
fn temporary_marks_navigate_during_session_but_do_not_persist() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Marks"), "Marks").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Road before the bridge.\nNext line.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.refresh().unwrap();
    let first_buffer_id = format!("scene:{first}");
    let first_buffer = state.editor.get_buffer_mut(&first_buffer_id).unwrap();
    first_buffer.replace_lines(vec![
        "Road before the bridge.".into(),
        "UNSAVED Next line.".into(),
    ]);
    first_buffer.dirty = true;
    state.cursor = (0, 0);
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state
        .execute_legacy_palette_command("mark-set bridge")
        .unwrap();
    assert!(state.message.contains("temporary"));
    assert_eq!(state.ephemeral_marks.len(), 1);
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);

    state.open_scene(second).unwrap();
    state
        .execute_legacy_palette_command("mark-jump bridge")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.cursor, (0, 0));
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);
    assert_eq!(
        state.editor.get_buffer(&first_buffer_id).unwrap().lines(),
        ["Road before the bridge.", "UNSAVED Next line."]
    );
    assert_eq!(
        state.app.load_scene_text(first).unwrap().0,
        "Road before the bridge.\nNext line."
    );
    state.execute_legacy_palette_command("mark-list").unwrap();
    assert!(state.message.contains("bridge"));
    state
        .execute_legacy_palette_command("mark-clear bridge")
        .unwrap();
    assert!(state.ephemeral_marks.is_empty());

    state
        .execute_legacy_palette_command("mark-set bridge")
        .unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    assert!(reopened.ephemeral_marks.is_empty());
    assert!(
        reopened
            .execute_legacy_palette_command("mark-jump bridge")
            .is_err()
    );
}

#[test]
fn project_editor_preferences_apply_line_endings_and_tab_indentation() {
    let root = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(root.path().join("Preferences"), "Preferences").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("editor-preferences line-ending crlf")
        .unwrap();
    state
        .execute_legacy_palette_command("editor-preferences indentation spaces")
        .unwrap();
    state
        .execute_legacy_palette_command("editor-preferences indent-width 2")
        .unwrap();
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["first".into(), "second".into()]);
    state.editor.dirty = true;
    state.save().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "first\r\nsecond"
    );
    state.editor.replace_active(vec![String::new()]);
    state.cursor = (0, 0);
    state.insert('\t');
    assert_eq!(state.editor, ["  "]);
    let reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    assert_eq!(reopened.editor_preferences.line_ending, "crlf");
    assert_eq!(reopened.editor_preferences.indentation, "spaces");
    assert_eq!(reopened.editor_preferences.indent_width, 2);
}

#[test]
fn project_date_time_preferences_validate_preview_and_survive_reopen() {
    let root = tempfile::tempdir().unwrap();
    let project =
        WriterApp::create_project(root.path().join("Date Format"), "Date Format").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .execute_legacy_palette_command("editor-preferences date-format custom")
        .unwrap();
    state
        .execute_legacy_palette_command("editor-preferences custom-date-format d MMM yy")
        .unwrap();
    state
        .execute_legacy_palette_command("editor-preferences time-format 12-hour")
        .unwrap();
    state
        .execute_legacy_palette_command("editor-preferences time-zone utc")
        .unwrap();
    assert!(
        state
            .execute_legacy_palette_command("editor-preferences show")
            .is_ok()
    );
    assert!(state.message.contains("preview="));
    assert!(
        state
            .execute_legacy_palette_command("editor-preferences custom-date-format dd/QQ/yyyy")
            .is_err()
    );

    let reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    assert_eq!(reopened.editor_preferences.date_format, "custom");
    assert_eq!(reopened.editor_preferences.custom_date_format, "d MMM yy");
    assert_eq!(reopened.editor_preferences.time_format, "12-hour");
    assert_eq!(reopened.editor_preferences.time_zone, "utc");
}

#[test]
fn project_word_count_policy_command_updates_counting_convention() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Language"), "Language").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("project-word-count-policy script-graphemes")
        .unwrap();
    assert_eq!(
        state.app.get_project().unwrap().word_count_policy,
        story_core::WordCountPolicy::UnspacedScriptGraphemes
    );
    assert!(state.message.contains("script-graphemes"));
}

#[test]
fn restored_scene_preserves_trailing_blank_lines_when_edited() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "text\n\n").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.save_session().unwrap();
    drop(state);

    let mut state = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    state.restore_session().unwrap();
    assert_eq!(
        state.focused_registered_buffer_text().as_deref(),
        Some("text\n\n")
    );
    state.cursor = (0, 0);
    state.insert_text_at_cursor("new ").unwrap();
    state.save().unwrap();
    drop(state);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "new text\n\n");
}

#[test]
fn writing_session_counts_unsaved_nonfiction_prose() {
    for with_scene in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project_with_type(
            root.path().join("Book"),
            "Book",
            story_core::BookType::Nonfiction,
        )
        .unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        if with_scene {
            let scene = app.create_scene(chapter, "Scene", 0).unwrap();
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), "one saved scene")
                .unwrap();
        }
        let unit = app
            .create_content_unit(
                story_core::ContentUnitKind::ChapterBody,
                "Prose",
                Some(chapter),
                0,
                None,
            )
            .unwrap();
        let (_, hash) = app.load_content_unit_text(unit).unwrap();
        app.save_content_unit_text(unit, Some(&hash), "first draft")
            .unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.open_content_unit(unit).unwrap();
        state
            .execute_legacy_palette_command("writing-stats on")
            .unwrap();
        state.cursor = (0, 0);
        state.insert_text_at_cursor("new words ").unwrap();
        state
            .execute_legacy_palette_command("writing-stats off")
            .unwrap();
        let sessions = state.app.list_writing_sessions().unwrap();
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].scene_id, None);
        let initial = if with_scene { 5 } else { 2 };
        assert_eq!(sessions[0].start_words, initial);
        assert_eq!(sessions[0].end_words, Some(initial + 2));
        assert_eq!(sessions[0].words_delta, Some(2));
        assert_eq!(
            state.app.load_content_unit_text(unit).unwrap().0,
            "first draft"
        );
    }
}

#[test]
fn writing_session_remains_active_when_final_word_count_fails() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.scenes = vec![(scene, "Scene".into(), SceneStatus::Idea, 0)];
    state
        .execute_legacy_palette_command("writing-stats on")
        .unwrap();
    let path = fs::read_dir(project.join("manuscript"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let bytes = fs::read(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert!(
        state
            .execute_legacy_palette_command("writing-stats off")
            .is_err()
    );
    assert!(state.writing_session.is_some());
    assert!(state.writing_stats_enabled);
    fs::write(path, bytes).unwrap();
    state
        .execute_legacy_palette_command("writing-stats off")
        .unwrap();
    assert!(state.writing_session.is_none());
    assert!(!state.writing_stats_enabled);
    assert_eq!(
        state.app.list_writing_sessions().unwrap()[0].status,
        "completed"
    );
}

#[test]
fn coverage_rules_are_project_local_persistent_and_read_only() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    let character_id = story_core::CharacterId::new().to_string();
    state.prompt = format!("coverage-add protag character {character_id} 2 Protagonist coverage");
    state.command().unwrap();
    assert!(state.message.contains("Added coverage requirement"));
    let rows = coverage_report_rows(state.app.project_root(), &[]);
    assert!(rows[0].contains("GAP"));
    state.prompt = "coverage-list".into();
    state.command().unwrap();
    assert!(
        state
            .message
            .contains("protag character Protagonist coverage ≥2")
    );
    state.prompt = "coverage-remove protag".into();
    state.command().unwrap();
    assert_eq!(
        load_coverage_config(state.app.project_root())
            .unwrap()
            .requirements
            .len(),
        0
    );
}

#[test]
fn terminal_restores_one_scene_from_project_history_safely() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = project.load_scene_text(scene).unwrap();
    project
        .save_scene_text(scene, Some(&hash), "First draft.")
        .unwrap();
    let commit = project.git_snapshot("First draft").unwrap().unwrap();
    let (_, hash) = project.load_scene_text(scene).unwrap();
    project
        .save_scene_text(scene, Some(&hash), "Revised draft.")
        .unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(scene).unwrap();
    let unrelated_buffer_id = "scratch-buffer:903";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);

    state
        .execute_legacy_palette_command(&format!("git-restore-scene {commit} {scene}"))
        .unwrap();

    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "First draft.");
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "First draft."
    );
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
    assert!(
        state
            .message
            .contains("prior project state was snapshotted")
    );
    assert!(
        state.app.git_history(10).unwrap()[0]
            .subject
            .contains("Before restoring scene Opening")
    );
}

#[test]
fn git_snapshot_preserves_hidden_scratch_recovery_without_marking_it_saved() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let hidden_buffer_id = "scratch-buffer:905";
    state
        .editor
        .seed_loaded_buffer(hidden_buffer_id, vec!["unsaved scratch text".to_owned()]);
    state.editor.get_buffer_mut(hidden_buffer_id).unwrap().dirty = true;
    state.mode = Some(':');
    state.prompt = "git-snapshot Must not omit hidden dirty text".into();

    state.command().unwrap();
    assert!(state.editor.get_buffer(hidden_buffer_id).unwrap().dirty);
    assert!(!state.app.git_history(10).unwrap().is_empty());
    state.save_session().unwrap();
    let session: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert!(
        session["buffer_recovery"]
            .as_array()
            .unwrap()
            .iter()
            .any(|buffer| buffer["id"] == hidden_buffer_id && buffer["dirty"] == true)
    );
}

#[test]
fn project_recovery_does_not_fail_or_mark_hidden_scratch_saved() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let hidden_buffer_id = "scratch-buffer:907";
    state
        .editor
        .seed_loaded_buffer(hidden_buffer_id, vec!["unsaved scratch text".to_owned()]);
    state.editor.get_buffer_mut(hidden_buffer_id).unwrap().dirty = true;

    state.save_all_dirty_buffers().unwrap();
    assert!(state.editor.get_buffer(hidden_buffer_id).unwrap().dirty);
    assert!(!state.project_persistence_failed);
}

#[test]
fn terminal_persists_and_checks_saved_query_assertions() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    project.create_scene(chapter, "One", 0).unwrap();
    let query = story_core::SavedSceneQuery {
        id: story_core::QueryId::new(),
        name: "All scenes".into(),
        description: String::new(),
        filters: vec![],
    };
    project.save_scene_query(&query).unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.prompt = format!("query-assert-save {} exactly:1 non-empty", query.id);
    state.command().unwrap();
    state.prompt = format!("query-assert-check {}", query.id);
    state.command().unwrap();
    assert!(state.message.contains("PASS exactly 1"));
    assert_eq!(
        state.app.get_query_assertions(query.id).unwrap(),
        [
            story_core::QueryAssertion::Exactly(1),
            story_core::QueryAssertion::NonEmpty
        ]
    );
}

#[test]
fn session_from_another_project_is_not_restored_or_overwritten() {
    let directory = tempfile::tempdir().unwrap();
    let source = WriterApp::create_project(directory.path().join("Source"), "Source").unwrap();
    let mut source = AppState::new(source, default_bindings());
    source
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    for character in "Recoverable scratch".chars() {
        source.insert(character);
    }
    let buffer_id = source
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    source.save_session().unwrap();
    let bytes = fs::read(source.session_path()).unwrap();

    let target = WriterApp::create_project(directory.path().join("Target"), "Target").unwrap();
    let mut target = AppState::new(target, default_bindings());
    fs::write(target.session_path(), &bytes).unwrap();
    let error = target.restore_session().unwrap_err().to_string();
    assert!(error.contains("belongs to another project"), "{error}");
    assert_eq!(fs::read(target.session_path()).unwrap(), bytes);
    assert!(target.editor.get_buffer(&buffer_id).is_none());
}

#[test]
fn session_checkpoint_does_not_replace_damaged_or_foreign_session() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    state.insert_text_at_cursor("Current work").unwrap();
    state.save_session().unwrap();
    let other = WriterApp::create_project(directory.path().join("Other"), "Other").unwrap();
    let mut foreign = AppState::new(other, default_bindings());
    foreign.save_session().unwrap();
    let foreign_bytes = fs::read(foreign.session_path()).unwrap();

    for bytes in [b"{unfinished scratch".to_vec(), foreign_bytes] {
        fs::write(state.session_path(), &bytes).unwrap();
        state.session_revision = None;
        let error = state.save_session().unwrap_err().to_string();
        assert!(
            error.contains("invalid") || error.contains("another project"),
            "{error}"
        );
        assert_eq!(fs::read(state.session_path()).unwrap(), bytes);
        assert_eq!(
            state.focused_registered_buffer_text().unwrap(),
            "Current work"
        );
        state.workspace = Workspace::Editor;
        state.editor_focus_mode = false;
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL),
        )
        .unwrap();
        assert!(state.message.contains("session was not saved"));
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL),
        )
        .unwrap();
        assert!(state.message.contains("session was not saved"));
        assert_eq!(fs::read(state.session_path()).unwrap(), bytes);
    }
}

#[test]
fn session_checkpoint_preserves_external_changes_and_deletion() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    state.insert_text_at_cursor("Current work").unwrap();
    state.save_session().unwrap();
    let mut session: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    session["selected"] = serde_json::json!(42);
    let changed = serde_json::to_vec(&session).unwrap();
    fs::write(state.session_path(), &changed).unwrap();

    assert!(
        state
            .save_session()
            .unwrap_err()
            .to_string()
            .contains("changed outside WIDE")
    );
    assert_eq!(fs::read(state.session_path()).unwrap(), changed);
    fs::remove_file(state.session_path()).unwrap();
    assert!(
        state
            .save_session()
            .unwrap_err()
            .to_string()
            .contains("changed outside WIDE")
    );
    assert!(!state.session_path().exists());
    assert_eq!(
        state.focused_registered_buffer_text().unwrap(),
        "Current work"
    );
}

#[test]
fn legacy_session_without_project_identity_remains_recoverable() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    for character in "Legacy recovery".chars() {
        state.insert(character);
    }
    let buffer_id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    state.save_session().unwrap();
    let path = state.session_path();
    let mut session: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    session.as_object_mut().unwrap().remove("project_id");
    fs::write(&path, serde_json::to_vec(&session).unwrap()).unwrap();
    drop(state);

    let mut restored = AppState::new(
        WriterApp::open_project(project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();
    assert_eq!(
        restored.editor.get_buffer(&buffer_id).unwrap().join("\n"),
        "Legacy recovery"
    );
}

#[test]
fn global_close_project_shortcut_uses_the_registered_command_without_function_keys() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("file.close-project").unwrap()),
        ["Ctrl+W"]
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL),
    )
    .unwrap();
    wait_for_project_close(&mut state);
    assert_eq!(state.workspace, Workspace::Dashboard);
    assert!(state.message.contains("closed") || state.message.contains("start"));
}

#[test]
fn quit_letter_remains_manuscript_text_and_ctrl_q_quits_from_editor() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
        )
        .unwrap()
    );
    assert_eq!(state.editor.join("\n"), "q");
    assert!(state.editor.dirty);
    assert_eq!(state.mode, None);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        )
        .unwrap()
    );
    assert_eq!(state.mode, Some('q'));
    assert!(state.prompt.contains("Quit Without Saving"));
    assert!(state.message.contains("project files unchanged"));
    state.mode = None;
    state.request_close_project().unwrap();
    assert_eq!(state.mode, Some('X'));
    assert!(state.prompt.contains("Close Without Saving"));
    assert!(state.message.contains("project files unchanged"));
}

#[test]
fn quit_confirmation_identifies_dirty_scratch_separately_from_project_edits() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.save_project().unwrap();

    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 48,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let scratch_id = *state
        .pane_layout
        .as_ref()
        .unwrap()
        .panes()
        .iter()
        .find(|id| **id != 1)
        .unwrap();
    assert!(state.focus_manual_pane(scratch_id));
    let scratch_key = state.focused_registered_pane().unwrap().source_key.clone();
    let scratch = state.editor.get_buffer_mut(&scratch_key).unwrap();
    scratch.replace_lines(vec!["UNSAVED-SCRATCH-COPY".into()]);
    scratch.dirty = true;
    let external_version = "externally changed while scratch is open";
    fs::write(
        state
            .app
            .project_root()
            .join("manuscript")
            .join(format!("{scene}.md")),
        external_version,
    )
    .unwrap();

    assert!(!state.project_has_unsaved_changes());
    assert_eq!(state.editor.dirty_scratch_buffer_count(), 1);
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        )
        .unwrap()
    );
    assert_eq!(state.mode, Some('q'));
    assert!(
        state
            .message
            .contains("1 unsaved scratch buffer contains text outside the manuscript")
    );
    assert!(
        !state
            .message
            .contains("project changes are not explicitly saved")
    );

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, None);
    assert_eq!(
        state.editor.get_buffer(&scratch_key).unwrap().lines(),
        ["UNSAVED-SCRATCH-COPY"]
    );
    assert!(state.editor.get_buffer(&scratch_key).unwrap().dirty);

    // Choosing project discard first must not silently remove the
    // scratch text. The author gets a second, explicit Save/Discard/Cancel
    // decision for content outside the manuscript.
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.mode, Some('q'));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('j'));
    assert!(state.prompt.contains("Save Scratch"));
    assert!(state.prompt.contains("Discard Scratch"));
    assert_eq!(
        state.editor.get_buffer(&scratch_key).unwrap().lines(),
        ["UNSAVED-SCRATCH-COPY"]
    );
    assert!(!handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),).unwrap());
    assert_eq!(state.mode, None);
    assert!(state.editor.get_buffer(&scratch_key).unwrap().dirty);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('j'));
    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
        )
        .unwrap()
    );
    assert!(state.quit_requested);
    assert!(state.abandon_unsaved_project_changes);
    assert_eq!(state.editor.dirty_scratch_buffer_count(), 0);
    assert_eq!(state.editor.get_buffer(&scratch_key).unwrap().lines(), [""]);
    let snapshot = read_session_snapshot(
        &state.app.project_root().join(".writers-ide/session.json"),
        state.app.get_project().unwrap().id,
    )
    .unwrap()
    .unwrap()
    .0;
    assert!(
        snapshot.buffer_recovery.iter().all(|buffer| {
            !buffer.id().starts_with("assembly-draft:")
                && buffer.lines().iter().all(String::is_empty)
        }),
        "explicitly discarded Scratch and manuscript content must not remain recoverable; an empty singleton Scratch buffer is harmless"
    );
    assert_eq!(
        fs::read_to_string(
            state
                .app
                .project_root()
                .join("manuscript")
                .join(format!("{scene}.md"))
        )
        .unwrap(),
        external_version,
        "discard and quit must leave a conflicting external manuscript intact"
    );
}

#[test]
fn registered_quit_command_is_global_and_uses_safe_dialogue() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut clean = AppState::new(app, default_bindings());
    clean.workspace = Workspace::Editor;
    let quit = command_by_id("file.quit").unwrap();
    assert_eq!(quit.default_shortcuts, &["Ctrl+Q"]);
    assert_eq!(quit.category, "File");
    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    assert!(MENU_COMMON_COMMANDS[file_menu].contains(&"file.quit"));
    assert_eq!(
        effective_shortcut_label(&clean, "file.quit", "unbound"),
        "Ctrl+Q"
    );
    clean.toggle_menu();
    assert!(clean.menu.is_some());
    assert!(
        !handle(
            &mut clean,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        )
        .unwrap()
    );
    assert!(clean.quit_requested);
    assert!(clean.menu.is_none());

    clean.quit_requested = false;
    clean.show_context_help();
    assert!(clean.help_panel.is_some());
    assert!(
        !handle(
            &mut clean,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        )
        .unwrap()
    );
    assert!(clean.quit_requested);
    assert!(clean.help_panel.is_none());

    let chapter = clean.app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = clean.app.create_scene(chapter, "Scene", 0).unwrap();
    clean.open_scene(scene).unwrap();
    clean.editor.replace_active(vec!["unsaved draft".into()]);
    clean.editor.dirty = true;
    clean.quit_requested = false;
    assert!(
        !handle(
            &mut clean,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
        )
        .unwrap()
    );
    assert_eq!(clean.mode, Some('q'));
    assert!(clean.prompt.contains("Quit Without Saving"));
    assert!(clean.editor.dirty);
    assert!(
        handle(
            &mut clean,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
        )
        .unwrap()
    );
}

#[test]
fn invalid_session_layout_is_not_restored() {
    for field in ["pane_layout", "restore_pane_layout"] {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("Session");
        let app = WriterApp::create_project(&project, "Session").unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.pane_bounds = pane_layout::PaneRect {
            x: 0,
            y: 1,
            width: 120,
            height: 40,
        };
        state
            .split_focused_window(pane_layout::Orientation::Vertical)
            .unwrap();
        if field == "restore_pane_layout" {
            state
                .execute_legacy_palette_command("window-maximize")
                .unwrap();
        } else {
            state.save_session().unwrap();
        }
        let path = state.session_path();
        let mut session: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        session[field]["root"]["Split"]["ratio"] = serde_json::json!(0);
        fs::write(&path, serde_json::to_vec(&session).unwrap()).unwrap();
        drop(state);

        let mut reopened = AppState::new(
            WriterApp::open_project(&project).unwrap(),
            default_bindings(),
        );
        reopened.restore_session().unwrap();
        if field == "restore_pane_layout" {
            assert!(reopened.restore_pane_layout.is_none());
        } else {
            let layout = reopened.pane_layout.as_ref().unwrap();
            assert_eq!(layout.pane_count(), 2);
            assert!(
                layout.is_valid_subset_of_panes(
                    &reopened
                        .pane_states
                        .panes
                        .iter()
                        .map(|pane| pane.pane_id)
                        .collect::<Vec<_>>()
                )
            );
        }
        assert!(reopened.message.contains("invalid previous window layout"));
    }
}

#[test]
fn sustained_terminal_key_editing_survives_autosaves_and_reopens() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Sustained session", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let mut expected = String::new();
    let measure = std::env::var_os("WIDE_TEST_TIMING").is_some();
    let mut batch_started = Instant::now();
    let mut typing_duration = Duration::ZERO;
    for total_paragraphs in 0..120 {
        let line = format!(
            "Session paragraph {total_paragraphs}: café — Mira follows the harbour lights."
        );
        for character in line.chars() {
            handle(
                &mut state,
                KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
            )
            .unwrap();
        }
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        )
        .unwrap();
        expected.push_str(&line);
        expected.push('\n');
        typing_duration += batch_started.elapsed();

        if total_paragraphs % 30 == 29 {
            assert!(state.editor.dirty);
            let save_started = Instant::now();
            state.save().unwrap();
            assert!(
                !state
                    .editor
                    .get_buffer(&format!("scene:{scene}"))
                    .unwrap()
                    .dirty
            );
            state.save_session().unwrap();
            drop(state);
            state = AppState::new(
                WriterApp::open_project(&project_path).unwrap(),
                default_bindings(),
            );
            state.restore_session().unwrap();
            assert_eq!(state.focused_scene_id(), Some(scene));
            assert_eq!(state.editor.join("\n"), expected);
            if measure {
                eprintln!(
                    "typing stress: {} paragraphs, {} chars, key handling {:.3}s, save/reopen {:.3}s",
                    total_paragraphs + 1,
                    expected.chars().count(),
                    typing_duration.as_secs_f64(),
                    save_started.elapsed().as_secs_f64(),
                );
            }
            typing_duration = Duration::ZERO;
        }
        batch_started = Instant::now();
    }

    let (saved, hash) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(saved, expected);
    assert_eq!(hash, state.editor.saved_hash);
    assert_eq!(state.app.get_scene(scene).unwrap().actual_words, 1080);
}

#[test]
fn opening_a_peer_scene_view_keeps_unsaved_text_and_document_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Shared scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "abcdef").unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let peer = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(peer));
    state.open_scene(scene).unwrap();
    assert!(state.focus_manual_pane(1));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor.dirty);
    assert!(state.focus_manual_pane(peer));

    // This is the production open-document operation used after choosing
    // the same scene from the outline in a different pane.
    state.open_scene(scene).unwrap();
    assert!(
        state.editor.dirty,
        "opening a peer view must retain unsaved text"
    );
    assert_eq!(state.editor.join("\n"), "Xabcdef");
    assert_eq!(
        state.editor.undo_stack.len(),
        1,
        "document undo history is shared"
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "abcdef",
        "opening a peer view must not persist the active edit"
    );

    let unrelated_buffer_id = "scratch-buffer:renderer-probe";
    state
        .editor
        .seed_loaded_buffer(unrelated_buffer_id, vec!["WRONG-FACADE-CONTENT".into()]);
    state.editor.activate(unrelated_buffer_id);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let output = terminal
        .backend()
        .buffer()
        .content()
        .chunks(160)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        output.matches("Xabcdef").count(),
        2,
        "both scene views must display their shared unsaved text"
    );
    assert!(
        !output.contains("WRONG-FACADE-CONTENT"),
        "pane rendering must use each view's source buffer, not the active facade"
    );
    state.editor.activate(format!("scene:{scene}"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "abcdef");
    state.save().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "abcdef");
}

#[test]
fn shared_document_display_modes_are_independent_and_survive_session_restore() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "**Shared prose**\n\nSecond paragraph.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    state.focus_window_number(2).unwrap();
    state.open_scene(scene).unwrap();
    let id = format!("scene:{scene}");
    let revision = state.editor.get_buffer(&id).unwrap().revision;
    state
        .dispatch_registered(CommandAction::ToggleRenderedMarkdown)
        .unwrap();
    state
        .dispatch_registered(CommandAction::ToggleFormattingMarks)
        .unwrap();
    assert!(!state.renders_manuscript_markdown());
    state.focus_window_number(1).unwrap();
    assert!(state.renders_manuscript_markdown());
    let marks = command_by_id("view.formatting-marks").unwrap();
    assert_eq!(
        displayed_command_label(&state, marks),
        "Show Formatting Marks"
    );
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    for number in [1, 2, 1] {
        state.focus_window_number(number).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert_eq!(screen.matches("**Shared prose**").count(), 1);
        assert_eq!(screen.matches('¶').count(), 2);
        assert_eq!(
            displayed_command_label(&state, marks),
            if number == 1 {
                "Show Formatting Marks"
            } else {
                "Hide Formatting Marks"
            }
        );
    }
    state.save_session().unwrap();
    let mut restored = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();
    for number in [2, 1, 2] {
        restored.focus_window_number(number).unwrap();
        assert_eq!(restored.renders_manuscript_markdown(), number == 1);
        assert_eq!(
            displayed_command_label(&restored, marks),
            if number == 1 {
                "Show Formatting Marks"
            } else {
                "Hide Formatting Marks"
            }
        );
    }
    for current in [&state, &restored] {
        let buffer = current.editor.get_buffer(&id).unwrap();
        assert_eq!(buffer.join("\n"), source);
        assert!(!buffer.dirty);
    }
    assert_eq!(state.editor.get_buffer(&id).unwrap().revision, revision);
    assert_eq!(restored.app.load_scene_text(scene).unwrap().0, source);
}

#[test]
fn same_scene_views_scroll_independently_and_restore_both_offsets() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Long scene", 0).unwrap();
    let text = (0..40)
        .map(|line| format!("Paragraph {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), &text).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .execute_legacy_palette_command(&format!("reference-scene {scene}"))
        .unwrap();
    state.scroll = 2;
    state.cursor = (3, 0);
    state.pane_states.get_mut(1).unwrap().scroll = 3;
    state.pane_states.get_mut(2).unwrap().scroll = 14;
    state.pane_states.get_mut(1).unwrap().editor_viewport_width = 61;
    state.pane_states.get_mut(1).unwrap().editor_viewport_height = 13;
    state.pane_states.get_mut(2).unwrap().editor_viewport_width = 43;
    state.pane_states.get_mut(2).unwrap().editor_viewport_height = 9;
    state.pane_states.get_mut(2).unwrap().cursor = (14, 0);
    state.toggle_reference_focus();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.additional()[0].scroll, 24);
    assert_eq!(state.scroll, 24);
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert!(reopened.pane_states.focused_id() != 1);
    assert_eq!(reopened.scroll, 24);
    assert_eq!(reopened.pane_states.additional()[0].scroll, 24);
    assert_eq!(
        reopened.pane_states.get(1).unwrap().editor_viewport_width,
        61
    );
    assert_eq!(
        reopened.pane_states.get(1).unwrap().editor_viewport_height,
        13
    );
    assert_eq!(
        reopened.pane_states.get(2).unwrap().editor_viewport_width,
        43
    );
    assert_eq!(
        reopened.pane_states.get(2).unwrap().editor_viewport_height,
        9
    );
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(reopened.pane_states.additional()[0].scroll, 14);
    assert_eq!(reopened.scroll, 14);
    assert!(reopened.focus_manual_pane(1));
    assert_eq!(reopened.scroll, 3);
}

#[test]
fn maximized_layout_and_legacy_session_fields_restore_from_session() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .execute_legacy_palette_command(&format!("reference-scene {scene}"))
        .unwrap();
    let pane_order_before_swap = state.pane_layout.as_ref().unwrap().panes();
    state.execute_legacy_palette_command("window-swap").unwrap();
    let pane_order_after_swap = state.pane_layout.as_ref().unwrap().panes();
    assert_eq!(
        pane_order_after_swap,
        vec![pane_order_before_swap[1], pane_order_before_swap[0]]
    );
    state
        .dispatch_registered_command_id("window.maximize")
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().pane_count(), 1);
    let saved_session: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert!(saved_session.get("reference_layout").is_none());
    assert_eq!(state.restore_pane_layout.as_ref().unwrap().pane_count(), 2);
    let complete_layout = state.restore_pane_layout.clone().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.additional().len(), 1);
    assert_eq!(reopened.pane_layout.as_ref().unwrap().pane_count(), 1);
    assert_eq!(
        reopened.restore_pane_layout.as_ref().unwrap().pane_count(),
        2
    );
    reopened
        .dispatch_registered_command_id("window.maximize")
        .unwrap();
    assert_eq!(reopened.pane_layout.as_ref().unwrap().pane_count(), 2);
    assert_eq!(
        reopened.pane_layout.as_ref().unwrap().panes(),
        pane_order_after_swap
    );
    reopened
        .execute_legacy_palette_command("window-maximize")
        .unwrap();
    assert!(reopened.editor_focus_mode);
    reopened
        .execute_legacy_palette_command("window-restore")
        .unwrap();
    assert!(!reopened.editor_focus_mode);
    reopened.open_reference_buffer(
        "fixture:two".into(),
        None,
        "Second reference".into(),
        "second reference text".into(),
    );
    assert!(reopened.focus_manual_pane(2));
    assert_eq!(reopened.pane_states.focused_id(), 2);
    assert!(reopened.focus_manual_pane(1));
    assert_eq!(reopened.pane_states.focused_id(), 1);

    // Older sessions represented hidden reference panes with a separate
    // boolean. Convert that representation into the shared maximised-pane
    // layout when reopening.
    let session_path = reopened.session_path();
    let mut legacy: serde_json::Value =
        serde_json::from_slice(&fs::read(&session_path).unwrap()).unwrap();
    // The old preference no longer describes recursive geometry; legacy
    // sessions safely ignore it while retaining their saved pane tree.
    legacy["reference_layout"] = serde_json::json!("Stacked");
    legacy["secondary_panes_hidden"] = serde_json::json!(true);
    legacy["pane_layout"] = serde_json::to_value(&complete_layout).unwrap();
    legacy["restore_pane_layout"] = serde_json::Value::Null;
    fs::write(&session_path, serde_json::to_vec_pretty(&legacy).unwrap()).unwrap();
    let mut migrated = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    migrated.restore_session().unwrap();
    assert_eq!(migrated.pane_layout.as_ref().unwrap().pane_count(), 1);
    assert_eq!(
        migrated.restore_pane_layout.as_ref().unwrap().pane_count(),
        2
    );
    assert!(migrated.editor_focus_mode);
}

#[test]
fn recursive_window_splits_close_and_restore_without_losing_documents() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript remains intact.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };

    let view_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    state.open_menu_category(view_menu);
    let split_command = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "window.split-side-by-side")
        .expect("View menu exposes side-by-side split");
    state.menu.as_mut().unwrap().selected = split_command;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), vec![1, 2]);
    state.dispatch_registered_command_id("window.grow").unwrap();
    let pane_layout::PaneNode::Split { ratio, .. } = state.pane_layout.as_ref().unwrap().root()
    else {
        panic!("window split should remain active after resize");
    };
    assert_eq!(*ratio, 5_500);
    assert!(state.focus_manual_pane(2));
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), vec![1, 2, 3]);
    assert!(state.focus_manual_pane(3));
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert_eq!(
        state.pane_layout.as_ref().unwrap().panes(),
        vec![1, 2, 3, 4]
    );
    let pane_four_id = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.pane_id == 4)
        .unwrap()
        .pane_id;
    // Type through the active editor buffer, as the author does. The
    // document remains keyed by pane 3's stable buffer identity while
    // focus moves to pane 4.
    state
        .editor
        .replace_active(vec!["Author scratch text survives reopening.".into()]);
    state.editor.dirty = true;
    assert!(state.focus_manual_pane(4));
    state
        .switch_view_in_focused_window(Workspace::Timeline)
        .unwrap();
    assert_eq!(state.pane_states.additional().len(), 3);
    assert_eq!(
        state
            .pane_states
            .additional()
            .iter()
            .find(|pane| pane.pane_id == 4)
            .unwrap()
            .pane_id,
        pane_four_id
    );
    assert_eq!(
        state
            .pane_states
            .additional()
            .iter()
            .find(|pane| pane.pane_id == 4)
            .unwrap()
            .workspace,
        Workspace::Timeline
    );

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_layout, state.pane_layout);
    assert_eq!(reopened.pane_states.additional().len(), 3);
    let scratch = reopened
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.pane_id == 3)
        .unwrap();
    assert!(scratch.content.is_empty());
    assert_eq!(
        reopened
            .editor
            .get_buffer(&scratch.source_key)
            .unwrap()
            .join("\n"),
        "Author scratch text survives reopening."
    );
    for (width, height) in [(80, 24), (177, 60), (201, 60)] {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, &mut reopened)).unwrap();
    }
    reopened
        .execute_legacy_palette_command("reference-return")
        .unwrap();
    assert_eq!(reopened.pane_states.focused_id(), 1);
    reopened.pane_states.focus(4).unwrap();
    reopened.sync_focused_window(4);
    reopened.close_focused_window().unwrap();
    assert_eq!(
        reopened.pane_layout.as_ref().unwrap().panes(),
        vec![1, 2, 3]
    );
    reopened.keep_only_focused_window().unwrap();
    assert_eq!(reopened.pane_layout.as_ref().unwrap().panes().len(), 1);
    assert_eq!(
        reopened.app.load_scene_text(scene).unwrap().0,
        "The manuscript remains intact."
    );
}

#[test]
fn modern_session_restore_does_not_invent_a_scratch_scene_from_legacy_fields() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    let scratch = state.editor.create_scratch_buffer();
    state.set_focused_pane_source_key(scratch.clone());
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state.open_scene(scene).unwrap();
    state.save_session().unwrap();
    let mut snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    snapshot["reference_scenes"] = serde_json::json!([scene.to_string()]);
    fs::write(state.session_path(), serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );

    reopened.restore_session().unwrap();

    assert_eq!(reopened.pane_states.get(1).unwrap().source_key, scratch);
    assert_eq!(reopened.pane_states.get(1).unwrap().scene_id, None);
    assert!(reopened.focus_manual_pane(1));
    assert_eq!(reopened.focused_scene_id(), None);
    assert_eq!(
        reopened.focused_registered_buffer_identity(),
        Some(scratch.as_str())
    );
}

#[test]
fn book_custom_metadata_workflow_defines_shared_scope_and_saves_value() {
    fn set_owner_value(state: &mut AppState, owner: story_core::CustomFieldOwner, value: &str) {
        let rows = {
            let pane = state.focused_registered_pane().unwrap();
            outline_rows_for_pane(state, pane)
        };
        let selected = rows
            .iter()
            .position(|row| match (owner, row) {
                (story_core::CustomFieldOwner::Book(id), OutlineRow::Book(row_id)) => id == *row_id,
                (
                    story_core::CustomFieldOwner::Section(id),
                    OutlineRow::Section { id: row_id, .. },
                ) => id == *row_id,
                (
                    story_core::CustomFieldOwner::Chapter(id),
                    OutlineRow::Chapter { id: row_id, .. },
                ) => id == *row_id,
                (story_core::CustomFieldOwner::Scene(id), OutlineRow::Scene(row_id)) => {
                    id == *row_id
                }
                _ => false,
            })
            .expect("owner is visible in the active Outline");
        state.focused_registered_pane_mut().unwrap().selected = selected;
        assert_eq!(state.selected_custom_metadata_owner(), Some(owner));
        state.dispatch_registered_command_id("scene.field").unwrap();
        handle(state, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)).unwrap();
        state.prompt = value.to_owned();
        state.command().unwrap();
        let detail = selected_outline_detail(state);
        let metadata_line = detail
            .lines()
            .find(|line| line.starts_with("Custom metadata:"))
            .expect("the owner custom metadata line is visible in the inspector");
        assert!(
            metadata_line.contains("planned-words:") && metadata_line.contains(value),
            "owner inspector did not display the persisted custom value: {detail}"
        );
    }

    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Book Metadata");
    let mut app = WriterApp::create_project(project_path.clone(), "Book Metadata").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let book = app.get_project().unwrap().id;
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();

    assert_eq!(
        state.selected_custom_metadata_owner(),
        Some(story_core::CustomFieldOwner::Book(book))
    );
    state.dispatch_registered_command_id("scene.field").unwrap();
    assert_eq!(state.help_panel.as_ref().unwrap().title, "Custom Metadata");
    state.open_owner_custom_field_type_picker(story_core::CustomFieldOwner::Book(book));
    state.select_scene_custom_field_type(2);
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Custom Metadata Applicability"
    );

    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    state.prompt = "planned-words".into();
    state.command().unwrap();

    let definition = state
        .app
        .custom_field_definitions_for_owner(story_core::CustomFieldOwnerKind::Book)
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "planned-words")
        .unwrap();
    for owner in [
        story_core::CustomFieldOwnerKind::Book,
        story_core::CustomFieldOwnerKind::Section,
        story_core::CustomFieldOwnerKind::Chapter,
    ] {
        assert!(
            state
                .app
                .custom_field_definitions_for_owner(owner)
                .unwrap()
                .iter()
                .any(|candidate| candidate.id == definition.id)
        );
    }
    assert!(
        state
            .app
            .custom_field_definitions_for_owner(story_core::CustomFieldOwnerKind::Scene)
            .unwrap()
            .iter()
            .all(|candidate| candidate.id != definition.id)
    );

    state.open_outline_item_custom_metadata_picker();
    assert_eq!(
        state.help_panel.as_ref().unwrap().lines[0],
        "planned-words: (not set)"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.pending_owner_custom_field,
        Some((story_core::CustomFieldOwner::Book(book), definition.id))
    );
    state.prompt = "52000".into();
    state.command().unwrap();
    assert_eq!(
        state
            .app
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Book(book))
            .unwrap()[0]
            .1,
        Some(story_core::FieldValue::Integer(52_000))
    );
    let book_detail = selected_outline_detail(&state);
    assert!(
        book_detail.contains("planned-words: 52000"),
        "{book_detail}"
    );
    set_owner_value(
        &mut state,
        story_core::CustomFieldOwner::Section(section),
        "45000",
    );
    set_owner_value(
        &mut state,
        story_core::CustomFieldOwner::Chapter(chapter),
        "3500",
    );
    drop(state);

    let reopened = WriterApp::open_project(project_path).unwrap();
    assert_eq!(
        reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Book(book))
            .unwrap()[0]
            .1,
        Some(story_core::FieldValue::Integer(52_000))
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Section(section))
            .unwrap()[0]
            .1,
        Some(story_core::FieldValue::Integer(45_000))
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Chapter(chapter))
            .unwrap()[0]
            .1,
        Some(story_core::FieldValue::Integer(3_500))
    );

    let mut reopened_state = AppState::new(reopened, default_bindings());
    reopened_state.switch(Workspace::Outline);
    reopened_state
        .focused_registered_pane_mut()
        .unwrap()
        .outliner_columns = vec![OutlinerColumn::CustomMetadataField(definition.id)];
    let outline = outline_workspace_items(&reopened_state);
    assert!(
        outline
            .iter()
            .any(|row| row.contains("Book Metadata") && row.contains("planned-words 52000")),
        "Book custom metadata should be available as an Outliner column: {outline:?}"
    );
    assert!(
        outline
            .iter()
            .any(|row| row.contains("Part One") && row.contains("planned-words 45000")),
        "Section custom metadata should be available as an Outliner column: {outline:?}"
    );
    assert!(
        outline
            .iter()
            .any(|row| row.contains("Chapter One") && row.contains("planned-words 3500")),
        "Chapter custom metadata should be available as an Outliner column: {outline:?}"
    );
}

#[test]
fn maximize_menu_action_toggles_and_restores_the_exact_recursive_layout() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 180,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    state.pane_states.focus(2).unwrap();
    state.sync_focused_window(2);
    state
        .editor
        .replace_active(vec!["Unsaved pane text".into()]);
    state.editor.dirty = true;
    let before = state.pane_layout.clone().unwrap();
    let view = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    state.open_menu_category(view);
    let maximize = state
        .menu_commands()
        .into_iter()
        .find(|command| command.id == "window.maximize")
        .unwrap();
    assert_eq!(
        displayed_command_label(&state, maximize),
        "Maximize Current Window"
    );
    assert!(
        !state
            .menu_commands()
            .iter()
            .any(|command| command.id == "window.restore-layout"),
        "the menu should expose one toggle, not competing maximize/restore rows"
    );
    state.menu = None;
    state
        .execute_legacy_palette_command("window-maximize")
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [2]);
    assert_eq!(state.pane_states.panes.len(), 3);
    assert_eq!(
        displayed_command_label(&state, command_by_id("window.maximize").unwrap()),
        "Restore Windows"
    );
    state
        .execute_legacy_palette_command("window-maximize")
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap(), &before);
    assert_eq!(state.pane_states.panes.len(), 3);
    assert_eq!(state.editor, ["Unsaved pane text"]);
    assert!(state.editor.dirty);
}

#[test]
fn session_restore_keeps_narrowing_local_when_shared_document_views_differ() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Shared", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "0123456789abcdefghij klmnopqrst uvwxyz")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.narrowed_passage = Some((0, 10));
    state.cursor = (0, 4);
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second));
    state.open_scene(scene).unwrap();
    state.narrowed_passage = Some((11, 21));
    state.cursor = (0, 16);
    state.save_session().unwrap();
    let mut saved_session: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert!(saved_session.get("cursor").is_none());
    assert!(saved_session.get("selected").is_none());
    assert!(saved_session.get("scroll").is_none());
    assert!(saved_session.get("narrowed_passage").is_none());
    assert!(saved_session.get("primary_pane_cursor").is_none());
    assert!(saved_session.get("primary_pane_scene").is_none());
    assert!(saved_session.get("reference_cursors").is_none());
    assert!(saved_session.get("reference_scrolls").is_none());
    assert!(saved_session.get("reference_sources").is_none());
    assert!(saved_session.get("reference_swapped").is_none());
    assert!(saved_session.get("focused_secondary_index").is_none());
    assert!(saved_session.get("focused_pane_is_secondary").is_none());
    assert!(saved_session.get("secondary_panes_hidden").is_none());
    assert!(saved_session.get("workspace").is_none());
    assert!(saved_session.get("selected_scene").is_none());
    assert!(saved_session.get("reading_document").is_none());
    assert!(saved_session.get("reading_offset").is_none());
    assert!(saved_session.get("editing_scene").is_none());
    assert!(saved_session.get("editing_content_unit").is_none());
    assert!(saved_session.get("assembly_draft").is_none());
    assert_eq!(saved_session["focused_pane_id"], second);
    let pane_views = saved_session["pane_view_states"].as_array_mut().unwrap();
    assert_eq!(pane_views.len(), 2);
    pane_views.reverse();
    fs::write(
        state.session_path(),
        serde_json::to_vec(&saved_session).unwrap(),
    )
    .unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(
        reopened.pane_states.get(1).unwrap().narrowed_passage,
        Some((0, 10))
    );
    assert_eq!(
        reopened.pane_states.get(second).unwrap().narrowed_passage,
        Some((11, 21))
    );
    assert_eq!(reopened.pane_states.get(1).unwrap().cursor, (0, 4));
    assert_eq!(reopened.pane_states.get(second).unwrap().cursor, (0, 16));
    assert_eq!(reopened.pane_states.focused_id(), second);
}

#[test]
fn previous_position_without_history_is_a_nonfatal_menu_action_and_preserves_unsaved_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "At the Gate", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor[0].push_str(" Unsaved changes.");
    state.editor.dirty = true;
    let original_editor = state.editor.to_vec();
    let original_cursor = state.cursor;

    let navigate = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Navigate")
        .unwrap();
    state.open_menu_category(navigate);
    let previous = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "search.return-position")
        .unwrap();
    state.menu.as_mut().unwrap().selected = previous;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.editor, original_editor);
    assert_eq!(state.cursor, original_cursor);
    assert!(state.editor.dirty);
    assert_eq!(state.message, "No previous manuscript position");

    assert!(!handle_interactive_result(
        &mut state,
        Err("test recoverable command failure".into())
    ));
    assert!(state.message.contains("test recoverable command failure"));
    assert_eq!(state.editor, original_editor);
    assert!(state.editor.dirty);
}

#[test]
fn open_and_selected_scopes_include_unsaved_and_explicitly_selected_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Mara is here.")
            .unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Cards;
    state.selected = 1;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.selected_scenes, BTreeSet::from([second]));
    state.open_scene(first).unwrap();
    state
        .editor
        .replace_active(vec!["An unsaved passage mentions Mara.".into()]);
    state.editor.dirty = true;
    state.find_panel = Some(FindPanel {
        replacing: false,
        mode: story_core::FindMode::Normal,
        scope: "open".into(),
        pattern: "unsaved".into(),
        replacement: String::new(),
        pattern_cursor: 7,
        replacement_cursor: 0,
        scope_cursor: 4,
        case_sensitive: true,
        whole_word: false,
        accent_sensitive: false,
        field: FindPanelField::Pattern,
        history_position: None,
        history_draft: None,
        format_filter: None,
        last_enter_search_signature: None,
    });
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.search_locations[0].0, first);

    state.find_panel.as_mut().unwrap().scope = "selected".into();
    state.find_panel.as_mut().unwrap().pattern = "Mara".into();
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.search_locations[0].0, second);
}

#[test]
fn select_all_in_continuous_view_covers_all_sources_and_cut_undo_restores_them() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let scene_one = app.create_scene(chapter, "First scene", 0).unwrap();
    let scene_two = app.create_scene(chapter, "Second scene", 1).unwrap();
    let body_hash = app.load_content_unit_text(body).unwrap().1;
    app.save_content_unit_text(body, Some(&body_hash), "Chapter-owned prose")
        .unwrap();
    let first_hash = app.load_scene_text(scene_one).unwrap().1;
    app.save_scene_text(scene_one, Some(&first_hash), "First scene prose")
        .unwrap();
    let second_hash = app.load_scene_text(scene_two).unwrap().1;
    app.save_scene_text(scene_two, Some(&second_hash), "Second scene prose")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state.selected_text().as_deref(),
        Some("Chapter-owned prose\n\nFirst scene prose\n\nSecond scene prose")
    );
    assert!(state.message.contains("across 3 documents"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state.clipboard,
        "Chapter-owned prose\n\nFirst scene prose\n\nSecond scene prose"
    );
    for key in [
        format!("content-unit:{body}"),
        format!("scene:{scene_one}"),
        format!("scene:{scene_two}"),
    ] {
        assert_eq!(state.editor.get_buffer(&key).unwrap().join("\n"), "");
    }
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("content-unit:{body}"))
            .unwrap()
            .join("\n"),
        "Chapter-owned prose"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene_one}"))
            .unwrap()
            .join("\n"),
        "First scene prose"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene_two}"))
            .unwrap()
            .join("\n"),
        "Second scene prose"
    );
    state.save_all_dirty_buffers().unwrap();
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(body).unwrap().0,
        "Chapter-owned prose"
    );
    assert_eq!(
        reopened.load_scene_text(scene_one).unwrap().0,
        "First scene prose"
    );
    assert_eq!(
        reopened.load_scene_text(scene_two).unwrap().0,
        "Second scene prose"
    );
}

#[test]
fn continuous_group_save_conflict_keeps_the_other_source_and_recovers_conflicted_text() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Continuous Conflict");
    let mut app = WriterApp::create_project(&project_path, "Continuous Conflict").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let body_hash = app.load_content_unit_text(body).unwrap().1;
    app.save_content_unit_text(body, Some(&body_hash), "Original direct prose")
        .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let scene_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&scene_hash), "Opening scene passage")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    state.move_editor_cursors(CursorMotion::Down, true);
    for _ in 0..8 {
        state.move_editor_cursors(CursorMotion::Right, true);
    }
    assert!(state.replace_continuous_selection("Replacement").unwrap());
    let (_, external_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&external_hash), "External scene revision")
        .unwrap();

    let error = state.save_all_dirty_buffers().unwrap_err();
    assert!(error.to_string().contains("conflict resolution"));
    assert_eq!(
        state.app.load_content_unit_text(body).unwrap().0,
        "Replacement"
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "External scene revision"
    );
    let scene_key = format!("scene:{scene}");
    let conflicted = state.editor.get_buffer(&scene_key).unwrap();
    assert!(conflicted.dirty);
    assert_eq!(conflicted.join("\n"), "scene passage");
    state.save_session().unwrap();
    drop(state);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    let mut restored = AppState::new(reopened, default_bindings());
    restored.restore_session().unwrap();
    assert_eq!(
        restored.app.load_content_unit_text(body).unwrap().0,
        "Replacement"
    );
    assert_eq!(
        restored.app.load_scene_text(scene).unwrap().0,
        "External scene revision"
    );
    assert!(restored.message.contains(RECOVERED_MANUSCRIPT_NOTICE));
    let recovered_scene = restored
        .editor
        .loaded_buffer_ids()
        .into_iter()
        .filter(|id| id.starts_with("scratch-buffer:recovered-manuscript:scene:"))
        .any(|id| {
            restored
                .editor
                .get_buffer(&id)
                .is_some_and(|buffer| buffer.join("\n") == "scene passage")
        });
    assert!(recovered_scene);
}

#[test]
fn explicit_discard_quit_drops_project_and_scratch_drafts_from_session() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Discard Recovery");
    let mut app = WriterApp::create_project(&project_path, "Discard Recovery").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer_id = format!("scene:{scene}");
    state
        .editor
        .get_buffer_mut(&scene_buffer_id)
        .unwrap()
        .replace_lines(vec!["Discarded manuscript draft.".into()]);
    state.editor.get_buffer_mut(&scene_buffer_id).unwrap().dirty = true;
    state.editor.seed_loaded_buffer(
        "scratch-buffer:keep-on-discard",
        vec!["Separate scratch.".into()],
    );
    state
        .editor
        .get_buffer_mut("scratch-buffer:keep-on-discard")
        .unwrap()
        .dirty = true;

    state.mode = Some('j');
    assert!(state.finish_quit_after_scratch_resolution().unwrap());
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Saved manuscript.",
        "project discard after Scratch resolution must restore the saved manuscript baseline when safe"
    );
    let snapshot = read_session_snapshot(
        &project_path.join(".writers-ide/session.json"),
        state.app.get_project().unwrap().id,
    )
    .unwrap()
    .unwrap()
    .0;
    assert!(
        snapshot
            .buffer_recovery
            .iter()
            .any(|buffer| buffer.id() == "scratch-buffer:keep-on-discard")
    );
    assert!(snapshot.buffer_recovery.iter().all(|buffer| {
        !buffer.id().starts_with("assembly-draft:")
            && !buffer
                .id()
                .starts_with("scratch-buffer:recovered-manuscript:")
    }));
}

#[test]
fn open_scope_searches_unsaved_assembly_text_and_replace_apply_preserves_it() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    let assembly = app.create_assembly("Reading order").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_assembly_draft(draft.id).unwrap();
    state.editor.replace_active(
        format_assembly_draft(&state.app.load_assembly_draft(draft.id).unwrap())
            .replace("The cat waits.", "The unsaved cat waits.")
            .lines()
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    assert!(
        state
            .execute_legacy_palette_command("replace normal open cat => fox")
            .unwrap_err()
            .to_string()
            .contains("assembly")
    );
    state.find_panel = Some(FindPanel {
        replacing: false,
        mode: story_core::FindMode::Normal,
        scope: "open".into(),
        pattern: "unsaved".into(),
        replacement: String::new(),
        pattern_cursor: 7,
        replacement_cursor: 0,
        scope_cursor: 4,
        case_sensitive: true,
        whole_word: false,
        accent_sensitive: false,
        field: FindPanelField::Pattern,
        history_position: None,
        history_draft: None,
        format_filter: None,
        last_enter_search_signature: None,
    });
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.search_locations[0].0, scene);
    let find_panel = state.find_panel.as_mut().unwrap();
    find_panel.pattern = "cat".into();
    find_panel.pattern_cursor = find_panel.pattern.chars().count();
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.selected_text().as_deref(), Some("cat"));
    assert_eq!(state.focused_assembly_draft_id(), Some(draft.id));
    assert!(
        state
            .editor
            .get_buffer(&format!("assembly-draft:{}", draft.id))
            .unwrap()
            .dirty
    );
    state
        .stage_replace_preview(
            "open",
            "cat",
            "fox",
            story_core::FindOptions {
                mode: story_core::FindMode::Normal,
                case_sensitive: true,
                whole_word: false,
            },
            false,
        )
        .unwrap();
    assert!(
        state
            .execute_legacy_palette_command("replace-apply")
            .is_err()
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "The cat waits."
    );
    assert!(state.editor.dirty);
}

#[test]
fn scoped_replace_retains_recovery_when_a_later_write_fails_after_rename() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "line\r\ncat")
            .unwrap();
    }
    let db = app.project_root().join("story.db");
    let trigger = "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute(\"CREATE TRIGGER reject_second BEFORE UPDATE ON scene_content WHEN NEW.scene_id='\"+sys.argv[2]+\"' BEGIN SELECT RAISE(ABORT, 'injected'); END\"); c.commit()";
    assert!(
        std::process::Command::new("python3")
            .args(["-c", trigger])
            .arg(&db)
            .arg(second.to_string())
            .status()
            .unwrap()
            .success()
    );
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.line_ending = "crlf".into();
    state.open_scene(first).unwrap();
    state
        .stage_replace_preview(
            "all",
            "cat",
            "fox",
            story_core::FindOptions {
                mode: story_core::FindMode::Normal,
                case_sensitive: true,
                whole_word: false,
            },
            false,
        )
        .unwrap();
    let error = state
        .execute_legacy_palette_command("replace-apply")
        .unwrap_err();
    assert!(error.to_string().contains("recovery"), "{error}");
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "line\r\ncat");
    assert!(state.app.load_scene_text(second).is_err());
    assert!(
        fs::read_dir(replace_recovery_directory(state.app.project_root()))
            .unwrap()
            .any(|entry| entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("replace-group-"))
    );
    drop(state);
    assert!(std::process::Command::new("python3")
            .args(["-c", "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute('DROP TRIGGER reject_second'); c.commit()"])
            .arg(&db)
            .status()
            .unwrap()
            .success());
    let mut reopened = WriterApp::open_project(&path).unwrap();
    let notices = recover_replace_groups(&mut reopened).unwrap();
    assert!(
        notices
            .iter()
            .any(|notice| notice.contains("rolled back safely"))
    );
    for scene in [first, second] {
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, "line\r\ncat");
    }
}

#[test]
fn scoped_replace_undo_retains_recovery_when_a_later_write_fails_after_rename() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "line\r\ncat")
            .unwrap();
    }
    let db = app.project_root().join("story.db");
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.line_ending = "crlf".into();
    state.open_scene(first).unwrap();
    state
        .stage_replace_preview(
            "all",
            "cat",
            "fox",
            story_core::FindOptions {
                mode: story_core::FindMode::Normal,
                case_sensitive: true,
                whole_word: false,
            },
            false,
        )
        .unwrap();
    state
        .execute_legacy_palette_command("replace-apply")
        .unwrap();
    let trigger = "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute(\"CREATE TRIGGER reject_second BEFORE UPDATE ON scene_content WHEN NEW.scene_id='\"+sys.argv[2]+\"' BEGIN SELECT RAISE(ABORT, 'injected'); END\"); c.commit()";
    assert!(
        std::process::Command::new("python3")
            .args(["-c", trigger])
            .arg(&db)
            .arg(second.to_string())
            .status()
            .unwrap()
            .success()
    );
    let error = state.undo_last_scoped_replace().unwrap_err();
    assert!(error.to_string().contains("recovery"), "{error}");
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "line\r\nfox");
    assert!(state.app.load_scene_text(second).is_err());
    drop(state);
    assert!(std::process::Command::new("python3")
            .args(["-c", "import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute('DROP TRIGGER reject_second'); c.commit()"])
            .arg(&db)
            .status()
            .unwrap()
            .success());
    let mut reopened = WriterApp::open_project(&path).unwrap();
    let notices = recover_replace_groups(&mut reopened).unwrap();
    assert!(
        notices
            .iter()
            .any(|notice| notice.contains("rolled back safely"))
    );
    for scene in [first, second] {
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, "line\r\nfox");
    }
}

#[test]
fn replace_group_recovery_preserves_external_conflicts_without_partial_rollback() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(first, Some(&first_hash), "fox")
        .unwrap();
    app.save_scene_text(second, Some(&second_hash), "external edit")
        .unwrap();
    let operation = ReplaceRecoveryFile {
        version: 1,
        operation_id: "conflict".into(),
        entries: vec![
            ReplaceRecoveryEntry {
                scene_id: first,
                title: "First".into(),
                original: String::new(),
                expected_hash: first_hash,
                proposed: "fox".into(),
            },
            ReplaceRecoveryEntry {
                scene_id: second,
                title: "Second".into(),
                original: String::new(),
                expected_hash: second_hash,
                proposed: "fox".into(),
            },
        ],
    };
    let path = persist_replace_recovery(app.project_root(), &operation).unwrap();
    let notices = recover_replace_groups(&mut app).unwrap();
    assert!(notices[0].contains("conflicts with externally changed scene Second"));
    assert_eq!(app.load_scene_text(first).unwrap().0, "fox");
    assert_eq!(app.load_scene_text(second).unwrap().0, "external edit");
    assert!(path.exists());
}

#[test]
fn stale_save_keeps_dirty_text_and_exposes_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let scenes = app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .map(|row| {
            (
                row.scene.id,
                row.scene.title,
                row.scene.status,
                row.actual_words,
            )
        })
        .collect();
    let mut state = AppState {
        app,
        temporary_project: false,
        project_persistence_failed: false,
        session_revision: None,
        scratch_guard: None,
        pending_close_start_screen: None,
        pending_project_close_check: None,
        pending_system_print: None,
        scenes,
        removed_scene_rows: Vec::new(),
        scene_move_target: None,
        structural_move_target: None,
        prose_move_target: None,
        editor: DocumentBuffers::from(vec![String::new()]),
        mode: None,
        prompt: String::new(),
        prompt_cursor: 0,
        prompt_selection_anchor: None,
        prompt_history: PromptEditHistory::default(),
        hidden_command_prefix_len: None,
        message: String::new(),
        help_panel: None,
        pending_scene_custom_field: None,
        pending_scene_split: None,
        pending_semantic_index_entry: None,
        pending_publication_replacement: None,
        pending_scene_custom_field_targets: Vec::new(),
        pending_owner_custom_field: None,
        pending_owner_custom_field_management: None,
        pending_book_publication_field: None,
        pending_scene_plotline_edit: None,
        pending_scene_character_edit: None,
        pending_scene_association_creation: None,
        pending_scene_query_name: None,
        pending_scene_query_custom_field: None,
        pending_scene_query_filters: Vec::new(),
        pending_bulk_scene_association: None,
        escape_return_context: None,
        pending_custom_field_definition: None,
        tutorial_preferences_path: user_tutorial_preferences_path(),
        tutorial_progress_label: None,
        command_palette: None,
        width: 80,
        editor_focus_mode: false,
        horizontal_split_ratio: default_split_ratio(),
        vertical_split_ratio: default_split_ratio(),
        writing_stats_enabled: false,
        typed_characters: 0,
        pasted_characters: 0,
        successful_saves: 0,
        writing_session: None,
        pending_reading_removal: None,
        pending_scene_removal: None,
        pending_content_unit_removal: None,
        pending_structural_node_removal: None,
        pending_series_book_removal: None,
        scrivener_import: None,
        series_form: None,
        book_type_dialog: None,
        recent_project_picker: None,
        recent_projects_path: None,
        last_file_browser_directory: None,
        file_browser: None,
        grammar_worker: None,
        plugin_host: None,
        plugin_host_error: None,
        plugin_permission_review: None,
        plugin_command_choices: Vec::new(),
        plugin_parameter_dialog: None,
        plugin_shortcut_dialog: None,
        plugin_proposal_preview: None,
        plugin_character_proposal_preview: None,
        plugin_character_update_preview: None,
        plugin_custom_metadata_preview: None,
        plugin_character_association_preview: None,
        plugin_outline_proposal_preview: None,
        plugin_outline_move_preview: None,
        plugin_relationship_proposal_preview: None,
        plugin_ai_request_preview: None,
        pending_plugin_ai_request: None,
        pending_plugin_run: None,
        function_bindings: default_bindings(),
        command_bindings: Vec::new(),
        context_command_bindings: Vec::new(),
        quit_requested: false,
        abandon_unsaved_project_changes: false,
        quit_after_project_save: false,
        close_after_project_save: false,
        pending_project_open: None,
        pending_project_browser: None,
        pending_command_sequence: None,
        keybinding_manager: None,
        clipboard: String::new(),
        format_clipboard: None,
        outline_clipboard: None,
        pending_terminal_clipboard: None,
        snippets: BTreeMap::new(),
        user_snippets: BTreeMap::new(),
        user_snippets_path: PathBuf::new(),
        registers: BTreeMap::new(),
        macros: BTreeMap::new(),
        recording_macro: None,
        command_macros: BTreeMap::new(),
        recording_command_macro: None,
        text_expansion: TextExpansionConfig::default(),
        user_text_expansion: TextExpansionConfig::default(),
        editor_preferences: EditorPreferences::default(),
        bookmarks: BTreeMap::new(),
        ephemeral_marks: BTreeMap::new(),
        kill_ring: Vec::new(),
        kill_ring_index: 0,
        last_yank: None,
        macro_preview: None,
        multi_replace_preview: None,
        snippet_preview: None,
        snippet_chooser: None,
        special_character_picker: None,
        structural_conversion: None,
        bulk_node_insert: None,
        challenge_setup: None,
        challenge_draft_picker: None,
        challenge_draft_save: None,
        scene_open_picker: None,
        character_choice_picker: None,
        scene_status_picker: None,
        analytics_export_picker: None,
        analytics_report_dialog: None,
        unicode_scope_picker: None,
        unicode_policy_dialog: None,
        editor_preferences_dialog: None,
        grammar_provider_dialog: None,
        unicode_paste_review: None,
        manuscript_status_settings: None,
        pending_replace: None,
        replace_preview_target: 0,
        replace_preview_match: 0,
        find_panel: None,
        active_challenge: None,
        menu: None,
        window_prefix_active: false,
        window_layout_picker: None,
        pane_states: PaneStates::for_workspace(Workspace::Outline),
        pane_layout: None,
        restore_pane_layout: None,
        pane_bounds: pane_layout::PaneRect {
            x: 0,
            y: 1,
            width: 80,
            height: 18,
        },
    };
    state.selected = 1;
    state.editor.saved_hash = String::new();
    state.editor.dirty = false;
    state.editor.undo_stack = Vec::new();
    state.editor.redo_stack = Vec::new();
    state.cursor = (0, 0);
    state.scroll = 0;
    state.editor_selection = None;
    state.open_selected().unwrap();
    state.insert('A');
    let (_, external_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&external_hash), "Another writer changed this.")
        .unwrap();
    state.save().unwrap();
    assert!(state.editor.dirty);
    assert!(state.message.contains("Save conflict/error"));
    assert_eq!(state.editor[0], "A");
}

#[test]
fn abandon_unsaved_project_changes_exits_without_touching_external_file_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved version")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["My in-memory edit".into()]);
    state.editor.dirty = true;
    fs::write(
        project.join("manuscript").join(format!("{scene}.md")),
        "Newer disk version",
    )
    .unwrap();

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)
        )
        .unwrap()
    );
    assert_eq!(state.mode, Some('q'));
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(state.editor.dirty);
    assert!(!state.message.is_empty());
    assert!(!handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap());
    assert_eq!(state.mode, None);
    assert_eq!(state.editor.join("\n"), "My in-memory edit");

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)
        )
        .unwrap()
    );
    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(state.abandon_unsaved_project_changes);
    assert_eq!(state.mode, None);
    assert!(state.editor.dirty);
    assert!(state.message.contains("existing disk versions preserved"));
    assert_eq!(state.editor.join("\n"), "My in-memory edit");
    assert_eq!(
        fs::read_to_string(project.join("manuscript").join(format!("{scene}.md"))).unwrap(),
        "Newer disk version"
    );
}

#[test]
fn close_without_saving_leaves_external_conflict_untouched_and_returns_to_start() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved version")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Local unsaved draft".into()]);
    state.editor.dirty = true;
    state.editor_preferences.backup_on_close = true;
    state.editor_preferences.backup_destination = project
        .join("forbidden-backup-inside-project")
        .display()
        .to_string();
    fs::write(
        project.join("manuscript").join(format!("{scene}.md")),
        "External version",
    )
    .unwrap();
    state.show_project_close_confirmation();

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    wait_for_project_close(&mut state);
    assert!(state.temporary_project);
    assert!(state.message.contains("Project closed"));
    assert_eq!(
        fs::read_to_string(project.join("manuscript").join(format!("{scene}.md"))).unwrap(),
        "External version"
    );
    assert!(!project.join("forbidden-backup-inside-project").exists());
}

#[test]
fn quit_without_saving_restores_the_saved_baseline_without_recovery_when_conflict_free() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved version")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["Unsaved draft".into()]);
    state.editor.dirty = true;

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)
        )
        .unwrap()
    );
    assert!(
        state.prompt.contains("Save and Quit")
            && state.prompt.contains("Quit Without Saving")
            && state.prompt.contains("Cancel")
    );
    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(
        !state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty,
        "an explicit discard restores the saved baseline before exit when conflict-free"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        ["Saved version"]
    );
    assert_eq!(
        fs::read_to_string(project.join("manuscript").join(format!("{scene}.md"))).unwrap(),
        "Saved version"
    );
    let recovery = project.join(".writers-ide/recovery");
    assert_eq!(fs::read_dir(recovery).unwrap().count(), 0);
}

#[test]
fn save_conflict_discard_restores_explicit_baseline_not_newer_working_commit() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved copy")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["In-memory edits".into()]);
    state.editor.dirty = true;
    let (_, current_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&current_hash), "Newer disk copy")
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert_eq!(state.mode, Some('q'));
    assert!(state.editor.dirty);
    assert!(state.message.contains("unsaved"));
    assert!(state.message.contains("Project: Novel"));
    assert!(state.message.contains("Document: Scene"));
    assert!(state.message.contains("On-disk modified:"));
    assert!(state.prompt.contains("Quit Without Saving") && state.prompt.contains("Review"));
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert_eq!(state.mode, Some('R'));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Saved copy");
}

#[test]
fn quit_conflict_render_shows_save_failure_unsaved_state_and_recovery_keys() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved version")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved in-memory version".into()]);
    state.editor.dirty = true;
    let mut concurrent = WriterApp::open_project(&project).unwrap();
    let (_, disk_hash) = concurrent.load_scene_text(scene).unwrap();
    concurrent
        .save_scene_text(scene, Some(&disk_hash), "External on-disk version")
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('q'));
    assert!(state.editor.dirty);
    assert!(state.message.contains("remain unsaved"));
    assert!(state.message.contains("Project: Novel"));

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Save failed") || screen.contains("not saved"));
    assert!(screen.contains("UNSAVED"));
    assert!(screen.contains("Save Ctrl+S"));
    assert!(
        screen.contains("Menu") && screen.contains("Ctrl+/"),
        "{screen:?}"
    );
    assert!(
        screen.contains("? Help") || screen.contains("Help"),
        "{screen:?}"
    );
    assert!(screen.contains("Quit Without Saving") || screen.contains("Quit Without Sav"));
}

#[test]
fn quit_conflict_recovery_copy_preserves_external_database_commit() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original saved version")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["My in-memory edits".into()]);
    state.editor.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:recovery-probe", vec!["Unrelated".into()]);
    state.editor.activate("scratch-buffer:recovery-probe");

    let mut concurrent = WriterApp::open_project(&project).unwrap();
    let (_, current_hash) = concurrent.load_scene_text(scene).unwrap();
    concurrent
        .save_scene_text(scene, Some(&current_hash), "Newer on-disk version")
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(state.prompt.contains("Review (v)"));
    assert!(state.prompt.contains("Recovery Copy (r)"));

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );
    assert!(state.message.contains("separate recovery copy"));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Newer on-disk version"
    );
    let recovery_dir = project.join(".writers-ide/recovery");
    let recovery_files = fs::read_dir(&recovery_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(recovery_files.len(), 1);
    assert_eq!(
        fs::read_to_string(&recovery_files[0]).unwrap(),
        "My in-memory edits"
    );

    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(state.message.contains("existing disk versions preserved"));
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Newer on-disk version"
    );
}

#[test]
fn keeping_memory_after_review_requires_confirmation_and_saves_disk_copy_first() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Initial saved copy")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["My confirmed version".into()]);
    state.editor.dirty = true;
    let mut concurrent = WriterApp::open_project(&project).unwrap();
    let (_, current_hash) = concurrent.load_scene_text(scene).unwrap();
    concurrent
        .save_scene_text(scene, Some(&current_hash), "Concurrent saved copy")
        .unwrap();

    state
        .dispatch_registered_command_id("edit.resolve-save-conflict")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('K'));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Concurrent saved copy"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, Some('R'));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('k'), KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(state.mode, None);
    assert!(!state.editor.dirty);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "My confirmed version"
    );
    let recovery = project.join(".writers-ide/recovery");
    let copies = fs::read_dir(recovery)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 1);
    assert_eq!(
        fs::read_to_string(&copies[0]).unwrap(),
        "Concurrent saved copy"
    );
}

#[test]
fn recovery_storage_failure_blocks_unsafe_discard_and_retains_memory() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Disk version")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["Unsaved memory".into()]);
    state.editor.dirty = true;

    let recovery = project.join(".writers-ide/recovery");
    fs::remove_dir(&recovery).unwrap();
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    symlink(&outside, &recovery).unwrap();
    state
        .dispatch_registered_command_id("edit.resolve-save-conflict")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('R'));
    assert!(state.message.contains("Could not save the recovery copy"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Disk version");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)
        )
        .unwrap()
    );
    assert!(state.message.contains("existing disk versions preserved"));
    assert!(state.editor.dirty);
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
    assert_eq!(state.editor.join("\n"), "Unsaved memory");
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Disk version");
}

#[test]
fn discarding_singleton_scratch_clears_it_without_retiring_its_identity() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();
    let id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    state
        .editor
        .get_buffer_mut(&id)
        .unwrap()
        .replace_lines(vec!["unsaved note".into()]);
    state.editor.get_buffer_mut(&id).unwrap().dirty = true;

    state.finish_close_buffer(false, true).unwrap();

    assert_eq!(
        state.focused_registered_buffer_identity(),
        Some(id.as_str())
    );
    assert_eq!(state.editor.get_buffer(&id).unwrap().join("\n"), "");
    assert!(!state.editor.get_buffer(&id).unwrap().dirty);
    assert_eq!(
        state
            .loaded_buffer_choices()
            .iter()
            .filter(|choice| { choice.kind == "Scratch" && choice.id == id })
            .count(),
        1
    );
}

#[test]
fn custom_manuscript_statuses_render_their_project_labels() {
    let definitions = [story_core::ManuscriptStatusDefinition {
        status: SceneStatus::Custom(1),
        label: "Third Draft".into(),
        position: 0,
        enabled: true,
    }];
    assert_eq!(
        manuscript_status_label(SceneStatus::Custom(1), &definitions),
        "Third Draft"
    );
    assert_eq!(
        manuscript_status_label(SceneStatus::Archived, &definitions),
        "Archived"
    );
}

#[test]
fn new_projects_use_a_single_writing_canvas_with_persistent_menu_and_status() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["A sentence ready for drafting.".into()]);
    assert!(state.editor_focus_mode);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();

    let backend = ratatui::backend::TestBackend::new(80, 24);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("File"));
    assert!(rendered.contains("A sentence ready for drafting."));
    assert!(
        rendered.contains("Novel > Chapter One > Opening"),
        "{rendered:?}"
    );
    assert!(rendered.contains("[SAVED]"));
    assert!(rendered.contains("Saved"));
    assert!(state.message.starts_with("Saved at "));
    assert!(state.message.ends_with(" UTC"));
    assert!(!rendered.contains(&scene.to_string()));
    assert!(!rendered.contains("Scenes"));

    state.editor.dirty = true;
    state.message = "Save conflict/error: the file changed on disk".into();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let failed = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(failed.contains("[SAVE FAILED]"));

    state.editor.dirty = false;
    state.message = "Autosaved".into();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let autosaved = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(autosaved.contains("[AUTOSAVED]"));
}

#[test]
fn first_launch_opens_existing_manuscript_but_restores_saved_destination() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    open_default_manuscript_if_unrestored(&mut state, false).unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(scene));

    let mut resumed = AppState::new(state.app, default_bindings());
    resumed.refresh().unwrap();
    open_default_manuscript_if_unrestored(&mut resumed, true).unwrap();
    assert_eq!(resumed.workspace, Workspace::Dashboard);
    assert_eq!(resumed.focused_scene_id(), None);
}

#[test]
fn ctrl_o_opens_the_registered_project_browser() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL),
    )
    .unwrap();

    assert!(state.file_browser.is_some());
}

#[test]
fn reference_library_remove_and_restore_work_through_menus_without_touching_source() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let source = directory.path().join("reference.txt");
    fs::write(&source, "The observatory opens at midnight.").unwrap();
    let parsed = story_reading::import_reference(&source).unwrap();
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript text.")
        .unwrap();
    let reading = app
        .import_reading_document(&parsed, source.to_str().unwrap())
        .unwrap();
    let copied_path = project.join(app.get_reading_document(reading).unwrap().relative_path);
    let original_bytes = fs::read(&source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved manuscript edit".into()]);
    state.editor.dirty = true;
    state.workspace = Workspace::Reading;
    state.selected = 0;
    state.reading_document = Some(reading);
    state.set_reading_text(parsed.extracted_text);

    let research_menu = MENU_CATEGORIES
        .iter()
        .position(|item| *item == "Research")
        .unwrap();
    state.open_menu_category(research_menu);
    state.menu.as_mut().unwrap().selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "research.remove-reference")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.pending_reading_removal.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.app.list_reading_documents().unwrap().len(), 1);
    assert!(copied_path.exists());

    state.open_menu_category(research_menu);
    state.menu.as_mut().unwrap().selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "research.remove-reference")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.app.list_reading_documents().unwrap().is_empty());
    assert_eq!(state.app.list_removed_reading_documents().unwrap().len(), 1);
    assert!(copied_path.exists());
    assert_eq!(fs::read(&source).unwrap(), original_bytes);
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "Unsaved manuscript edit"
    );
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Saved manuscript text."
    );

    state.open_menu_category(research_menu);
    state.menu.as_mut().unwrap().selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "research.removed-references")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.reading_removed_list);
    state.open_menu_category(research_menu);
    state.menu.as_mut().unwrap().selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "research.restore-reference")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state
            .app
            .list_removed_reading_documents()
            .unwrap()
            .is_empty()
    );
    assert_eq!(state.app.list_reading_documents().unwrap().len(), 1);
    assert!(!state.app.get_reading_document(reading).unwrap().archived);
    assert_eq!(fs::read(&source).unwrap(), original_bytes);
}

#[test]
fn selected_passage_readability_is_a_labeled_snapshot_and_groups_in_linguistics() {
    let snapshot = AnalyticsSelectionSnapshot {
        source_label: "Scene · Opening".into(),
        language: "en-GB".into(),
        text: "The river bends beneath the hill. Mara walks toward the station.".into(),
        source_span: None,
    };
    let rows = analytics_selection_readability_rows(&snapshot);
    assert!(
        rows.iter()
            .any(|row| { row == "Selection readability · Scene · Opening · en-GB" })
    );
    assert!(rows.iter().any(|row| {
        row.starts_with("Selection detail · Scene · Opening · Readability · Flesch Reading Ease")
    }));
    assert!(rows.iter().any(|row| {
        row.starts_with("Selection scope · captured manuscript text from Scene · Opening")
    }));
    assert!(rows.contains(&"Selection source · Return to captured manuscript passage".into()));
    let sections = analytics_sections(&rows);
    let linguistic = sections
        .iter()
        .find(|(category, _)| category == "Linguistic Analysis")
        .unwrap();
    let selected = analytics_subsections(&linguistic.0, &linguistic.1)
        .into_iter()
        .find(|subsection| subsection.title == "Selected passage")
        .unwrap();
    assert_eq!(selected.rows, rows);
}

#[test]
fn saved_query_is_a_dynamic_virtual_collection_and_opens_by_id() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let matching = app.create_scene(chapter, "Matching", 1).unwrap();
    let query = story_core::SavedSceneQuery {
        id: story_core::QueryId::new(),
        name: "Drafting scenes".into(),
        description: String::new(),
        filters: vec![story_core::SceneQueryFilter::Status(SceneStatus::Drafting)],
    };
    app.save_scene_query(&query).unwrap();
    let scenes = app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .map(|row| {
            (
                row.scene.id,
                row.scene.title,
                row.scene.status,
                row.actual_words,
            )
        })
        .collect::<Vec<_>>();
    let mut state = AppState {
        app,
        temporary_project: false,
        project_persistence_failed: false,
        session_revision: None,
        scratch_guard: None,
        pending_close_start_screen: None,
        pending_project_close_check: None,
        pending_system_print: None,
        scenes: scenes.into_iter().take(1).collect(),
        removed_scene_rows: Vec::new(),
        scene_move_target: None,
        structural_move_target: None,
        prose_move_target: None,
        editor: DocumentBuffers::from(vec![String::new()]),
        mode: None,
        prompt: String::new(),
        prompt_cursor: 0,
        prompt_selection_anchor: None,
        prompt_history: PromptEditHistory::default(),
        hidden_command_prefix_len: None,
        message: String::new(),
        help_panel: None,
        pending_scene_custom_field: None,
        pending_scene_split: None,
        pending_semantic_index_entry: None,
        pending_publication_replacement: None,
        pending_scene_custom_field_targets: Vec::new(),
        pending_owner_custom_field: None,
        pending_owner_custom_field_management: None,
        pending_book_publication_field: None,
        pending_scene_plotline_edit: None,
        pending_scene_character_edit: None,
        pending_scene_association_creation: None,
        pending_scene_query_name: None,
        pending_scene_query_custom_field: None,
        pending_scene_query_filters: Vec::new(),
        pending_bulk_scene_association: None,
        escape_return_context: None,
        pending_custom_field_definition: None,
        tutorial_preferences_path: user_tutorial_preferences_path(),
        tutorial_progress_label: None,
        command_palette: None,
        width: 80,
        editor_focus_mode: false,
        horizontal_split_ratio: default_split_ratio(),
        vertical_split_ratio: default_split_ratio(),
        writing_stats_enabled: false,
        typed_characters: 0,
        pasted_characters: 0,
        successful_saves: 0,
        writing_session: None,
        pending_reading_removal: None,
        pending_scene_removal: None,
        pending_content_unit_removal: None,
        pending_structural_node_removal: None,
        pending_series_book_removal: None,
        scrivener_import: None,
        series_form: None,
        book_type_dialog: None,
        recent_project_picker: None,
        recent_projects_path: None,
        last_file_browser_directory: None,
        file_browser: None,
        grammar_worker: None,
        plugin_host: None,
        plugin_host_error: None,
        plugin_permission_review: None,
        plugin_command_choices: Vec::new(),
        plugin_parameter_dialog: None,
        plugin_shortcut_dialog: None,
        plugin_proposal_preview: None,
        plugin_character_proposal_preview: None,
        plugin_character_update_preview: None,
        plugin_custom_metadata_preview: None,
        plugin_character_association_preview: None,
        plugin_outline_proposal_preview: None,
        plugin_outline_move_preview: None,
        plugin_relationship_proposal_preview: None,
        plugin_ai_request_preview: None,
        pending_plugin_ai_request: None,
        pending_plugin_run: None,
        function_bindings: default_bindings(),
        command_bindings: Vec::new(),
        context_command_bindings: Vec::new(),
        quit_requested: false,
        abandon_unsaved_project_changes: false,
        quit_after_project_save: false,
        close_after_project_save: false,
        pending_project_open: None,
        pending_project_browser: None,
        pending_command_sequence: None,
        keybinding_manager: None,
        clipboard: String::new(),
        format_clipboard: None,
        outline_clipboard: None,
        pending_terminal_clipboard: None,
        snippets: BTreeMap::new(),
        user_snippets: BTreeMap::new(),
        user_snippets_path: PathBuf::new(),
        registers: BTreeMap::new(),
        macros: BTreeMap::new(),
        recording_macro: None,
        command_macros: BTreeMap::new(),
        recording_command_macro: None,
        text_expansion: TextExpansionConfig::default(),
        user_text_expansion: TextExpansionConfig::default(),
        editor_preferences: EditorPreferences::default(),
        bookmarks: BTreeMap::new(),
        ephemeral_marks: BTreeMap::new(),
        kill_ring: Vec::new(),
        kill_ring_index: 0,
        last_yank: None,
        macro_preview: None,
        multi_replace_preview: None,
        snippet_preview: None,
        snippet_chooser: None,
        special_character_picker: None,
        structural_conversion: None,
        bulk_node_insert: None,
        challenge_setup: None,
        challenge_draft_picker: None,
        challenge_draft_save: None,
        scene_open_picker: None,
        character_choice_picker: None,
        scene_status_picker: None,
        analytics_export_picker: None,
        analytics_report_dialog: None,
        unicode_scope_picker: None,
        unicode_policy_dialog: None,
        editor_preferences_dialog: None,
        grammar_provider_dialog: None,
        unicode_paste_review: None,
        manuscript_status_settings: None,
        pending_replace: None,
        replace_preview_target: 0,
        replace_preview_match: 0,
        find_panel: None,
        active_challenge: None,
        menu: None,
        window_prefix_active: false,
        window_layout_picker: None,
        pane_states: PaneStates::for_workspace(Workspace::Search),
        pane_layout: None,
        restore_pane_layout: None,
        pane_bounds: pane_layout::PaneRect {
            x: 0,
            y: 1,
            width: 80,
            height: 18,
        },
    };
    state.editor.saved_hash = String::new();
    state.editor.dirty = false;
    state.editor.undo_stack = Vec::new();
    state.editor.redo_stack = Vec::new();
    state.cursor = (0, 0);
    state.scroll = 0;
    state.editor_selection = None;
    state.mode = Some(':');
    state.prompt = format!("query {}", query.id);
    state.command().unwrap();
    assert_eq!(state.query_view, Some(query.id));
    assert!(workspace_items(&state).is_empty());
    let mut scene = state.app.get_scene(matching).unwrap().scene;
    scene.status = SceneStatus::Drafting;
    state.app.update_scene_metadata(&scene).unwrap();
    let rows = workspace_items(&state);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].starts_with("[ ] Matching"));
    assert_eq!(state.scenes.len(), 2);
    assert_eq!(state.scenes[0].0, first);
    assert_eq!(state.scenes[1].0, matching);
    state.selected = 10;
    state.open_selected().unwrap();
    assert_eq!(state.focused_scene_id(), Some(matching));
    assert_eq!(state.workspace, Workspace::Editor);
    let mut scene = state.app.get_scene(matching).unwrap().scene;
    scene.status = SceneStatus::Idea;
    state.app.update_scene_metadata(&scene).unwrap();
    state.workspace = Workspace::Search;
    state.open_selected().unwrap();
    assert_eq!(state.message, "Saved query has no matching scenes");
    assert_eq!(state.scenes.len(), 2);
    state.mode = Some(':');
    state.prompt = "query-clear".into();
    state.command().unwrap();
    assert_eq!(state.query_view, None);
    assert_eq!(workspace_items(&state).len(), 2);
}

#[test]
fn tutorial_uses_a_separate_sample_project_and_keeps_original_prose_intact() {
    let dir = tempfile::tempdir().unwrap();
    let original_path = dir.path().join("Original Novel");
    let mut original = WriterApp::create_project(&original_path, "Original Novel").unwrap();
    let chapter = original.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = original.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = original.load_scene_text(scene).unwrap();
    original
        .save_scene_text(scene, Some(&hash), "Author's existing manuscript.")
        .unwrap();
    let demo_path = dir.path().join("tutorial/sample-project");
    let preferences_path = dir.path().join("config/tutorial-state.json");
    let mut state = AppState::new(original, default_bindings());
    state.refresh().unwrap();

    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::QuickStart,
            demo_path.clone(),
            preferences_path.clone(),
        )
        .unwrap();

    assert_eq!(state.app.project_root(), demo_path);
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Tutorial ·")
    );
    let sample = state.app.list_scenes(false).unwrap();
    assert_eq!(sample.len(), 1);
    assert!(
        state
            .app
            .load_scene_text(sample[0].scene.id)
            .unwrap()
            .0
            .contains("disposable tutorial scene")
    );
    let reopened_original = WriterApp::open_project(&original_path).unwrap();
    assert_eq!(
        reopened_original.load_scene_text(scene).unwrap().0,
        "Author's existing manuscript."
    );
    let preferences = onboarding::load(&preferences_path).unwrap();
    let progress = preferences.active_tutorial.unwrap();
    assert_eq!(progress.track, onboarding::TutorialTrack::QuickStart);
    assert_eq!(progress.step, 0);
    assert_eq!(
        PathBuf::from(progress.return_project),
        original_path.canonicalize().unwrap()
    );
}

#[test]
fn tutorial_return_preserves_startup_temporary_project_across_restart() {
    let directory = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let original = scratch.path().join("Temporary Start Project");
    let app = WriterApp::create_project(&original, "Temporary Start Project").unwrap();
    let demo = directory.path().join("tutorial");
    let preferences = directory.path().join("preferences/tutorial.json");
    let mut state = AppState::new(app, default_bindings());
    state.temporary_project = true;
    state.scratch_guard = Some(scratch);
    state.app.create_character("Working character").unwrap();
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::QuickStart,
            demo.clone(),
            preferences.clone(),
        )
        .unwrap();
    let progress = onboarding::load(&preferences)
        .unwrap()
        .active_tutorial
        .unwrap();
    let preserved = PathBuf::from(progress.return_project);
    assert!(is_staged_project(&preserved));
    assert!(!original.exists());
    drop(state);

    let mut resumed = AppState::new(WriterApp::open_project(&demo).unwrap(), default_bindings());
    resumed.tutorial_preferences_path = preferences;
    resumed.exit_tutorial().unwrap();
    assert_eq!(resumed.app.project_root(), preserved);
    assert!(resumed.temporary_project);
    assert!(resumed.app.project_has_unsaved_changes().unwrap());
    assert_eq!(
        resumed.app.list_characters().unwrap()[0].name,
        "Working character"
    );
    drop(resumed);
    fs::remove_dir_all(preserved).unwrap();
    // Save As migration backups may remain alongside the staged project;
    // this test's thread-scoped staging root is disposable and isolated.
    fs::remove_dir_all(staged_projects_root()).unwrap();
}

#[test]
fn tutorial_cold_entry_and_warm_resume_are_measured_and_restore_context() {
    use std::time::Instant;

    let dir = tempfile::tempdir().unwrap();
    let original = WriterApp::create_project(dir.path().join("Original"), "Original").unwrap();
    let demo_path = dir.path().join("Tutorial");
    let preferences_path = dir.path().join("prefs/tutorial-state.json");
    let mut state = AppState::new(original, default_bindings());

    let cold_start = Instant::now();
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path,
            preferences_path.clone(),
        )
        .unwrap();
    let cold_entry = cold_start.elapsed();
    state.exit_tutorial().unwrap();

    let warm_start = Instant::now();
    state.resume_tutorial_at(&preferences_path).unwrap();
    let warm_resume = warm_start.elapsed();

    eprintln!(
        "tutorial timing (disposable project): cold entry {cold_entry:?}, warm resume {warm_resume:?}"
    );
    // The full terminal suite performs several concurrent, disk-heavy
    // integration tests. Keep a generous ceiling here to catch a stuck
    // entry path without making machine load look like a tutorial defect.
    assert!(
        cold_entry < std::time::Duration::from_secs(15),
        "cold tutorial entry should not block for more than fifteen seconds: {cold_entry:?}"
    );
    assert!(
        warm_resume < std::time::Duration::from_secs(5),
        "tutorial resume should not block for more than five seconds: {warm_resume:?}"
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .is_some_and(|panel| panel.title.starts_with("Tutorial ·"))
    );
    assert_eq!(
        state.app.get_project().unwrap().title,
        "Writer's IDE Tutorial Sample"
    );
}

#[test]
fn first_run_start_screen_offers_project_actions_before_the_new_project_browser() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Temporary"), "Temporary").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.tutorial_preferences_path = directory.path().join("preferences/tutorial.json");
    state.help_panel = Some(welcome_panel(false));

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    for choice in [
        "Resume Last Project",
        "New Project",
        "Open Project",
        "Recent Projects",
        "Import Scrivener Project",
        "Guided Tour",
        "Quick Start",
    ] {
        assert!(rendered.contains(choice), "missing {choice}: {rendered}");
    }
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.help_panel.as_ref().unwrap().scroll, 1);
    assert!(state.file_browser.is_none());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::NewProject
    );
    assert!(
        onboarding::load(&state.tutorial_preferences_path)
            .unwrap()
            .welcome_seen
    );
}

#[test]
fn navigation_tutorial_requires_verified_menu_write_save_explicit_view_switch_and_resume() {
    let directory = tempfile::tempdir().unwrap();
    let original_path = directory.path().join("Original");
    let app = WriterApp::create_project(&original_path, "Original").unwrap();
    let demo_path = directory.path().join("Tutorial");
    let preferences_path = directory.path().join("prefs/tutorial.json");
    let mut state = AppState::new(app, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path.clone(),
            preferences_path.clone(),
        )
        .unwrap();

    state.advance_tutorial(1).unwrap();
    assert_eq!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .step,
        0,
        "F6 must not skip the navigation practice"
    );
    assert!(state.message.contains("Complete the current practice"));

    state.record_tutorial_action("write");
    assert!(state.message.contains("step is not complete"));
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .is_empty()
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu.is_some());
    assert!(
        state.help_panel.is_some(),
        "practice card stays visible in menu"
    );
    assert_eq!(tutorial_next_action(&state), Some("navigate-menu"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Dashboard);
    assert_eq!(
        state.menu.unwrap().top,
        0,
        "wrong action keeps menu context"
    );
    for _ in 0..4 {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(tutorial_next_action(&state), Some("outline-select"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Dashboard);
    assert_eq!(state.menu.unwrap().top, NAVIGATE_MENU_INDEX);
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(tutorial_next_action(&state), Some("outline"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(
        state.help_panel.is_some(),
        "practice card follows navigation"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::SHIFT),
    )
    .unwrap();
    for character in " additional words".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(!state.editor.dirty);
    assert!(
        state.editor.join("\n").contains("X additional words"),
        "tutorial input filtering must let an author finish writing after the first verified character"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.workspace,
        Workspace::Editor,
        "idle Esc pauses the tutorial without switching the displayed view"
    );
    assert!(state.help_panel.is_none());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    for _ in 0..MENU_CATEGORIES.len() {
        if MENU_CATEGORIES[state.menu.unwrap().top] == "View" {
            break;
        }
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    let visible_view = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "view.outline")
        .or_else(|| {
            state
                .menu_visible_entries()
                .iter()
                .position(|command| command.id == "view.cards")
        })
        .expect("View menu exposes an outliner presentation");
    state.menu.as_mut().unwrap().selected = visible_view;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    if state.workspace != Workspace::Outline {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
        )
        .unwrap();
        for _ in 0..MENU_CATEGORIES.len() {
            if MENU_CATEGORIES[state.menu.unwrap().top] == "View" {
                break;
            }
            handle(
                &mut state,
                KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            )
            .unwrap();
        }
        let outline = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == "view.cards")
            .expect("Scene Cards menu exposes the Outline presentation toggle");
        state.menu.as_mut().unwrap().selected = outline;
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("show-outline"),
        "explicit View command did not record the tutorial action: {}",
        state.message
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    for _ in 0..=MENU_CATEGORIES.len() {
        if MENU_CATEGORIES[state.menu.unwrap().top] == "Help" {
            break;
        }
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(MENU_CATEGORIES[state.menu.unwrap().top], "Help");
    assert!(
        state
            .menu_visible_entries()
            .get(state.menu.unwrap().selected)
            .is_some_and(|command| command.id == "help.resume-tutorial")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state
            .tutorial_progress_label
            .as_deref()
            .unwrap()
            .contains("1/6")
    );
    state.advance_tutorial(1).unwrap();
    let progress = onboarding::load(&preferences_path)
        .unwrap()
        .active_tutorial
        .unwrap();
    assert_eq!(
        progress.step, 1,
        "verified actions: {:?}; message: {}",
        progress.verified_actions, state.message
    );
}

#[test]
fn tutorial_resume_restores_the_menu_context_for_the_next_unverified_action() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Original"), "Original").unwrap();
    let preferences_path = directory.path().join("prefs/tutorial.json");
    let demo_path = directory.path().join("Tutorial");
    let mut state = AppState::new(app, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path,
            preferences_path.clone(),
        )
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    for _ in 0..4 {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(tutorial_next_action(&state), Some("outline-select"));

    state.menu = None;
    state.switch(Workspace::Dashboard);
    state.resume_tutorial_at(&preferences_path).unwrap();

    let menu = state
        .menu
        .expect("menu restored at the expected lesson step");
    assert_eq!(MENU_CATEGORIES[menu.top], "Navigate");
    assert_eq!(tutorial_next_action(&state), Some("outline-select"));
    assert!(state.help_panel.is_some());
}

#[test]
fn tutorial_retry_skip_exit_and_resume_controls_restore_saved_step() {
    let directory = tempfile::tempdir().unwrap();
    let original_path = directory.path().join("Original");
    let app = WriterApp::create_project(&original_path, "Original").unwrap();
    let demo_path = directory.path().join("Tutorial");
    let preferences_path = directory.path().join("prefs/tutorial.json");
    let mut state = AppState::new(app, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path.clone(),
            preferences_path.clone(),
        )
        .unwrap();

    handle(&mut state, KeyEvent::new(KeyCode::F(4), KeyModifiers::NONE)).unwrap();
    assert!(state.message.contains("first tutorial step"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("menu")
    );
    handle(&mut state, KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)).unwrap();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .is_empty()
    );

    handle(&mut state, KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)).unwrap();
    assert_eq!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .step,
        1
    );
    handle(&mut state, KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE)).unwrap();
    assert_eq!(state.app.project_root(), original_path);
    assert!(state.help_panel.is_none());

    state.resume_tutorial_at(&preferences_path).unwrap();
    assert_eq!(state.app.project_root(), demo_path);
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Tutorial · Your sample book · 2/6"
    );
}

#[test]
fn first_save_promotes_temporary_project_as_a_complete_independent_copy() {
    let directory = tempfile::tempdir().unwrap();
    let temporary_root = directory.path().join("Temporary");
    let mut project =
        WriterApp::create_project(&temporary_root, "Temporary Start Project").unwrap();
    let chapter = project.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = project.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = project.load_scene_text(scene).unwrap();
    project
        .save_scene_text(scene, Some(&hash), "Beginning.")
        .unwrap();
    fs::create_dir_all(temporary_root.join(".git/objects/pack")).unwrap();
    fs::write(
        temporary_root.join(".git/config"),
        "[core]\nrepositoryformatversion = 0\n",
    )
    .unwrap();
    let git_config = fs::read(temporary_root.join(".git/config")).unwrap();
    fs::create_dir_all(temporary_root.join("attachments")).unwrap();
    fs::write(
        temporary_root.join("attachments/research.txt"),
        "Research notes",
    )
    .unwrap();
    fs::create_dir_all(temporary_root.join("templates/empty-nested")).unwrap();
    fs::create_dir_all(temporary_root.join("exports")).unwrap();
    write_staged_project_marker(&temporary_root).unwrap();

    let mut state = AppState::new(project, default_bindings());
    state.temporary_project = true;
    state.open_scene(scene).unwrap();
    let mut temporary_screen =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    temporary_screen
        .draw(|frame| draw(frame, &mut state))
        .unwrap();
    let temporary_text = temporary_screen
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(temporary_text.contains("[TEMPORARY]"), "{temporary_text}");
    state
        .editor
        .replace_active(vec!["Beginning with saved changes.".into()]);
    state.editor.dirty = true;
    state.dispatch_registered(CommandAction::Save).unwrap();
    assert!(!state.editor.dirty);
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::SaveProjectAs
    );

    let parent = directory.path().to_owned();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = parent.clone();
    browser.entries = file_browser_entries(&parent).unwrap();
    browser.name = "Saved Novel".into();
    browser.focus = 2;
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.file_browser.as_ref().unwrap().overwrite_confirmed);
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    let destination = parent.join("Saved Novel");
    assert_eq!(state.app.project_root(), destination, "{}", state.message);
    assert!(!state.temporary_project);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Beginning with saved changes."
    );
    assert_eq!(
        fs::read(destination.join("attachments/research.txt")).unwrap(),
        b"Research notes"
    );
    assert_eq!(
        fs::read(destination.join(".git/config")).unwrap(),
        git_config
    );
    assert!(!destination.join(STAGED_PROJECT_MARKER).exists());
    assert!(!destination.join(STAGED_PROMOTION_INTENT).exists());
    assert!(destination.join("templates/empty-nested").is_dir());
    assert!(destination.join("exports").is_dir());
    assert!(
        !temporary_root.exists(),
        "successful promotion removes staged copy"
    );
    let reopened = WriterApp::open_project(&destination).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Beginning with saved changes."
    );
}

#[test]
fn interrupted_save_as_reopens_the_verified_permanent_copy_once() {
    let directory = tempfile::tempdir().unwrap();
    let staging_root = directory.path().join("staging");
    fs::create_dir(&staging_root).unwrap();
    let staged = staging_root.join("working-copy");
    let mut app = WriterApp::create_project(&staged, "Recovered Copy").unwrap();
    let project_id = app.get_project().unwrap().id.to_string();
    write_staged_project_marker(&staged).unwrap();
    let destination = directory.path().join("permanent");
    let archive = directory.path().join("project.zip");
    app.backup_project_archive(&archive).unwrap();
    WriterApp::restore_project_archive(&archive, &destination).unwrap();
    assert!(
        !destination.join(STAGED_PROJECT_MARKER).exists(),
        "archives omit the temporary-project marker"
    );
    let intent = serde_json::to_value(StagedPromotionIntent {
        version: 1,
        destination: destination.clone(),
        project_id,
    })
    .unwrap();
    write_json_atomically(&staged.join(STAGED_PROMOTION_INTENT), &intent).unwrap();

    let (promoted, conflicts) = reconcile_staged_promotions_from(&staging_root);

    assert_eq!(promoted, vec![destination.clone()]);
    assert!(conflicts.is_empty());
    assert!(!staged.exists());
    assert_eq!(
        WriterApp::open_project(destination)
            .unwrap()
            .get_project()
            .unwrap()
            .title,
        "Recovered Copy"
    );
}

#[test]
fn interrupted_save_as_preserves_both_projects_when_identity_conflicts() {
    let directory = tempfile::tempdir().unwrap();
    let staging_root = directory.path().join("staging");
    fs::create_dir(&staging_root).unwrap();
    let staged = staging_root.join("working-copy");
    let staged_app = WriterApp::create_project(&staged, "Working Copy").unwrap();
    write_staged_project_marker(&staged).unwrap();
    let destination = directory.path().join("existing");
    WriterApp::create_project(&destination, "Unrelated Project").unwrap();
    let intent = serde_json::to_value(StagedPromotionIntent {
        version: 1,
        destination: destination.clone(),
        project_id: staged_app.get_project().unwrap().id.to_string(),
    })
    .unwrap();
    write_json_atomically(&staged.join(STAGED_PROMOTION_INTENT), &intent).unwrap();

    let (promoted, conflicts) = reconcile_staged_promotions_from(&staging_root);

    assert!(promoted.is_empty());
    assert_eq!(conflicts.len(), 1);
    assert!(staged.join("project.toml").is_file());
    assert_eq!(
        WriterApp::open_project(destination)
            .unwrap()
            .get_project()
            .unwrap()
            .title,
        "Unrelated Project"
    );
}

#[test]
fn save_project_as_cancel_and_existing_destination_preserve_the_current_project() {
    let directory = tempfile::tempdir().unwrap();
    let current_path = directory.path().join("Current");
    let project = WriterApp::create_project(&current_path, "Current").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.temporary_project = true;
    let existing = directory.path().join("Existing");
    fs::create_dir(&existing).unwrap();
    fs::write(existing.join("keep.txt"), "do not overwrite").unwrap();

    state
        .dispatch_registered_command_id("file.save-as")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.name = "Existing".into();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        fs::read(existing.join("keep.txt")).unwrap(),
        b"do not overwrite"
    );
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    assert!(state.file_browser.is_none());
    assert_eq!(state.app.project_root(), current_path);
    assert!(state.temporary_project);
}

#[test]
fn temporary_project_quit_requires_a_permanent_save_or_explicit_discard() {
    let directory = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.temporary_project = true;
    state.request_quit();
    assert!(state.prompt.contains("Save Project and Quit"));
    assert!(!state.quit_requested);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::SaveProjectAs
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.file_browser.is_none());
    assert_eq!(state.mode, Some('q'));
    assert!(!state.quit_requested);

    let should_quit = handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(should_quit);
    assert!(state.temporary_project);
}

#[test]
fn new_project_browser_creates_a_persistent_wide_managed_working_project() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("Projects");
    fs::create_dir(&root).unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.new-project")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = root.clone();
    browser.entries = file_browser_entries(&root).unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(4), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().focus, 2);
    assert!(state.message.contains("temporary storage"));
    let browser = state.file_browser.as_mut().unwrap();
    browser.name = "New Novel".into();
    browser.folder_name = "Novel Files".into();
    browser.folder_name_overridden = true;
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    let project_path = state.app.project_root().to_owned();
    assert!(project_path.starts_with(staged_projects_root()));
    assert!(project_path.join("project.toml").is_file());
    assert!(is_staged_project(&project_path));
    assert!(!root.join("Novel Files").exists());
    assert!(state.file_browser.is_none());
    assert_eq!(
        state.app.get_project().unwrap().book_type,
        story_core::BookType::Fiction
    );
    assert_eq!(state.app.get_project().unwrap().title, "New Novel");
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(state.app.list_scenes(false).unwrap().is_empty());
}

#[test]
fn cancelling_confirmed_new_project_does_not_create_its_folder() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.name = "Cancelled Novel".into();

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();

    assert!(!directory.path().join("Cancelled Novel").exists());
    assert_eq!(state.app.get_project().unwrap().title, "Current");
}

#[test]
fn new_project_defaults_to_fiction_and_creates_without_a_destination() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.current_dir = directory.path().to_owned();
        browser.name = "Unchosen".into();
    }
    assert_eq!(
        state.file_browser.as_ref().unwrap().new_project_book_type,
        Some(story_core::BookType::Fiction)
    );
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(state.app.project_root().starts_with(staged_projects_root()));
    assert_eq!(state.app.get_project().unwrap().title, "Unchosen");
    assert_eq!(state.workspace, Workspace::Outline);
}

#[test]
fn launch_without_project_argument_uses_disposable_startup_project_outside_home() {
    let (path, guard) = prepare_startup_project(None).unwrap();
    assert!(guard.is_some());
    assert!(path.starts_with(std::env::temp_dir()));
    assert_eq!(
        WriterApp::open_project(&path)
            .unwrap()
            .get_project()
            .unwrap()
            .title,
        "Temporary Start Project"
    );
    drop(guard);
    assert!(!path.exists());
}

#[test]
fn launch_with_project_argument_uses_that_project_without_startup_scratch() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Existing");
    WriterApp::create_project(&path, "Existing").unwrap();
    let (selected, guard) = prepare_startup_project(Some(path.clone())).unwrap();
    assert_eq!(selected, path);
    assert!(guard.is_none());
}

#[test]
fn new_project_dialog_is_compact_and_does_not_show_a_directory_picker() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().name, "My Novel");
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();

    assert!(rendered.contains("New Project"));
    assert!(!rendered.contains("Directory tree"));
    assert!(!rendered.contains("Folder contents"));
    assert!(!rendered.contains("Selected path:"));
    assert!(rendered.contains("Title"));
    assert!(rendered.contains("My Novel"), "{rendered}");
    assert!(rendered.contains("Fiction"));
    assert!(rendered.contains("Non-fiction"));
    assert!(rendered.contains("Create"));
    assert!(rendered.contains("Cancel"));
}

#[test]
fn file_browser_recognizes_directory_symlinks_as_navigable_folders() {
    use std::os::unix::fs::symlink;

    let directory = tempfile::tempdir().unwrap();
    let target = directory.path().join("target");
    let link = directory.path().join("linked-folder");
    fs::create_dir(&target).unwrap();
    symlink(&target, &link).unwrap();

    let entries = file_browser_entries(directory.path()).unwrap();
    assert!(entries.contains(&("linked-folder".into(), true)));
}

#[test]
fn file_browser_hides_dotfiles_by_default_and_supports_direct_path_entry() {
    let root = tempfile::tempdir().unwrap();
    let target = root.path().join("Library");
    fs::create_dir(&target).unwrap();
    fs::write(target.join(".private"), "private").unwrap();
    fs::write(target.join("Visible.txt"), "visible").unwrap();
    let entries = file_browser_entries(&target).unwrap();
    assert!(entries.iter().any(|(name, _)| name == "Visible.txt"));
    assert!(!entries.iter().any(|(name, _)| name == ".private"));
    assert!(
        file_browser_entries_with_hidden(&target, true)
            .unwrap()
            .iter()
            .any(|(name, _)| name == ".private")
    );

    let project = WriterApp::create_project(root.path().join("Project"), "Project").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::OpenProject)
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    set_file_browser_directory(browser, root.path().to_owned()).unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL))
        .unwrap();
    for character in target.display().to_string().chars() {
        state
            .handle_file_browser_key(KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE))
            .unwrap();
    }
    let target_text = target.display().to_string();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().path_input, target_text);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Directory:"), "{rendered}");
    assert!(rendered.contains("Library"), "{rendered}");
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().current_dir, target);
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE))
        .unwrap();
    let browser = state.file_browser.as_ref().unwrap();
    assert!(browser.show_hidden);
    assert!(browser.entries.iter().any(|(name, _)| name == ".private"));
}

#[test]
fn cancelling_file_browser_has_no_project_side_effect() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.new-project")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.name = "Never Created".into();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    assert!(!directory.path().join("Never Created").exists());
    assert!(state.file_browser.is_none());
    assert_eq!(state.message, "File selection cancelled");
}

#[test]
fn new_project_browser_rejects_parent_path_traversal() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let parent = directory.path().join("Parent");
    fs::create_dir(&parent).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.current_dir = parent;
        browser.name = "../Escaped".into();
    }
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(!directory.path().join("Escaped").exists());
    assert!(state.app.project_root().starts_with(staged_projects_root()));
    assert!(is_staged_project(state.app.project_root()));
}

#[test]
fn open_project_browser_opens_selected_project_folder() {
    let directory = tempfile::tempdir().unwrap();
    let current = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let target = directory.path().join("Target");
    drop(WriterApp::create_project(&target, "Target").unwrap());
    let mut state = AppState::new(current, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state
        .dispatch_registered_command_id("file.open-project")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|entry| entry.0 == "Target")
        .unwrap();
    // The highlighted folder remains openable from either pane.
    browser.focus = 0;
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.app.project_root(), target);
    assert_eq!(state.app.get_project().unwrap().title, "Target");
    assert!(state.file_browser.is_none());
}

#[test]
fn open_project_enter_opens_project_as_an_atomic_folder() {
    let directory = tempfile::tempdir().unwrap();
    let current = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let target = directory.path().join("Target");
    drop(WriterApp::create_project(&target, "Target").unwrap());
    let mut state = AppState::new(current, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state
        .dispatch_registered_command_id("file.open-project")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|entry| entry.0 == "Target")
        .unwrap();

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.project_root(), target);
    assert_eq!(state.app.get_project().unwrap().title, "Target");
    assert!(state.file_browser.is_none());
}

#[test]
fn open_project_enter_on_tree_project_opens_the_project_object() {
    let directory = tempfile::tempdir().unwrap();
    let current = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let target = directory.path().join("Target");
    drop(WriterApp::create_project(&target, "Target").unwrap());
    let mut state = AppState::new(current, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state
        .dispatch_registered_command_id("file.open-project")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = target.clone();
    browser.entries = file_browser_entries(&target).unwrap();
    browser.focus = 0;
    browser.tree_selected = file_browser_ancestors(&target).len() - 1;

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.project_root(), target);
    assert_eq!(state.app.get_project().unwrap().title, "Target");
    assert!(state.file_browser.is_none());
}

#[test]
fn open_project_browser_does_not_offer_new_folder_or_a_filename_field() {
    let directory = tempfile::tempdir().unwrap();
    let current = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(current, default_bindings());
    state
        .dispatch_registered_command_id("file.open-project")
        .unwrap();

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE))
        .unwrap();
    assert!(state.message.contains("only opens existing WIDE projects"));
    assert_eq!(
        fs::read_dir(directory.path()).unwrap().count(),
        1,
        "F7 must not create a folder in Open Project"
    );

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(!screen.contains("Name:"));
    assert!(!screen.contains("F7 New Folder"));
}

#[test]
fn help_is_reachable_from_dirty_quit_dialogue_via_f10_menu_and_returns_to_dialogue() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.mode = Some('q');
    state.prompt = "Save and Quit · Quit Without Saving · Cancel".into();
    state.message = "Choose how to leave the current unsaved text".into();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu.is_some());
    assert_eq!(state.mode, Some('q'));

    let help_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Help")
        .unwrap();
    let visible_menus = visible_menu_category_indices(&state);
    let help_position = visible_menus
        .iter()
        .position(|index| *index == help_menu)
        .unwrap();
    for _ in 0..help_position {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(state.menu.unwrap().top, help_menu);
    assert_eq!(state.menu_commands()[1].id, "help.context");
    state.menu.as_mut().unwrap().selected = 1;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.help_panel.is_some());
    assert_eq!(state.mode, Some('q'));

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());
    assert_eq!(state.mode, Some('q'));
    assert_eq!(state.prompt, "Save and Quit · Quit Without Saving · Cancel");
}

#[test]
fn backup_transition_prompts_describe_the_requested_project_action() {
    assert!(
        backup_policy::transition_progress_prompt(
            backup_policy::PendingBackupTransition::OpenProject
        )
        .contains("project-switch backup")
    );
    assert!(
        backup_policy::transition_failure_prompt(
            backup_policy::PendingBackupTransition::OpenProject
        )
        .contains("Open Anyway")
    );
    assert!(
        backup_policy::transition_failure_prompt(
            backup_policy::PendingBackupTransition::OpenProject
        )
        .contains("Cancel Open")
    );
    assert!(
        backup_policy::transition_failure_prompt(
            backup_policy::PendingBackupTransition::CloseProject
        )
        .contains("Close Anyway")
    );
}

#[test]
fn automatic_backup_preferences_are_discoverable_configurable_and_persisted() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    assert!(MENU_COMMON_COMMANDS[file_menu].contains(&"file.backup-preferences"));
    let command = command_by_id("file.backup-preferences").unwrap();
    assert_eq!(command.category, "File");
    state
        .dispatch_registered(CommandAction::OpenBackupPreferences)
        .unwrap();
    assert_eq!(
        state.editor_preferences_dialog.as_ref().unwrap().selected,
        10
    );

    let external = directory.path().join("mounted-backups");
    let dialog = state.editor_preferences_dialog.as_mut().unwrap();
    dialog.staged.backup_interval_minutes = 30;
    dialog.staged.backup_retention = 12;
    dialog.staged.backup_destination = external.to_string_lossy().into_owned();
    dialog.staged.automatic_backups = false;
    dialog.staged.backup_on_exit = false;
    dialog.staged.backup_on_close = false;
    dialog.staged.backup_changed_only = false;
    state
        .handle_editor_preferences_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    let stored = load_editor_preferences(&project).unwrap();
    assert!(!stored.automatic_backups);
    assert_eq!(stored.backup_interval_minutes, 30);
    assert_eq!(stored.backup_retention, 12);
    assert_eq!(stored.backup_destination, external.to_string_lossy());
    assert!(!stored.backup_on_exit);
    assert!(!stored.backup_on_close);
    assert!(!stored.backup_changed_only);
}

#[test]
fn backup_status_view_reports_no_successful_backup_without_claiming_one() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_backup_status().unwrap();

    let panel = state
        .help_panel
        .as_ref()
        .expect("backup status view opened");
    assert_eq!(panel.title, "Backup Status");
    assert!(
        panel
            .lines
            .iter()
            .any(|line| { line.contains("No successful automatic backup is recorded") })
    );
    assert!(state.message.contains("Backup Status"));
}

#[test]
fn continuous_selected_text_matches_projection_for_unicode_and_empty_sources() {
    let texts = [
        "café\nfirst".to_owned(),
        String::new(),
        "🖋️ end\nlast".to_owned(),
    ];
    let keys = ["scene:first", "scene:empty", "scene:last"];
    let mut buffers = DocumentBuffers::default();
    for (key, text) in keys.iter().zip(&texts) {
        buffers.seed_loaded_buffer(*key, text.split('\n').map(str::to_owned).collect());
    }
    let sources = keys
        .iter()
        .zip(&texts)
        .enumerate()
        .map(
            |(index, (key, text))| story_document::continuous_edit::DocumentSource {
                id: key,
                title: ["First", "Empty", "Last"][index],
                text,
            },
        )
        .collect::<Vec<_>>();
    let projection = story_document::continuous_edit::ContinuousProjection::new(&sources).unwrap();
    let cases = [
        (0, (0, 1), 0, (0, 5)),
        (0, (1, 0), 2, (0, 1)),
        (2, (0, 1), 0, (1, 0)),
    ];

    for (anchor_source, anchor, cursor_source, cursor) in cases {
        let anchor_byte = editor_position_byte(
            buffers.get_buffer(keys[anchor_source]).unwrap().lines(),
            anchor.0,
            anchor.1,
        );
        let cursor_byte = editor_position_byte(
            buffers.get_buffer(keys[cursor_source]).unwrap().lines(),
            cursor.0,
            cursor.1,
        );
        let (start, end) = if (anchor_source, anchor_byte) <= (cursor_source, cursor_byte) {
            (
                story_document::continuous_edit::DocumentPosition {
                    document_id: keys[anchor_source],
                    byte_offset: anchor_byte,
                },
                story_document::continuous_edit::DocumentPosition {
                    document_id: keys[cursor_source],
                    byte_offset: cursor_byte,
                },
            )
        } else {
            (
                story_document::continuous_edit::DocumentPosition {
                    document_id: keys[cursor_source],
                    byte_offset: cursor_byte,
                },
                story_document::continuous_edit::DocumentPosition {
                    document_id: keys[anchor_source],
                    byte_offset: anchor_byte,
                },
            )
        };
        let expected = projection.selected_text(start, end).unwrap();
        let mut pane = PaneState::new(4);
        pane.source_key = keys[cursor_source].into();
        pane.cursor = cursor;
        pane.continuous_edit = Some(pane_registry::ContinuousEditPane {
            root: Some(story_core::NodeId(uuid::Uuid::new_v4())),
            find_matches: Vec::new(),
            find_index: 0,
            sources: keys
                .iter()
                .zip(["First", "Empty", "Last"])
                .map(|(key, title)| pane_registry::ContinuousEditSource {
                    key: (*key).into(),
                    title: title.into(),
                })
                .collect(),
            selection_anchor: Some(pane_registry::ContinuousSelectionAnchor {
                source_key: keys[anchor_source].into(),
                byte_offset: anchor_byte,
            }),
        });
        assert_eq!(
            continuous_selected_text(&buffers, &pane, cursor),
            Some(expected),
            "selection from source {anchor_source} to source {cursor_source}"
        );
    }
}
