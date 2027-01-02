use super::*;

#[test]
fn untouched_startup_workspace_opens_without_confirmation_but_retains_modified_work() {
    let root = tempfile::tempdir().unwrap();
    let target_path = root.path().join("Target");
    drop(WriterApp::create_project(&target_path, "Target").unwrap());
    for modified in [false, true] {
        let scratch = tempfile::tempdir().unwrap();
        let current_path = scratch.path().join("Temporary Start Project");
        let current = WriterApp::create_project(&current_path, "Temporary Start Project").unwrap();
        let mut state = AppState::new(current, default_bindings());
        state.project_session.set_temporary(true);
        state.project_session.set_scratch_guard(Some(scratch));
        assert!(!state.project_has_unsaved_changes());
        if modified {
            state
                .dispatch_registered_command_id("buffer.new-scratch")
                .unwrap();
            state.insert('S');
        }
        assert!(
            state
                .request_open_project(root.path().join("Missing"))
                .is_err()
        );
        assert!(state.project_session.has_scratch_guard());
        assert!(current_path.exists());
        state.request_open_project(target_path.clone()).unwrap();
        if modified {
            assert_eq!(state.mode, Some('X'));
            assert!(current_path.exists());
            handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
            assert_eq!(state.app.project_root(), current_path.as_path());
            assert_eq!(state.focused_registered_buffer_text().unwrap(), "S");
        } else {
            assert_eq!(state.mode, None);
            assert!(state.project_transition.pending_project_open().is_none());
            assert_eq!(state.app.get_project().unwrap().title, "Target");
            assert!(!current_path.exists());
        }
    }
}

#[test]
fn opening_a_project_from_a_temporary_workspace_offers_cancel_without_switching() {
    let current_root = tempfile::tempdir().unwrap();
    let target_root = tempfile::tempdir().unwrap();
    let current =
        WriterApp::create_project(current_root.path().join("Current"), "Current").unwrap();
    let target_path = target_root.path().join("Target");
    drop(WriterApp::create_project(&target_path, "Target").unwrap());
    let mut state = AppState::new(current, default_bindings());
    state.project_session.set_temporary(true);
    state
        .dispatch_registered_command_id("file.open-project")
        .unwrap();
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.current_dir = target_root.path().to_owned();
        browser.entries = file_browser_entries(target_root.path()).unwrap();
        browser.selected = 0;
        browser.focus = 1;
    }
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.mode, Some('X'));
    assert!(state.prompt.contains("Save Project and Open Selected"));
    assert_eq!(state.app.get_project().unwrap().title, "Current");
    assert_eq!(
        state.project_transition.pending_project_open(),
        Some(target_path.as_path())
    );

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    assert_eq!(state.app.get_project().unwrap().title, "Current");
    assert!(state.project_transition.pending_project_open().is_none());
    assert_eq!(state.mode, None);
}

#[test]
fn new_project_preflight_checks_hidden_dirty_document_buffers() {
    let root = tempfile::tempdir().unwrap();
    let current_path = root.path().join("Current");
    let mut current = WriterApp::create_project(&current_path, "Current").unwrap();
    let chapter = current.create_chapter(None, "Chapter", 0).unwrap();
    let first = current.create_scene(chapter, "First", 0).unwrap();
    let second = current.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(current, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    let first_buffer = state
        .editor
        .get_buffer_mut(&format!("scene:{first}"))
        .unwrap();
    first_buffer.replace_lines(vec!["Unsaved first-scene text".to_owned()]);
    first_buffer.dirty = true;
    state.editor.activate(format!("scene:{second}"));
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.name = "Must Not Be Created".into();
        browser.new_project_book_type = Some(story_core::BookType::Fiction);
        browser.focus = 5;
    }

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.app.project_root(), current_path);
    assert!(!state.project_session.is_temporary());
    assert!(state.file_browser.is_some());
    assert!(state.message.contains("Save all manuscript buffers"));
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{first}"))
            .unwrap()
            .dirty
    );
}

#[test]
fn opening_another_project_refuses_to_discard_a_dirty_buffer() {
    let current_root = tempfile::tempdir().unwrap();
    let target_root = tempfile::tempdir().unwrap();
    let target_path = target_root.path().join("Target");
    drop(WriterApp::create_project(&target_path, "Target").unwrap());
    let app = WriterApp::create_project(current_root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.editor.dirty = true;
    state.mode = Some(':');
    state.prompt = format!("open-project {}", target_path.display());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.app.get_project().unwrap().title, "Current");
    assert_eq!(state.mode, Some('X'));
    assert!(state.prompt.contains("Save"));
}

#[test]
fn opening_a_missing_project_keeps_the_current_workspace_running() {
    let current_root = tempfile::tempdir().unwrap();
    let missing = current_root.path().join("Missing Project");
    let app = WriterApp::create_project(current_root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.mode = Some(':');
    state.prompt = format!("open-project {}", missing.display());

    let should_quit = handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert!(!should_quit);
    assert_eq!(state.app.get_project().unwrap().title, "Current");
    assert!(state.message.contains("Could not open project"));
}

#[test]
fn challenge_completion_counts_its_registered_buffer_not_the_active_facade() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.prompt = "challenge-start 10 60 pressure".into();
    state.command().unwrap();

    let challenge_buffer_id = state.writing_challenge.active().unwrap().buffer_id.clone();
    state
        .editor
        .get_buffer_mut(&challenge_buffer_id)
        .unwrap()
        .replace_lines(vec!["one two three".into()]);
    let unrelated_buffer_id = "scratch-buffer:unrelated";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["one two three four five six seven eight nine ten".into()],
    );
    state.editor.activate(unrelated_buffer_id);

    assert!(!state.active_challenge_reached_target().unwrap());

    state
        .editor
        .get_buffer_mut(&challenge_buffer_id)
        .unwrap()
        .replace_lines(vec![
            "one two three four five six seven eight nine ten".into(),
        ]);
    assert!(state.active_challenge_reached_target().unwrap());
}

#[test]
fn git_snapshot_saves_dirty_buffers_for_all_open_scenes() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [(first, "First draft"), (second, "Second draft")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    for (scene, text) in [(first, "First unsaved"), (second, "Second unsaved")] {
        let buffer = state
            .editor
            .get_buffer_mut(&format!("scene:{scene}"))
            .unwrap();
        buffer.replace_lines(vec![text.to_owned()]);
        buffer.dirty = true;
    }
    state.editor.activate(format!("scene:{second}"));
    state.mode = Some(':');
    state.prompt = "git-snapshot All documents checkpointed".into();

    state.command().unwrap();

    assert_eq!(state.app.load_scene_text(first).unwrap().0, "First unsaved");
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "Second unsaved"
    );
    assert!(!state.editor.has_dirty_manuscript_buffers());
    assert!(state.message.contains("Project snapshot created"));
}

