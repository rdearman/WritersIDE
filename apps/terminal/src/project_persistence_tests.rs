use super::*;

fn key(state: &mut AppState, code: KeyCode, modifiers: KeyModifiers) -> bool {
    handle_interactive_key(state, KeyEvent::new(code, modifiers))
}

fn wait_for_project_close_check(state: &mut AppState) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while state.project_transition.project_close_check_pending()
        && std::time::Instant::now() < deadline
    {
        state.poll_pending_project_close_check();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(
        !state.project_transition.project_close_check_pending(),
        "project close state inspection did not complete"
    );
}

fn wait_for_project_close(state: &mut AppState) {
    wait_for_project_close_check(state);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while state.project_transition.close_start_screen_pending()
        && std::time::Instant::now() < deadline
    {
        state.poll_pending_close_start_screen();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(
        !state.project_transition.close_start_screen_pending(),
        "project close start-screen preparation did not complete"
    );
    assert!(state.project_session.is_temporary(), "{}", state.message);
}

#[test]
fn session_recovery_extracts_dirty_manuscript_when_its_file_is_missing() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved work\nÉlodie").unwrap();
    state.save_session().unwrap();
    let session = state.session_path();
    let original = fs::read(&session).unwrap();
    fs::remove_file(root.join("manuscript").join(format!("{scene}.md"))).unwrap();
    drop(state);

    let output = directory.path().join("recovered");
    assert_eq!(session_recovery::extract(&session, &output).unwrap(), 1);
    assert_eq!(
        fs::read_to_string(output.join("recovered-001.txt")).unwrap(),
        "Unsaved work\nÉlodie"
    );
    assert_eq!(fs::read(session).unwrap(), original);
}

#[test]
fn temporary_project_quit_keeping_work_does_not_mark_it_for_discard() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("project");
    let mut app = WriterApp::create_project(&project, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    write_staged_project_marker(&project).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.project_session.set_temporary(true);
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Temporary work").unwrap();
    state.request_quit();
    assert!(key(&mut state, KeyCode::Char('k'), KeyModifiers::NONE));
    state.prepare_to_quit(false).unwrap();
    assert!(!project.join(".writers-ide/discard-on-exit").exists());
    drop(state);
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    let choice = reopened
        .loaded_buffer_choices()
        .into_iter()
        .find(|choice| choice.title == "Recovered manuscript: Scene")
        .unwrap();
    reopened.switch_to_buffer(&choice).unwrap();
    assert_eq!(
        reopened.focused_registered_buffer_text().unwrap(),
        "Temporary work"
    );
}

#[test]
fn quit_keeping_work_rejects_unattached_dirty_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let buffer = state.editor.get_buffer_mut("manuscript-editor").unwrap();
    buffer.replace_lines(vec!["Unattached work".into()]);
    buffer.dirty = true;
    state.request_quit();
    assert!(!key(&mut state, KeyCode::Char('k'), KeyModifiers::NONE));
    assert_eq!(state.mode, Some('q'));
    assert!(state.message.contains("unattached editor buffer"));
    assert!(state.editor.get_buffer("manuscript-editor").unwrap().dirty);
}

#[test]
fn quit_keeping_work_preserves_external_file_and_dirty_buffer_recovery() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved work").unwrap();
    let path = root.join("manuscript").join(format!("{scene}.md"));
    fs::write(&path, "External version").unwrap();
    state.request_quit();
    assert!(state.prompt.contains("Keep Work (k)"));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(48, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    for choice in ["Save(s)", "Keep(k)", "Discard(d)", "Cancel(Esc)"] {
        assert!(screen.contains(choice), "{choice} missing from {screen}");
    }
    assert!(key(&mut state, KeyCode::Char('k'), KeyModifiers::NONE));
    state.prepare_to_quit(false).unwrap();
    drop(state);

    let mut reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    reopened.restore_session().unwrap();
    let choice = reopened
        .loaded_buffer_choices()
        .into_iter()
        .find(|choice| choice.title == "Recovered manuscript: Scene")
        .unwrap();
    reopened.switch_to_buffer(&choice).unwrap();
    assert_eq!(
        reopened.focused_registered_buffer_text().unwrap(),
        "Unsaved work"
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "External version");
}

#[test]
fn session_recovery_copy_survives_scene_removal() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved work").unwrap();
    state.save_session().unwrap();
    state.app.archive_scene(scene).unwrap();
    drop(state);

    let mut reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    reopened.restore_session().unwrap();
    let choice = reopened
        .loaded_buffer_choices()
        .into_iter()
        .find(|choice| choice.title == "Recovered manuscript: Scene")
        .unwrap();
    reopened.switch_to_buffer(&choice).unwrap();
    assert_eq!(
        reopened.focused_registered_buffer_text().unwrap(),
        "Unsaved work"
    );
    assert_eq!(reopened.app.load_scene_text(scene).unwrap().0, "");
}

#[test]
fn session_recovery_copy_survives_external_manuscript_change() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved work").unwrap();
    state.save_session().unwrap();
    let path = root.join("manuscript").join(format!("{scene}.md"));
    fs::write(&path, "External version").unwrap();
    drop(state);

    let mut reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    reopened.restore_session().unwrap();
    let choice = reopened
        .loaded_buffer_choices()
        .into_iter()
        .find(|choice| choice.title == "Recovered manuscript: Scene")
        .unwrap();
    reopened.switch_to_buffer(&choice).unwrap();
    assert_eq!(
        reopened.focused_registered_buffer_text().unwrap(),
        "Unsaved work"
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "External version");
}

