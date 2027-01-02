use super::*;

#[test]
fn plugin_insert_preview_applies_only_to_captured_buffer_and_is_undoable() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate was open.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 9);
    let buffer_id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    let buffer = state.editor.get_buffer(&buffer_id).unwrap();
    let source = buffer.lines().join("\n");
    let cache = state.app.cache_revision();
    state
        .plugin_proposal_state
        .set_proposal(PluginProposalPreview {
            plugin_name: "Example Writer".into(),
            command_label: "Insert phrase".into(),
            buffer_id: buffer_id.clone(),
            buffer_revision: buffer.revision,
            project_id: state.app.get_project().unwrap().id.to_string(),
            project_revision: format!("{}:{}", cache.0, cache.1),
            byte_offset: 9,
            replace_range: None,
            cursor: state.cursor,
            source,
            text: "quietly ".into(),
        });
    state.help_panel = Some(plugin_proposal_panel(
        state.plugin_proposal_state.proposal().unwrap(),
    ));
    state
        .handle_plugin_proposal_preview_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.editor.join("\n"), "The gate quietly was open.");
    assert!(state.editor.get_buffer(&buffer_id).unwrap().dirty);
    state.dispatch_registered_command_id("edit.undo").unwrap();
    assert_eq!(state.editor.join("\n"), "The gate was open.");
    assert!(state.editor.get_buffer(&buffer_id).unwrap().dirty);
}

#[test]
fn plugin_insert_preview_rejects_a_stale_buffer_revision() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original text.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    let buffer = state.editor.get_buffer(&buffer_id).unwrap();
    let cache = state.app.cache_revision();
    state
        .plugin_proposal_state
        .set_proposal(PluginProposalPreview {
            plugin_name: "Example Writer".into(),
            command_label: "Insert phrase".into(),
            buffer_id: buffer_id.clone(),
            buffer_revision: buffer.revision,
            project_id: state.app.get_project().unwrap().id.to_string(),
            project_revision: format!("{}:{}", cache.0, cache.1),
            byte_offset: 0,
            replace_range: None,
            cursor: state.cursor,
            source: buffer.lines().join("\n"),
            text: "unsafe stale change".into(),
        });
    state
        .editor
        .get_buffer_mut(&buffer_id)
        .unwrap()
        .replace_lines(vec!["Changed while the proposal was pending.".into()]);
    state.help_panel = Some(plugin_proposal_panel(
        state.plugin_proposal_state.proposal().unwrap(),
    ));
    state
        .handle_plugin_proposal_preview_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state.editor.join("\n"),
        "Changed while the proposal was pending."
    );
    assert!(state.message.contains("expired"));
    assert!(state.plugin_proposal_state.proposal().is_none());
}

#[test]
fn register_and_cursor_commands_use_focused_buffer_when_facade_is_stale() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "one two").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let scratch_id = "scratch-buffer:unrelated";
    state
        .editor
        .seed_loaded_buffer(scratch_id, vec!["abcdef".into()]);
    state.editor.activate(scratch_id);
    state.cursor = (0, 7);
    state.editor_selection = Some((0, 4));
    state.prompt = "register-save selected-word".into();
    state.command().unwrap();
    assert_eq!(state.editor_automation.registers()["selected-word"], "two");

    state.cursor = (0, 0);
    state.prompt = "cursor-add 0 7".into();
    state.command().unwrap();
    assert_eq!(state.extra_cursors, [(0, 7)]);
    assert_eq!(
        state.editor.get_buffer(scratch_id).unwrap().lines(),
        ["abcdef"]
    );
}

#[test]
fn snippet_preview_targets_focused_buffer_when_active_facade_differs() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer_id = format!("scene:{scene}");
    let scene_buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    scene_buffer.replace_lines(vec!["body".into()]);
    scene_buffer.dirty = true;
    state.cursor = (0, 4);
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["scratch".into()]);
    state
        .editor
        .get_buffer_mut("scratch-buffer:unrelated")
        .unwrap()
        .dirty = true;
    state.editor.activate("scratch-buffer:unrelated");
    state
        .snippet_state
        .set_project("greeting".into(), "Hello ${cursor}".into());

    state
        .execute_legacy_palette_command("snippet-preview greeting")
        .unwrap();
    let preview = state.snippet_state.preview().unwrap();
    assert_eq!(preview.buffer_id, scene_buffer_id);
    assert_eq!(preview.source, "body");
    assert_eq!(preview.proposed, "Hello ");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let scene_buffer = state.editor.get_buffer(&scene_buffer_id).unwrap();
    assert_eq!(scene_buffer.lines(), ["bodyHello "]);
    assert!(scene_buffer.dirty);
    let scratch_buffer = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(scratch_buffer.lines(), ["scratch"]);
    assert!(scratch_buffer.dirty);

    state
        .execute_legacy_palette_command("snippet-insert greeting")
        .unwrap();
    assert_eq!(
        state.editor.get_buffer(&scene_buffer_id).unwrap().lines(),
        ["bodyHello Hello "]
    );
    assert_eq!(
        state.cursor,
        (0, "bodyHello Hello ".graphemes(true).count())
    );
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .lines(),
        ["scratch"]
    );
}