#[test]
fn unicode_inspection_uses_hidden_buffers_and_opens_crlf_findings() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let third = app.create_scene(chapter, "Third", 2).unwrap();
    let (_, hash) = app.load_scene_text(third).unwrap();
    app.save_scene_text(third, Some(&hash), "line\r\nodd\u{200B}tail")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.insert_text_at_cursor("unsaved\u{200B}text").unwrap();
    state.open_scene(second).unwrap();
    state.open_unicode_scope_picker();
    let picker = state.unicode_dialog_state.scope_picker_mut().unwrap();
    picker.selected = picker
        .choices
        .iter()
        .position(|scope| *scope == UnicodeInspectionScope::EntireManuscript)
        .unwrap();
    state.finish_unicode_scope_picker().unwrap();
    let review = state
        .focused_registered_pane_mut()
        .unwrap()
        .unicode
        .as_mut()
        .unwrap();
    assert_eq!(
        review
            .documents
            .iter()
            .find(|document| document.scene_id == Some(first))
            .unwrap()
            .source_text,
        "unsaved\u{200B}text"
    );
    review.selected = review
        .findings
        .iter()
        .position(|finding| review.documents[finding.document].scene_id == Some(third))
        .unwrap();
    state.jump_to_selected_unicode_finding().unwrap();
    assert_eq!(state.focused_scene_id(), Some(third));
    assert_eq!(state.cursor, (1, 3));
    assert_eq!(state.editor_selection, Some((1, 4)));
    assert_eq!(
        state.app.load_scene_text(third).unwrap().0,
        "line\r\nodd\u{200B}tail"
    );
}

#[test]
fn snapshot_command_captures_unsaved_scene_and_rejects_stale_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "saved").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer = state
        .editor
        .get_buffer_mut(&format!("scene:{scene}"))
        .unwrap();
    buffer.replace_lines(vec!["draft".into(), "".into(), "".into()]);
    buffer.dirty = true;
    state.mode = Some(':');
    state.prompt = "snapshot Working draft".into();
    state.command().unwrap();
    assert_eq!(state.message, "Snapshot created: Working draft");
    let snapshots = state.app.list_snapshots(scene).unwrap();
    assert_eq!(
        state.app.load_snapshot(snapshots[0].id).unwrap().1,
        "draft\n\n"
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "saved");
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );

    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "newer")
        .unwrap();
    state.mode = Some(':');
    state.prompt = "snapshot Stale".into();
    assert!(state.command().is_err());
    assert_eq!(state.app.list_snapshots(scene).unwrap().len(), 1);
}

#[test]
fn snapshot_restore_refreshes_the_scene_buffer_not_the_active_facade() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "before\nmiddle\nend")
        .unwrap();
    let snapshot = app.create_snapshot(scene, "Before changes").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "current\nmiddle\nend")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer_id = format!("scene:{scene}");
    let unrelated_buffer_id = "scratch-buffer:902";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);
    state.mode = Some(':');
    state.prompt = format!("restore {snapshot}");

    state.command().unwrap();

    let (restored_text, restored_hash) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(restored_text, "before\nmiddle\nend");
    let scene_buffer = state.editor.get_buffer(&scene_buffer_id).unwrap();
    assert_eq!(scene_buffer.join("\n"), restored_text);
    assert_eq!(scene_buffer.saved_hash, restored_hash);
    assert!(!scene_buffer.dirty);
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );

    state
        .app
        .save_scene_text(scene, Some(&restored_hash), "later\nmiddle\nend")
        .unwrap();
    state
        .editor
        .get_buffer_mut(&scene_buffer_id)
        .unwrap()
        .replace_lines(vec!["stale pane text".to_owned()]);
    state.editor.activate(unrelated_buffer_id);
    state.mode = Some(':');
    state.prompt = format!("restore-lines {snapshot} 0:1 0:1");

    state.command().unwrap();

    let (restored_text, restored_hash) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(restored_text, "before\nmiddle\nend");
    let scene_buffer = state.editor.get_buffer(&scene_buffer_id).unwrap();
    assert_eq!(scene_buffer.join("\n"), restored_text);
    assert_eq!(scene_buffer.saved_hash, restored_hash);
    assert!(!scene_buffer.dirty);
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
}

#[test]
fn revision_restore_guards_and_refreshes_the_selected_scene_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Historical prose")
        .unwrap();
    let snapshot = app.create_snapshot(scene, "Historical version").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Current prose")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.revision_scene = Some(scene);
    state.revision_diff = Some(snapshot);
    let scene_buffer_id = format!("scene:{scene}");
    let scene_buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    scene_buffer.replace_lines(vec!["Unsaved current prose".to_owned()]);
    scene_buffer.dirty = true;

    let error = state.request_revision_document_restore().unwrap_err();
    assert!(error.to_string().contains("selected scene's unsaved edits"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Current prose");

    let scene_buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    scene_buffer.replace_lines(vec!["Current prose".to_owned()]);
    scene_buffer.dirty = false;
    state.request_revision_document_restore().unwrap();
    let unrelated_buffer_id = "scratch-buffer:906";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);

    state.confirm_revision_document_restore().unwrap();

    let (restored_text, restored_hash) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(restored_text, "Historical prose");
    let scene_buffer = state.editor.get_buffer(&scene_buffer_id).unwrap();
    assert_eq!(scene_buffer.join("\n"), restored_text);
    assert_eq!(scene_buffer.saved_hash, restored_hash);
    assert!(!scene_buffer.dirty);
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
}

#[test]
fn closing_activity_origin_retires_only_its_temporary_panes() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Origins"), "Origins").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let mut layout = pane_layout::PaneLayout::default();
    let second = layout
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            pane_layout::PaneRect {
                x: 0,
                y: 0,
                width: 160,
                height: 48,
            },
            18,
            6,
        )
        .unwrap();
    let third = layout
        .split(
            second,
            pane_layout::Orientation::Horizontal,
            5_000,
            pane_layout::PaneRect {
                x: 0,
                y: 0,
                width: 160,
                height: 48,
            },
            18,
            6,
        )
        .unwrap();
    let mut other_author = PaneState::new(second);
    other_author.title = "Other manuscript pane".into();
    other_author.source_key = "author-outline:other".into();
    state.pane_states.push(other_author);

    let mut temporary = PaneState::new(third);
    temporary.title = "Spell Check".into();
    temporary.source_key = "spellcheck:current".into();
    temporary.ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "review-language-tools".into(),
        origin_pane_id: Some(1),
    };
    state.pane_states.push(temporary);
    state.pane_layout = Some(layout);
    assert!(state.focus_manual_pane(1));

    state.close_focused_window().unwrap();

    assert!(state.pane_states.get(1).is_none());
    assert!(state.pane_states.get(third).is_none());
    assert_eq!(
        state.pane_states.get(second).unwrap().title,
        "Other manuscript pane"
    );
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [second]);
}