#[test]
fn session_recovers_dirty_manuscripts_as_independent_copies_after_conflict() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let unit = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved scene").unwrap();
    state.open_content_unit(unit).unwrap();
    state.insert_text_at_cursor("Unsaved prose").unwrap();
    state.save_session().unwrap();
    let (_, scene_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&scene_hash), "Newer scene")
        .unwrap();
    let (_, unit_hash) = state.app.load_content_unit_text(unit).unwrap();
    state
        .app
        .save_content_unit_text(unit, Some(&unit_hash), "Newer prose")
        .unwrap();
    drop(state);

    let mut reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    reopened.restore_session().unwrap();
    assert!(reopened.message.starts_with(RECOVERED_MANUSCRIPT_NOTICE));
    reopened.message = "Start screen".into();
    show_recovered_manuscript_notice(&mut reopened);
    show_recovered_manuscript_notice(&mut reopened);
    assert_eq!(
        reopened.message,
        format!("{RECOVERED_MANUSCRIPT_NOTICE} Start screen")
    );
    let choices = reopened.loaded_buffer_choices();
    for (title, text) in [
        ("Recovered manuscript: Scene", "Unsaved scene"),
        ("Recovered manuscript: Prose", "Unsaved prose"),
    ] {
        let choice = choices.iter().find(|choice| choice.title == title).unwrap();
        assert!(choice.dirty);
        reopened.switch_to_buffer(choice).unwrap();
        assert_eq!(reopened.focused_registered_buffer_text().unwrap(), text);
    }
    assert_eq!(
        reopened.app.load_scene_text(scene).unwrap().0,
        "Newer scene"
    );
    assert_eq!(
        reopened.app.load_content_unit_text(unit).unwrap().0,
        "Newer prose"
    );
    drop(reopened);
    let mut again = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    again.restore_session().unwrap();
    let choices = again.loaded_buffer_choices();
    assert!(
        choices
            .iter()
            .any(|choice| choice.title == "Recovered manuscript: Scene")
    );
    assert!(
        choices
            .iter()
            .any(|choice| choice.title == "Recovered manuscript: Prose")
    );
}

#[test]
fn crlf_manuscript_buffers_round_trip_without_duplicate_carriage_returns() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let unit = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let source = "First\r\nSecond\rinner\r\n";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let (_, hash) = app.load_content_unit_text(unit).unwrap();
    app.save_content_unit_text(unit, Some(&hash), source)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("editor-preferences line-ending crlf")
        .unwrap();
    state.open_scene(scene).unwrap();
    assert_eq!(
        state.focused_registered_buffer_text().unwrap(),
        "First\nSecond\rinner\n"
    );
    state.cursor = (0, 0);
    state.insert_text_at_cursor("Scene ").unwrap();
    state.open_content_unit(unit).unwrap();
    assert_eq!(
        state.focused_registered_buffer_text().unwrap(),
        "First\nSecond\rinner\n"
    );
    state.cursor = (0, 0);
    state.insert_text_at_cursor("Prose ").unwrap();
    state.save_project().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Scene First\r\nSecond\rinner\r\n"
    );
    assert_eq!(
        state.app.load_content_unit_text(unit).unwrap().0,
        "Prose First\r\nSecond\rinner\r\n"
    );
    state.save_session().unwrap();
    drop(state);
    let mut reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    reopened.restore_session().unwrap();
    assert_eq!(
        reopened.focused_registered_buffer_text().unwrap(),
        "Prose First\nSecond\rinner\n"
    );
    reopened.cursor = (0, 0);
    reopened.insert_text_at_cursor("Again ").unwrap();
    reopened.save_project().unwrap();
    assert_eq!(
        reopened.app.load_content_unit_text(unit).unwrap().0,
        "Again Prose First\r\nSecond\rinner\r\n"
    );
}

#[test]
fn keeping_conflicted_crlf_manuscript_preserves_both_versions() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "First\r\nSecond")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.line_ending = "crlf".into();
    state.open_scene(scene).unwrap();
    state.cursor = (0, 0);
    state.insert_text_at_cursor("Edited ").unwrap();
    fs::write(
        root.join("manuscript").join(format!("{scene}.md")),
        "External\r\nversion",
    )
    .unwrap();
    let recovery = state.keep_conflicted_memory_version().unwrap();
    assert_eq!(fs::read_to_string(recovery).unwrap(), "External\r\nversion");
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Edited First\r\nSecond"
    );
}

#[test]
fn project_save_dispatch_commits_hidden_documents_and_metadata_not_scratch() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    key(&mut state, KeyCode::Char('A'), KeyModifiers::NONE);
    state.open_scene(second).unwrap();
    key(&mut state, KeyCode::Char('B'), KeyModifiers::NONE);
    state.app.create_character("Character").unwrap();
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    key(&mut state, KeyCode::Char('S'), KeyModifiers::NONE);
    let scratch = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();

    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(
        !state.project_session.persistence_failed(),
        "{}",
        state.message
    );
    assert!(state.file_browser.is_none());
    assert!(state.editor.get_buffer(&scratch).unwrap().dirty);
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "B");
    assert!(!state.project_has_unsaved_changes());
    state.save_session().unwrap();
    drop(state);
    let mut reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
    reopened.restore_session().unwrap();
    assert_eq!(
        reopened.editor.get_buffer(&scratch).unwrap().join("\n"),
        "S"
    );
    assert!(reopened.editor.get_buffer(&scratch).unwrap().dirty);
    assert!(!reopened.app.project_has_unsaved_changes().unwrap());
}

#[test]
fn external_asset_changes_require_confirmation_before_leaving_project() {
    for change in ["modify", "delete", "add"] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let app = WriterApp::create_project(&root, "Project").unwrap();
        let asset = root.join("attachments/asset.txt");
        fs::create_dir_all(asset.parent().unwrap()).unwrap();
        fs::write(&asset, "Saved asset").unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.save_project().unwrap();
        match change {
            "modify" => fs::write(&asset, "External edit").unwrap(),
            "delete" => fs::remove_file(&asset).unwrap(),
            "add" => fs::write(root.join("attachments/added.txt"), "External asset").unwrap(),
            _ => unreachable!(),
        }

        assert!(!state.project_has_unsaved_changes(), "{change}");
        state.request_quit();
        assert_eq!(state.mode, Some('q'), "{change}");
        assert!(!state.project_transition.quit_requested(), "{change}");
        assert!(
            state
                .message
                .starts_with("Quit Without Saving leaves project files unchanged"),
            "{change}"
        );
        key(&mut state, KeyCode::Esc, KeyModifiers::NONE);
        state.request_close_project().unwrap();
        wait_for_project_close_check(&mut state);
        assert_eq!(state.mode, Some('X'), "{change}");
        assert!(
            state
                .message
                .starts_with("Close Without Saving leaves project files unchanged"),
            "{change}"
        );
        key(&mut state, KeyCode::Esc, KeyModifiers::NONE);
        state
            .dispatch_registered_command_id("file.new-project")
            .unwrap();
        assert_eq!(state.mode, Some('X'), "{change}");
        assert!(
            state
                .message
                .starts_with("Close Without Saving leaves project files unchanged"),
            "{change}"
        );
        key(&mut state, KeyCode::Esc, KeyModifiers::NONE);
        let target = directory.path().join("target");
        drop(WriterApp::create_project(&target, "Target").unwrap());
        state.request_open_project(target).unwrap();
        assert_eq!(state.mode, Some('X'), "{change}");
        assert!(
            state
                .message
                .starts_with("Discard may erase outside changes"),
            "{change}"
        );
        assert_eq!(state.app.project_root(), root);
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(48, 24)).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(
            screen.contains("Discard may erase outside changes"),
            "{change}"
        );
    }
}