#[test]
fn destructive_macro_preview_is_bound_to_its_document_buffer() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Macro"), "Macro").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "word").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    let scratch_id = "scratch-buffer:unrelated";
    state
        .editor
        .seed_loaded_buffer(scratch_id, vec!["word".into()]);
    state.editor.get_buffer_mut(scratch_id).unwrap().dirty = true;
    state.editor.activate(scratch_id);
    state
        .editor_automation
        .macros_mut()
        .insert("trim".into(), vec![story_core::EditMacroOp::Backspace]);

    state.prompt = "macro-run trim 2".into();
    state.command().unwrap();
    let preview = state.macro_preview_state.current().unwrap();
    assert_eq!(preview.buffer_id, buffer_id);
    assert_eq!(preview.proposed, "wo");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.get_buffer(&buffer_id).unwrap().lines(), ["wo"]);
    assert_eq!(
        state.editor.get_buffer(scratch_id).unwrap().lines(),
        ["word"]
    );
    assert!(state.editor.get_buffer(scratch_id).unwrap().dirty);
    assert_eq!(state.editor.active_id(), scratch_id);
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().lines(),
        ["word"]
    );

    state.prompt = "macro-run trim 2".into();
    state.command().unwrap();
    state.set_focused_pane_source_key(scratch_id);
    state.editor.activate(scratch_id);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!state.macro_preview_state.is_open());
    assert!(state.message.contains("preview expired"));
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().lines(),
        ["word"]
    );
    assert_eq!(
        state.editor.get_buffer(scratch_id).unwrap().lines(),
        ["word"]
    );
    assert!(state.editor.get_buffer(scratch_id).unwrap().dirty);
}

#[test]
fn multi_cursor_insert_targets_focused_buffer_when_facade_is_stale() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "one two\n\n")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    let scratch_id = "scratch-buffer:unrelated";
    state
        .editor
        .seed_loaded_buffer(scratch_id, vec!["Scratch remains.".into()]);
    state.editor.get_buffer_mut(scratch_id).unwrap().dirty = true;
    state.editor.activate(scratch_id);

    state.prompt = "multi-insert 0,7 !".into();
    state.command().unwrap();

    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "!one two!\n\n"
    );
    assert!(state.editor.get_buffer(&buffer_id).unwrap().dirty);
    assert_eq!(
        state.editor.get_buffer(scratch_id).unwrap().lines(),
        ["Scratch remains."]
    );
    assert!(state.editor.get_buffer(scratch_id).unwrap().dirty);
    assert_eq!(state.editor.active_id(), scratch_id);

    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "one two\n\n"
    );
    assert!(state.editor.get_buffer(scratch_id).unwrap().dirty);
    assert_eq!(state.editor.active_id(), scratch_id);
}

#[test]
fn cursor_navigation_uses_focused_buffer_when_facade_is_stale() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "one two").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let scratch_id = "scratch-buffer:unrelated";
    state
        .editor
        .seed_loaded_buffer(scratch_id, vec!["Scratch remains.".into()]);
    state.editor.activate(scratch_id);
    state.cursor = (0, 7);

    state.move_editor_cursors(CursorMotion::Right, false);

    assert_eq!(state.cursor, (0, 7));
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        ["one two"]
    );
}

#[test]
fn multi_scene_replace_protects_hidden_dirty_scene_buffers() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Replace"), "Replace").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "A cat waits.")
            .unwrap();
    }
    let first_hash = app.load_scene_text(first).unwrap().1;
    let second_hash = app.load_scene_text(second).unwrap().1;
    let mut state = AppState::new(app, default_bindings());
    state.set_focused_scene_identity(first);
    let first_buffer = format!("scene:{first}");
    let second_buffer = format!("scene:{second}");
    state
        .editor
        .seed_loaded_buffer(first_buffer.clone(), vec!["A cat waits.".into()]);
    state.editor.mark_saved(&first_buffer, first_hash);
    state.editor.seed_loaded_buffer(
        second_buffer.clone(),
        vec!["A cat waits after an unsaved edit.".into()],
    );
    {
        let buffer = state.editor.get_buffer_mut(&second_buffer).unwrap();
        buffer.saved_hash = second_hash;
        buffer.dirty = true;
    }
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["unrelated".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state
        .execute_legacy_palette_command("replace-preview normal all cat => fox")
        .unwrap();
    assert!(
        state
            .execute_legacy_palette_command("replace-apply")
            .unwrap_err()
            .to_string()
            .contains("save dirty manuscript buffers")
    );
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A cat waits.");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "A cat waits.");
    assert!(state.editor.get_buffer(&second_buffer).unwrap().dirty);
    assert_eq!(
        state.editor.get_buffer(&second_buffer).unwrap().join("\n"),
        "A cat waits after an unsaved edit."
    );
    assert_eq!(state.editor.join("\n"), "unrelated");
}