#[test]
fn buffer_chooser_finds_hidden_dirty_documents_and_switches_without_saving() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Buffer Chooser");
    let mut app = WriterApp::create_project(&project, "Buffer Chooser").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First scene", 0).unwrap();
    let second = app.create_scene(chapter, "Second scene", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Persisted prose.")
            .unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    let first_key = format!("scene:{first}");
    let first_buffer = state.editor.get_buffer_mut(&first_key).unwrap();
    first_buffer.replace_lines(vec!["Unsaved first-scene edit.".into()]);
    first_buffer.dirty = true;
    let saved_hash = first_buffer.saved_hash.clone();
    state.open_scene(second).unwrap();
    let focused_pane = state.pane_states.focused_id();

    let choices = state.loaded_buffer_choices();
    assert_eq!(choices.len(), state.editor.loaded_buffer_ids().len());
    let hidden = choices
        .iter()
        .find(|choice| choice.id == first_key)
        .expect("the undisplayed loaded scene must be discoverable");
    assert!(hidden.dirty);
    assert_eq!(hidden.visible_panes, 0);

    state
        .dispatch_registered_command_id("window.switch-buffer")
        .unwrap();
    for character in "First scene".chars() {
        handle_command_palette_key(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle_command_palette_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(state.pane_states.focused_id(), focused_pane);
    assert_eq!(
        state.pane_states.get(focused_pane).unwrap().source_key,
        first_key
    );
    let restored = state.editor.get_buffer(&first_key).unwrap();
    assert_eq!(restored.join("\n"), "Unsaved first-scene edit.");
    assert!(restored.dirty);
    assert_eq!(restored.saved_hash, saved_hash);
    assert_eq!(
        state.app.load_scene_text(first).unwrap().0,
        "Persisted prose.",
        "switching buffers must not save unsaved prose"
    );

    let choices = state.loaded_buffer_choices();
    let current = choices
        .iter()
        .position(|choice| choice.id == first_key)
        .unwrap();
    let next = choices[(current + 1) % choices.len()].id.clone();
    state
        .dispatch_registered_command_id("window.next-buffer")
        .unwrap();
    assert_eq!(
        state.pane_states.get(focused_pane).unwrap().source_key,
        next
    );
    state
        .dispatch_registered_command_id("window.previous-buffer")
        .unwrap();
    assert_eq!(
        state.pane_states.get(focused_pane).unwrap().source_key,
        first_key
    );
    assert!(state.editor.get_buffer(&first_key).unwrap().dirty);
}

#[test]
fn closing_a_dirty_buffer_requires_confirmation_and_replaces_every_shared_view() {
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(directory.path().join("Close Buffer"), "Close Buffer").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved prose.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    let first_pane_id = state.pane_states.focused_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane_id = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.pane_id != first_pane_id)
        .unwrap()
        .pane_id;
    let second = state.pane_states.get_mut(second_pane_id).unwrap();
    second.workspace = Workspace::Editor;
    second.source_key = buffer_id.clone();
    second.scene_id = Some(scene);
    second.title = "Scene".into();
    state.focus_manual_pane(second_pane_id);
    let buffer = state.editor.get_buffer_mut(&buffer_id).unwrap();
    buffer.replace_lines(vec!["Unsaved prose.".into()]);
    buffer.dirty = true;

    state
        .dispatch_registered_command_id("window.close-buffer")
        .unwrap();
    assert_eq!(state.mode, Some('B'));
    assert!(state.editor.get_buffer(&buffer_id).unwrap().dirty);

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.pane_states.get(second_pane_id).unwrap().source_key,
        buffer_id
    );
    assert!(state.editor.get_buffer(&buffer_id).unwrap().dirty);
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Saved prose.");

    state
        .dispatch_registered_command_id("window.close-buffer")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor.get_buffer(&buffer_id).is_none());
    for pane_id in [first_pane_id, second_pane_id] {
        let pane = state.pane_states.get(pane_id).unwrap();
        assert!(pane.source_key.starts_with("scratch-buffer:"));
        assert_eq!(pane.workspace, Workspace::Editor);
    }
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Saved prose.");
}

#[test]
fn saving_a_dirty_buffer_during_close_persists_it_before_retirement() {
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(directory.path().join("Save Buffer"), "Save Buffer").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved prose.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    let buffer = state.editor.get_buffer_mut(&buffer_id).unwrap();
    buffer.replace_lines(vec!["Updated prose.".into()]);
    buffer.dirty = true;

    state
        .dispatch_registered_command_id("window.close-buffer")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();

    assert!(state.editor.get_buffer(&buffer_id).is_none());
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Updated prose."
    );
}

#[test]
fn closing_buffer_and_pane_retires_the_buffer_without_saving_the_pane() {
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(directory.path().join("Close Both"), "Close Both").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved prose.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    state
        .editor
        .get_buffer_mut(&buffer_id)
        .unwrap()
        .replace_lines(vec!["Unsaved prose.".into()]);
    state.editor.get_buffer_mut(&buffer_id).unwrap().dirty = true;

    state
        .dispatch_registered_command_id("window.close-buffer-and-pane")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE),
    )
    .unwrap();

    assert!(state.editor.get_buffer(&buffer_id).is_none());
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Saved prose.");
}

#[test]
fn session_with_empty_recovery_buffer_is_rejected_without_losing_current_work() {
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
    session["buffer_recovery"][0]["lines"] = serde_json::json!([]);
    let bytes = serde_json::to_vec(&session).unwrap();
    fs::write(state.session_path(), &bytes).unwrap();

    let error = state.restore_session().unwrap_err().to_string();
    assert!(error.contains("recovered buffer has no lines"), "{error}");
    assert_eq!(fs::read(state.session_path()).unwrap(), bytes);
    assert_eq!(
        state.focused_registered_buffer_text().unwrap(),
        "Current work"
    );
}

#[test]
fn session_with_duplicate_or_unknown_recovery_buffer_is_rejected() {
    for variant in ["duplicate", "unknown", "empty-identity"] {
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
        match variant {
            "duplicate" => {
                let duplicate = session["buffer_recovery"][0].clone();
                session["buffer_recovery"]
                    .as_array_mut()
                    .unwrap()
                    .push(duplicate);
            }
            "unknown" => session["buffer_recovery"][0]["id"] = serde_json::json!("future:1"),
            "empty-identity" => {
                session["buffer_recovery"][0]["id"] = serde_json::json!("scratch-buffer:")
            }
            _ => unreachable!(),
        }
        let bytes = serde_json::to_vec(&session).unwrap();
        fs::write(state.session_path(), &bytes).unwrap();
        let error = state.restore_session().unwrap_err().to_string();
        assert!(
            error.contains("unsupported or duplicate identity"),
            "{variant}: {error}"
        );
        assert_eq!(fs::read(state.session_path()).unwrap(), bytes);
        assert_eq!(
            state.focused_registered_buffer_text().unwrap(),
            "Current work"
        );
    }
}

#[test]
fn opening_project_with_invalid_session_preserves_current_dirty_workspace() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    for character in "Unsaved notes".chars() {
        state.insert(character);
    }
    let target_path = directory.path().join("Target");
    let target = WriterApp::create_project(&target_path, "Target").unwrap();
    drop(target);
    let session_path = target_path.join(".writers-ide/session.json");
    let broken = b"{broken recovery";
    fs::write(&session_path, broken).unwrap();

    assert!(state.project_replacement_requires_confirmation().unwrap());
    let error = state
        .request_open_project(target_path)
        .unwrap_err()
        .to_string();
    assert!(error.contains("is invalid"), "{error}");
    assert!(state.project_transition.pending_project_open().is_none());
    assert!(state.mode.is_none());
    assert_eq!(
        state.focused_registered_buffer_text().unwrap(),
        "Unsaved notes"
    );
    assert_eq!(fs::read(session_path).unwrap(), broken);
}