#[test]
#[cfg(unix)]
fn quit_reports_failure_to_inspect_project_files() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let app = WriterApp::create_project(&root, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    fs::create_dir_all(root.join("attachments")).unwrap();
    std::os::unix::fs::symlink(directory.path(), root.join("attachments/link")).unwrap();
    state.request_quit();
    assert!(!state.project_transition.quit_requested());
    assert!(state.message.contains("Could not check project changes"));
    assert_eq!(state.prompt, QUIT_INSPECTION_FAILED_PROMPT);
    assert!(state.prompt.contains("Quit Without Saving (d)"));
    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::NONE));
    assert_eq!(state.mode, Some('q'));
    assert!(key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE));
    state.prepare_to_quit(false).unwrap();
    assert!(root.join("attachments/link").is_symlink());
    assert!(state.message.contains("existing disk versions preserved"));
}

#[test]
fn project_save_preflights_external_conflicts_before_writing_dirty_buffers() {
    for conflict in ["manuscript", "reference", "revision"] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let source = directory.path().join("reference.txt");
        fs::write(&source, "Imported reference").unwrap();
        let document = story_reading::import_reference(&source).unwrap();
        let mut app = WriterApp::create_project(&root, "Project").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let reading = app.import_reading_document(&document, "reference").unwrap();
        let reference = root.join(app.get_reading_document(reading).unwrap().relative_path);
        let mut state = AppState::new(app, default_bindings());
        state.save_project().unwrap();
        let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
        state.open_scene(first).unwrap();
        state.insert_text_at_cursor("Unsaved work").unwrap();
        state.open_scene(second).unwrap();
        state.insert_text_at_cursor("More work").unwrap();
        let external = if conflict == "reference" {
            reference
        } else {
            root.join("manuscript").join(format!("{second}.md"))
        };
        if conflict == "revision" {
            let (_, hash) = state.app.load_scene_text(second).unwrap();
            state
                .app
                .save_scene_text(second, Some(&hash), "External revision")
                .unwrap();
        } else {
            fs::write(&external, "External revision").unwrap();
        }

        assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert!(state.project_session.persistence_failed());
        assert!(
            state.message.contains("mismatch")
                || state.message.contains("modified externally")
                || state.message.contains("newer saved version"),
            "{conflict}: {}",
            state.message
        );
        assert_eq!(state.app.load_scene_text(first).unwrap().0, "");
        let buffer = state.editor.get_buffer(&format!("scene:{first}")).unwrap();
        assert!(buffer.dirty);
        assert_eq!(buffer.join("\n"), "Unsaved work");
        let buffer = state.editor.get_buffer(&format!("scene:{second}")).unwrap();
        assert!(buffer.dirty);
        assert_eq!(buffer.join("\n"), "More work");
        assert_eq!(fs::read_to_string(external).unwrap(), "External revision");
        assert_eq!(
            fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
        );
    }
}

#[test]
#[cfg(unix)]
fn replaced_database_blocks_project_save_before_dirty_buffers_are_flushed() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved work").unwrap();
    let database = root.join("story.db");
    let replacement = root.join("replacement.db");
    fs::copy(&database, &replacement).unwrap();
    let replacement_bytes = fs::read(&replacement).unwrap();
    fs::rename(&replacement, &database).unwrap();

    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(state.message.contains("database file was replaced"));
    assert_eq!(fs::read(database).unwrap(), replacement_bytes);
    let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert!(buffer.dirty);
    assert_eq!(buffer.join("\n"), "Unsaved work");
}

#[test]
fn external_database_commit_blocks_project_save_before_dirty_buffers_are_flushed() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Unsaved work").unwrap();
    let mut external = WriterApp::open_project(&root).unwrap();
    external.create_character("External character").unwrap();
    drop(external);

    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(state.message.contains("another connection"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
    assert_eq!(state.app.list_characters().unwrap().len(), 1);
    assert_eq!(
        fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
        baseline
    );
    let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert!(buffer.dirty);
    assert_eq!(buffer.join("\n"), "Unsaved work");
}

#[test]
fn damaged_save_manifest_cannot_leave_project_visibly_saved_or_quit_without_prompt() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let app = WriterApp::create_project(&root, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    assert_eq!(project_save_indicator(&state).0, "[SAVED]");
    fs::write(root.join(".writers-ide/explicit-save.json"), b"broken").unwrap();

    assert_eq!(project_save_indicator(&state).0, "[UNSAVED]");
    assert!(!key(&mut state, KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert_eq!(state.mode, Some('q'));
    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::NONE));
    assert!(state.message.contains("invalid explicit save"));
    assert_eq!(project_save_indicator(&state).0, "[SAVE FAILED]");
}

#[test]
fn missing_or_corrupt_save_baseline_does_not_flush_dirty_documents() {
    for missing in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut app = WriterApp::create_project(&root, "Project").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.save_project().unwrap();
        state.open_scene(scene).unwrap();
        state.insert_text_at_cursor("Unsaved work").unwrap();
        let baseline = root.join(".writers-ide/explicit-save.json");
        if missing {
            fs::remove_file(&baseline).unwrap();
        } else {
            fs::write(&baseline, b"broken baseline").unwrap();
        }

        assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert!(state.project_session.persistence_failed());
        assert!(
            state.message.contains(if missing {
                "baseline is unavailable"
            } else {
                "invalid explicit save"
            }),
            "{}",
            state.message
        );
        assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
        if missing {
            assert!(!baseline.exists());
        } else {
            assert_eq!(fs::read(&baseline).unwrap(), b"broken baseline");
        }
        let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
        assert!(buffer.dirty);
        assert_eq!(buffer.join("\n"), "Unsaved work");
        drop(state);
        let reopened = AppState::new(WriterApp::open_project(&root).unwrap(), default_bindings());
        assert!(reopened.message.contains("baseline unavailable"));
        if missing {
            assert!(reopened.message.contains("saved generations remain"));
            assert!(!baseline.exists());
        } else {
            assert_eq!(fs::read(&baseline).unwrap(), b"broken baseline");
        }
    }
}