#[test]
fn replace_uses_dirty_scene_buffer_and_saves_with_its_expected_hash() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Replace"), "Replace").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Cats", 0).unwrap();
    let (saved, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A CAT catfish waits.\r\nBefore.")
        .unwrap();
    let saved_hash = app.load_scene_text(scene).unwrap().1;
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.line_ending = "crlf".into();
    state.set_focused_scene_identity(scene);
    let scene_buffer = format!("scene:{scene}");
    state.editor.seed_loaded_buffer(
        scene_buffer.clone(),
        vec![
            "A cat waits, and the new sentence remains.".into(),
            "After.".into(),
        ],
    );
    {
        let buffer = state.editor.get_buffer_mut(&scene_buffer).unwrap();
        buffer.saved_hash = saved_hash;
        buffer.dirty = true;
    }
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["unrelated".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state
        .execute_legacy_palette_command("replace normal all cat => fox")
        .unwrap();
    assert!(state.message.contains("1 occurrence(s)"));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A fox waits, and the new sentence remains.\r\nAfter."
    );
    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().join("\n"),
        "A fox waits, and the new sentence remains.\nAfter."
    );
    let snapshot = state
        .app
        .list_snapshots(scene)
        .unwrap()
        .into_iter()
        .find(|snapshot| snapshot.label == "Before replacement (unsaved text)")
        .unwrap();
    assert_eq!(
        state.app.load_snapshot(snapshot.id).unwrap().1,
        "A cat waits, and the new sentence remains.\r\nAfter."
    );
    assert!(!state.editor.get_buffer(&scene_buffer).unwrap().dirty);
    assert_eq!(state.editor.join("\n"), "unrelated");
    assert_ne!(
        saved,
        state.editor.get_buffer(&scene_buffer).unwrap().join("\n")
    );
}

#[test]
fn shared_document_undo_redo_preserves_pane_local_view_state() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Undo", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "ab");
    state.cursor = (0, 1);
    state.editor_selection = Some((0, 1));
    state.narrowed_passage = Some((0, 2));
    state.extra_cursors = vec![(0, 0)];
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "a");
    assert_eq!(state.cursor, (0, 1));
    assert_eq!(
        state.editor_selection,
        Some((0, 1)),
        "undo changes document text without restoring a cursor or selection snapshot"
    );
    assert_eq!(
        state.narrowed_passage,
        Some((0, 1)),
        "pane-local narrowing is clamped to the restored document length"
    );
    assert_eq!(state.extra_cursors, [(0, 0)]);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "ab");
    assert_eq!(state.cursor, (0, 1));
    assert_eq!(
        state.editor_selection,
        Some((0, 1)),
        "redo leaves pane-local selection unchanged"
    );
    assert_eq!(
        state.narrowed_passage,
        Some((0, 1)),
        "redo does not restore document-owned narrowing state"
    );
    assert_eq!(state.extra_cursors, [(0, 0)]);
    handle(
        &mut state,
        KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "ab");
    assert_eq!(state.cursor, (0, 1));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "a");
    assert!(state.editor.dirty);
}

#[test]
fn shared_buffer_undo_redo_remaps_each_panes_selection_without_restoring_view_snapshots() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Formatting", 0).unwrap();
    let source = "A **bold** and *italic* line.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.open_reference_buffer(
        format!("scene:{scene}"),
        Some(scene),
        "Shared manuscript view".into(),
        source.into(),
    );
    let peer = state.pane_states.focused_id();
    assert_ne!(peer, 1);
    state.pane_states.get_mut(1).unwrap().cursor = (0, 0);
    state.pane_states.get_mut(1).unwrap().editor_selection = Some((0, 1));

    let start = source.find("bold").unwrap();
    let end = start + "bold".len();
    let pane = state.pane_states.get_mut(peer).unwrap();
    pane.editor_selection = Some(editor_position_from_byte(source, start).unwrap());
    pane.cursor = editor_position_from_byte(source, end).unwrap();
    state
        .dispatch_registered(CommandAction::ToggleItalicSelection)
        .unwrap();
    assert_eq!(state.editor.join("\n"), "A ***bold*** and *italic* line.");

    state.undo_edit();
    assert_eq!(state.editor.join("\n"), source);
    assert_eq!(state.selected_text().as_deref(), Some("bold"));
    state.focus_manual_pane(1);
    assert_eq!(state.cursor, (0, 0));
    assert_eq!(state.selected_text().as_deref(), Some("A"));

    state.focus_manual_pane(peer);
    state.redo_edit();
    assert_eq!(state.editor.join("\n"), "A ***bold*** and *italic* line.");
    assert_eq!(state.selected_text().as_deref(), Some("bold"));
    state.focus_manual_pane(1);
    assert_eq!(state.cursor, (0, 0));
    assert_eq!(state.selected_text().as_deref(), Some("A"));
}