#[test]
fn switched_transient_buffer_text_survives_session_restoration() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Transient Buffer Session");
    let app = WriterApp::create_project(&project, "Transient Buffer Session").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let buffer_id = "review-language-tools:scene-1";
    state
        .editor
        .seed_loaded_buffer(buffer_id, vec!["Review activity text".into()]);
    state.editor.activate(buffer_id);
    let focused_pane = state.pane_states.focused_id();
    let pane = state.pane_states.get_mut(focused_pane).unwrap();
    pane.workspace = Workspace::Editor;
    pane.source_key = buffer_id.into();
    pane.title = "Language review".into();
    state.save_session().unwrap();
    drop(state);

    let mut restored = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();

    assert_eq!(
        restored.editor.get_buffer(buffer_id).unwrap().join("\n"),
        "Review activity text"
    );
    assert_eq!(
        restored
            .pane_states
            .get(restored.pane_states.focused_id())
            .unwrap()
            .source_key,
        buffer_id
    );
    assert_eq!(
        restored
            .pane_states
            .get(restored.pane_states.focused_id())
            .unwrap()
            .title,
        "Language review"
    );
}

#[test]
fn legacy_scratch_view_recovers_text_as_unsaved_in_any_pane() {
    for focus_scratch in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let project = directory.path().join("Project");
        let app = WriterApp::create_project(&project, "Project").unwrap();
        let mut state = AppState::new(app, default_bindings());
        state
            .split_focused_window(pane_layout::Orientation::Vertical)
            .unwrap();
        let panes = state.pane_layout.as_ref().unwrap().panes();
        assert!(state.focus_manual_pane(panes[1]));
        state
            .dispatch_registered_command_id("buffer.new-scratch")
            .unwrap();
        state.insert_text_at_cursor("Recovered work").unwrap();
        let buffer_id = state
            .focused_registered_buffer_identity()
            .unwrap()
            .to_owned();
        if !focus_scratch {
            assert!(state.focus_manual_pane(panes[0]));
        }
        state.save_session().unwrap();
        let mut session: serde_json::Value =
            serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
        session.as_object_mut().unwrap().remove("buffer_recovery");
        fs::write(state.session_path(), serde_json::to_vec(&session).unwrap()).unwrap();
        drop(state);

        let mut restored = AppState::new(
            WriterApp::open_project(&project).unwrap(),
            default_bindings(),
        );
        restored.restore_session().unwrap();
        let buffer = restored.editor.get_buffer(&buffer_id).unwrap();
        assert_eq!(buffer.join("\n"), "Recovered work");
        assert!(buffer.dirty, "focus_scratch={focus_scratch}");
    }
}

#[test]
fn independent_panes_restore_and_save_distinct_direct_prose_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Nonfiction");
    let mut app = WriterApp::create_project_with_type(
        &project,
        "Nonfiction",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let first_chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let first = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter One prose",
            Some(first_chapter),
            0,
            None,
        )
        .unwrap();
    let second = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter Two prose",
            Some(second_chapter),
            0,
            None,
        )
        .unwrap();
    for (id, text) in [
        (first, "First chapter text."),
        (second, "Second chapter text."),
    ] {
        let (_, hash) = app.load_content_unit_text(id).unwrap();
        app.save_content_unit_text(id, Some(&hash), text).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_content_unit(first).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_states.additional()[0].pane_id;
    assert!(state.focus_manual_pane(second_pane));
    state.open_content_unit(second).unwrap();
    assert_eq!(
        state.pane_states.get(second_pane).unwrap().source_key,
        format!("content-unit:{second}")
    );
    state
        .editor
        .replace_active(vec!["Second chapter edit.".into()]);
    state.cursor = (0, 7);
    state.editor.dirty = true;
    state.save().unwrap();

    assert!(state.focus_manual_pane(1));
    assert_eq!(state.focused_content_unit_id(), Some(first));
    assert_eq!(state.editor.join("\n"), "First chapter text.");
    assert!(state.focus_manual_pane(second_pane));
    assert_eq!(state.focused_content_unit_id(), Some(second));
    assert_eq!(state.editor.join("\n"), "Second chapter edit.");
    assert_eq!(state.cursor, (0, 7));

    // Create the peer view before typing so switching into it cannot
    // require saving another document.
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let third_pane = *state.pane_layout.as_ref().unwrap().panes().last().unwrap();
    assert!(state.focus_manual_pane(third_pane));
    state.open_content_unit(second).unwrap();
    assert!(state.focus_manual_pane(second_pane));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor.dirty);

    // Open the same non-fiction document in a third pane. Edits and undo
    // belong to that document, while the two panes keep independent view
    // state. Focusing Pane 2 must not save/reload the shared live buffer.
    assert!(state.focus_manual_pane(third_pane));
    state.open_content_unit(second).unwrap();
    assert!(
        state.editor.dirty,
        "opening a peer view must retain unsaved prose"
    );
    assert_eq!(state.editor.join("\n"), "Second !chapter edit.");
    handle(&mut state, KeyEvent::new(KeyCode::End, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state.editor.dirty,
        "typing in the shared direct-prose buffer must mark the document dirty (editor={:?}, workspace={:?}, focused={})",
        state.editor,
        state.workspace,
        state.pane_states.focused_id()
    );
    assert!(state.focus_manual_pane(second_pane));
    assert!(
        state.editor.dirty,
        "focus of the same document must preserve unsaved text"
    );
    assert_eq!(state.editor.join("\n"), "Second !chapter edit.X");
    assert_eq!(
        state.app.load_content_unit_text(second).unwrap().0,
        "Second chapter edit.",
        "focus must not persist the document as a side effect"
    );

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered_rows = terminal
        .backend()
        .buffer()
        .content()
        .chunks(160)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>();
    let first_column = rendered_rows
        .iter()
        .find_map(|row| row.find("First chapter text."))
        .expect("pane 1 must render its own chapter prose while unfocused");
    let second_column = rendered_rows
        .iter()
        .find_map(|row| row.find("Second !chapter edit.X"))
        .expect("the focused pane must render its own chapter prose");
    assert!(first_column < 80, "pane 1 content must stay on its side");
    assert!(second_column >= 80, "pane 2 content must stay on its side");
    let output = rendered_rows.join("\n");
    assert!(output.contains("Pane 1 · Editor — Chapter One prose"));
    assert!(
        output.contains("╔ Pane 2 · Editor — Chapter Two prose"),
        "focused pane should be rendered as the active editor; output:\n{output}"
    );
    assert!(output.contains("Pane 3 · Editor — Chapter Two prose"));
    assert_eq!(
        output.matches("Second !chapter edit.X").count(),
        2,
        "both views must render the same unsaved document content"
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "Second chapter edit.");
    state.save().unwrap();

    state.save_session().unwrap();

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(first).unwrap().0,
        "First chapter text."
    );
    assert_eq!(
        reopened.load_content_unit_text(second).unwrap().0,
        "Second chapter edit."
    );
    let mut restored = AppState::new(reopened, default_bindings());
    restored.restore_session().unwrap();
    assert_eq!(
        restored.pane_states.get(1).unwrap().source_key,
        format!("content-unit:{first}")
    );
    assert_eq!(
        restored.focused_registered_pane().unwrap().source_key,
        format!("content-unit:{second}")
    );
    assert!(restored.focus_manual_pane(1));
    assert_eq!(restored.focused_content_unit_id(), Some(first));
    assert_eq!(restored.editor.join("\n"), "First chapter text.");
    assert!(restored.focus_manual_pane(second_pane));
    assert_eq!(restored.focused_content_unit_id(), Some(second));
    assert_eq!(restored.editor.join("\n"), "Second chapter edit.");
}