#[test]
fn corrupt_explicit_generation_blocks_save_before_dirty_documents_are_flushed() {
    for saved_file in ["project.toml", "story.db"] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut app = WriterApp::create_project(&root, "Project").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.save_project().unwrap();
        let manifest_path = root.join(".writers-ide/explicit-save.json");
        let baseline = fs::read(&manifest_path).unwrap();
        let manifest: serde_json::Value = serde_json::from_slice(&baseline).unwrap();
        let generation = manifest["generation"].as_str().unwrap();
        let saved = root
            .join(".writers-ide/explicit")
            .join(generation)
            .join(saved_file);
        fs::write(&saved, b"damaged baseline").unwrap();
        state.open_scene(scene).unwrap();
        state.insert_text_at_cursor("Unsaved work").unwrap();

        assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert!(state.project_session.persistence_failed());
        assert!(
            state.message.contains("checksum mismatch"),
            "{}",
            state.message
        );
        assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
        assert_eq!(fs::read(manifest_path).unwrap(), baseline);
        assert_eq!(fs::read(saved).unwrap(), b"damaged baseline");
        let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
        assert!(buffer.dirty);
        assert_eq!(buffer.join("\n"), "Unsaved work");
    }
}

#[test]
fn project_save_preflights_stale_prose_buffer_before_writing_other_documents() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let unit = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Scene work").unwrap();
    state.open_content_unit(unit).unwrap();
    state.insert_text_at_cursor("Prose work").unwrap();
    let (_, hash) = state.app.load_content_unit_text(unit).unwrap();
    state
        .app
        .save_content_unit_text(unit, Some(&hash), "Newer prose")
        .unwrap();

    let error = state.save_project().unwrap_err().to_string();
    assert!(error.contains("Prose") && error.contains("newer saved version"));
    assert!(state.project_session.persistence_failed());
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
    assert_eq!(
        state.app.load_content_unit_text(unit).unwrap().0,
        "Newer prose"
    );
    for (id, text) in [
        (format!("scene:{scene}"), "Scene work"),
        (format!("content-unit:{unit}"), "Prose work"),
    ] {
        let buffer = state.editor.get_buffer(&id).unwrap();
        assert!(buffer.dirty);
        assert_eq!(buffer.join("\n"), text);
    }
}

#[test]
fn save_as_preserves_dirty_assembly_and_keeps_source_baseline_on_cancel() {
    check_save_as_preserves_dirty_assembly(false);
}

#[test]
fn temporary_first_save_preserves_dirty_assembly_and_recovers_after_cancel() {
    check_save_as_preserves_dirty_assembly(true);
}

fn check_save_as_preserves_dirty_assembly(temporary: bool) {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("source");
    let destination = directory.path().join("copy");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original").unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let id = format!("assembly-draft:{}", draft.id);
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    let baseline_path = root.join(".writers-ide/explicit-save.json");
    let baseline = fs::read(&baseline_path).unwrap();
    if temporary {
        write_staged_project_marker(&root).unwrap();
        state.project_session.set_temporary(true);
    }
    state.open_assembly_draft(draft.id).unwrap();
    let text = state.editor.get_buffer(&id).unwrap().join("\n");
    state.editor.replace_active(
        text.replace("Original", "Draft work")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    assert!(state.save_project_copy(&destination).is_err());
    assert!(!destination.exists());

    if temporary {
        assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    } else {
        state
            .dispatch_registered_command_id("file.save-as")
            .unwrap();
    }
    assert!(!state.editor.get_buffer(&id).unwrap().dirty);
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Draft work");
    assert_eq!(fs::read(&baseline_path).unwrap(), baseline);
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.app.project_root(), root);
    assert_eq!(fs::read(&baseline_path).unwrap(), baseline);

    if temporary {
        assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    } else {
        state
            .dispatch_registered_command_id("file.save-as")
            .unwrap();
    }
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.name = "copy".into();
    browser.focus = 2;
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.project_root(), destination);
    assert_eq!(
        state.focused_registered_buffer_identity(),
        Some(id.as_str())
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Draft work");
    assert_eq!(
        state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
        "Draft work"
    );
    assert!(!state.app.project_has_unsaved_changes().unwrap());
    if temporary {
        assert!(!root.exists());
        assert!(!state.project_session.is_temporary());
    } else {
        assert_eq!(fs::read(baseline_path).unwrap(), baseline);
    }
}

#[test]
fn project_switch_and_close_guard_dirty_assembly_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("source");
    let target = directory.path().join("target");
    let mut app = WriterApp::create_project(&root, "Source").unwrap();
    let other = WriterApp::create_project(&target, "Target").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original").unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let id = format!("assembly-draft:{}", draft.id);
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_assembly_draft(draft.id).unwrap();
    let text = state.editor.get_buffer(&id).unwrap().join("\n");
    state.editor.replace_active(
        text.replace("Original", "Unsaved draft")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;

    assert!(
        state
            .switch_to_project(target.clone(), "Open".into())
            .is_err()
    );
    assert!(
        state
            .switch_to_open_project(target.clone(), other, "Open".into())
            .is_err()
    );
    assert!(state.close_project_to_start_screen().is_err());
    assert_eq!(state.app.project_root(), root);
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Original");
    assert!(state.editor.get_buffer(&id).unwrap().dirty);
    assert!(
        state
            .editor
            .get_buffer(&id)
            .unwrap()
            .join("\n")
            .contains("Unsaved draft")
    );
    state.request_open_project(target).unwrap();
    assert_eq!(state.mode, Some('X'));
    assert!(state.editor.get_buffer(&id).unwrap().dirty);
}

#[test]
fn unattached_buffer_blocks_project_save_before_other_documents_are_flushed() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Scene work").unwrap();
    let unattached = state.editor.get_buffer_mut("manuscript-editor").unwrap();
    unattached.replace_lines(vec!["Unattached work".into()]);
    unattached.dirty = true;

    let error = state.save_all_before_transition("Compile").unwrap_err();
    assert!(error.to_string().contains("Compile was not started"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );
    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(state.message.contains("unattached editor buffer"));
    assert!(state.start_save_project_as().is_err());
    assert!(state.file_browser.is_none());
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
    let scene = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert!(scene.dirty);
    assert_eq!(scene.join("\n"), "Scene work");
    let unattached = state.editor.get_buffer("manuscript-editor").unwrap();
    assert!(unattached.dirty);
    assert_eq!(unattached.join("\n"), "Unattached work");
}