#[test]
fn focused_document_undo_redo_ignores_the_active_buffer_facade() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Undo", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .get_buffer_mut(&scene_buffer)
        .unwrap()
        .replace_lines(vec!["before".into()]);
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["scratch".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.push_undo();
    {
        let buffer = state.editor.get_buffer_mut(&scene_buffer).unwrap();
        buffer.replace_lines(vec!["after".into()]);
        buffer.dirty = true;
    }
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().join("\n"),
        "before"
    );
    assert!(state.editor.get_buffer(&scene_buffer).unwrap().dirty);
    assert_eq!(state.editor.join("\n"), "scratch");

    state.redo_edit();
    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().join("\n"),
        "after"
    );
    assert_eq!(state.editor.join("\n"), "scratch");
    assert_eq!(state.editor.active_id(), "scratch-buffer:unrelated");
}

#[test]
fn shared_document_undo_redo_keeps_each_panes_cursor_and_narrowing_independent() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Shared", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "shared draft\nline two\nline three")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (2, 2);
    state.scroll = 3;
    state.editor_selection = Some((2, 1));
    state.narrowed_passage = Some((0, 6));
    state.extra_cursors = vec![(0, 4)];
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second = *state
        .pane_layout
        .as_ref()
        .unwrap()
        .panes()
        .last()
        .expect("split creates a second independently addressable pane");

    assert!(state.focus_manual_pane(second));
    state.open_scene(scene).unwrap();
    state.cursor = (1, 2);
    state.scroll = 1;
    state.narrowed_passage = None;
    state.extra_cursors.clear();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.editor.undo_stack.last().unwrap().lines,
        [
            "shared draft".to_owned(),
            "line two".to_owned(),
            "line three".to_owned(),
        ],
        "shared document history stores document text, not pane presentation state"
    );
    assert_eq!(
        state.editor.join("\n"),
        "shared draft\nli!ne two\nline three"
    );
    state.editor_selection = Some((1, 5));

    assert!(state.focus_manual_pane(1));
    assert_eq!(state.cursor, (2, 2));
    assert_eq!(state.scroll, 3);
    assert_eq!(state.editor_selection, Some((2, 1)));
    assert_eq!(state.narrowed_passage, Some((0, 6)));
    assert_eq!(state.extra_cursors, [(0, 4)]);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state.editor.join("\n"),
        "shared draft\nline two\nline three"
    );
    assert_eq!(state.cursor, (2, 2));
    assert_eq!(state.narrowed_passage, Some((0, 6)));
    assert_eq!(state.extra_cursors, [(0, 4)]);

    assert!(state.focus_manual_pane(second));
    assert_eq!(state.cursor, (1, 3));
    assert_eq!(state.scroll, 1);
    assert_eq!(state.editor_selection, Some((1, 5)));
    assert_eq!(state.narrowed_passage, None);
    assert!(state.extra_cursors.is_empty());
    handle(
        &mut state,
        KeyEvent::new(
            KeyCode::Char('z'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        ),
    )
    .unwrap();
    assert_eq!(
        state.editor.join("\n"),
        "shared draft\nli!ne two\nline three"
    );
    assert_eq!(
        state.cursor,
        (1, 4),
        "the focused pane's current caret follows retained text when redo inserts before it"
    );
    assert_eq!(state.narrowed_passage, None);

    assert!(state.focus_manual_pane(1));
    assert_eq!(state.cursor, (2, 2));
    assert_eq!(state.scroll, 0); // The narrowed view contains only one visual row.
    assert_eq!(state.editor_selection, Some((2, 1)));
    assert_eq!(state.narrowed_passage, Some((0, 6)));
    assert_eq!(state.extra_cursors, [(0, 4)]);
}

#[test]
fn shared_document_shrink_clamps_stale_peer_view_when_refocused() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Shared", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "first\nsecond\nthird")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let panes = state.pane_layout.as_ref().unwrap().panes();
    assert!(state.focus_manual_pane(panes[1]));
    state.open_scene(scene).unwrap();
    state.cursor = (2, 5);
    state.editor_selection = Some((1, 4));
    state.narrowed_passage = Some((0, 18));
    assert!(state.focus_manual_pane(panes[0]));
    state.cursor = (0, 0);
    state.editor_selection = Some((2, 5));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "");
    assert!(state.focus_manual_pane(panes[1]));
    assert_eq!(state.cursor, (0, 0));
    assert_eq!(state.editor_selection, Some((0, 0)));
    assert_eq!(state.narrowed_passage, Some((0, 0)));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "x");
    state.cursor = (0, 0);
    state.narrowed_passage = Some((0, 1));
    assert!(state.focus_manual_pane(panes[0]));
    state.cursor = (0, 0);
    state.editor_selection = Some((0, 1));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.focus_manual_pane(panes[1]));
    assert_eq!(state.cursor, (0, 0));
    assert_eq!(state.narrowed_passage, Some((0, 0)));
}

#[test]
fn prose_insertion_mutates_focused_buffer_when_active_identity_is_stale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original prose")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.push_undo();
    state.insert('X');

    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "XOriginal prose"
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
    let focused = state.editor.get_buffer(&scene_buffer).unwrap();
    assert!(focused.dirty);
    assert_eq!(focused.undo_stack.len(), 1);
}