#[test]
fn navigation_quit_prompts_when_a_hidden_buffer_is_dirty() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer_id = format!("scene:{scene}");
    let buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    buffer.replace_lines(vec!["unsaved prose".into()]);
    buffer.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:clean", vec!["clean".into()]);
    state.editor.activate("scratch-buffer:clean");
    state.workspace = Workspace::Outline;

    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
        )
        .unwrap()
    );
    assert_eq!(state.mode, Some('q'));
    assert!(state.prompt.contains("Quit Without Saving"));
    assert_eq!(
        state.editor.get_buffer(&scene_buffer_id).unwrap().lines(),
        ["unsaved prose"]
    );
}

#[test]
fn removed_scene_view_does_not_replace_another_panes_manuscript() {
    fn assert_both_views(state: &mut AppState) {
        let normal = scene_card_ids_for_pane(state, state.pane_states.get(1).unwrap());
        let removed = scene_card_ids_for_pane(state, state.pane_states.get(2).unwrap());
        assert_eq!(normal.len(), 2);
        assert_eq!(removed.len(), 2);
        assert!(normal.iter().all(|id| !removed.contains(id)));
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(180, 50)).unwrap();
        terminal.draw(|frame| draw(frame, state)).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        for text in ["Included", "Removed Scenes", "Discarded letter", "Lost map"] {
            assert!(screen.contains(text), "missing {text:?}: {screen}");
        }
        assert!(
            !screen.contains("Excluded"),
            "the superseded separate Included/Excluded list must not be rendered: {screen}"
        );
    }

    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    app.create_scene(chapter, "Arrival", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let removed = app.create_scene(chapter, "Discarded letter", 2).unwrap();
    let excluded_removed = app.create_scene(chapter, "Lost map", 3).unwrap();
    app.set_scene_included(excluded_removed, false).unwrap();
    app.archive_scene(removed).unwrap();
    app.archive_scene(excluded_removed).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    state.select_scene_in_current_outliner(later);
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    state.select_scene_in_current_outliner(later);
    state.toggle_removed_scenes().unwrap();
    assert_eq!(selected_scene_for_workspace(&state), Some(removed));
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        selected_scene_for_workspace(&state),
        Some(excluded_removed),
        "Removed Scenes must navigate excluded publications too"
    );
    let peer_items = outline_workspace_items_for_pane(&state, state.pane_states.get(1).unwrap());
    assert!(
        peer_items.iter().any(|row| row.contains("Arrival"))
            && peer_items.iter().any(|row| row.contains("Later")),
        "opening Removed Scenes replaced the other pane's active manuscript: {peer_items:?}"
    );
    assert!(state.focus_manual_pane(1));
    assert!(!state.removed_scenes_list);
    assert_eq!(selected_scene_for_workspace(&state), Some(later));
    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    assert_both_views(&mut state);
    assert!(state.focus_manual_pane(2));
    assert_both_views(&mut state);
    assert!(state.focus_manual_pane(1));
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.focused_id(), 1);
    assert!(!reopened.removed_scenes_list);
    assert_both_views(&mut reopened);
    assert!(reopened.focus_manual_pane(2));
    assert!(reopened.removed_scenes_list);
    assert_eq!(
        selected_scene_for_workspace(&reopened),
        Some(excluded_removed)
    );
    reopened.toggle_removed_scenes().unwrap();
    assert!(!reopened.removed_scenes_list);
    assert_eq!(reopened.workspace, Workspace::Cards);
    assert_eq!(selected_scene_for_workspace(&reopened), Some(later));
    assert!(reopened.focus_manual_pane(1));
    assert!(!reopened.removed_scenes_list);
    assert_eq!(selected_scene_for_workspace(&reopened), Some(later));
}

#[test]
fn assembly_workspace_lists_assemblies_and_enter_opens_editable_draft() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Editions"), "Editions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let assembly = app.create_assembly("Alternate edition").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let front = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Dedication",
            None,
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command(&format!("assembly-add-content {assembly} {front} 0"))
        .unwrap();
    assert!(state.message.contains("Added content unit"));
    assert_eq!(state.app.list_assembly_items(assembly).unwrap().len(), 2);
    state.switch(Workspace::Assemblies);
    assert!(workspace_items(&state)[0].contains("Alternate edition"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert!(state.focused_assembly_draft_id().is_some());
    assert!(
        !state.message.contains("scene markers"),
        "{}",
        state.message
    );
    assert!(state.editor.join("\n").contains(&scene.to_string()));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let buffer = terminal.backend().buffer();
    let title_row = (0..160)
        .map(|x| buffer[(x, 1)].symbol())
        .collect::<String>();
    assert!(
        title_row.contains("Editor — Alternate edition"),
        "unexpected title row: {title_row:?}"
    );
    assert!(!title_row.contains(&state.focused_assembly_draft_id().unwrap().to_string()));
}

#[test]
fn new_project_starts_with_its_registered_pane_in_the_recursive_layout() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let state = AppState::new(app, default_bindings());

    let layout = state
        .pane_layout
        .as_ref()
        .expect("new projects have a layout from the start");
    assert_eq!(layout.pane_count(), 1);
    let layout_panes = layout.panes();
    let [layout_pane_id] = layout_panes.as_slice() else {
        panic!("a new project must have exactly one layout leaf");
    };
    let pane = state
        .pane_states
        .get(*layout_pane_id)
        .expect("the initial layout leaf must resolve to a registered view");
    assert_eq!(pane.pane_id, state.pane_states.focused_id());
    assert_eq!(pane.pane_id, *layout_pane_id);
}

#[test]
fn closing_the_first_pane_removes_only_its_view_and_other_pane_can_reopen_document() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 120,
        height: 40,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    state.pane_states.focus(1).unwrap();
    state.sync_focused_window(1);
    state.close_focused_window().unwrap();
    assert!(!state.pane_layout.as_ref().unwrap().panes().contains(&1));
    assert!(state.pane_states.get(1).is_none());
    assert_eq!(state.pane_states.panes().len(), 1);
    assert_eq!(state.pane_states.focused_id(), 2);
    assert!(state.pane_states.get(2).is_some());
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");
    state.switch(Workspace::Outline);
    state.open_scene(scene).unwrap();
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.pane_states.focused_id(), 2);
    state.save_session().unwrap();

    drop(state);
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert!(reopened.pane_states.get(1).is_none());
    assert_eq!(reopened.pane_states.focused_id(), 2);
    assert_eq!(reopened.focused_scene_id(), Some(scene));
}