#[test]
fn save_key_checkpoints_active_challenge_without_saving_project() {
    for temporary in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("project");
        let mut app = WriterApp::create_project(&root, "Project").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Original").unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.save_project().unwrap();
        let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
        state.project_session.set_temporary(temporary);
        state.open_scene(scene).unwrap();
        state.prompt = format!("challenge-start 10 60 steady scene={scene}");
        state.command().unwrap();
        state.insert_text_at_cursor("Challenge work").unwrap();
        let challenge = state.writing_challenge.active().unwrap();
        let id = challenge.id.clone();
        let buffer_id = challenge.buffer_id.clone();

        assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert!(state.file_browser.is_none());
        assert!(!state.editor.get_buffer(&buffer_id).unwrap().dirty);
        assert!(state.message.contains("checkpointed separately"));
        let path = challenge_draft_path(&root.join(".writers-ide/recovery"), &id);
        let draft: ChallengeDraftFile = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(draft.text, "Challenge work");
        assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Original");
        assert_eq!(
            fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
            baseline
        );
    }
}

#[test]
fn failed_quit_save_reports_possible_partial_writes() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    let baseline = fs::read(root.join(".writers-ide/explicit-save.json")).unwrap();
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("New work").unwrap();
    let session = state.session_path();
    fs::remove_file(&session).unwrap();
    fs::create_dir(&session).unwrap();

    assert!(!key(&mut state, KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert_eq!(state.mode, Some('q'));
    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::NONE));
    assert_eq!(state.mode, Some('q'));
    assert!(state.project_session.persistence_failed());
    assert!(
        state
            .message
            .contains("some changes may already be written")
    );
    assert!(
        !state
            .message
            .contains("on-disk manuscript was not replaced")
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "New work");
    assert_eq!(
        fs::read(root.join(".writers-ide/explicit-save.json")).unwrap(),
        baseline
    );
}

#[test]
fn quit_discard_dispatch_restores_baseline_after_recovery_and_cancel_preserves_work() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("project");
    let mut app = WriterApp::create_project(&root, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    key(&mut state, KeyCode::Char('A'), KeyModifiers::NONE);
    key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL);
    key(&mut state, KeyCode::Char('B'), KeyModifiers::NONE);
    state.save_all_dirty_buffers().unwrap();
    state.save_session().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "AB");
    assert!(state.project_has_unsaved_changes());

    assert!(!key(&mut state, KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert!(!key(&mut state, KeyCode::Esc, KeyModifiers::NONE));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "AB");
    assert!(!key(&mut state, KeyCode::Char('q'), KeyModifiers::CONTROL));
    assert!(
        key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE),
        "{}",
        state.message
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "A");
    assert_eq!(state.cursor, (0, 1));
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "A"
    );
    drop(state);
    let reopened = WriterApp::open_project(root).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "A");
}

#[test]
fn assembly_draft_accepts_editor_input_undo_and_save_through_focused_pane() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original.")
        .unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let id = format!("assembly-draft:{}", draft.id);
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 3);
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let panes = state.pane_layout.as_ref().unwrap().panes();
    assert!(state.focus_manual_pane(panes[1]));
    state.open_assembly_draft(draft.id).unwrap();
    let original = state.editor.get_buffer(&id).unwrap().join("\n");
    state.cursor =
        editor_position_from_byte(&original, original.find("Original.").unwrap()).unwrap();

    key(&mut state, KeyCode::Char('N'), KeyModifiers::SHIFT);
    assert!(
        state
            .editor
            .get_buffer(&id)
            .unwrap()
            .join("\n")
            .contains("NOriginal.")
    );
    key(&mut state, KeyCode::Char('z'), KeyModifiers::CONTROL);
    assert_eq!(state.editor.get_buffer(&id).unwrap().join("\n"), original);
    key(&mut state, KeyCode::Char('y'), KeyModifiers::CONTROL);
    state.dispatch_registered_command_id("buffer.save").unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "NOriginal.");
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "NOriginal."
    );
    assert!(state.focus_manual_pane(panes[0]));
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.cursor, (0, 3));
}

#[test]
fn project_save_keeps_assembly_identity_and_discard_restores_all_loaded_project_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original.")
        .unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let id = format!("assembly-draft:{}", draft.id);
    let scene_id = format!("scene:{scene}");
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.open_assembly_draft(draft.id).unwrap();
    let original = state.editor.get_buffer(&id).unwrap().join("\n");
    state.editor.replace_active(
        original
            .replace("Original.", "First edit.")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL);
    assert!(
        !state.project_session.persistence_failed(),
        "{}",
        state.message
    );
    assert_eq!(
        state.focused_registered_buffer_identity(),
        Some(id.as_str())
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "First edit.");
    assert_eq!(
        state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
        "First edit."
    );
    let undo = state.editor.get_buffer(&scene_id).unwrap().undo_stack.len();
    state.open_scene(scene).unwrap();
    state.cursor = (0, 5);
    key(&mut state, KeyCode::Char('z'), KeyModifiers::CONTROL);
    assert_eq!(
        state.cursor,
        (0, 5),
        "assembly Save must not attribute the hidden scene edit to its own view"
    );
    key(&mut state, KeyCode::Char('y'), KeyModifiers::CONTROL);
    state.open_assembly_draft(draft.id).unwrap();
    key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL);
    assert_eq!(
        state.editor.get_buffer(&scene_id).unwrap().undo_stack.len(),
        undo
    );

    state.editor.replace_active(
        original
            .replace("Original.", "Second edit.")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    state.dispatch_registered_command_id("buffer.save").unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Second edit.");
    state.save_session().unwrap();
    state.discard_project_changes().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "First edit.");
    assert_eq!(
        state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
        "First edit."
    );
    assert!(
        state
            .editor
            .get_buffer(&id)
            .unwrap()
            .join("\n")
            .contains("First edit.")
    );
    assert!(!state.editor.get_buffer(&id).unwrap().dirty);

    let late = state.app.create_assembly_draft(assembly).unwrap();
    let late_id = format!("assembly-draft:{}", late.id);
    state.open_assembly_draft(late.id).unwrap();
    state.discard_project_changes().unwrap();
    assert!(state.editor.get_buffer(&late_id).is_none());
    assert_eq!(state.workspace, Workspace::Outline);
}