#[test]
fn basic_edit_commands_mutate_focused_buffer_when_active_identity_is_stale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original prose")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.cursor = (0, 0);
    state.insert('X');
    state.backspace();
    state.delete_forward();
    state.cursor = (0, 7);
    state.split_line();
    state.paste_text("New ");
    state.editor_selection = Some((1, 0));
    state.cursor = (1, 3);
    assert_eq!(state.selected_text().as_deref(), Some("New"));
    assert!(state.delete_selection());
    state.cursor = (0, 1);
    state.extra_cursors = vec![(1, 1)];
    state.backspace();

    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "iginal\n prose"
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
    assert!(state.editor.get_buffer(&scene_buffer).unwrap().dirty);
}

#[test]
fn delete_word_shortcut_uses_focused_buffer_when_active_identity_is_stale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "alpha beta")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    let unrelated_buffer_id = "scratch-buffer:unrelated";
    state
        .editor
        .seed_loaded_buffer(unrelated_buffer_id, vec!["XXXXXXXXXXX".into()]);
    state.editor.activate(unrelated_buffer_id);
    state.cursor = (0, 10);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::CONTROL),
    )
    .unwrap();

    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "alpha"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["XXXXXXXXXXX"]
    );
}

#[test]
fn text_transforms_mutate_focused_buffer_when_active_identity_is_stale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "alpha beta")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.editor_selection = Some((0, 0));
    state.cursor = (0, 5);
    state.transform_text_case("upper");
    state.editor_selection = None;
    state.cursor = (0, 0);
    state.adjust_paragraph_indentation(true);

    let indent = "\u{00a0}".repeat(state.editor_preferences.indent_width.max(1));
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        format!("{indent}ALPHA beta")
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn sentence_and_select_all_commands_use_focused_buffer_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "First sentence. Second sentence.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.cursor = (0, 2);
    state.delete_sentence_at_cursor();
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "Second sentence."
    );
    state.cursor = (0, 0);
    state.select_all_text();
    assert_eq!(state.selected_text().as_deref(), Some("Second sentence."));
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn inline_format_and_command_insertion_use_focused_buffer_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "alpha beta\n\n")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.editor_selection = Some((0, 0));
    state.cursor = (0, 5);
    state.toggle_inline_format("**", "bold").unwrap();
    state.editor_selection = None;
    state.cursor = (0, 9);
    state.insert_text_at_cursor("!").unwrap();

    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "**alpha**! beta\n\n"
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn text_expansion_uses_focused_buffer_when_active_identity_is_stale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "%D%").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor_automation
        .text_expansion_mut()
        .mappings
        .insert("%D%".into(), "expanded".into());
    state.cursor = (0, 3);
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    state.insert(' ');

    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().lines(),
        ["expanded "]
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn edit_macro_preview_and_apply_use_focused_buffer_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "alpha").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    let operations = [story_core::EditMacroOp::UppercaseSelection];

    assert_eq!(state.preview_edit_macro(&operations).unwrap(), "ALPHA");
    state.apply_edit_macro(&operations).unwrap();

    assert_eq!(
        state.editor.get_buffer(&scene_buffer).unwrap().lines(),
        ["ALPHA"]
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn yank_pop_cannot_cross_document_buffer_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.paste_text("source");
    state
        .kill_ring_state
        .replace_entries(vec!["second".into(), "first".into()]);
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.set_focused_pane_source_key("scratch-buffer:unrelated");
    state.editor.activate("scratch-buffer:unrelated");

    assert!(state.yank_pop().is_err());
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        ["source"]
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn unicode_paste_review_expires_when_focused_buffer_changes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let unusual_text = "safe\u{00A0}space\u{200B}\n    literal\u{00A0}value";
    assert!(!state.insert_text_undoably(unusual_text, "Pasted text"));
    assert!(state.unicode_dialog_state.paste_review().is_some());
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.set_focused_pane_source_key("scratch-buffer:unrelated");
    state.editor.activate("scratch-buffer:unrelated");
    state.handle_unicode_paste_review_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

    assert!(state.unicode_dialog_state.paste_review().is_none());
    assert!(state.message.contains("Insertion review expired"));
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        [""]
    );
    let unrelated = state.editor.get_buffer("scratch-buffer:unrelated").unwrap();
    assert_eq!(unrelated.lines(), ["Other text"]);
    assert!(!unrelated.dirty);
}

#[test]
fn find_panel_enter_advances_when_search_signature_is_unchanged() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "cat one cat two cat three")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);
    let panel = state.find_replace_state.panel_mut().unwrap();
    panel.pattern = "cat".into();
    panel.pattern_cursor = 3;
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_location_index, 0);

    for expected in [1, 2, 0, 1] {
        handle_find_panel_key(
            &mut state,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        )
        .unwrap();
        assert_eq!(state.search_location_index, expected);
        assert_eq!(state.selected_text().as_deref(), Some("cat"));
    }

    state.find_replace_state.panel_mut().unwrap().pattern = "two".into();
    state.find_replace_state.panel_mut().unwrap().pattern_cursor = 3;
    state.run_find_panel_search().unwrap();
    handle_find_panel_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.search_location_index, 0);
    assert_eq!(state.selected_text().as_deref(), Some("two"));
}