#[test]
fn closing_a_pane_does_not_save_dirty_documents_in_other_panes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    let first_buffer_id = format!("scene:{first}");
    let first_buffer = state.editor.get_buffer_mut(&first_buffer_id).unwrap();
    first_buffer.replace_lines(vec!["Hidden unsaved first document".to_owned()]);
    first_buffer.dirty = true;
    state.editor.activate(format!("scene:{second}"));

    state.close_focused_window().unwrap();

    assert_eq!(state.app.load_scene_text(first).unwrap().0, "");
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [1]);
    assert_eq!(state.pane_states.focused_id(), 1);
}

#[test]
fn closing_dirty_document_pane_keeps_its_buffer_available_for_reopening() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let closing_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(closing_pane));
    state.open_scene(second).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved text survives pane close".into()]);
    state.editor.dirty = true;
    let second_buffer_id = format!("scene:{second}");

    state.close_focused_window().unwrap();

    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    assert_eq!(
        state
            .editor
            .get_buffer(&second_buffer_id)
            .unwrap()
            .join("\n"),
        "Unsaved text survives pane close"
    );
    assert!(state.editor.get_buffer(&second_buffer_id).unwrap().dirty);

    assert!(state.focus_manual_pane(1));
    state.open_scene(second).unwrap();
    assert_eq!(state.editor.join("\n"), "Unsaved text survives pane close");
    assert!(state.editor.dirty);
    state.save().unwrap();
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "Unsaved text survives pane close"
    );
}

#[test]
fn save_all_persists_each_dirty_document_buffer_independently() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT),
    )
    .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('B'), KeyModifiers::SHIFT),
    )
    .unwrap();

    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{first}"))
            .unwrap()
            .dirty
    );
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .unwrap()
            .dirty
    );
    state.save_all_dirty_buffers().unwrap();

    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "B");
    assert!(!state.editor.has_dirty_manuscript_buffers());
}

#[test]
fn save_targets_focused_pane_document_identity_when_multiple_scenes_are_open() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [(first, "first text"), (second, "second text")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(pane));
    state.open_scene(second).unwrap();
    state.editor.replace_active(vec!["second revised".into()]);
    state.editor.dirty = true;

    state.save().unwrap();

    assert_eq!(state.app.load_scene_text(first).unwrap().0, "first text");
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "second revised"
    );
    assert!(
        !state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .unwrap()
            .dirty
    );
}

#[test]
fn save_from_reference_pane_does_not_follow_dirty_active_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    state.open_reference_buffer(
        "research:reference".into(),
        None,
        "Research".into(),
        "Reference text".into(),
    );

    state.save().unwrap();

    assert_eq!(
        state.message,
        "No manuscript document is selected; focus one before saving."
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Original");
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty,
        "saving from another pane must not persist or clear the hidden scene buffer"
    );
}

#[test]
fn save_all_continues_other_documents_after_a_conflict_and_keeps_conflicted_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [(first, "first"), (second, "second")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE),
    )
    .unwrap();

    // Conflict the last buffer in Save All's deterministic key order so
    // this proves an earlier independent document is still persisted.
    let dirty = state.editor.dirty_manuscript_buffers();
    assert_eq!(dirty.len(), 2);
    let conflicted_id = dirty.last().unwrap().0.clone();
    let conflicted_scene =
        SceneId(uuid::Uuid::parse_str(conflicted_id.strip_prefix("scene:").unwrap()).unwrap());
    let (_, external_hash) = state.app.load_scene_text(conflicted_scene).unwrap();
    state
        .app
        .save_scene_text(conflicted_scene, Some(&external_hash), "external revision")
        .unwrap();

    let error = state.save_all_dirty_buffers().unwrap_err();
    let message = autosave_failure_message(error.as_ref());
    assert!(message.contains("unsaved edits may be lost if WIDE stops"));
    assert!(message.contains("some documents may already have been written"));
    let error = error.to_string();
    assert!(error.contains("conflict resolution"), "{error}");
    let (conflicted_scene, unaffected_scene, conflicted_text, unaffected_text) =
        if conflicted_scene == first {
            (first, second, "!first", "?second")
        } else {
            (second, first, "?second", "!first")
        };
    assert_eq!(
        state.app.load_scene_text(unaffected_scene).unwrap().0,
        unaffected_text
    );
    assert_eq!(
        state.app.load_scene_text(conflicted_scene).unwrap().0,
        "external revision"
    );
    let conflicted = state.editor.get_buffer(&conflicted_id).unwrap();
    assert!(
        conflicted.dirty,
        "conflicted in-memory text remains recoverable"
    );
    assert_eq!(conflicted.join("\n"), conflicted_text);
    assert_eq!(
        state
            .editor
            .dirty_manuscript_buffers()
            .iter()
            .map(|(id, _, _)| id.as_str())
            .collect::<Vec<_>>(),
        [conflicted_id.as_str()],
        "only the document requiring conflict resolution remains dirty"
    );

    let conflicted_pane = if conflicted_scene == first {
        1
    } else {
        second_pane
    };
    assert!(state.focus_manual_pane(conflicted_pane));
    let unrelated_buffer_id = "scratch-buffer:900";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);
    let recovery_path = state.keep_conflicted_memory_version().unwrap();
    assert_eq!(
        std::fs::read_to_string(recovery_path).unwrap(),
        "external revision",
        "conflict recovery preserves the competing on-disk version"
    );
    assert_eq!(
        state.app.load_scene_text(conflicted_scene).unwrap().0,
        conflicted_text,
        "Keep My Changes restores the focused pane's document content"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
    assert!(!state.editor.has_dirty_manuscript_buffers());
}

#[test]
fn opening_assembly_preserves_dirty_manuscript_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript text.")
        .unwrap();
    let assembly = app.create_assembly("Reading order").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let draft = app.create_assembly_draft(assembly).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .replace_active(vec!["Unsaved manuscript edit".into()]);
    state.editor.dirty = true;

    state.open_assembly_draft(draft.id).unwrap();

    let manuscript = state.editor.get_buffer(&scene_buffer).unwrap();
    assert_eq!(manuscript.join("\n"), "Unsaved manuscript edit");
    assert!(manuscript.dirty);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Saved manuscript text."
    );

    state.open_scene(scene).unwrap();
    assert_eq!(state.editor.join("\n"), "Unsaved manuscript edit");
    assert!(state.editor.dirty);
}