#[test]
fn assembly_save_preserves_independently_dirty_scene_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original.")
        .unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let draft_id = format!("assembly-draft:{}", draft.id);
    let scene_id = format!("scene:{scene}");
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    key(&mut state, KeyCode::Char('X'), KeyModifiers::NONE);
    let scene_text = state.editor.get_buffer(&scene_id).unwrap().join("\n");
    state.open_assembly_draft(draft.id).unwrap();
    let text = state.editor.get_buffer(&draft_id).unwrap().join("\n");
    state.editor.replace_active(
        text.replace("Original.", "Assembly edit.")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;

    for error in [
        state
            .dispatch_registered_command_id("buffer.save")
            .unwrap_err()
            .to_string(),
        state.save().unwrap_err().to_string(),
        state.save_project().unwrap_err().to_string(),
        state.start_save_project_as().unwrap_err().to_string(),
    ] {
        assert!(
            error.contains("separately open manuscript buffers"),
            "{error}"
        );
    }
    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(state.file_browser.is_none());
    assert!(
        state.message.contains("separately open manuscript buffers"),
        "{}",
        state.message
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Original.");
    assert_eq!(
        state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
        "Original."
    );
    assert_eq!(
        state.editor.get_buffer(&scene_id).unwrap().join("\n"),
        scene_text
    );
    assert!(state.editor.get_buffer(&scene_id).unwrap().dirty);
    assert!(state.editor.get_buffer(&draft_id).unwrap().dirty);

    state.persist_manuscript_buffer(&scene_id).unwrap();
    assert!(state.save_assembly_buffer(&draft_id).is_err());
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, scene_text);
    assert_eq!(
        state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
        "Assembly edit."
    );
    assert!(state.editor.get_buffer(&draft_id).unwrap().dirty);
}

#[test]
fn malformed_assembly_does_not_flush_other_dirty_documents_on_project_save() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, first, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let draft_id = format!("assembly-draft:{}", draft.id);
    let scene_id = format!("scene:{second}");
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_scene(second).unwrap();
    state.insert_text_at_cursor("Scene work").unwrap();
    state.open_assembly_draft(draft.id).unwrap();
    state.editor.replace_active(vec!["Invalid assembly".into()]);
    state.editor.dirty = true;

    let error = state.save_all_before_transition("Compile").unwrap_err();
    assert!(error.to_string().contains("Compile was not started"));
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    assert!(state.editor.get_buffer(&scene_id).unwrap().dirty);
    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(state.message.contains("expected stable scene marker"));
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    let scene = state.editor.get_buffer(&scene_id).unwrap();
    assert!(scene.dirty);
    assert_eq!(scene.join("\n"), "Scene work");
    let assembly = state.editor.get_buffer(&draft_id).unwrap();
    assert!(assembly.dirty);
    assert_eq!(assembly.join("\n"), "Invalid assembly");
}

#[test]
fn stale_assembly_does_not_flush_other_dirty_documents_on_project_save() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Original").unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, first, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let draft_id = format!("assembly-draft:{}", draft.id);
    let scene_id = format!("scene:{second}");
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_scene(second).unwrap();
    state.insert_text_at_cursor("Scene work").unwrap();
    state.open_assembly_draft(draft.id).unwrap();
    let text = state.editor.get_buffer(&draft_id).unwrap().join("\n");
    state.editor.replace_active(
        text.replace("Original", "Draft work")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    let (_, hash) = state.app.load_scene_text(first).unwrap();
    state
        .app
        .save_scene_text(first, Some(&hash), "Newer version")
        .unwrap();

    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(
        state
            .message
            .contains("changed outside this assembly draft")
    );
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "Newer version");
    assert_eq!(
        state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
        "Original"
    );
    assert!(state.editor.get_buffer(&scene_id).unwrap().dirty);
    assert!(state.editor.get_buffer(&draft_id).unwrap().dirty);
}

#[test]
fn overlapping_assembly_drafts_do_not_flush_other_dirty_documents_on_project_save() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Original").unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, first, 0).unwrap();
    let drafts = [
        app.create_assembly_draft(assembly).unwrap(),
        app.create_assembly_draft(assembly).unwrap(),
    ];
    let mut state = AppState::new(app, default_bindings());
    state.save_project().unwrap();
    state.open_scene(second).unwrap();
    state.insert_text_at_cursor("Scene work").unwrap();
    for (draft, replacement) in drafts.iter().zip(["First draft", "Second draft"]) {
        state.open_assembly_draft(draft.id).unwrap();
        let id = format!("assembly-draft:{}", draft.id);
        let text = state.editor.get_buffer(&id).unwrap().join("\n");
        state.editor.replace_active(
            text.replace("Original", replacement)
                .split('\n')
                .map(str::to_owned)
                .collect(),
        );
        state.editor.dirty = true;
    }

    assert!(!key(&mut state, KeyCode::Char('s'), KeyModifiers::CONTROL));
    assert!(state.project_session.persistence_failed());
    assert!(state.message.contains("drafts include the same scene"));
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "Original");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .unwrap()
            .dirty
    );
    for draft in &drafts {
        assert!(
            state
                .editor
                .get_buffer(&format!("assembly-draft:{}", draft.id))
                .unwrap()
                .dirty
        );
        assert_eq!(
            state.app.load_assembly_draft(draft.id).unwrap().items[0].text,
            "Original"
        );
    }
    let active = state
        .editor
        .get_buffer(&format!("assembly-draft:{}", drafts[1].id))
        .unwrap()
        .join("\n");
    state.editor.replace_active(
        active
            .replace("Second draft", "First draft")
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    state.save_project().unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "First draft");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "Scene work");
    for draft in &drafts {
        assert!(
            !state
                .editor
                .get_buffer(&format!("assembly-draft:{}", draft.id))
                .unwrap()
                .dirty
        );
    }
}

#[test]
fn legacy_assembly_save_refreshes_loaded_clean_scene_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let assembly = app.create_assembly("Assembly").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.open_assembly_draft(draft.id).unwrap();
    state.editor.replace_active(
        format!("{}X", format_assembly_draft(&draft))
            .split('\n')
            .map(str::to_owned)
            .collect(),
    );
    state.editor.dirty = true;
    state.save().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "X");
    let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert_eq!(buffer.join("\n"), "X");
    assert!(!buffer.dirty);
}