#[test]
fn find_panel_can_search_for_formatted_text_without_a_text_pattern() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "**bold Élodie** and plain and *italic text* and **second bold**",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);
    let panel = state.find_replace_state.panel_mut().unwrap();
    panel.format_filter = Some(story_document::InlineFormatting::Bold);

    state.run_find_panel_search().unwrap();

    assert_eq!(state.search_locations.len(), 2);
    assert_eq!(state.selected_text().as_deref(), Some("bold Élodie"));
    handle_find_panel_key(&mut state, KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE)).unwrap();
    assert_eq!(state.selected_text().as_deref(), Some("second bold"));
}

#[test]
fn find_navigation_from_dirty_focused_scene_opens_target_without_saving_source() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "Original source")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Target phrase")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    let first_buffer_id = format!("scene:{first}");
    let first_buffer = state.editor.get_buffer_mut(&first_buffer_id).unwrap();
    first_buffer.replace_lines(vec!["Unsaved source".into()]);
    first_buffer.dirty = true;
    state.mode = Some(':');
    state.prompt = "find normal all Target".into();

    state.command().unwrap();

    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.selected_text().as_deref(), Some("Target"));
    assert_eq!(
        state.app.load_scene_text(first).unwrap().0,
        "Original source"
    );
    assert_eq!(
        state.editor.get_buffer(&first_buffer_id).unwrap().lines(),
        ["Unsaved source"]
    );
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);
    assert_eq!(state.editor.join("\n"), "Target phrase");
    assert_eq!(state.search_locations.len(), 1);
}

#[test]
fn bottom_find_panel_defaults_to_normal_and_runs_scoped_search() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A cat waits.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state.find_replace_state.panel().unwrap().mode,
        story_core::FindMode::Normal
    );
    for character in "cat".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(&mut state, KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.search_locations[0].0, scene);
    assert!(state.find_replace_state.is_open());
}

#[test]
fn focused_scene_reads_ignore_the_active_buffer_facade() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "saved prose")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    let buffer = state.editor.get_buffer_mut(&scene_buffer).unwrap();
    buffer.replace_lines(vec!["unsaved alpha".into()]);
    buffer.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["x".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    assert_eq!(state.current_writing_words(Some(scene)).unwrap(), 2);
    assert_eq!(
        state.editor_bookmark_at_cursor().unwrap().quote,
        "unsaved alpha"
    );

    open_find_panel(&mut state, false);
    state.find_replace_state.panel_mut().unwrap().pattern = "alpha".into();
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(
        &state.search_result_rows[0],
        &format_search_result_row("First", "unsaved alpha", 8)
    );
    assert_eq!(state.editor_selection, Some((0, 8)));
    assert_eq!(state.cursor, (0, 13));
    assert!(state.editor.get_buffer(&scene_buffer).unwrap().dirty);
}

#[test]
fn replace_this_is_one_shot_closes_panel_and_remains_undoable() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "word word")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, true);
    {
        let panel = state.find_replace_state.panel_mut().unwrap();
        panel.pattern = "word".into();
        panel.replacement = "term".into();
    }

    handle(&mut state, KeyEvent::new(KeyCode::F(9), KeyModifiers::NONE)).unwrap();
    assert!(state.find_replace_state.is_closed());
    assert!(state.editor.dirty);
    assert!(state.message.contains("Replaced one match"));
    assert_eq!(state.editor.join("\n"), "term word");

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "word word");
}

#[test]
fn grep_and_occur_aliases_share_the_scene_aware_find_panel() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [(first, "Mara is here."), (second, "Mara is elsewhere.")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.execute_legacy_palette_command("occur mara").unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().scope, "current");
    assert_eq!(
        state
            .search_locations
            .iter()
            .map(|(scene, _, _, _)| *scene)
            .collect::<Vec<_>>(),
        [first]
    );

    state.execute_legacy_palette_command("grep mara").unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().scope, "all");
    assert_eq!(
        state
            .search_locations
            .iter()
            .map(|(scene, _, _, _)| *scene)
            .collect::<Vec<_>>(),
        [first, second]
    );
}

#[test]
fn find_panel_can_toggle_and_persist_accent_sensitive_matching() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "café cafe")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);
    let panel = state.find_replace_state.panel_mut().unwrap();
    panel.pattern = "cafe".into();
    panel.case_sensitive = false;
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 2);

    handle(&mut state, KeyEvent::new(KeyCode::F(8), KeyModifiers::NONE)).unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(
        &state.app.load_scene_text(scene).unwrap().0
            [state.search_locations[0].1..state.search_locations[0].2],
        "cafe"
    );
    assert!(load_find_panel_session(state.app.project_root()).accent_sensitive);
}