#[test]
fn assembly_draft_uses_its_own_buffer_and_preserves_unsaved_text() {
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
    state.open_scene(scene).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let panes = state.pane_layout.as_ref().unwrap().panes();
    let manuscript_pane = panes[0];
    let assembly_pane = panes[1];
    assert!(state.focus_manual_pane(assembly_pane));
    let scene_buffer = format!("scene:{scene}");
    let assembly_buffer = format!("assembly-draft:{}", draft.id);
    let saved_hash = state
        .editor
        .get_buffer(&scene_buffer)
        .unwrap()
        .saved_hash
        .clone();

    state.open_assembly_draft(draft.id).unwrap();
    assert_eq!(state.editor.active_id(), assembly_buffer);
    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().join("\n"),
        "The cat waits."
    );
    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().saved_hash,
        saved_hash
    );
    assert!(!state.editor.get_buffer(&scene_buffer).unwrap().dirty);
    assert!(
        state
            .editor
            .get_buffer(&assembly_buffer)
            .unwrap()
            .join("\n")
            .contains("The cat waits.")
    );
    assert!(state.focus_manual_pane(manuscript_pane));
    assert_eq!(state.editor.active_id(), scene_buffer);
    assert!(state.focus_manual_pane(assembly_pane));
    assert_eq!(state.editor.active_id(), assembly_buffer);

    state.save_session().unwrap();
    state.open_scene(scene).unwrap();
    state.restore_session().unwrap();
    assert_eq!(state.editor.active_id(), assembly_buffer);
    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().join("\n"),
        "The cat waits."
    );

    state
        .editor
        .replace_active(vec!["Unsaved assembly edit".into()]);
    state.editor.dirty = true;
    state.open_scene(scene).unwrap();
    assert_eq!(state.editor.join("\n"), "The cat waits.");
    state.save_all_dirty_buffers().unwrap();
    state.save_session().unwrap();
    assert!(state.editor.get_buffer(&assembly_buffer).unwrap().dirty);
    state.open_assembly_draft(draft.id).unwrap();
    assert_eq!(state.editor.active_id(), assembly_buffer);
    assert_eq!(state.editor.join("\n"), "Unsaved assembly edit");
    assert!(state.editor.dirty);
}

#[test]
fn save_conflict_context_uses_focused_buffer_dirty_state() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved copy")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved focused prose".into()]);
    state.editor.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    assert!(
        state
            .save_conflict_context()
            .contains("In-memory edits: unsaved")
    );
}

#[test]
fn scratch_open_reuses_one_dirty_buffer_and_close_offers_save() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    let first = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    state
        .editor
        .get_buffer_mut(&first)
        .unwrap()
        .replace_lines(vec!["keep".into()]);
    state.editor.get_buffer_mut(&first).unwrap().dirty = true;
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    let second = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    assert_eq!(first, second, "Scratch has one shared buffer identity");
    assert_eq!(state.editor.get_buffer(&first).unwrap().join("\n"), "keep");
    assert!(state.editor.get_buffer(&first).unwrap().dirty);
    state
        .editor
        .get_buffer_mut(&second)
        .unwrap()
        .replace_lines(vec!["save me".into()]);
    state.editor.get_buffer_mut(&second).unwrap().dirty = true;
    state.begin_close_buffer(false).unwrap();
    assert!(state.prompt.contains("Save Buffer"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().close_buffer_after_save,
        Some(false)
    );
    assert!(state.editor.get_buffer(&second).unwrap().dirty);
}

#[test]
fn buffer_menu_and_contextual_help_preference_are_consistent() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let buffer_menu = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "Buffer")
        .unwrap();
    assert!(visible_menu_category_indices(&state).contains(&buffer_menu));
    state.open_menu_category(buffer_menu);
    let ids = state
        .menu_commands()
        .iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    for id in [
        "window.list-buffers",
        "window.switch-buffer",
        "window.previous-buffer",
        "window.next-buffer",
        "buffer.new-scratch",
        "buffer.save",
        "buffer.save-as",
        "window.close-buffer",
        "window.close-buffer-and-pane",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
    assert_eq!(
        command_by_id("file.save").unwrap().action,
        CommandAction::Save
    );
    assert!(
        command_by_id("buffer.save")
            .unwrap()
            .default_shortcuts
            .is_empty()
    );
    assert!(
        command_by_id("buffer.save-as")
            .unwrap()
            .default_shortcuts
            .is_empty()
    );
    state.editor_preferences.contextual_help = true;
    state.message = "Important status".into();
    for top in visible_menu_category_indices(&state) {
        state.open_menu_category(top);
        let entries = state.menu_visible_entries();
        if let Some(selected) = entries
            .iter()
            .position(|entry| state.command_disabled_reason(*entry).is_some())
        {
            state.menu_state.set_selected(selected);
            let mut terminal =
                ratatui::Terminal::new(ratatui::backend::TestBackend::new(140, 40)).unwrap();
            terminal.draw(|frame| draw(frame, &mut state)).unwrap();
            let screen = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|cell| cell.symbol())
                .collect::<String>();
            assert!(!screen.contains("Unavailable:"), "{top}: {screen}");
        }
    }
    state.open_menu_category(buffer_menu);
    state.menu_state.set_selected(
        state
            .menu_visible_entries()
            .iter()
            .position(|entry| entry.id == "buffer.save")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.message.contains("unavailable"));
}

#[test]
fn focusing_nonfiction_panes_restores_direct_prose_from_the_registered_document() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Nonfiction");
    let mut app = WriterApp::create_project_with_type(
        &project,
        "Nonfiction",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let first_section = app
        .create_structural_node(None, story_core::NodeKind::Section, "Part One", 0)
        .unwrap();
    let second_section = app
        .create_structural_node(None, story_core::NodeKind::Section, "Part Two", 1)
        .unwrap();
    let first = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part One prose",
            Some(first_section),
            0,
            None,
        )
        .unwrap();
    let second = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part Two prose",
            Some(second_section),
            0,
            None,
        )
        .unwrap();
    for (unit, text) in [
        (first, "First section text."),
        (second, "Second section text."),
    ] {
        let (_, hash) = app.load_content_unit_text(unit).unwrap();
        app.save_content_unit_text(unit, Some(&hash), text).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_content_unit(first).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 48,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_content_unit(second).unwrap();
    state.pane_states.get_mut(second_pane).unwrap().cursor = (0, 7);

    assert!(state.focus_manual_pane(1));
    assert_eq!(state.focused_content_unit_id(), Some(first));
    assert_eq!(state.editor.join("\n"), "First section text.");
    assert!(state.focus_manual_pane(second_pane));
    assert_eq!(state.focused_content_unit_id(), Some(second));
    assert_eq!(state.editor.join("\n"), "Second section text.");
    assert_eq!(state.cursor, (0, 7));
    assert_eq!(
        state.pane_states.get(second_pane).unwrap().source_key,
        format!("content-unit:{second}")
    );
}