#[test]
fn scratch_save_browser_preserves_identity_undo_and_views_and_rejects_overwrite() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    key(&mut state, KeyCode::Char('A'), KeyModifiers::NONE);
    let id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    let depth = state.editor.get_buffer(&id).unwrap().undo_stack.len();
    state.dispatch_registered_command_id("buffer.save").unwrap();
    assert!(state.file_browser.is_some());
    key(&mut state, KeyCode::Esc, KeyModifiers::NONE);
    assert!(state.editor.get_buffer(&id).unwrap().dirty);
    assert_eq!(
        state.focused_registered_buffer_identity(),
        Some(id.as_str())
    );
    state.dispatch_registered_command_id("buffer.save").unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.name = "note.txt".into();
    browser.name_cursor = 8;
    key(&mut state, KeyCode::Enter, KeyModifiers::NONE);
    assert!(state.file_browser.is_none(), "{}", state.message);
    let destination = directory.path().join("note.txt");
    assert_eq!(fs::read_to_string(&destination).unwrap(), "A");
    let buffer = state.editor.get_buffer(&id).unwrap();
    assert_eq!(buffer.named_path.as_deref(), Some(destination.as_path()));
    assert!(!buffer.dirty);
    assert_eq!(buffer.undo_stack.len(), depth);
    assert_eq!(
        state.focused_registered_buffer_identity(),
        Some(id.as_str())
    );
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let other = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(other));
    let choice = state
        .loaded_buffer_choices()
        .into_iter()
        .find(|choice| choice.id == id)
        .unwrap();
    state.switch_to_buffer(&choice).unwrap();
    assert_eq!(
        state
            .pane_states
            .panes()
            .iter()
            .filter(|pane| pane.source_key == id)
            .count(),
        2
    );
    key(&mut state, KeyCode::Char('B'), KeyModifiers::NONE);
    state.dispatch_registered_command_id("buffer.save").unwrap();
    assert!(state.file_browser.is_none());
    assert_eq!(fs::read_to_string(&destination).unwrap(), "BA");
    state
        .dispatch_registered_command_id("buffer.save-as")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.name = "note.txt".into();
    key(&mut state, KeyCode::Enter, KeyModifiers::NONE);
    assert!(state.file_browser.is_some());
    assert_eq!(fs::read_to_string(&destination).unwrap(), "BA");
}

#[test]
fn scratch_save_rejects_project_destinations_and_preserves_unsaved_text() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    key(&mut state, KeyCode::Char('A'), KeyModifiers::NONE);
    let id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    state.dispatch_registered_command_id("buffer.save").unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = project.join("attachments");
    browser.name = "note.txt".into();
    browser.name_cursor = browser.name.len();
    key(&mut state, KeyCode::Enter, KeyModifiers::NONE);
    assert!(state.file_browser.is_some());
    assert!(state.message.contains("outside the project folder"));
    assert!(!project.join("attachments/note.txt").exists());
    assert!(state.editor.get_buffer(&id).unwrap().dirty);
    assert_eq!(state.editor.get_buffer(&id).unwrap().join("\n"), "A");

    #[cfg(unix)]
    {
        let alias = directory.path().join("alias");
        std::os::unix::fs::symlink(project.join("attachments"), &alias).unwrap();
        let error = state
            .save_named_buffer(&id, &alias.join("note.txt"), true)
            .unwrap_err();
        assert!(error.to_string().contains("outside the project folder"));
    }

    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.name = "note.txt".into();
    browser.name_cursor = browser.name.len();
    key(&mut state, KeyCode::Enter, KeyModifiers::NONE);
    assert!(state.file_browser.is_none(), "{}", state.message);
    assert_eq!(
        fs::read_to_string(directory.path().join("note.txt")).unwrap(),
        "A"
    );
}

#[test]
fn discard_requires_legacy_project_local_scratch_to_be_saved_elsewhere() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    key(&mut state, KeyCode::Char('A'), KeyModifiers::NONE);
    let id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    let legacy = project.join("attachments/legacy.txt");
    fs::write(&legacy, "A").unwrap();
    state.editor.get_buffer_mut(&id).unwrap().named_path = Some(legacy.clone());
    state.app.create_character("Working character").unwrap();
    let error = state.discard_project_changes().unwrap_err().to_string();
    assert!(error.contains("save it outside the project"), "{error}");
    assert_eq!(fs::read_to_string(&legacy).unwrap(), "A");
    assert!(state.project_has_unsaved_changes());
    let destination = directory.path().join("safe.txt");
    state.save_named_buffer(&id, &destination, true).unwrap();
    state.discard_project_changes().unwrap();
    assert_eq!(fs::read_to_string(destination).unwrap(), "A");
}

#[test]
fn temporary_project_discard_preserves_unsaved_scratch_on_close_and_quit() {
    for action in ["close", "quit"] {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("project");
        let app = WriterApp::create_project(&project, "Project").unwrap();
        write_staged_project_marker(&project).unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.project_session.set_temporary(true);
        state.app.create_character("Working character").unwrap();
        state
            .dispatch_registered_command_id("buffer.new-scratch")
            .unwrap();
        state.insert_text_at_cursor("Independent scratch").unwrap();
        let id = state
            .focused_registered_buffer_identity()
            .unwrap()
            .to_owned();

        if action == "close" {
            state.request_close_project().unwrap();
            assert_eq!(state.mode, Some('X'));
        } else {
            state.request_quit();
            assert_eq!(state.mode, Some('q'));
        }
        assert!(!key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE));
        let warning = state.message.to_ascii_lowercase();
        assert!(
            warning.contains("scratch")
                && (warning.contains("discard") || warning.contains("remain outside")),
            "{action}: {}",
            state.message
        );
        assert_eq!(
            state.editor.get_buffer(&id).unwrap().join("\n"),
            "Independent scratch"
        );
        assert!(state.editor.get_buffer(&id).unwrap().dirty);
        assert_eq!(
            state.app.list_characters().unwrap()[0].name,
            "Working character"
        );
        assert!(project.exists());
        assert!(!project.join(".writers-ide/discard-on-exit").exists());
        key(&mut state, KeyCode::Esc, KeyModifiers::NONE);
        let safe_scratch = directory.path().join("scratch.txt");
        state.save_named_buffer(&id, &safe_scratch, true).unwrap();
        if action == "close" {
            state.request_close_project().unwrap();
            assert!(!key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE));
            wait_for_project_close(&mut state);
            assert!(!project.exists(), "{}", state.message);
        } else {
            state.request_quit();
            assert!(key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE));
        }
        assert_eq!(
            fs::read_to_string(safe_scratch).unwrap(),
            "Independent scratch"
        );
    }
}