#[test]
fn find_panel_remembers_query_and_toggles_without_restoring_regex_or_scope() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    open_find_panel(&mut state, false);
    let panel = state.find_replace_state.panel_mut().unwrap();
    panel.pattern = "Mara".into();
    panel.replacement = "Mira".into();
    panel.case_sensitive = false;
    panel.whole_word = true;
    panel.mode = story_core::FindMode::Regex;
    panel.scope = "all".into();
    state.persist_find_panel_session().unwrap();
    state.find_replace_state.close_panel();

    let app = WriterApp::open_project(directory.path().join("Novel")).unwrap();
    let mut reopened = AppState::new(app, default_bindings());
    open_find_panel(&mut reopened, false);
    let panel = reopened.find_replace_state.panel().unwrap();
    assert_eq!(panel.pattern, "Mara");
    assert_eq!(panel.replacement, "Mira");
    assert!(!panel.case_sensitive);
    assert!(panel.whole_word);
    assert_eq!(panel.mode, story_core::FindMode::Normal);
    assert_eq!(panel.scope, "current");
}

#[test]
fn find_panel_history_persists_and_f11_f12_navigate_older_and_draft_queries() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Mara met Mira.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);

    for query in ["Mara", "Mira"] {
        state.find_replace_state.panel_mut().unwrap().pattern = query.into();
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        )
        .unwrap();
    }
    let session = load_find_panel_session(state.app.project_root());
    assert_eq!(session.history, vec!["Mira", "Mara"]);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(11), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().pattern, "Mara");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().pattern, "Mira");
    state.command_bindings.push((
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
        "search.history-older".into(),
    ));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().pattern, "Mara");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().pattern, "Mira");

    state.find_replace_state.panel_mut().unwrap().pattern = "draft query".into();
    state
        .find_replace_state
        .panel_mut()
        .unwrap()
        .history_position = None;
    state.find_replace_state.panel_mut().unwrap().history_draft = None;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(11), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().pattern, "Mira");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(12), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.find_replace_state.panel().unwrap().pattern,
        "draft query"
    );

    state.find_replace_state.close_panel();
    open_find_panel(&mut state, false);
    assert_eq!(
        state.find_replace_state.panel().unwrap().pattern,
        "draft query"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(11), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_replace_state.panel().unwrap().pattern, "Mira");
    assert_eq!(
        load_find_panel_session(state.app.project_root()).history,
        vec!["Mira", "Mara"]
    );
}

#[test]
fn continuous_editor_session_restores_source_order_and_live_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Continuous Session");
    let mut app = WriterApp::create_project(&project_path, "Continuous Session").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let prose_hash = app.load_content_unit_text(prose).unwrap().1;
    app.save_content_unit_text(prose, Some(&prose_hash), "Body text.")
        .unwrap();
    let scene = app.create_scene(chapter, "The Arrival", 0).unwrap();
    let scene_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&scene_hash), "Scene text.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    state.save_session().unwrap();
    drop(state);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    let mut restored = AppState::new(reopened, default_bindings());
    restored.restore_session().unwrap();
    let pane = restored
        .pane_states
        .get(restored.focused_pane_id())
        .unwrap();
    let continuous = pane.continuous_edit.as_ref().unwrap();
    assert_eq!(continuous.root, Some(chapter));
    assert_eq!(continuous.sources.len(), 2);
    let rendered = continuous_editor_view(
        &mut restored.editor,
        pane,
        &restored.editor_preferences,
        true,
        0,
        100,
    )
    .unwrap();
    let visible = rendered
        .lines
        .iter()
        .flat_map(|line| line.spans.iter().map(|span| span.content.as_ref()))
        .collect::<String>()
        .replace('\u{a0}', " ");
    assert!(visible.contains("Body text."));
    assert!(visible.contains("Scene text."));
    assert!(
        restored
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .is_some()
    );
    assert!(
        restored
            .editor
            .get_buffer(&format!("content-unit:{prose}"))
            .is_some()
    );
}

#[test]
fn bottom_replace_panel_previews_then_applies_with_enter() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A CAT catalog waits.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL),
    )
    .unwrap();
    for character in "cat".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    for character in "fox".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(&mut state, KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::F(7), KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A CAT catalog waits."
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A fox catalog waits."
    );
}

#[test]
fn scoped_replace_undo_retains_unsaved_buffer_text_with_configured_crlf() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "old\r\ncat")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.line_ending = "crlf".into();
    state.open_scene(scene).unwrap();
    let buffer = state
        .editor
        .get_buffer_mut(&format!("scene:{scene}"))
        .unwrap();
    buffer.replace_lines(vec!["unsaved".into(), "cat".into()]);
    buffer.dirty = true;
    state
        .stage_replace_preview(
            "current",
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
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "unsaved\r\nfox"
    );
    let snapshots = state.app.list_snapshots(scene).unwrap();
    let snapshot = snapshots
        .iter()
        .find(|snapshot| snapshot.label == "Before scoped replacement (unsaved text)")
        .unwrap();
    assert_eq!(
        state.app.load_snapshot(snapshot.id).unwrap().1,
        "unsaved\r\ncat"
    );
    state.undo_last_scoped_replace().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "unsaved\r\ncat"
    );
    assert_eq!(state.editor.join("\n"), "unsaved\ncat");
}

#[test]
fn scoped_replace_undo_refreshes_all_loaded_scene_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "cat").unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.open_scene(second).unwrap();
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
    state.undo_last_scoped_replace().unwrap();
    for scene in [first, second] {
        let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
        assert_eq!(buffer.join("\n"), "cat");
        assert_eq!(
            buffer.saved_hash,
            state.app.load_scene_text(scene).unwrap().1
        );
        assert!(!buffer.dirty);
    }
    state.open_scene(first).unwrap();
    assert_eq!(state.editor.join("\n"), "cat");
}