#[test]
fn removing_content_unit_guards_and_detaches_its_keyed_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let unit = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part One prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(unit).unwrap();
    app.save_content_unit_text(unit, Some(&hash), "Original prose.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_content_unit(unit).unwrap();
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    let unit_buffer = format!("content-unit:{unit}");
    let buffer = state.editor.get_buffer_mut(&unit_buffer).unwrap();
    buffer.replace_lines(vec!["Unsaved prose.".into()]);
    buffer.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Unrelated text.".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.begin_content_unit_removal(false).unwrap();
    assert!(state.destructive_actions.content_unit().is_none());
    assert!(state.content_unit_buffer_is_dirty(unit));
    assert_eq!(
        state.editor.get_buffer(&unit_buffer).unwrap().join("\n"),
        "Unsaved prose."
    );
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .join("\n"),
        "Unrelated text."
    );

    state.editor.get_buffer_mut(&unit_buffer).unwrap().dirty = false;
    state.begin_content_unit_removal(false).unwrap();
    let dialog = state.destructive_actions.content_unit().cloned().unwrap();
    state.editor.get_buffer_mut(&unit_buffer).unwrap().dirty = true;
    state.finish_content_unit_removal(dialog).unwrap();
    assert!(state.destructive_actions.content_unit().is_none());
    assert!(!state.app.get_content_unit(unit).unwrap().archived);

    {
        let buffer = state.editor.get_buffer_mut(&unit_buffer).unwrap();
        buffer.replace_lines(vec!["Original prose.".into()]);
        buffer.dirty = false;
    }
    state.begin_content_unit_removal(false).unwrap();
    let dialog = state.destructive_actions.content_unit().cloned().unwrap();
    state.finish_content_unit_removal(dialog).unwrap();

    let pane = state.focused_registered_pane().unwrap();
    assert!(pane.source_key.starts_with("scratch-buffer:"));
    assert_eq!(state.editor.active_id(), pane.source_key);
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .join("\n"),
        "Unrelated text."
    );
    assert_eq!(
        state.editor.get_buffer(&unit_buffer).unwrap().join("\n"),
        "Original prose."
    );
    assert!(state.app.get_content_unit(unit).unwrap().archived);
    assert!(state.app.list_content_units(false).unwrap().is_empty());
}

#[test]
fn external_text_reuses_focused_pane_without_discarding_populated_scratch() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("reference.txt");
    fs::write(&source, "Read-only reference text").unwrap();

    let make_state = |name: &str| {
        let mut app = WriterApp::create_project(directory.path().join(name), name).unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene", 0).unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.open_scene(scene).unwrap();
        state.pane_layout_state.set_bounds(pane_layout::PaneRect {
            x: 0,
            y: 0,
            width: 160,
            height: 48,
        });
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
        (state, scratch_id)
    };

    let (mut empty_state, scratch_id) = make_state("EmptyScratch");
    empty_state
        .open_external_text_file(&source, empty_state.pane_states.focused_id())
        .unwrap();
    assert_eq!(empty_state.pane_states.additional().len(), 1);
    let pane = empty_state.pane_states.get(scratch_id).unwrap();
    assert_eq!(pane.pane_id, scratch_id);
    assert_eq!(
        pane.source_key,
        format!("external-text:{}", source.display())
    );
    assert!(pane.content.is_empty());
    assert_eq!(
        empty_state
            .editor
            .get_buffer(&pane.source_key)
            .unwrap()
            .join("\n"),
        "Read-only reference text"
    );
    empty_state.save_session().unwrap();
    let project = directory.path().join("EmptyScratch");
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    let restored_external = reopened
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == format!("external-text:{}", source.display()))
        .unwrap();
    assert!(restored_external.content.is_empty());
    assert_eq!(
        reopened
            .editor
            .get_buffer(&restored_external.source_key)
            .unwrap()
            .join("\n"),
        "Read-only reference text"
    );

    let (mut populated_state, scratch_id) = make_state("PopulatedScratch");
    let scratch_key = populated_state
        .pane_states
        .get(scratch_id)
        .unwrap()
        .source_key
        .clone();
    populated_state
        .editor
        .replace_active(vec!["Keep this scratch text".into()]);
    populated_state.editor.dirty = true;
    populated_state
        .open_external_text_file(&source, populated_state.pane_states.focused_id())
        .unwrap();
    assert_eq!(populated_state.pane_states.additional().len(), 1);
    assert_eq!(
        populated_state
            .pane_states
            .get(scratch_id)
            .unwrap()
            .source_key,
        format!("external-text:{}", source.display())
    );
    assert_eq!(
        populated_state
            .editor
            .get_buffer(&scratch_key)
            .unwrap()
            .join("\n"),
        "Keep this scratch text",
        "changing the pane view retains scratch text in the document buffer"
    );
    assert!(
        populated_state
            .pane_states
            .get(scratch_id)
            .unwrap()
            .content
            .is_empty()
    );
    assert!(
        populated_state
            .pane_states
            .additional()
            .iter()
            .any(|pane| pane.source_key == format!("external-text:{}", source.display()))
    );
    populated_state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(directory.path().join("PopulatedScratch")).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert!(
        reopened
            .editor
            .get_buffer(&scratch_key)
            .is_some_and(|buffer| {
                buffer.dirty && buffer.join("\n") == "Keep this scratch text"
            })
    );

    let (mut empty_dirty_state, scratch_id) = make_state("DirtyEmptyScratch");
    let scratch_key = empty_dirty_state
        .pane_states
        .get(scratch_id)
        .unwrap()
        .source_key
        .clone();
    let scratch = empty_dirty_state
        .editor
        .get_buffer_mut(&scratch_key)
        .unwrap();
    scratch.replace_lines(vec![String::new()]);
    scratch.dirty = true;
    empty_dirty_state.editor.activate(format!(
        "scene:{}",
        empty_dirty_state
            .pane_states
            .get(1)
            .unwrap()
            .scene_id
            .unwrap()
    ));
    empty_dirty_state
        .open_external_text_file(&source, empty_dirty_state.pane_states.focused_id())
        .unwrap();
    assert_eq!(
        empty_dirty_state
            .pane_states
            .get(scratch_id)
            .unwrap()
            .source_key,
        format!("external-text:{}", source.display())
    );
    assert!(
        empty_dirty_state
            .editor
            .get_buffer(&scratch_key)
            .unwrap()
            .dirty
    );
    assert_eq!(empty_dirty_state.pane_states.additional().len(), 1);

    let (mut dirty_scene_state, _) = make_state("DirtyScene");
    let scene = dirty_scene_state
        .pane_states
        .get(1)
        .unwrap()
        .scene_id
        .unwrap();
    assert!(dirty_scene_state.focus_manual_pane(1));
    let scene_buffer_id = format!("scene:{scene}");
    let scene_buffer = dirty_scene_state
        .editor
        .get_buffer_mut(&scene_buffer_id)
        .unwrap();
    scene_buffer.replace_lines(vec!["Unsaved scene text".into()]);
    scene_buffer.dirty = true;
    dirty_scene_state
        .open_external_text_file(&source, dirty_scene_state.pane_states.focused_id())
        .unwrap();
    assert_eq!(dirty_scene_state.app.load_scene_text(scene).unwrap().0, "");
    assert_eq!(
        dirty_scene_state
            .editor
            .get_buffer(&scene_buffer_id)
            .unwrap()
            .lines(),
        ["Unsaved scene text"]
    );
    assert!(
        dirty_scene_state
            .editor
            .get_buffer(&scene_buffer_id)
            .unwrap()
            .dirty
    );
    assert_eq!(
        dirty_scene_state.pane_states.get(1).unwrap().source_key,
        format!("external-text:{}", source.display())
    );
    assert!(dirty_scene_state.focus_manual_pane(1));
    dirty_scene_state.open_scene(scene).unwrap();
    assert_eq!(dirty_scene_state.editor.join("\n"), "Unsaved scene text");
    let external = populated_state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == format!("external-text:{}", source.display()))
        .unwrap();
    assert!(external.content.is_empty());
    assert_eq!(
        populated_state
            .editor
            .get_buffer(&external.source_key)
            .unwrap()
            .join("\n"),
        "Read-only reference text"
    );
}