#[test]
fn session_conflict_blocks_project_discard_before_working_state_changes() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.save_session().unwrap();
    state.app.create_character("Working character").unwrap();
    let mut session: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    session["selected"] = serde_json::json!(42);
    let external = serde_json::to_vec(&session).unwrap();
    fs::write(state.session_path(), &external).unwrap();

    let error = state.discard_project_changes().unwrap_err().to_string();
    assert!(error.contains("changed outside WIDE"), "{error}");
    assert_eq!(fs::read(state.session_path()).unwrap(), external);
    assert_eq!(
        state.app.list_characters().unwrap()[0].name,
        "Working character"
    );
    assert!(state.project_has_unsaved_changes());
}

#[test]
fn quit_retains_temporary_project_when_session_changes_after_discard() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    write_staged_project_marker(&project).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.project_session.set_temporary(true);
    state.app.create_character("Working character").unwrap();
    state.request_quit();
    assert!(key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE));
    let original = fs::read(state.session_path()).unwrap();
    let mut session: serde_json::Value = serde_json::from_slice(&original).unwrap();
    session["selected"] = serde_json::json!(42);
    let external = serde_json::to_vec(&session).unwrap();
    fs::write(state.session_path(), &external).unwrap();

    state.prepare_to_quit(true).unwrap();
    assert_eq!(fs::read(state.session_path()).unwrap(), external);
    assert!(project.exists());
    assert!(!project.join(".writers-ide/discard-on-exit").exists());
    assert!(
        state
            .message
            .contains("project files or the session changed after the discard decision")
    );
    fs::write(state.session_path(), original).unwrap();
    state.prepare_to_quit(true).unwrap();
    assert!(project.join(".writers-ide/discard-on-exit").is_file());
}

#[test]
fn discard_does_not_depend_on_an_absent_scratch_directory() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    key(&mut state, KeyCode::Char('A'), KeyModifiers::NONE);
    let id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    state.editor.get_buffer_mut(&id).unwrap().named_path =
        Some(directory.path().join("missing/note.txt"));
    state.app.create_character("Working character").unwrap();
    state.discard_project_changes().unwrap();
    assert_eq!(state.editor.get_buffer(&id).unwrap().join("\n"), "A");
    assert!(state.editor.get_buffer(&id).unwrap().dirty);
}

#[test]
fn new_project_and_import_use_the_same_save_discard_cancel_gate() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("project");
    let app = WriterApp::create_project(&project_path, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.app.create_character("Working character").unwrap();
    state
        .dispatch_registered_command_id("file.new-project")
        .unwrap();
    assert_eq!(state.mode, Some('X'));
    assert!(state.file_browser.is_none());
    key(&mut state, KeyCode::Esc, KeyModifiers::NONE);
    assert!(state.project_has_unsaved_changes());
    assert!(!state.project_transition.has_pending_project_browser());
    state
        .dispatch_registered_command_id("file.import-scrivener")
        .unwrap();
    assert_eq!(state.mode, Some('X'));
    key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::ImportScrivenerSource
    );
    assert!(!state.project_has_unsaved_changes());
    assert!(
        state
            .app
            .list_characters()
            .unwrap()
            .iter()
            .all(|character| character.name != "Working character"),
        "confirmed Discard must restore the current project's saved baseline before opening the import picker"
    );

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.app.project_root(), project_path.as_path());
    assert!(!state.project_has_unsaved_changes());
    assert_eq!(
        WriterApp::open_project(&project_path)
            .unwrap()
            .list_characters()
            .unwrap()
            .iter()
            .filter(|character| character.name == "Working character")
            .count(),
        0,
        "cancelling the picker after explicit Discard must not resurrect discarded project changes"
    );

    state
        .app
        .create_character("Second unsaved character")
        .unwrap();
    state
        .dispatch_registered_command_id("file.new-project")
        .unwrap();
    key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE);
    state.file_browser.as_mut().unwrap().name = "Replacement Project".into();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state.app.get_project().unwrap().title,
        "Replacement Project"
    );
    assert!(!state.project_has_unsaved_changes());
    assert!(
        WriterApp::open_project(&project_path)
            .unwrap()
            .list_characters()
            .unwrap()
            .iter()
            .all(|character| character.name != "Second unsaved character")
    );
}

#[test]
fn replacement_discard_resolves_scratch_before_opening_the_project_picker() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("project");
    let app = WriterApp::create_project(&project_path, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.app.create_character("Unsaved character").unwrap();
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    key(&mut state, KeyCode::Char('S'), KeyModifiers::NONE);
    state
        .request_project_replacement_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE);

    assert_eq!(state.mode, Some('k'));
    assert!(state.file_browser.is_none());
    assert!(state.project_has_unsaved_changes());
    key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE);

    assert_eq!(state.mode, None);
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::NewProject
    );
    assert!(!state.project_has_unsaved_changes());
    assert_eq!(state.editor.dirty_scratch_buffer_count(), 0);
    assert!(
        state
            .app
            .list_characters()
            .unwrap()
            .iter()
            .all(|character| character.name != "Unsaved character")
    );
}

#[test]
fn replacement_discard_conflict_keeps_the_current_project_and_external_version() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("project");
    let mut app = WriterApp::create_project(&project_path, "Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved baseline")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.insert_text_at_cursor("Local draft").unwrap();
    let manuscript = project_path.join("manuscript").join(format!("{scene}.md"));
    let mut concurrent = WriterApp::open_project(&project_path).unwrap();
    let (_, external_hash) = concurrent.load_scene_text(scene).unwrap();
    concurrent
        .save_scene_text(scene, Some(&external_hash), "External version")
        .unwrap();

    state
        .request_project_replacement_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    key(&mut state, KeyCode::Char('d'), KeyModifiers::NONE);

    assert_eq!(state.app.project_root(), project_path.as_path());
    assert_eq!(state.mode, None);
    assert!(state.file_browser.is_none());
    assert!(state.editor.has_dirty_project_buffers());
    assert!(state.message.contains("could not be discarded safely"));
    assert_eq!(fs::read_to_string(manuscript).unwrap(), "External version");
}