#[test]
fn view_toggle_label_uses_the_focused_pane_context() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    assert_eq!(
        state.focused_registered_pane().unwrap().workspace,
        Workspace::Cards
    );
    state.menu_state.set(MenuState {
        top: VIEW_MENU_INDEX,
        selected: 0,
    });

    let toggle = state
        .menu_commands()
        .into_iter()
        .find(|command| command.id == "view.cards")
        .unwrap();
    assert_eq!(toggle.label, "Show Outline Tree");
}

#[test]
fn continuous_editor_view_renders_live_source_buffers_with_noneditable_boundaries() {
    let first = "scene:00000000-0000-0000-0000-000000000001";
    let second = "content-unit:00000000-0000-0000-0000-000000000002";
    let mut buffers = DocumentBuffers::default();
    buffers.seed_loaded_buffer(first, vec!["First **scene** text".into()]);
    buffers.seed_loaded_buffer(second, vec!["Direct *chapter* prose".into()]);
    let mut pane = PaneState::new(7);
    pane.source_key = second.into();
    pane.cursor = (0, 9);
    pane.continuous_edit = Some(pane_registry::ContinuousEditPane {
        root: Some(story_core::NodeId(uuid::Uuid::new_v4())),
        selection_anchor: None,
        find_matches: Vec::new(),
        find_index: 0,
        sources: vec![
            pane_registry::ContinuousEditSource {
                key: first.into(),
                title: "The Arrival".into(),
            },
            pane_registry::ContinuousEditSource {
                key: second.into(),
                title: "Chapter prose".into(),
            },
        ],
    });

    let view = continuous_editor_view(
        &mut buffers,
        &pane,
        &EditorPreferences::default(),
        true,
        0,
        100,
    )
    .unwrap();
    let visible = view
        .lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    let searchable = visible.join("\n").replace('\u{a0}', " ");

    assert!(searchable.contains("First scene text"));
    assert!(searchable.contains("Direct chapter prose"));
    assert!(
        !searchable.contains("**"),
        "rendered continuous view leaked bold delimiters"
    );
    assert!(
        !searchable.contains('*'),
        "rendered continuous view leaked italic delimiters"
    );
    assert!(view.lines.iter().flat_map(|line| &line.spans).any(|span| {
        span.content.as_ref() == "scene" && span.style.add_modifier.contains(Modifier::BOLD)
    }));
    let italic_content = view
        .lines
        .iter()
        .flat_map(|line| &line.spans)
        .filter(|span| span.style.add_modifier.contains(Modifier::ITALIC))
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(
        italic_content.contains("chapter"),
        "italic content: {italic_content:?}"
    );
    assert!(
        view.lines.iter().flat_map(|line| &line.spans).any(|span| {
            span.content.as_ref() == "h" && span.style.add_modifier.contains(Modifier::REVERSED)
        }),
        "the source cursor inside italic markup did not map to its rendered character"
    );
    assert!(searchable.contains("The Arrival"));
    assert_eq!(
        buffers.get_buffer(first).unwrap().join("\n"),
        "First **scene** text"
    );
    assert_eq!(
        buffers.get_buffer(second).unwrap().join("\n"),
        "Direct *chapter* prose",
        "rendering a continuous view must not rewrite or flatten its source buffers"
    );

    pane.display.rendered_markdown = false;
    let source_view = continuous_editor_view(
        &mut buffers,
        &pane,
        &EditorPreferences::default(),
        true,
        0,
        100,
    )
    .unwrap();
    let source = source_view
        .lines
        .iter()
        .flat_map(|line| line.spans.iter().map(|span| span.content.as_ref()))
        .collect::<String>();
    assert!(source.contains("**scene**"));
    assert!(source.contains("*chapter*"));
}

#[test]
fn ordinary_editor_edits_keep_large_plain_buffer_hint_without_rejoining_document() {
    let directory = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let key = format!("scene:{scene}");
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .get_buffer_mut(&key)
        .unwrap()
        .replace_lines(vec!["Plain prose".into(); 10_000]);
    assert_eq!(
        state.editor.may_contain_rendered_markdown(&key),
        Some(false)
    );

    state.cursor = (9_999, 11);
    state.insert_text_char('x');
    assert_eq!(
        state.editor.may_contain_rendered_markdown(&key),
        Some(false)
    );
    state.backspace();
    assert_eq!(
        state.editor.may_contain_rendered_markdown(&key),
        Some(false)
    );

    state.cursor = (9_999, 0);
    state.delete_forward();
    assert_eq!(
        state.editor.may_contain_rendered_markdown(&key),
        Some(false)
    );
    state.split_line();
    assert_eq!(
        state.editor.may_contain_rendered_markdown(&key),
        Some(false)
    );
    assert_eq!(state.editor.get_buffer(&key).unwrap().lines().len(), 10_001);
}
