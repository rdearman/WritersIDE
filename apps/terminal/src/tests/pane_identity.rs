use super::*;

#[test]
fn series_workspace_lists_member_books_and_enter_opens_the_selected_book() {
    let root = tempfile::tempdir().unwrap();
    let series_root = root.path().join("The North Books");
    let mut series = story_series::SeriesStore::create(&series_root, "The North Books").unwrap();
    let first_path = series_root.join("Book One");
    let second_path = series_root.join("Book Two");
    let mut first = WriterApp::create_project(&first_path, "Book One").unwrap();
    let first_id = first.get_project().unwrap().id;
    let chapter = first.create_chapter(None, "Chapter", 0).unwrap();
    let scene = first.create_scene(chapter, "Opening", 0).unwrap();
    let (_, saved_hash) = first.load_scene_text(scene).unwrap();
    first
        .save_scene_text(scene, Some(&saved_hash), "Saved first-book prose.")
        .unwrap();
    let saved_hash = first.load_scene_text(scene).unwrap().1;
    drop(first);
    let second = WriterApp::create_project(&second_path, "Book Two").unwrap();
    let second_id = second.get_project().unwrap().id;
    drop(second);
    series
        .add_book(first_id, &first_path, "Book One", None)
        .unwrap();
    series
        .add_book(second_id, &second_path, "Book Two", None)
        .unwrap();
    drop(series);

    let first = WriterApp::open_project(&first_path).unwrap();
    let mut state = AppState::new(first, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    state.set_focused_scene_identity(scene);
    let scene_buffer = format!("scene:{scene}");
    state.editor.seed_loaded_buffer(
        scene_buffer.clone(),
        vec!["Unsaved first-book prose.".into()],
    );
    {
        let buffer = state.editor.get_buffer_mut(&scene_buffer).unwrap();
        buffer.saved_hash = saved_hash;
        buffer.dirty = true;
    }
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Unrelated".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state.workspace = Workspace::Series;
    let rows = workspace_items(&state);
    assert_eq!(rows.len(), 2);
    assert!(rows[0].contains("Book One"));
    assert!(rows[0].contains("open"));
    assert!(rows[1].contains("Book Two"));
    state.selected = 1;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.app.get_project().unwrap().id, first_id);
    assert_eq!(state.mode, Some('X'));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.app.get_project().unwrap().id, second_id);
    assert!(state.message.contains("Book Two"));
    assert_eq!(
        WriterApp::open_project(&first_path)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        "Unsaved first-book prose."
    );
}

#[test]
fn configured_menu_sequences_use_visible_menu_actions_and_preserve_pane() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(scene).unwrap();
    let pane_id = state.focused_pane_id();
    let cursor = state.cursor;
    let config: KeymapFile = toml::from_str(
        r#"
            [commands]
            "Alt+V" = "menu.view"
            [contexts.menu]
            "Alt+V, y" = "view.formatting-marks"
            "Alt+V, z" = "scene.create"
            "#,
    )
    .unwrap();
    state.command_bindings = validate_command_binding_config(&config).unwrap();
    state.context_command_bindings = merge_context_keymap_configs(vec![config]).unwrap();

    let opener = KeyEvent::new(KeyCode::Char('v'), KeyModifiers::ALT);
    handle(&mut state, opener).unwrap();
    assert!(state.menu.is_some());
    assert!(state.pending_command_sequence.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor_display().show_formatting_marks);
    assert!(state.menu.is_none());
    assert_eq!(state.focused_pane_id(), pane_id);
    assert_eq!(state.cursor, cursor);

    handle(&mut state, opener).unwrap();
    state.pending_command_sequence.as_mut().unwrap().started =
        Instant::now() - KEY_SEQUENCE_TIMEOUT - Duration::from_secs(1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert!(!state.editor_display().show_formatting_marks);
    assert!(state.menu.is_none());

    handle(&mut state, opener).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu.is_some());
    assert!(state.message.contains("not available in this menu"));
    assert_eq!(state.focused_pane_id(), pane_id);
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.menu.is_none());
}

#[test]
fn plugin_permission_prompt_describes_non_buffer_scopes_correctly() {
    let choice = PluginCommandChoice {
        plugin_id: "example.cast".into(),
        command_id: "read-cast".into(),
        label: "Example Cast · Read Cast".into(),
        context: "characters".into(),
        menu: None,
        parameters: Vec::new(),
        requires: vec!["character.read".into()],
        terminal_access: false,
        shortcuts: Vec::new(),
    };
    let prompt = plugin_permission_review_message(&choice);
    assert!(prompt.contains("current-project character read"));
    assert!(!prompt.contains("active-buffer"));
    let outline_choice = PluginCommandChoice {
        requires: vec!["outline.read".into()],
        ..choice
    };
    assert!(
        plugin_permission_review_message(&outline_choice)
            .contains("current-project outline and planning metadata read")
    );
    let plotline_choice = PluginCommandChoice {
        requires: vec!["plotline.read".into()],
        ..outline_choice
    };
    assert!(
        plugin_permission_review_message(&plotline_choice)
            .contains("current-project plotline names, stable IDs and scene counts")
    );
    let structural_choice = PluginCommandChoice {
        requires: vec!["outline.duplicate".into(), "outline.convert".into()],
        ..plotline_choice
    };
    let structural_prompt = plugin_permission_review_message(&structural_choice);
    assert!(structural_prompt.contains("copy the selected Section or Chapter"));
    assert!(structural_prompt.contains("convert the selected Section or Chapter subtree"));
    assert!(!structural_prompt.contains("outline.duplicate"));
    assert!(!structural_prompt.contains("outline.convert"));
}

#[test]
fn editor_help_matches_the_actual_focus_and_tab_behaviour() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;

    let panel = context_help_panel(&state);
    assert!(panel.lines.iter().any(|line| {
        line.contains(r"Ctrl+\ then Tab cycles panes") && line.contains("click a pane to focus it")
    }));
    assert!(panel.lines.iter().any(|line| {
        line.contains("Tab inserts indentation")
            && line.contains("idle Esc leaves this view unchanged")
    }));
    assert!(
        !panel
            .lines
            .iter()
            .any(|line| line.contains("Ctrl+G switches"))
    );
}

#[test]
fn non_editor_status_hint_uses_the_approved_pane_navigation_scheme() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Research;

    let hint = workspace_action_hint(&state);
    assert!(hint.contains(r"Ctrl+\ then Tab: next pane"));
    assert!(hint.contains(r"Ctrl+\ then 1–4: focus pane"));
    assert!(hint.contains("click pane to focus"));
    assert!(!hint.contains("Tab: next primary view"));
    assert!(!hint.contains("Shift+Tab: previous"));
}

#[test]
fn temporary_pane_lifecycle_removes_only_obsolete_application_panes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(directory.path().join("Lifecycle"), "Lifecycle").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript remains here.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let mut layout = pane_layout::PaneLayout::default();
    let bounds = pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 48,
    };
    let author_id = layout
        .split(1, pane_layout::Orientation::Vertical, 5_000, bounds, 18, 6)
        .unwrap();
    let mut author = PaneState::new(author_id);
    author.source_key = "external-text:notes.txt".into();
    author.title = "Author reference".into();
    author.content = "Retain this buffer".into();
    state.pane_states.push(author);
    state.pane_layout = Some(layout);
    assert!(state.focus_manual_pane(author_id));

    state.open_temporary_activity_buffer(
        "review-language-tools",
        "spell-check:project".into(),
        None,
        "Spell Check".into(),
        "spelling findings".into(),
    );
    let spell_id = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == "spell-check:project")
        .unwrap()
        .pane_id;
    assert_eq!(
        state.pane_states.get(spell_id).unwrap().ownership,
        PaneOwnership::ApplicationTemporary {
            activity_id: "review-language-tools".into(),
            origin_pane_id: Some(author_id),
        }
    );

    // Focus changes never trigger lifecycle cleanup.
    assert!(state.focus_manual_pane(author_id));
    assert!(state.pane_states.get(spell_id).is_some());
    assert_eq!(
        state.pane_states.get(author_id).unwrap().content,
        "Retain this buffer"
    );

    state.open_temporary_activity_buffer(
        "review-language-tools",
        "grammar-check:project".into(),
        None,
        "Grammar Check".into(),
        "grammar findings".into(),
    );
    assert!(state.pane_states.get(spell_id).is_some());
    assert!(state.pane_states.get(author_id).is_some());
    let grammar_pane = state.pane_states.get(spell_id).unwrap();
    assert_eq!(grammar_pane.source_key, "grammar-check:project");
    assert_eq!(grammar_pane.title, "Grammar Check");

    state.open_temporary_activity_buffer(
        "review-language-tools",
        "thesaurus:pilot".into(),
        None,
        "Thesaurus".into(),
        "synonyms".into(),
    );
    assert!(state.pane_states.get(spell_id).is_some());
    assert!(state.pane_states.get(author_id).is_some());
    let thesaurus_pane = state.pane_states.get(spell_id).unwrap();
    assert_eq!(thesaurus_pane.source_key, "thesaurus:pilot");
    assert!(matches!(
        thesaurus_pane.ownership,
        PaneOwnership::ApplicationTemporary { .. }
    ));

    // Explicitly closing the currently focused tool pane removes its
    // interaction state along with its display. Its surviving pane keeps
    // its own source identity and content rather than inheriting the
    // retired spelling/thesaurus handler.
    assert!(state.focus_manual_pane(spell_id));
    state.close_focused_window().unwrap();
    assert!(state.pane_states.get(spell_id).is_none());
    assert_eq!(
        state.pane_states.get(author_id).unwrap().source_key,
        "external-text:notes.txt"
    );
    assert_eq!(
        state.pane_states.get(author_id).unwrap().content,
        "Retain this buffer"
    );
    assert_eq!(state.pane_states.additional().len(), 1);
    assert!(!state.select_spelling_occurrence(true));

    // Returning to Outline retires the current temporary activity pane but
    // preserves the author pane and its content.
    state.switch(Workspace::Outline);
    assert!(state.pane_states.get(author_id).is_some());
    assert!(
        !state
            .pane_states
            .additional()
            .iter()
            .any(|pane| { matches!(pane.ownership, PaneOwnership::ApplicationTemporary { .. }) })
    );
    assert_eq!(
        state.pane_states.get(author_id).unwrap().content,
        "Retain this buffer"
    );
    let encoded =
        serde_json::to_string(&state.pane_states.get(author_id).unwrap().ownership).unwrap();
    assert_eq!(
        serde_json::from_str::<PaneOwnership>(&encoded).unwrap(),
        PaneOwnership::Author
    );

    state.open_temporary_activity_buffer(
        "hidden-review",
        "review:hidden".into(),
        None,
        "Hidden review result".into(),
        "Retire this detached pane".into(),
    );
    let detached_id = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == "review:hidden")
        .unwrap()
        .pane_id;
    state
        .pane_layout
        .as_mut()
        .unwrap()
        .close(detached_id, author_id)
        .unwrap();
    state.sync_focused_window(author_id);
    state.pane_states.remove_id(detached_id).unwrap();
    state.switch(Workspace::Editor);
    state.switch(Workspace::Outline);
    assert!(state.pane_states.get(detached_id).is_none());
    assert!(state.pane_states.get(author_id).is_some());
}

#[test]
fn pane_ownership_loads_sessions_written_before_activity_origins_were_recorded() {
    let ownership: PaneOwnership =
        serde_json::from_str(r#"{"ApplicationTemporary":{"activity_id":"review-language-tools"}}"#)
            .unwrap();
    assert_eq!(
        ownership,
        PaneOwnership::ApplicationTemporary {
            activity_id: "review-language-tools".into(),
            origin_pane_id: None,
        }
    );
}

#[test]
fn escape_dismisses_focused_activity_and_returns_to_its_author_pane() {
    let directory = tempfile::tempdir().unwrap();
    let app =
        WriterApp::create_project(directory.path().join("ActivityEsc"), "ActivityEsc").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let origin = state.pane_states.focused_id();
    let origin_pane = state.pane_states.get_mut(origin).unwrap();
    origin_pane.workspace = Workspace::Outline;
    origin_pane.selected = 7;
    origin_pane.scroll = 3;
    origin_pane.title = "Author outline".into();

    let mut layout = pane_layout::PaneLayout::single(origin).unwrap();
    let activity_id = layout
        .split(
            origin,
            pane_layout::Orientation::Vertical,
            5_000,
            pane_layout::PaneRect {
                x: 0,
                y: 0,
                width: 120,
                height: 40,
            },
            18,
            6,
        )
        .unwrap();
    let mut activity = PaneState::new(activity_id);
    activity.workspace = Workspace::Research;
    activity.title = "Grammar Check".into();
    activity.ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "grammar-review".into(),
        origin_pane_id: Some(origin),
    };
    state.pane_states.push(activity);
    state.pane_layout = Some(layout);
    assert!(state.focus_manual_pane(activity_id));

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    assert!(state.pane_states.get(activity_id).is_none());
    assert_eq!(state.pane_states.focused_id(), origin);
    let origin = state.pane_states.get(origin).unwrap();
    assert_eq!(origin.workspace, Workspace::Outline);
    assert_eq!(origin.selected, 7);
    assert_eq!(origin.scroll, 3);
    assert_eq!(origin.title, "Author outline");
    assert_eq!(
        state.pane_layout.as_ref().unwrap().panes(),
        [origin.pane_id]
    );
}

#[test]
fn temporary_pane_cleanup_includes_first_pane_and_preserves_author_view() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Lifecycle"), "Lifecycle").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_states.get_mut(1).unwrap().ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "review".into(),
        origin_pane_id: None,
    };
    let mut layout = pane_layout::PaneLayout::default();
    let pane_id = layout
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            pane_layout::PaneRect {
                x: 0,
                y: 0,
                width: 120,
                height: 40,
            },
            18,
            6,
        )
        .unwrap();
    let mut author = PaneState::new(pane_id);
    author.workspace = Workspace::Outline;
    author.source_key = "author-outline:project".into();
    author.title = "Author Outline".into();
    state.pane_states.push(author);
    state.pane_layout = Some(layout);

    state.retire_temporary_panes_except(None).unwrap();

    assert!(state.pane_states.get(1).is_none());
    assert_eq!(state.pane_states.focused_id(), pane_id);
    assert_eq!(
        state.pane_states.get(pane_id).unwrap().title,
        "Author Outline"
    );
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [pane_id]);
}

#[test]
fn temporary_pane_cleanup_prefers_registered_peer_identity_without_layout() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Peers"), "Peers").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout = None;
    state.pane_states.get_mut(1).unwrap().ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "ended".into(),
        origin_pane_id: None,
    };

    let mut preferred = PaneState::new(2);
    preferred.title = "Preferred author pane".into();
    state.pane_states.push(preferred);

    let mut retained = PaneState::new(3);
    retained.ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "retained".into(),
        origin_pane_id: None,
    };
    state.pane_states.push(retained);
    state.pane_states.preferred_other_pane_id = Some(2);
    state.pane_states.panes.swap(1, 2);

    state
        .retire_temporary_panes_except(Some("retained"))
        .unwrap();

    assert_eq!(state.pane_states.focused_id(), 2);
    assert_eq!(
        state
            .pane_states
            .get(state.pane_states.focused_id())
            .unwrap()
            .title,
        "Preferred author pane"
    );
    assert!(state.pane_states.get(3).is_some());
}

#[test]
fn retired_temporary_pane_keeps_the_explicit_view_on_escape() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Scene(id) if *id == scene))
        .unwrap();
    state.pane_states.get_mut(1).unwrap().ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "review".into(),
        origin_pane_id: None,
    };
    state.open_selected_from_outline().unwrap();
    state.retire_temporary_panes_except(None).unwrap();
    state.open_scene(scene).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(scene));
}

#[test]
fn retiring_a_temporary_pane_keeps_dirty_document_buffer_without_saving_it() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A **focused** sentence.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_states.get_mut(1).unwrap().ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "temporary-scene-view".into(),
        origin_pane_id: None,
    };
    let scene_buffer_id = format!("scene:{scene}");
    let scene_buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    scene_buffer.replace_lines(vec!["Unsaved prose".into()]);
    scene_buffer.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state
        .editor
        .get_buffer_mut("scratch-buffer:unrelated")
        .unwrap()
        .dirty = true;
    state.editor.activate("scratch-buffer:unrelated");

    state.retire_temporary_panes_except(None).unwrap();

    assert_eq!(state.pane_states.panes.len(), 1);
    assert_eq!(
        state.pane_states.get(1).unwrap().ownership,
        PaneOwnership::Author
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A **focused** sentence.",
        "retiring the pane must not persist its unsaved buffer"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_buffer_id).unwrap().lines(),
        ["Unsaved prose"]
    );
    assert!(state.editor.get_buffer(&scene_buffer_id).unwrap().dirty);
    assert!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .dirty
    );

    state.open_scene(scene).unwrap();
    assert_eq!(state.editor.join("\n"), "Unsaved prose");
    assert!(state.editor.dirty);
}

#[test]
fn approved_global_pane_shortcuts_route_input_to_independent_pane_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Primary manuscript text.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 1);
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 50,
    };

    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second = state.pane_states.additional()[0].pane_id;
    assert_eq!(
        state.pane_states.focused_id(),
        1,
        "split must preserve original focus"
    );
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.pane_layout.as_ref().unwrap().number(1), Some(1));
    assert_eq!(state.pane_layout.as_ref().unwrap().number(second), Some(2));
    assert!(
        state.pane_states.additional()[0]
            .source_key
            .starts_with("scratch-buffer:")
    );
    assert!(state.pane_states.additional()[0].content.is_empty());

    let decoded_ctrl_backslash = KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL);
    handle(&mut state, decoded_ctrl_backslash).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), second);
    assert_eq!(state.focused_scene_id(), None);
    assert_eq!(state.editor.join("\n"), "");
    state
        .editor
        .replace_active(vec!["Scratch notes stay in pane two.".into()]);
    state.cursor = (0, 7);
    state.editor.dirty = true;

    handle(&mut state, decoded_ctrl_backslash).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.editor.join("\n"), "Primary manuscript text.");
    assert_eq!(state.cursor, (0, 1));
    assert!(state.pane_states.additional()[0].content.is_empty());
    assert_eq!(
        state
            .editor
            .get_buffer(&state.pane_states.additional()[0].source_key)
            .unwrap()
            .join("\n"),
        "Scratch notes stay in pane two."
    );
    assert!(
        state
            .editor
            .get_buffer(&state.pane_states.additional()[0].source_key)
            .unwrap()
            .dirty,
        "switching panes must retain the unsaved scratch buffer"
    );

    handle(&mut state, KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.pane_states.focused_id(),
        1,
        "F6 is not a default pane command"
    );
    handle(&mut state, decoded_ctrl_backslash).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.pane_states.focused_id(), second);
    assert_eq!(state.editor.join("\n"), "Scratch notes stay in pane two.");
    assert_eq!(state.cursor, (0, 7));
    handle(&mut state, decoded_ctrl_backslash).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.editor.join("\n"), "Primary manuscript text.");
    assert_eq!(state.cursor, (0, 1));

    // Ctrl+Tab is consumed by common terminal hosts. Cycling remains
    // reachable as two distinct input events through the approved prefix.
    handle(&mut state, decoded_ctrl_backslash).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.pane_states.focused_id(), second);
    handle(&mut state, decoded_ctrl_backslash).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);

    for id in ["window.next", "window.previous"] {
        assert!(
            effective_command_shortcuts(&state, command_by_id(id).unwrap()).is_empty(),
            "{id} must not advertise a default F-key pane binding"
        );
    }
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("window.prefix").unwrap()),
        vec![r"Ctrl+\"]
    );
    for id in [
        "window.split-side-by-side",
        "window.split-top-bottom",
        "window.close",
    ] {
        assert!(effective_command_shortcuts(&state, command_by_id(id).unwrap()).is_empty());
    }
    assert!(workspace_default_shortcuts(Workspace::Characters).is_empty());
    assert!(workspace_default_shortcuts(Workspace::Search).is_empty());
}

#[test]
fn window_prefix_activates_from_every_nonmodal_workspace() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let prefix = KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL);
    for workspace in Workspace::ALL {
        state.workspace = workspace;
        handle(&mut state, prefix).unwrap();
        assert!(
            state.pane_navigation.prefix_active(),
            "prefix was not active in {workspace:?}"
        );
        handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
        assert!(!state.pane_navigation.prefix_active());
        assert!(state.message.contains("cancelled"));
    }
}

#[test]
fn pane_prefix_cycles_focus_while_a_reference_workspace_is_focused() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    state.focus_window_number(2).unwrap();
    state
        .switch_view_in_focused_window(Workspace::Research)
        .unwrap();
    assert_eq!(state.workspace, Workspace::Research);
    let research_pane = state.pane_states.focused_id();
    let original_source = state.focused_registered_pane().unwrap().source_key.clone();

    let prefix = KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL);
    for expected in [1, research_pane] {
        handle(&mut state, prefix).unwrap();
        assert!(state.pane_navigation.prefix_active());
        handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
        assert_eq!(state.pane_states.focused_id(), expected);
    }
    assert_eq!(state.workspace, Workspace::Research);
    assert_eq!(
        state.focused_registered_pane().unwrap().source_key,
        original_source,
        "cycling back to Research must retain the independent view buffer"
    );
    for id in ["window.next", "window.previous"] {
        assert!(
            effective_command_shortcuts(&state, command_by_id(id).unwrap()).is_empty(),
            "{id} must not have a default F6 pane-navigation shortcut"
        );
    }
    state.command_bindings.push((
        KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE),
        "window.next".into(),
    ));
    handle(&mut state, KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.pane_states.focused_id(),
        1,
        "an explicit author keymap may still bind F6 to pane focus"
    );
}

#[test]
fn registered_search_panes_keep_independent_result_context_when_focus_changes() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Search panes"), "Search panes").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let first = state.pane_states.focused_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second = state
        .pane_states
        .panes
        .iter()
        .find(|pane| pane.pane_id != first)
        .unwrap()
        .pane_id;

    assert!(state.focus_manual_pane(first));
    state.workspace = Workspace::Search;
    state.search_result_rows = vec!["first pane result".into()];
    state.search_location_index = 3;

    assert!(state.focus_manual_pane(second));
    assert!(state.search_result_rows.is_empty());
    assert_eq!(state.search_location_index, 0);
    state.workspace = Workspace::Search;
    state.search_result_rows = vec!["second pane result".into()];
    state.search_location_index = 1;

    assert!(state.focus_manual_pane(first));
    assert_eq!(state.search_result_rows, ["first pane result"]);
    assert_eq!(state.search_location_index, 3);
    assert!(state.focus_manual_pane(second));
    assert_eq!(state.search_result_rows, ["second pane result"]);
    assert_eq!(state.search_location_index, 1);
}

#[test]
fn revision_and_review_navigation_state_stays_with_its_registered_pane() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Review panes"), "Review panes").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let first = state.pane_states.focused_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second = state
        .pane_states
        .panes
        .iter()
        .find(|pane| pane.pane_id != first)
        .unwrap()
        .pane_id;

    assert!(state.focus_manual_pane(first));
    state.revision_diff = Some(story_core::SnapshotId(uuid::Uuid::new_v4()));
    state.revision_hunk = 4;
    state.proposal_review_active = true;
    state.proposal_review_rows = vec!["first pane proposal".into()];
    state.proposal_review_index = 2;

    assert!(state.focus_manual_pane(second));
    assert!(state.revision_diff.is_none());
    assert_eq!(state.revision_hunk, 0);
    assert!(!state.proposal_review_active);
    state.last_compile_diagnostic = Some(7);

    assert!(state.focus_manual_pane(first));
    assert!(state.revision_diff.is_some());
    assert_eq!(state.revision_hunk, 4);
    assert_eq!(state.proposal_review_rows, ["first pane proposal"]);
    assert_eq!(state.proposal_review_index, 2);
    assert!(state.last_compile_diagnostic.is_none());
    assert!(state.focus_manual_pane(second));
    assert_eq!(state.last_compile_diagnostic, Some(7));
    assert!(state.revision_diff.is_none());
}

#[test]
fn series_browsing_context_is_independent_per_pane() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Series panes"), "Series panes").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let first = state.pane_states.focused_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second = state
        .pane_states
        .panes
        .iter()
        .find(|pane| pane.pane_id != first)
        .unwrap()
        .pane_id;
    let first_series_root = root.path().join("First series");
    let second_series_root = root.path().join("Second series");

    {
        let pane = state.pane_states.get_mut(first).unwrap();
        pane.workspace = Workspace::Series;
        pane.selected_series_root = Some(first_series_root.clone());
        pane.series_reference_view = true;
        pane.series_references = vec![SeriesReferenceRow {
            book_title: "First book".into(),
            document_title: "First note".into(),
            source_key: "first-reference".into(),
            content: "First pane reference".into(),
        }];
    }
    {
        let pane = state.pane_states.get_mut(second).unwrap();
        pane.workspace = Workspace::Series;
        pane.selected_series_root = Some(second_series_root.clone());
        pane.series_removed_books_view = true;
    }

    assert!(state.focus_manual_pane(first));
    assert_eq!(
        state.selected_series_root.as_deref(),
        Some(first_series_root.as_path())
    );
    assert!(state.series_reference_view);
    assert_eq!(state.series_references[0].content, "First pane reference");
    assert!(!state.series_removed_books_view);

    assert!(state.focus_manual_pane(second));
    assert_eq!(
        state.selected_series_root.as_deref(),
        Some(second_series_root.as_path())
    );
    assert!(state.series_removed_books_view);
    assert!(!state.series_reference_view);
    assert!(state.series_references.is_empty());

    assert!(state.focus_manual_pane(first));
    assert_eq!(state.series_references[0].source_key, "first-reference");
}

#[test]
fn planning_board_svg_export_rejects_symlinked_exports_directory() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Project"), "Project").unwrap();
    let external = root.path().join("external");
    fs::create_dir(&external).unwrap();
    fs::remove_dir(project.project_root().join("exports")).unwrap();
    std::os::unix::fs::symlink(&external, project.project_root().join("exports")).unwrap();
    assert!(write_board_svg_export(project.project_root(), "board.svg", b"<svg/>").is_err());
    assert!(!external.join("board.svg").exists());
}

#[test]
fn planning_board_context_is_pane_local_and_restored_per_pane() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let first_board = app.create_planning_board("First board").unwrap();
    let second_board = app.create_planning_board("Second board").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::PlanningBoards;
    state.planning_board_id = Some(first_board);
    state.planning_board_view = Some(PlanningBoardView {
        board_id: first_board,
        x_bounds: [-8.0, 24.0],
        y_bounds: [-3.0, 11.0],
    });
    let first_pane = state.pane_states.focused_id();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state
        .pane_states
        .panes
        .iter()
        .find(|pane| pane.pane_id != first_pane)
        .unwrap()
        .pane_id;
    state.focus_manual_pane(second_pane);
    state.workspace = Workspace::PlanningBoards;
    state.planning_board_id = Some(second_board);
    state.planning_board_view = Some(PlanningBoardView {
        board_id: second_board,
        x_bounds: [40.0, 80.0],
        y_bounds: [12.0, 52.0],
    });
    state.save_session().unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert!(saved.get("planning_board_id").is_none());
    assert!(saved.get("planning_board_view").is_none());
    assert_eq!(
        saved["pane_view_states"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|pane| pane.get("planning_board_id").is_some())
            .count(),
        2
    );
    state
        .pane_states
        .get_mut(first_pane)
        .unwrap()
        .planning_board_view = None;
    state
        .pane_states
        .get_mut(second_pane)
        .unwrap()
        .planning_board_view = None;
    state.restore_session().unwrap();
    let first = state.pane_states.get(first_pane).unwrap();
    let first_view = first.planning_board_view.as_ref().unwrap();
    assert_eq!(first.planning_board_id, Some(first_board));
    assert_eq!(first_view.board_id, first_board);
    assert_eq!(first_view.x_bounds, [-8.0, 24.0]);
    assert_eq!(first_view.y_bounds, [-3.0, 11.0]);
    let second = state.pane_states.get(second_pane).unwrap();
    let second_view = second.planning_board_view.as_ref().unwrap();
    assert_eq!(second.planning_board_id, Some(second_board));
    assert_eq!(second_view.board_id, second_board);
    assert_eq!(second_view.x_bounds, [40.0, 80.0]);
    assert_eq!(second_view.y_bounds, [12.0, 52.0]);

    // Older sessions stored only the currently open board at the top
    // level. Keep that context on the restored focused pane when migrating.
    let mut legacy = saved;
    legacy["planning_board_id"] = serde_json::json!(second_board.to_string());
    legacy["planning_board_view"] = serde_json::to_value(PlanningBoardView {
        board_id: second_board,
        x_bounds: [5.0, 15.0],
        y_bounds: [25.0, 35.0],
    })
    .unwrap();
    for pane in legacy["pane_view_states"].as_array_mut().unwrap() {
        pane.as_object_mut().unwrap().remove("planning_board_id");
        pane.as_object_mut().unwrap().remove("planning_board_view");
    }
    fs::write(
        state.session_path(),
        serde_json::to_vec_pretty(&legacy).unwrap(),
    )
    .unwrap();
    let mut migrated = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    migrated.restore_session().unwrap();
    assert_eq!(
        migrated
            .pane_states
            .get(second_pane)
            .unwrap()
            .planning_board_id,
        Some(second_board)
    );
    let migrated_view = migrated
        .pane_states
        .get(second_pane)
        .unwrap()
        .planning_board_view
        .as_ref()
        .unwrap();
    assert_eq!(migrated_view.x_bounds, [5.0, 15.0]);
    assert_eq!(migrated_view.y_bounds, [25.0, 35.0]);
}

#[test]
fn indexed_scene_commands_check_dirty_scene_buffers_by_identity() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Mentions"), "Mentions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let object = app
        .create_story_object("Silver Key", "A small key.")
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Mara found the Silver Key.")
        .unwrap();
    let mention_id = app.list_scene_mentions(scene).unwrap()[0].id;
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved scene edit".into()]);
    state.editor.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state.editor.activate("scratch-buffer:unrelated");

    assert!(
        state
            .execute_legacy_palette_command("mention-preview")
            .is_ok()
    );
    assert!(state.message.contains("Save the scene"));
    assert!(
        state
            .execute_legacy_palette_command(&format!("mention-jump {mention_id}"))
            .unwrap_err()
            .to_string()
            .contains("save the scene")
    );
    assert!(
        state
            .execute_legacy_palette_command("typography-preview")
            .is_ok()
    );
    assert!(state.message.contains("Save the scene"));
    assert!(
        state
            .execute_legacy_palette_command("comment add context")
            .unwrap_err()
            .to_string()
            .contains("save the current scene")
    );
    assert!(
        state
            .execute_legacy_palette_command(&format!("entity-mentions object {object}"))
            .unwrap_err()
            .to_string()
            .contains("save changed scenes")
    );
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .dirty
    );
}

#[test]
fn pane_frames_follow_keyboard_focus_and_survive_narrow_viewports() {
    fn assert_frames(
        terminal: &ratatui::Terminal<ratatui::backend::TestBackend>,
        state: &AppState,
    ) {
        let layout = state
            .pane_layout
            .as_ref()
            .expect("every view has a pane layout");
        let buffer = terminal.backend().buffer();
        for (id, rect) in
            layout.rectangles(state.pane_states.focused_id(), state.pane_bounds, 18, 6)
        {
            let focused = id == state.pane_states.focused_id();
            for (x, y, expected) in [
                (rect.x, rect.y, if focused { "╔" } else { "┌" }),
                (
                    rect.x + rect.width - 1,
                    rect.y,
                    if focused { "╗" } else { "┐" },
                ),
                (
                    rect.x,
                    rect.y + rect.height - 1,
                    if focused { "╚" } else { "└" },
                ),
                (
                    rect.x + rect.width - 1,
                    rect.y + rect.height - 1,
                    if focused { "╝" } else { "┘" },
                ),
            ] {
                assert_eq!(buffer[(x, y)].symbol(), expected, "pane {id}");
            }
            let title = (rect.x..rect.x + rect.width)
                .map(|x| buffer[(x, rect.y)].symbol())
                .collect::<String>();
            assert!(
                title.contains(&format!(" Pane {} · ", layout.number(id).unwrap())),
                "{title}"
            );
            assert!(!title.contains("focused"), "{title}");
        }
    }

    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 40)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_frames(&terminal, &state);

    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state.open_scene(scene).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_frames(&terminal, &state);
    let associations = state
        .pane_states
        .panes
        .iter()
        .map(|pane| {
            (
                pane.pane_id,
                pane.workspace,
                pane.source_key.clone(),
                pane.cursor,
            )
        })
        .collect::<Vec<_>>();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_frames(&terminal, &state);
    assert_eq!(
        state
            .pane_states
            .panes
            .iter()
            .map(|pane| (
                pane.pane_id,
                pane.workspace,
                pane.source_key.clone(),
                pane.cursor
            ))
            .collect::<Vec<_>>(),
        associations
    );
    terminal.backend_mut().resize(30, 20);
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_frames(&terminal, &state);
    terminal.backend_mut().resize(160, 40);
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_frames(&terminal, &state);
    assert_eq!(state.pane_states.panes.len(), 2);
}

#[test]
fn project_keymap_overrides_function_key_workspace_targets() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        load_bindings(dir.path()).unwrap()[0].1,
        Workspace::Dashboard
    );
    fs::create_dir_all(dir.path().join(".writers-ide")).unwrap();
    fs::write(
        dir.path().join(".writers-ide/keybindings.toml"),
        "[bindings]\nF1 = \"Analytics\"\nF4 = \"Reading\"\nF10 = \"Issues\"\n",
    )
    .unwrap();
    let bindings = load_bindings(dir.path()).unwrap();
    assert_eq!(bindings[0], (1, Workspace::Analytics));
    assert_eq!(bindings[3], (4, Workspace::Reading));
    assert!(bindings.contains(&(10, Workspace::Issues)));
    assert_eq!(bindings[1].1, Workspace::Outline);
}

#[test]
fn narrow_terminal_switches_split_panes_to_stacked_layout() {
    assert_eq!(pane_direction(80), Direction::Vertical);
    assert_eq!(pane_direction(99), Direction::Vertical);
    assert_eq!(pane_direction(100), Direction::Horizontal);
}

#[test]
fn reference_buffers_switch_close_and_restore_by_stable_scene_id() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Main", 0).unwrap();
    let second = app.create_scene(chapter, "Reference A", 1).unwrap();
    let third = app.create_scene(chapter, "Reference B", 2).unwrap();
    let research = app
        .create_research_item(
            "World Notes",
            "The city follows a lunar calendar.",
            "text",
            None,
            None,
        )
        .unwrap();
    let character = app.create_character("Mira Vale").unwrap();
    let location = app.create_location("The harbour").unwrap();
    let mut location_profile = app.get_location(location).unwrap();
    location_profile.description = "A narrow harbour beneath the cliffs.".into();
    app.update_location(&location_profile).unwrap();
    for (scene, prose) in [
        (first, "Main prose"),
        (second, "Reference A text"),
        (third, "Reference B text"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state.refresh().unwrap();
    state.open_scene(first).unwrap();
    let execute = |state: &mut AppState, command: String| {
        state.mode = Some(':');
        state.prompt = command;
        state.command().unwrap();
    };
    execute(&mut state, format!("reference-scene {second}"));
    execute(&mut state, format!("reference-scene {third}"));
    assert_eq!(state.pane_states.additional().len(), 2);
    let second_pane = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.scene_id == Some(second))
        .unwrap()
        .pane_id;
    assert!(state.focus_manual_pane(second_pane));
    assert_eq!(
        state.focused_registered_pane().unwrap().scene_id,
        Some(second)
    );
    execute(&mut state, format!("reference-research {research}"));
    assert!(state.pane_states.additional().iter().any(|pane| {
        pane.source_key == format!("research:{research}")
            && pane.content == "The city follows a lunar calendar."
    }));
    assert_eq!(state.pane_states.additional().len(), 3);
    let research_pane = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == format!("research:{research}"))
        .unwrap()
        .pane_id;
    assert!(state.focus_manual_pane(research_pane));
    execute(&mut state, "reference-close".into());
    assert_eq!(state.pane_states.additional().len(), 2);
    execute(&mut state, format!("reference-character {character}"));
    assert!(state.pane_states.additional().iter().any(|pane| {
        pane.source_key == format!("character:{character}") && pane.content.contains("Mira Vale")
    }));
    let character_pane = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == format!("character:{character}"))
        .unwrap()
        .pane_id;
    assert!(state.focus_manual_pane(character_pane));
    execute(&mut state, "reference-close".into());
    execute(&mut state, format!("reference-location {location}"));
    assert!(state.pane_states.additional().iter().any(|pane| {
        pane.source_key == format!("location:{location}") && pane.content.contains("narrow harbour")
    }));
    let location_pane = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == format!("location:{location}"))
        .unwrap()
        .pane_id;
    assert!(state.focus_manual_pane(location_pane));
    execute(&mut state, "reference-close".into());
    execute(&mut state, format!("reference-research {research}"));
    assert_eq!(state.pane_states.additional().len(), 3);
    let focused_before_reopen = state.pane_states.focused_id();
    state.save_session().unwrap();
    let session_bytes = fs::read(state.session_path()).unwrap();
    let saved: SessionSnapshot = serde_json::from_slice(&session_bytes).unwrap();
    assert_eq!(
        saved
            .pane_view_states
            .iter()
            .filter(|pane| pane.pane_id != 1)
            .count(),
        3
    );
    let serialized: serde_json::Value = serde_json::from_slice(&session_bytes).unwrap();
    assert_eq!(serialized["focused_pane_id"], focused_before_reopen);
    let mut restored = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();
    assert_eq!(restored.pane_states.additional().len(), 3);
    assert_eq!(restored.pane_states.focused_id(), focused_before_reopen);
    assert!(restored.pane_states.additional().iter().any(|pane| {
        pane.source_key == format!("research:{research}")
            && pane.content == "The city follows a lunar calendar."
    }));
    let research_pane = restored
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.source_key == format!("research:{research}"))
        .unwrap()
        .pane_id;
    assert!(restored.focus_manual_pane(research_pane));
    execute(&mut restored, "reference-close".into());
    assert_eq!(restored.pane_states.additional().len(), 2);
    assert!(
        restored
            .pane_states
            .additional()
            .iter()
            .any(|pane| pane.scene_id == Some(third))
    );
    assert!(
        restored
            .pane_states
            .additional()
            .iter()
            .any(|pane| pane.scene_id == Some(second))
    );
}

#[test]
fn pane_positions_reorder_with_independent_state_and_restore_order() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let main = app.create_scene(chapter, "Main", 0).unwrap();
    let first = app.create_scene(chapter, "First reference", 1).unwrap();
    let second = app.create_scene(chapter, "Second reference", 2).unwrap();
    for (scene, text) in [
        (main, "Main manuscript"),
        (first, "First\nreference\ntext"),
        (second, "Second\nreference\ntext"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(main).unwrap();
    state
        .execute_legacy_palette_command(&format!("reference-scene {first}"))
        .unwrap();
    state.pane_states.get_mut(2).unwrap().scroll = 1;
    state.pane_states.get_mut(2).unwrap().cursor = (1, 3);
    state
        .execute_legacy_palette_command(&format!("reference-scene {second}"))
        .unwrap();
    state.pane_states.get_mut(3).unwrap().scroll = 2;
    state.pane_states.get_mut(3).unwrap().cursor = (2, 4);
    state.pane_states.get_mut(1).unwrap().pane_id = 17;
    state.pane_states.get_mut(2).unwrap().pane_id = 23;
    state.pane_states.get_mut(3).unwrap().pane_id = 31;
    state
        .pane_layout
        .as_mut()
        .unwrap()
        .remap_panes(&[(1, 17), (2, 23), (3, 31)])
        .unwrap();
    state.pane_states.focus(31).unwrap();
    state.pane_states.preferred_other_pane_id = Some(31);
    state.pane_states.focus(31).unwrap();
    assert_eq!(state.pane_states.focused_additional_index(), 1);
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [17, 31, 23]);

    state
        .execute_legacy_palette_command("reference-move-earlier")
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [31, 17, 23]);
    assert_eq!(state.pane_states.focused_id(), 31);
    assert_eq!(state.pane_states.get(31).unwrap().scene_id, Some(second));
    assert_eq!(state.pane_states.get(23).unwrap().scene_id, Some(first));
    assert_eq!(state.pane_states.get(31).unwrap().scroll, 2);
    assert_eq!(state.pane_states.get(31).unwrap().cursor, (2, 4));
    assert_eq!(state.pane_states.get(23).unwrap().scroll, 1);
    assert_eq!(state.pane_states.get(23).unwrap().cursor, (1, 3));

    state.save_session().unwrap();
    let mut restored = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();
    assert_eq!(restored.pane_layout.as_ref().unwrap().panes(), [31, 17, 23]);
    assert_eq!(restored.pane_states.get(31).unwrap().scene_id, Some(second));
    assert_eq!(restored.pane_states.get(23).unwrap().scene_id, Some(first));
    assert_eq!(restored.pane_states.get(31).unwrap().scroll, 2);
    assert_eq!(restored.pane_states.get(31).unwrap().cursor, (2, 4));

    restored
        .execute_legacy_palette_command("reference-move-earlier")
        .unwrap();
    assert_eq!(restored.pane_layout.as_ref().unwrap().panes(), [31, 17, 23]);
    assert_eq!(restored.pane_states.get(31).unwrap().scene_id, Some(second));
    assert!(restored.message.contains("already first"));
    restored
        .execute_legacy_palette_command("reference-move-later")
        .unwrap();
    assert_eq!(restored.pane_layout.as_ref().unwrap().panes(), [17, 31, 23]);
    assert_eq!(restored.pane_states.focused_id(), 31);
    assert_eq!(restored.pane_states.get(31).unwrap().scene_id, Some(second));
    restored
        .execute_legacy_palette_command("reference-move-later")
        .unwrap();
    assert_eq!(restored.pane_layout.as_ref().unwrap().panes(), [17, 23, 31]);
    assert_eq!(restored.pane_states.focused_id(), 31);
}

#[test]
fn legacy_reference_session_restores_focus_by_pane_identity() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let manuscript = app.create_scene(chapter, "Manuscript", 0).unwrap();
    let reference = app.create_scene(chapter, "Reference", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(manuscript).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let peer_id = state.pane_layout.as_ref().unwrap().panes()[1];
    state.focus_manual_pane(peer_id);
    state.open_scene(reference).unwrap();
    state.cursor = (0, 4);
    state.save_session().unwrap();

    let mut legacy: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    legacy["pane_view_states"] = serde_json::json!([]);
    legacy["pane_layout"] = serde_json::Value::Null;
    legacy["primary_pane_scene"] = serde_json::json!(manuscript.to_string());
    legacy["primary_pane_workspace"] = serde_json::to_value(Workspace::Editor).unwrap();
    legacy["primary_pane_cursor"] = serde_json::json!([0, 1]);
    legacy["focused_pane_is_secondary"] = serde_json::json!(true);
    legacy["focused_secondary_index"] = serde_json::json!(0);
    legacy["selected_additional_pane_id"] = serde_json::json!(peer_id);
    legacy["reference_sources"] = serde_json::json!([format!("scene:{reference}")]);
    legacy["reference_scenes"] = serde_json::json!([reference.to_string()]);
    legacy["reference_layout_ids"] = serde_json::json!([peer_id]);
    legacy["reference_workspaces"] =
        serde_json::json!([serde_json::to_value(Workspace::Editor).unwrap()]);
    legacy["reference_cursors"] = serde_json::json!([[0, 4]]);
    fs::write(state.session_path(), serde_json::to_vec(&legacy).unwrap()).unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();

    assert_eq!(reopened.pane_states.panes.len(), 2);
    assert_eq!(reopened.pane_states.focused_id(), peer_id);
    assert_eq!(reopened.pane_states.preferred_other_pane_id, Some(peer_id));
    assert_eq!(
        reopened.pane_states.get(1).unwrap().scene_id,
        Some(manuscript)
    );
    assert_eq!(
        reopened.pane_states.get(peer_id).unwrap().scene_id,
        Some(reference)
    );
    assert_eq!(reopened.pane_states.get(peer_id).unwrap().cursor, (0, 4));
}

#[test]
fn selected_additional_pane_tracks_stable_identity_across_reorder_and_close() {
    let mut panes = PaneStates::default();
    let mut first = PaneState::new(2);
    first.source_key = "scratch-buffer:2".into();
    let mut second = PaneState::new(3);
    second.source_key = "scratch-buffer:3".into();
    panes.push(first);
    panes.push(second);

    panes.preferred_other_pane_id = Some(3);
    assert_eq!(panes.preferred_other_pane_id, Some(3));
    panes.panes.swap(1, 2);
    assert_eq!(panes.focused_id(), 1);
    assert_eq!(panes.focused_additional_index(), 0);
    assert_eq!(
        panes.additional()[panes.focused_additional_index()].pane_id,
        3
    );

    panes.remove_id(3).unwrap();
    assert_eq!(panes.preferred_other_pane_id, Some(2));
    assert_eq!(panes.focused_additional_index(), 0);
}

#[test]
fn no_layout_focus_cycle_uses_registered_panes_without_a_primary_endpoint() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    for id in [2, 3] {
        let mut pane = PaneState::new(id);
        pane.workspace = Workspace::Outline;
        pane.title = format!("Outline {id}");
        pane.source_key = format!("outline:{id}");
        pane.content = format!("View {id}");
        state.pane_states.push(pane);
    }
    state.pane_states.focus(2).unwrap();
    state.pane_layout = None;

    state.cycle_reference(true);
    assert_eq!(state.pane_states.focused_id(), 3);
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.pane_states.get(2).unwrap().content, "View 2");
    assert_eq!(state.pane_states.get(3).unwrap().content, "View 3");

    state.cycle_reference(true);
    assert_eq!(state.pane_states.focused_id(), 2);
    assert!(
        state.pane_states.get(1).is_some(),
        "the registered root pane retains the same lifecycle as every other pane"
    );
}

#[test]
fn focused_surviving_pane_shows_caret_and_newline_immediately() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "abc").unwrap();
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
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::End, KeyModifiers::NONE)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let area = state.editor_screen_area;
    let caret = &terminal.backend().buffer()[(area.x + 6, area.y + 1)];
    assert!(caret.modifier.contains(Modifier::REVERSED));
    assert!(caret.symbol().chars().all(char::is_whitespace));
    assert_eq!(UnicodeWidthStr::width(caret.symbol()), 1);
    assert_eq!(state.cursor, (0, 3));
    assert_eq!(state.focused_registered_buffer_text().unwrap(), "abc");

    assert!(state.focus_manual_pane(1));
    state.close_focused_window().unwrap();
    assert_eq!(state.pane_states.focused_id(), peer);
    handle(&mut state, KeyEvent::new(KeyCode::End, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.cursor, (1, 0));
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let area = state.editor_screen_area;
    let marker = &terminal.backend().buffer()[(area.x + 1, area.y + 2)];
    let caret = &terminal.backend().buffer()[(area.x + 3, area.y + 2)];
    assert_eq!(marker.symbol(), ">");
    assert!(caret.symbol().chars().all(char::is_whitespace));
    assert_eq!(UnicodeWidthStr::width(caret.symbol()), 1);
    assert!(caret.modifier.contains(Modifier::REVERSED));
    assert_eq!(state.focused_registered_buffer_text().unwrap(), "abc\n");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.focused_registered_buffer_text().unwrap(), "abc");
}

#[test]
fn shared_scene_panes_render_formatted_prose_consistently() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "**bright** and *soft*")
        .unwrap();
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
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    for focused in [peer, 1] {
        assert!(state.focus_manual_pane(focused));
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut bold_words = 0;
        for row in buffer.content().chunks(160) {
            for cells in row.windows(6) {
                if cells.iter().map(|cell| cell.symbol()).collect::<String>() == "bright" {
                    assert!(
                        cells
                            .iter()
                            .all(|cell| cell.modifier.contains(Modifier::BOLD))
                    );
                    bold_words += 1;
                }
            }
        }
        assert_eq!(
            bold_words, 2,
            "both pane views must render the shared formatting"
        );
    }
    state
        .dispatch_registered(CommandAction::ToggleRenderedMarkdown)
        .unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let output = terminal
        .backend()
        .buffer()
        .content()
        .chunks(160)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(output.matches("**bright**").count(), 1);

    state
        .dispatch_registered(CommandAction::ToggleRenderedMarkdown)
        .unwrap();
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let output = terminal
        .backend()
        .buffer()
        .content()
        .chunks(160)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(output.contains("bright and soft"));
    assert!(!output.contains("**bright**"));
}

#[test]
fn pane_reordering_moves_geometry_without_privileging_the_first_pane() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Drafts", 0).unwrap();
    let scenes = (1..=3)
        .map(|number| {
            app.create_scene(chapter, &format!("Draft {number}"), number - 1)
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut state = AppState::new(app, default_bindings());
    // Scratch is a singleton shared buffer. Use distinct manuscript
    // documents here so this test verifies pane reordering without
    // accidentally asserting that duplicated scratch views are isolated.
    state.open_scene(scenes[0]).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 180,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    state.focus_window_number(2).unwrap();
    state.open_scene(scenes[1]).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    for number in [1, 2, 3] {
        state.focus_window_number(number).unwrap();
        state.open_scene(scenes[usize::from(number - 1)]).unwrap();
        state.paste_text(&format!("Draft {number}"));
        assert_eq!(
            state.focused_registered_buffer().unwrap().join("\n"),
            format!("Draft {number}")
        );
    }
    state.focus_window_number(1).unwrap();
    let before = state.pane_layout.clone().unwrap();
    let original_order = before.panes();
    let identities = state
        .pane_states
        .panes
        .iter()
        .map(|pane| {
            (
                pane.pane_id,
                pane.pane_id,
                pane.source_key.clone(),
                pane.cursor,
            )
        })
        .collect::<Vec<_>>();
    let focused = state.pane_states.focused_id();
    state
        .execute_legacy_palette_command("reference-move-later")
        .unwrap();
    let layout = state.pane_layout.as_ref().unwrap();
    assert_eq!(
        layout.panes(),
        [original_order[1], original_order[0], original_order[2]]
    );
    for id in &original_order {
        assert_eq!(layout.number(*id), before.number(*id));
    }
    assert_eq!(state.pane_states.focused_id(), focused);
    assert_eq!(
        state
            .pane_states
            .panes
            .iter()
            .map(|pane| (
                pane.pane_id,
                pane.pane_id,
                pane.source_key.clone(),
                pane.cursor
            ))
            .collect::<Vec<_>>(),
        identities
    );
    state
        .execute_legacy_palette_command("reference-move-earlier")
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap(), &before);
    state.focus_window_number(3).unwrap();
    state
        .execute_legacy_palette_command("reference-move-earlier")
        .unwrap();
    let reordered = state.pane_layout.clone().unwrap();
    assert_eq!(
        reordered.panes(),
        [original_order[0], original_order[2], original_order[1]]
    );
    state.save_project().unwrap();
    let mut restored = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();
    assert_eq!(restored.pane_layout.as_ref().unwrap(), &reordered);
    for number in [1, 2, 3] {
        restored.focus_window_number(number).unwrap();
        assert_eq!(
            restored.focused_registered_buffer().unwrap().join("\n"),
            format!("Draft {number}")
        );
        assert_eq!(restored.cursor, (0, 7));
        assert!(!restored.focused_registered_buffer().unwrap().dirty);
    }
}

#[test]
fn focus_mode_hides_secondary_panes_but_keeps_the_menu_bar_available() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["PROSEVISIBLE".into()]);
    state.open_reference_buffer(
        "research:fixture".into(),
        None,
        "Pinned reference".into(),
        "REFERENCEHIDDEN".into(),
    );
    state.editor.dirty = true;
    assert!(state.focus_manual_pane(1));
    let backend = ratatui::backend::TestBackend::new(120, 30);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(visible.contains("REFERENCEHIDDEN"));

    state.editor_focus_mode = true;
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let focused = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(focused.contains("PROSEVISIBLE"));
    assert!(!focused.contains("REFERENCEHIDDEN"));
    assert!(focused.contains("File"), "{focused:?}");

    state.focus_other_pane();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let maximized = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(maximized.contains("REFERENCEHIDDEN"));
    assert!(!maximized.contains("PROSEVISIBLE"));
}

#[test]
fn remapped_root_pane_is_not_rendered_as_a_focused_reference() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["ROOTMANUSCRIPT".into()]);
    state.open_reference_buffer(
        "research:fixture".into(),
        None,
        "Pinned reference".into(),
        "PEERREFERENCE".into(),
    );
    state.pane_states.get_mut(1).unwrap().pane_id = 17;
    state.pane_states.get_mut(2).unwrap().pane_id = 23;
    state.pane_states.focus(17).unwrap();
    state.editor_focus_mode = true;
    let mut layout = state.pane_layout.take().unwrap();
    layout.remap_panes(&[(1, 17), (2, 23)]).unwrap();
    state.pane_layout = Some(layout);
    assert!(
        state
            .pane_states
            .layouts_reference_registered_panes(&state.pane_layout, &state.restore_pane_layout,)
    );

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();

    assert!(rendered.contains("ROOTMANUSCRIPT"), "{rendered}");
    assert!(!rendered.contains("PEERREFERENCE"), "{rendered}");
}

#[test]
fn same_buffer_reference_uses_an_independent_pane_without_repeated_duplicates() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let original_source = state.pane_states.get(1).unwrap().source_key.clone();
    assert_eq!(original_source, format!("scene:{scene}"));

    state.open_reference_buffer(
        original_source.clone(),
        Some(scene),
        "Draft".into(),
        "same manuscript buffer".into(),
    );

    assert_eq!(state.pane_states.panes.len(), 2);
    let reference_pane = state.pane_states.focused_id();
    assert_ne!(reference_pane, 1);
    assert_eq!(
        state.pane_states.get(reference_pane).unwrap().source_key,
        original_source
    );

    state.open_reference_buffer(
        format!("scene:{scene}"),
        Some(scene),
        "Draft".into(),
        "same manuscript buffer".into(),
    );
    assert_eq!(state.pane_states.panes.len(), 2);
    assert_eq!(state.pane_states.focused_id(), reference_pane);
    assert_eq!(
        state.pane_states.get(reference_pane).unwrap().source_key,
        original_source
    );
}

#[test]
fn copy_shortcut_routes_by_buffer_capability_not_pane_number() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    state.pane_states.get_mut(1).unwrap().source_key = "external-text:/tmp/reference.txt".into();
    state.editor.seed_loaded_buffer(
        "external-text:/tmp/reference.txt",
        vec!["Selected reference text".into()],
    );

    let copy = parse_shortcut("Ctrl+C").unwrap();
    assert_ne!(
        command_for_effective_shortcut(&state, copy).map(|command| command.id),
        Some("edit.copy-selection"),
        "a read-only reference in registered pane 1 must reach the reference copy handler"
    );

    state.pane_states.get_mut(1).unwrap().source_key =
        "scene:00000000-0000-0000-0000-000000000001".into();
    assert_eq!(
        command_for_effective_shortcut(&state, copy).map(|command| command.id),
        Some("edit.copy-selection"),
        "editable manuscript text keeps its normal copy command in every pane"
    );
}

#[test]
fn first_registered_external_buffer_stays_read_only_and_supports_internal_copy() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    state.pane_states.get_mut(1).unwrap().source_key = "external-text:/tmp/reference.txt".into();
    state.editor.seed_loaded_buffer(
        "external-text:/tmp/reference.txt",
        vec!["Reference words".into()],
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer("external-text:/tmp/reference.txt")
            .unwrap()
            .join("\n"),
        "Reference words"
    );
    assert!(state.message.contains("read-only"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.clipboard, "Reference words");
}

#[test]
fn manuscript_mouse_position_is_resolved_for_any_focused_pane() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.open_reference_buffer(
        format!("scene:{second}"),
        Some(second),
        "Second".into(),
        "Second scene prose".into(),
    );
    let focused = state.focused_pane_id();
    assert_ne!(focused, 1);
    let source = format!("scene:{second}");
    state
        .editor
        .seed_loaded_buffer(&source, vec!["Second scene prose".into()]);
    let unrelated_buffer_id = "scratch-buffer:mouse-probe";
    state
        .editor
        .seed_loaded_buffer(unrelated_buffer_id, vec!["x".into()]);
    state.editor.activate(unrelated_buffer_id);
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 120,
        height: 40,
    };
    let rect = state
        .pane_layout
        .as_ref()
        .unwrap()
        .rectangles(state.pane_states.focused_id(), state.pane_bounds, 18, 6)
        .into_iter()
        .find(|(pane_id, _)| *pane_id == focused)
        .unwrap()
        .1;
    let mouse = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: rect.x.saturating_add(7),
        row: rect.y.saturating_add(1),
        modifiers: KeyModifiers::NONE,
    };
    handle_author_mouse(&mut state, mouse).unwrap();
    assert_eq!(
        state.pane_states.get(focused).unwrap().cursor,
        (0, 4),
        "mouse clicks must place the cursor in a manuscript buffer hosted outside pane 1"
    );
}

#[test]
fn compact_terminal_focus_and_resize_preserve_open_editor_and_reference_state() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["BOOKLENGTHPROSE".into()]);
    state.cursor = (0, 6);
    state.open_reference_buffer(
        "research:first".into(),
        None,
        "Pinned first reference".into(),
        "First heading\nFIRSTREFERENCE".into(),
    );
    state.open_reference_buffer(
        "research:second".into(),
        None,
        "Pinned second reference".into(),
        "Second heading\nSECONDREFERENCE".into(),
    );
    state.focus_editor_pane();
    state.pane_states.get_mut(2).unwrap().scroll = 1;
    state.pane_states.get_mut(3).unwrap().scroll = 1;
    state.pane_states.preferred_other_pane_id = Some(3);

    let backend = ratatui::backend::TestBackend::new(80, 10);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let editor_only = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(editor_only.contains("BOOKLENGTHPROSE"));
    assert!(editor_only.contains("FIRSTREFERENCE"));
    assert!(editor_only.contains("SECONDREFERENCE"));

    // Model an edited editor buffer: focus changes must checkpoint it
    // before activating another pane so the inactive pane renders the
    // same persisted document content.
    state.editor.dirty = true;
    assert!(state.focus_manual_pane(3));
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let reference_only = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(reference_only.contains("SECONDREFERENCE"));
    // A focused reference view is independent content; the manuscript
    // remains in its own pane and is verified again after returning to it.

    drop(terminal);
    let backend = ratatui::backend::TestBackend::new(120, 30);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    state.width = 120;
    state.focus_editor_pane();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let restored = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(restored.contains("BOOKLENGTHPROSE"));
    assert!(restored.contains("FIRSTREFERENCE"), "{restored:?}");
    assert!(restored.contains("SECONDREFERENCE"), "{restored:?}");
    assert_eq!(state.cursor, (0, 6));
    assert_eq!(state.pane_states.additional().len(), 2);
    assert_eq!(
        state.pane_states.additional()[0].source_key,
        "research:first"
    );
    assert_eq!(
        state.pane_states.additional()[1].source_key,
        "research:second"
    );
    assert_eq!(state.pane_states.additional()[0].scroll, 1);
    assert_eq!(state.pane_states.additional()[1].scroll, 1);
    assert_eq!(state.pane_states.focused_additional_index(), 1);
}

#[test]
fn swap_sides_changes_two_pane_geometry_and_restores_it_from_session() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let panes = state.pane_layout.as_ref().unwrap().panes();
    assert!(state.focus_manual_pane(panes[1]));
    let focused = state.focused_pane_id();
    let source = state.focused_registered_pane().unwrap().source_key.clone();
    state.execute_legacy_palette_command("window-swap").unwrap();
    assert_eq!(
        state.pane_layout.as_ref().unwrap().panes(),
        [panes[1], panes[0]]
    );
    assert_eq!(state.focused_pane_id(), focused);
    assert_eq!(state.focused_registered_pane().unwrap().source_key, source);

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(
        reopened.pane_layout.as_ref().unwrap().panes(),
        [panes[1], panes[0]]
    );
    assert_eq!(reopened.focused_pane_id(), focused);
    assert_eq!(
        reopened.focused_registered_pane().unwrap().source_key,
        source
    );

    reopened
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let before = reopened.pane_layout.clone();
    let error = reopened
        .execute_legacy_palette_command("window-swap")
        .unwrap_err();
    assert!(error.to_string().contains("requires two panes"));
    assert_eq!(reopened.pane_layout, before);
}

#[test]
fn pane_prefix_grow_and_reduce_preserve_focus_and_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let original_layout = state.pane_layout.take();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.message.contains("Split the view before resizing"));
    assert!(!state.pane_navigation.prefix_active());
    state.pane_layout = original_layout;
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let before = state.pane_layout.clone();
    let pane = state.focused_pane_id();
    let buffer = state.focused_registered_pane().unwrap().source_key.clone();
    for (suffix, modifiers) in [('g', KeyModifiers::NONE), ('R', KeyModifiers::SHIFT)] {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL),
        )
        .unwrap();
        assert!(state.pane_navigation.prefix_active());
        handle(&mut state, KeyEvent::new(KeyCode::Char(suffix), modifiers)).unwrap();
        assert!(!state.pane_navigation.prefix_active());
        assert_eq!(state.focused_pane_id(), pane);
        assert_eq!(state.focused_registered_pane().unwrap().source_key, buffer);
        if suffix == 'g' {
            assert_ne!(state.pane_layout, before);
        }
    }
    assert_eq!(state.pane_layout, before);
    let layout = state.pane_layout.as_mut().unwrap();
    let limit = if layout.panes()[0] == pane {
        9_000
    } else {
        1_000
    };
    layout.resize_parent_split(pane, limit).unwrap();
    let at_limit = state.pane_layout.clone();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.message.contains("resize limit"), "{}", state.message);
    assert_eq!(state.pane_layout, at_limit);
}

#[test]
fn return_to_writing_focuses_editor_by_registered_pane_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_states.get_mut(1).unwrap().pane_id = 17;
    state.pane_states.focus(17).unwrap();

    let mut layout = pane_layout::PaneLayout::default();
    let outline_layout_id = layout
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            state.pane_bounds,
            18,
            6,
        )
        .unwrap();
    layout
        .remap_panes(&[(1, 17), (outline_layout_id, 23)])
        .unwrap();
    let mut outline = PaneState::new(23);
    outline.workspace = Workspace::Outline;
    outline.source_key = "outline:project".into();
    outline.title = "Outline".into();
    state.pane_states.push(outline);
    state.pane_states.focus(23).unwrap();
    state.pane_layout = Some(layout);
    state.sync_focused_window(23);

    state.focus_editor_pane();
    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.pane_states.focused_id(), 17);
    assert!(state.focus_manual_pane(23));

    state
        .execute_legacy_palette_command("reference-return")
        .unwrap();

    assert_eq!(
        state.pane_states.focused_id(),
        17,
        "returning to writing should focus the registered editor pane"
    );
    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [17, 23]);
    assert!(state.pane_states.get(1).is_none());

    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state
        .execute_legacy_palette_command("reference-return")
        .unwrap();

    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [17, 23]);
    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(
        state.pane_states.get(17).unwrap().workspace,
        Workspace::Editor
    );
    assert!(state.pane_states.get(1).is_none());
}

#[test]
fn pane_number_one_does_not_describe_scratch_as_manuscript() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("buffer.new-scratch")
        .unwrap();
    state.focus_window_number(1).unwrap();
    assert!(state.focused_pane_is_scratch_buffer());
    assert!(!state.message.contains("manuscript"), "{}", state.message);
}

#[test]
fn pane_number_one_focuses_the_only_registered_pane_without_primary_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Stable pane text.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let pane = state.pane_states.get_mut(1).unwrap();
    pane.pane_id = 17;
    state.pane_states.focus(17).unwrap();
    state.pane_layout = None;

    state.focus_window_number(1).unwrap();

    assert_eq!(state.pane_states.focused_id(), 17);
    assert!(state.pane_states.get(1).is_none());
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), [17]);
    assert!(state.message.contains("Focused pane 1"));

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .chunks(100)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(rendered.contains("Pane 1 ·"), "{rendered}");
    assert!(!rendered.contains("Pane 7 ·"), "{rendered}");
    assert_eq!(state.pane_layout.as_ref().unwrap().number(17), Some(1));
    assert!(rendered.contains("> Stable pane text."), "{rendered}");

    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.focused_id(), 17);
    assert_eq!(reopened.pane_layout.as_ref().unwrap().number(17), Some(1));
    assert_eq!(reopened.pane_states.panes.len(), 1);
    assert_eq!(reopened.pane_states.focused_id(), 17);
    assert_eq!(reopened.pane_states.get(17).unwrap().pane_id, 17);
    assert_eq!(
        reopened.pane_states.get(17).unwrap().source_key,
        format!("scene:{scene}")
    );
    assert_eq!(reopened.pane_states.get(17).unwrap().scene_id, Some(scene));
}

#[test]
fn focus_other_pane_resolves_registered_views_without_reserved_pane_ids() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let mut layout = state.pane_layout.take().unwrap();
    layout.remap_panes(&[(1, 17), (2, 23)]).unwrap();
    let root = state.pane_states.get_mut(1).unwrap();
    root.pane_id = 17;
    root.workspace = Workspace::Editor;
    state.pane_states.focus(17).unwrap();
    state.workspace = Workspace::Editor;
    let secondary = state.pane_states.get_mut(2).unwrap();
    secondary.pane_id = 23;
    state.pane_states.focus(17).unwrap();
    state.pane_layout = Some(layout);
    state.focus_other_pane();

    assert_eq!(state.pane_states.focused_id(), 23);
    assert_eq!(state.pane_states.focused_id(), 23);
    assert_eq!(state.pane_states.get(23).unwrap().pane_id, 23);
}

#[test]
fn unavailable_buffer_focus_restores_layout_without_changing_document_or_view() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.refresh().unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let mut layout = state.pane_layout.take().unwrap();
    layout.remap_panes(&[(1, 17), (2, 23)]).unwrap();
    let retained = state.pane_states.get_mut(1).unwrap();
    retained.pane_id = 17;
    retained.cursor = (0, 3);
    retained.scroll = 4;
    retained.editor_selection = Some((0, 1));
    let unavailable = state.pane_states.get_mut(2).unwrap();
    unavailable.pane_id = 23;
    unavailable.workspace = Workspace::Editor;
    unavailable.source_key = format!("scene:{second}");
    unavailable.scene_id = Some(second);
    unavailable.content = "Stale duplicated manuscript text".into();
    state.pane_states.focus(17).unwrap();
    state.pane_layout = Some(layout);
    let source = format!("scene:{first}");
    let revision = state.editor.get_buffer(&source).unwrap().revision;
    let text = state.editor.get_buffer(&source).unwrap().join("\n");
    assert!(!state.focus_manual_pane(23));

    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.cursor, (0, 3));
    assert_eq!(state.scroll, 4);
    assert_eq!(state.editor_selection, Some((0, 1)));
    assert_eq!(state.editor.get_buffer(&source).unwrap().revision, revision);
    assert_eq!(state.editor.get_buffer(&source).unwrap().join("\n"), text);
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .is_none()
    );
    assert!(state.message.contains("open it again or recover it"));
    let unavailable = state.pane_states.get(23).unwrap();
    assert_eq!(
        pane_text_buffer(&state.editor, unavailable),
        UNAVAILABLE_DOCUMENT_BUFFER
    );
}

#[test]
fn pane_identity_is_preserved_when_reusing_remapped_temporary_view() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state.open_temporary_activity_buffer(
        "analysis",
        "analysis:first".into(),
        None,
        "Analysis".into(),
        "First analysis".into(),
    );
    state.pane_states.get_mut(2).unwrap().pane_id = 17;
    state
        .pane_layout
        .as_mut()
        .unwrap()
        .remap_panes(&[(1, 1), (2, 17)])
        .unwrap();
    state.pane_states.focus(17).unwrap();
    state.pane_states.preferred_other_pane_id = Some(17);
    state.open_pane_buffer(
        "analysis:second".into(),
        None,
        "Second analysis".into(),
        "Updated analysis".into(),
        PaneOwnership::Author,
        true,
    );

    assert_eq!(state.pane_states.panes.len(), 2);
    assert_eq!(state.focused_pane_id(), 17);
    let pane = state.pane_states.get(17).unwrap();
    assert_eq!(pane.pane_id, 17);
    assert!(state.pane_layout.as_ref().unwrap().panes().contains(&17));
    assert_eq!(pane.source_key, "analysis:second");
    assert_eq!(pane.ownership, PaneOwnership::Author);
    assert_eq!(
        state.pane_states.get(1).unwrap().source_key,
        format!("scene:{scene}")
    );
}

#[test]
fn pane_identity_recovers_a_session_with_colliding_view_ids() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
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
    let scratch = state.focused_registered_pane().unwrap().source_key.clone();
    state
        .editor
        .replace_active(vec!["Recovered working text".into()]);
    state.editor.dirty = true;
    state.cursor = (0, 4);
    state.save_session().unwrap();
    let mut snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    snapshot["pane_view_states"][1]["pane_id"] = serde_json::json!(1);
    snapshot["focused_pane_id"] = serde_json::json!(1);
    // Model a pre-migration session whose nested layout focus still
    // identifies the second view even though its duplicated pane ID is
    // ambiguous in the newer top-level field.
    snapshot["pane_view_states"][0]["layout_id"] = serde_json::json!(1);
    snapshot["pane_view_states"][1]["layout_id"] = serde_json::json!(2);
    snapshot["pane_layout"]["focused"] = serde_json::json!(2);
    snapshot.as_object_mut().unwrap().remove("next_pane_id");
    fs::write(state.session_path(), serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );

    reopened.restore_session().unwrap();

    assert_eq!(reopened.pane_states.panes.len(), 2);
    assert_ne!(
        reopened.pane_states.get(1).unwrap().pane_id,
        reopened.pane_states.get(2).unwrap().pane_id
    );
    assert_eq!(
        reopened.focused_registered_pane().unwrap().source_key,
        scratch
    );
    assert_eq!(reopened.cursor, (0, 4));
    let buffer = reopened.editor.get_buffer(&scratch).unwrap();
    assert_eq!(buffer.join("\n"), "Recovered working text");
    assert!(buffer.dirty);
    assert_eq!(
        reopened.pane_states.get(1).unwrap().source_key,
        format!("scene:{scene}")
    );
    assert!(
        reopened
            .message
            .contains("conflicting pane records were repaired")
    );
}

#[test]
fn pane_focus_does_not_require_available_session_storage() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Retained manuscript.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 3);
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let scratch = state.pane_states.get(2).unwrap().source_key.clone();
    fs::remove_file(state.session_path()).unwrap();
    fs::create_dir(state.session_path()).unwrap();

    state.focus_window_next(false).unwrap();
    assert_eq!(state.pane_states.focused_id(), 2);
    state.focus_window_number(1).unwrap();

    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.cursor, (0, 3));
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.pane_states.get(2).unwrap().source_key, scratch);
    assert!(state.session_path().is_dir());
    assert_eq!(
        state.focused_registered_buffer_text().unwrap(),
        "Retained manuscript."
    );
}

#[test]
fn legacy_reference_views_promote_to_layout_by_stable_pane_identity() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout = None;
    let root = state.pane_states.get_mut(1).unwrap();
    root.pane_id = 17;

    let mut outline = PaneState::new(23);
    outline.workspace = Workspace::Outline;
    outline.source_key = "outline:project".into();
    outline.title = "Outline".into();
    state.pane_states.push(outline);
    state.pane_states.focus(23).unwrap();

    state.ensure_manual_pane_layout().unwrap();

    let layout = state.pane_layout.as_ref().unwrap();
    assert_eq!(layout.panes(), [17, 23]);
    assert_eq!(state.pane_states.focused_id(), 23);
    assert_eq!(state.pane_states.focused_id(), 23);
    assert_eq!(state.pane_states.get(17).unwrap().pane_id, 17);
    assert_eq!(state.pane_states.get(23).unwrap().pane_id, 23);
}

#[test]
fn narrow_editor_bootstrap_uses_common_layout_and_restores_panes_on_resize() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "**Retained prose**")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(30, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().pane_count(), 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('g'), KeyModifiers::CONTROL),
    )
    .unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let layout = state
        .pane_layout
        .clone()
        .expect("narrow startup must have a layout");
    assert_eq!(layout.pane_count(), 2);
    assert_eq!(
        layout
            .rectangles(state.pane_states.focused_id(), state.pane_bounds, 18, 6)
            .len(),
        1
    );
    assert!(!state.message.contains("Could not restore"));
    let tree = layout.root().clone();
    for number in [2, 1, 2, 1] {
        state.focus_window_number(number).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        assert_eq!(state.pane_layout.as_ref().unwrap().root(), &tree);
        assert_eq!(
            state.pane_layout.as_ref().unwrap().rectangles(
                state.pane_states.focused_id(),
                state.pane_bounds,
                18,
                6
            ),
            [(state.pane_states.focused_id(), state.pane_bounds)]
        );
    }
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(180, 50)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let layout = state.pane_layout.as_ref().unwrap();
    assert_eq!(layout.root(), &tree);
    assert_eq!(
        layout
            .rectangles(state.pane_states.focused_id(), state.pane_bounds, 18, 6)
            .len(),
        2
    );
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Pane 1"));
    assert!(screen.contains("Pane 2"));
    assert!(screen.contains("Retained prose"));
    assert!(!screen.contains("**Retained prose**"));
    assert_eq!(
        state.focused_registered_buffer().unwrap().join("\n"),
        "**Retained prose**"
    );
}

#[test]
fn linked_scene_metadata_pane_is_metadata_only_interactive_and_follows_scene() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let mut first_metadata = app.get_scene(first).unwrap().scene;
    first_metadata.synopsis = "The author begins beside the water.".into();
    app.update_scene_metadata(&first_metadata).unwrap();
    let mut metadata = app.get_scene(second).unwrap().scene;
    metadata.synopsis = "A visitor reaches the harbour.".into();
    app.update_scene_metadata(&metadata).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.refresh().unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let character_pane_id = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(character_pane_id));
    state
        .switch_view_in_focused_window(Workspace::Characters)
        .unwrap();
    let character = state.app.create_character("Mara Venn").unwrap();
    state.refresh().unwrap();
    assert!(state.pane_states.get(character_pane_id).unwrap().workspace == Workspace::Characters);

    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let metadata_pane_id = *state.pane_layout.as_ref().unwrap().panes().last().unwrap();
    assert!(state.focus_manual_pane(metadata_pane_id));
    state
        .dispatch_registered_command_id("view.reference-scene-metadata")
        .unwrap();

    let pane = state.pane_states.get(metadata_pane_id).unwrap();
    assert!(is_scene_metadata_pane(pane));
    assert_eq!(pane.workspace, Workspace::Outline);
    assert_eq!(pane.scene_id, Some(first));
    assert_eq!(state.workspace, Workspace::Outline);
    let rows = outline_rows(&state);
    assert_eq!(rows[pane.selected], OutlineRow::Scene(first));

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .chunks(160)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(rendered.contains("Pane 3 · Scene Metadata"), "{rendered}");
    assert!(rendered.contains("Synopsis:"), "{rendered}");
    assert!(
        rendered.contains("The author begins beside the water."),
        "{rendered}"
    );
    assert!(!rendered.contains("Outline · Scene Metadata"), "{rendered}");

    // F4 must replace the focused metadata-only view with its linked
    // manuscript document rather than merely changing global workspace.
    assert!(state.focus_manual_pane(metadata_pane_id));
    handle(&mut state, KeyEvent::new(KeyCode::F(4), KeyModifiers::NONE)).unwrap();
    let pane = state.pane_states.get(metadata_pane_id).unwrap();
    assert_eq!(pane.workspace, Workspace::Editor);
    assert_eq!(pane.source_key, format!("scene:{first}"));
    assert_eq!(state.focused_scene_id(), Some(first));
    state
        .dispatch_registered_command_id("view.reference-scene-metadata")
        .unwrap();

    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert!(
        state
            .pane_states
            .get(metadata_pane_id)
            .unwrap()
            .outline_detail_focused
    );
    let field_count =
        outline_detail_field_count(&state, state.pane_states.get(metadata_pane_id).unwrap());
    let initial_field = state
        .pane_states
        .get(metadata_pane_id)
        .unwrap()
        .outline_detail_field;
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state
            .pane_states
            .get(metadata_pane_id)
            .unwrap()
            .outline_detail_field,
        (initial_field + 1) % field_count
    );

    assert!(state.focus_manual_pane(character_pane_id));
    assert_eq!(state.workspace, Workspace::Characters);
    assert!(state.app.get_character(character).is_ok());

    assert!(state.focus_manual_pane(1));
    for character in "Draft retained across pane switches.".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    let manuscript_cursor = state.cursor;
    assert!(state.focus_manual_pane(metadata_pane_id));
    assert!(state.focus_manual_pane(1));
    assert_eq!(state.cursor, manuscript_cursor);
    assert!(
        state
            .editor
            .join("\n")
            .contains("Draft retained across pane switches.")
    );
    state.save().unwrap();
    state.open_scene(second).unwrap();
    state.refresh_following_scene_cards().unwrap();
    assert_eq!(
        state.pane_states.get(metadata_pane_id).unwrap().scene_id,
        Some(second)
    );
    assert!(state.focus_manual_pane(character_pane_id));
    state.open_scene(first).unwrap();
    assert_eq!(
        state.pane_states.get(metadata_pane_id).unwrap().scene_id,
        Some(first),
        "opening a different scene in another editor pane updates linked metadata"
    );
    assert!(state.focus_manual_pane(1));
    assert_eq!(
        state.pane_states.get(metadata_pane_id).unwrap().scene_id,
        Some(second),
        "focusing the designated manuscript pane restores its scene in the inspector"
    );
    assert_eq!(
        state
            .pane_states
            .get(metadata_pane_id)
            .unwrap()
            .selection_key,
        Some(format!("scene:{second}"))
    );
    state.save_session().unwrap();
    let project_path = directory.path().join("Book");
    drop(state);
    let mut reopened = AppState::new(
        WriterApp::open_project(&project_path).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert!(
        reopened
            .app
            .load_scene_text(first)
            .unwrap()
            .0
            .contains("Draft retained across pane switches.")
    );
    assert!(
        reopened
            .pane_states
            .panes
            .iter()
            .any(|pane| pane.source_key == "workspace:scene-metadata-linked")
    );
}

#[test]
fn focused_scene_reference_can_become_an_editable_scene_pane() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "Second scene prose.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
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
    let pane_id = state.focused_registered_pane().unwrap().pane_id;
    {
        let pane = state.focused_registered_pane_mut().unwrap();
        pane.source_key = format!("scene:{second}");
        pane.scene_id = Some(second);
        pane.title = "Scene Two".into();
        pane.content = "Second scene prose.".into();
        pane.shared_scene = false;
    }

    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();

    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(second));
    assert!(state.pane_states.focused_id() != 1);
    assert!(state.focused_pane_shares_open_scene());
    assert_eq!(state.editor.join("\n"), "Second scene prose.");
    assert_eq!(state.pane_states.focused_id(), pane_id);
}

#[test]
fn split_editor_panes_restore_distinct_scene_documents_and_cursors() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "First scene prose.")
        .unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "Second scene prose.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.cursor = (0, 6);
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
    let second_pane = state.focused_registered_pane().unwrap().pane_id;
    {
        let pane = state.focused_registered_pane_mut().unwrap();
        pane.source_key = format!("scene:{second}");
        pane.scene_id = Some(second);
        pane.title = "Scene Two".into();
        pane.content = "Second scene prose.".into();
        pane.shared_scene = false;
    }
    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();
    state.push_undo();
    state.editor[0].push_str(" Edited.");
    state.cursor = (0, grapheme_count(&state.editor[0]));
    state.editor.dirty = true;

    state.focus_manual_pane(1);
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.cursor, (0, 6));
    assert_eq!(state.editor.join("\n"), "First scene prose.");
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "Second scene prose.",
        "switching focus must not implicitly write a manuscript buffer"
    );

    state.focus_manual_pane(second_pane);
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.editor.join("\n"), "Second scene prose. Edited.");
    assert_eq!(state.pane_states.focused_id(), second_pane);
    state.save_all_dirty_buffers().unwrap();
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "Second scene prose. Edited."
    );
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "Second scene prose.");
    state.redo_edit();
    assert_eq!(state.editor.join("\n"), "Second scene prose. Edited.");
    // Keep the second pane inactive while inspecting rendered text: the
    // focused editor deliberately draws its caret over the cursor cell.
    state.focus_manual_pane(1);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("First scene prose."), "{rendered}");
    assert!(
        rendered.contains("Second scene prose. Edited."),
        "{rendered}"
    );
    state.focus_manual_pane(second_pane);
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(directory.path().join("Book")).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.get(1).unwrap().scene_id, Some(first));
    assert_eq!(reopened.focused_scene_id(), Some(second));
    assert!(reopened.pane_states.focused_id() != 1);
    assert_eq!(reopened.pane_states.focused_id(), second_pane);
}

#[test]
fn reading_panes_restore_independent_document_and_navigation_state() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let first_source = directory.path().join("first-reference.txt");
    let second_source = directory.path().join("second-reference.txt");
    fs::write(&first_source, "First reference.\nA second paragraph.").unwrap();
    fs::write(&second_source, "Second reference.\nAnother paragraph.").unwrap();
    let first_text = story_reading::import_reference(&first_source).unwrap();
    let second_text = story_reading::import_reference(&second_source).unwrap();
    let first_id = app
        .import_reading_document(&first_text, "first-reference.txt")
        .unwrap();
    let second_id = app
        .import_reading_document(&second_text, "second-reference.txt")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let pane_ids = state
        .pane_states
        .panes
        .iter()
        .map(|pane| pane.pane_id)
        .collect::<Vec<_>>();
    assert_eq!(pane_ids.len(), 3);
    let first_offset = first_text.extracted_text.find("second paragraph").unwrap() as u64;
    let second_offset = second_text.extracted_text.find("Another").unwrap() as u64;
    for (pane_id, document, offset, focus, selection, removed) in [
        (pane_ids[0], first_id, first_offset, true, Some(3), false),
        (pane_ids[1], second_id, second_offset, false, Some(8), true),
        (pane_ids[2], first_id, 0, true, None, false),
    ] {
        let pane = state.pane_states.get_mut(pane_id).unwrap();
        pane.workspace = Workspace::Reading;
        pane.source_key = "workspace:Reading".into();
        pane.title = "Reference Library".into();
        pane.reading_document = Some(document);
        pane.reading_offset = offset;
        pane.reading_focus = focus;
        pane.reading_selection_start = selection;
        pane.reading_removed_list = removed;
        let text = if document == first_id {
            first_text.extracted_text.clone()
        } else {
            second_text.extracted_text.clone()
        };
        state.editor.seed_loaded_buffer(
            reading_buffer_key(Some(document), pane_id),
            text.split('\n').map(str::to_owned).collect(),
        );
    }
    state.focus_manual_pane(pane_ids[1]);
    let layout = state.pane_layout.clone().unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    terminal
        .draw(|frame| {
            let area = Rect::new(0, 0, 80, 30);
            draw_registered_inactive_pane(frame, &mut state, pane_ids[0], area, &layout);
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Reference Library"), "{rendered}");
    assert!(rendered.contains("First reference."), "{rendered}");
    assert!(
        !rendered.contains("Second reference."),
        "inactive reference content must follow this pane's reading-document identity: {rendered}"
    );
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    let first = reopened.pane_states.get(pane_ids[0]).unwrap();
    assert_eq!(first.reading_document, Some(first_id));
    assert_eq!(first.reading_offset, first_offset);
    assert!(first.reading_focus);
    assert_eq!(first.reading_selection_start, Some(3));
    assert!(!first.reading_removed_list);
    assert_eq!(
        reopened
            .editor
            .get_buffer(&reading_buffer_key(Some(first_id), pane_ids[0]))
            .unwrap()
            .join("\n"),
        first_text.extracted_text
    );

    let second = reopened.pane_states.get(pane_ids[1]).unwrap();
    assert_eq!(second.reading_document, Some(second_id));
    assert_eq!(second.reading_offset, second_offset);
    assert!(!second.reading_focus);
    assert_eq!(second.reading_selection_start, Some(8));
    assert!(second.reading_removed_list);
    assert_eq!(
        reopened
            .editor
            .get_buffer(&reading_buffer_key(Some(second_id), pane_ids[1]))
            .unwrap()
            .join("\n"),
        second_text.extracted_text
    );
    assert_eq!(reopened.pane_states.focused_id(), pane_ids[1]);
    let first_shared = reopened
        .editor
        .get_buffer(&reading_buffer_key(Some(first_id), pane_ids[0]))
        .unwrap();
    let third_shared = reopened
        .editor
        .get_buffer(&reading_buffer_key(Some(first_id), pane_ids[2]))
        .unwrap();
    assert!(std::ptr::eq(first_shared, third_shared));
    assert_eq!(
        reopened
            .pane_states
            .get(pane_ids[2])
            .unwrap()
            .reading_offset,
        0
    );

    // Older session snapshots kept a single Reading Library context at
    // the top level, even when they already had per-pane workspace state.
    // Restore that context into the focused pane during migration.
    let session_path = reopened.session_path();
    let mut legacy: serde_json::Value =
        serde_json::from_slice(&fs::read(&session_path).unwrap()).unwrap();
    legacy["reading_document"] = serde_json::json!(first_id.to_string());
    legacy["reading_offset"] = serde_json::json!(first_offset);
    for pane in legacy["pane_view_states"].as_array_mut().unwrap() {
        pane["reading_document"] = serde_json::Value::Null;
    }
    fs::write(&session_path, serde_json::to_vec_pretty(&legacy).unwrap()).unwrap();
    let mut migrated = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    migrated.restore_session().unwrap();
    let focused = migrated
        .pane_states
        .get(migrated.pane_states.focused_id())
        .unwrap();
    assert_eq!(focused.reading_document, Some(first_id));
    assert_eq!(focused.reading_offset, first_offset);
    assert_eq!(
        migrated
            .editor
            .get_buffer(&reading_buffer_key(Some(first_id), focused.pane_id))
            .unwrap()
            .join("\n"),
        first_text.extracted_text
    );
}

#[test]
fn inactive_research_pane_renders_its_project_items() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.create_research_item("Survey map", "coastal map", "text", None, None)
        .unwrap();
    app.create_research_item("Tide records", "tide notes", "text", None, None)
        .unwrap();
    app.create_issue("Check the coastal map").unwrap();
    app.create_issue("Verify tide records").unwrap();
    app.create_character("Ilyra Sen").unwrap();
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
    let layout = state.pane_layout.clone().unwrap();
    let research_pane = layout.panes()[0];
    let editor_pane = layout.panes()[1];
    {
        let pane = state.pane_states.get_mut(research_pane).unwrap();
        pane.workspace = Workspace::Research;
        pane.source_key = workspace_source_key(Workspace::Research);
        pane.selected = 1;
    }
    assert!(state.focus_manual_pane(editor_pane));

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    terminal
        .draw(|frame| {
            draw_registered_inactive_pane(
                frame,
                &mut state,
                research_pane,
                Rect::new(0, 0, 58, 30),
                &layout,
            );
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Research"), "{rendered}");
    assert!(rendered.contains("Survey map"), "{rendered}");
    assert!(rendered.contains("Tide records"), "{rendered}");
    assert!(!rendered.contains("Research view"), "{rendered}");
    let tide_row = rendered.find("Tide records").unwrap();
    assert_eq!(rendered[..tide_row].matches('▸').count(), 1, "{rendered}");

    let pane = state.pane_states.get_mut(research_pane).unwrap();
    pane.workspace = Workspace::Issues;
    pane.source_key = workspace_source_key(Workspace::Issues);
    terminal
        .draw(|frame| {
            draw_registered_inactive_pane(
                frame,
                &mut state,
                research_pane,
                Rect::new(0, 0, 58, 30),
                &layout,
            );
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Issues"), "{rendered}");
    assert!(rendered.contains("Check the coastal map"), "{rendered}");
    assert!(rendered.contains("Verify tide records"), "{rendered}");
    // Issues are rendered newest first. The pane's selection index is
    // intentionally still 1 from the preceding Research workspace, so it
    // selects the second visible issue (Check the coastal map).
    let selected_issue = rendered.find("Check the coastal map").unwrap();
    assert_eq!(
        rendered[..selected_issue].matches('▸').count(),
        1,
        "{rendered}"
    );

    let pane = state.pane_states.get_mut(research_pane).unwrap();
    pane.workspace = Workspace::StoryBible;
    pane.source_key = workspace_source_key(Workspace::StoryBible);
    terminal
        .draw(|frame| {
            draw_registered_inactive_pane(
                frame,
                &mut state,
                research_pane,
                Rect::new(0, 0, 58, 30),
                &layout,
            );
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Story Bible"), "{rendered}");
    assert!(rendered.contains("Character · Ilyra Sen"), "{rendered}");
}

#[test]
fn inactive_registered_workspaces_render_pane_owned_project_views() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening scene", 0).unwrap();
    app.create_snapshot(scene, "Before revisions").unwrap();
    let assembly = app.create_assembly("Editorial reading order").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let board = app.create_planning_board("Act One board").unwrap();
    app.add_planning_board_item(board, "scene", &scene.to_string(), 1.0, 2.0, "Opening beat")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let layout = state.pane_layout.clone().unwrap();
    let view_pane = layout.panes()[0];
    let editor_pane = layout.panes()[1];
    {
        let pane = state.pane_states.get_mut(view_pane).unwrap();
        pane.planning_board_id = Some(board);
        pane.revision_index = 0;
    }
    state.refresh().unwrap();
    assert!(state.focus_manual_pane(editor_pane));

    let cases = [
        (Workspace::Dashboard, "Novel", "Dashboard view"),
        (Workspace::PlotGrid, "Opening scene", "Plot Grid view"),
        (
            Workspace::Timeline,
            "Chronology is disabled",
            "Timeline view",
        ),
        (
            Workspace::Revisions,
            "Before revisions",
            "Revision History view",
        ),
        (
            Workspace::Assemblies,
            "Editorial reading order",
            "Manuscript Assembly view",
        ),
        (
            Workspace::PlanningBoards,
            "Opening beat",
            "Planning Boards view",
        ),
    ];
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    for (workspace, expected_content, placeholder) in cases {
        let pane = state.pane_states.get_mut(view_pane).unwrap();
        pane.workspace = workspace;
        pane.source_key = workspace_source_key(workspace);
        terminal
            .draw(|frame| {
                draw_registered_inactive_pane(
                    frame,
                    &mut state,
                    view_pane,
                    Rect::new(0, 0, 110, 40),
                    &layout,
                );
            })
            .unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(
            rendered.contains(expected_content),
            "{workspace:?}: {rendered}"
        );
        assert!(!rendered.contains(placeholder), "{workspace:?}: {rendered}");
    }
    assert_eq!(state.workspace, Workspace::Editor);
}

#[test]
fn inactive_revision_pane_keeps_its_selected_snapshot_and_difference_visible() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original passage stays visible.")
        .unwrap();
    let snapshot = app.create_snapshot(scene, "Original draft").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Revised passage stays visible.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let layout = state.pane_layout.clone().unwrap();
    let revision_pane = layout.panes()[0];
    let editor_pane = layout.panes()[1];
    {
        let pane = state.pane_states.get_mut(revision_pane).unwrap();
        pane.workspace = Workspace::Revisions;
        pane.source_key = workspace_source_key(Workspace::Revisions);
        pane.revision_diff = Some(snapshot);
        pane.revision_scene = Some(scene);
        pane.revision_index = 0;
    }
    state.refresh().unwrap();
    assert!(state.focus_manual_pane(editor_pane));

    let rows = revision_items(&state)
        .into_iter()
        .map(|(_, snapshot)| snapshot.label)
        .collect::<Vec<_>>();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(140, 40)).unwrap();
    terminal
        .draw(|frame| {
            draw_inactive_revision_pane(
                frame,
                &state,
                state.pane_states.get(revision_pane).unwrap(),
                Rect::new(0, 0, 70, 30),
                1,
                &rows,
            );
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Original draft"), "{rendered}");
    assert!(
        rendered.contains("Original passage stays visible."),
        "{rendered}"
    );
    assert!(
        rendered.contains("Revised passage stays visible."),
        "{rendered}"
    );
    assert_eq!(state.workspace, Workspace::Editor);
}

#[test]
fn splitting_a_registered_pane_preserves_its_identity_and_view_state() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "First paragraph.\nSecond paragraph.\nThird paragraph.",
    )
    .unwrap();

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
    state.pane_states.get_mut(2).unwrap().pane_id = 17;
    state
        .pane_layout
        .as_mut()
        .unwrap()
        .remap_panes(&[(1, 1), (2, 17)])
        .unwrap();
    assert!(state.focus_manual_pane(17));
    state.open_scene(scene).unwrap();
    state.cursor = (1, 4);
    state.scroll = 1;
    state.editor_selection = Some((1, 2));
    state.narrowed_passage = Some((17, 24));

    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();

    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.pane_states.focused_id(), 17);
    let focused = state.pane_states.get(17).unwrap();
    assert_eq!(focused.source_key, format!("scene:{scene}"));
    assert_eq!(focused.cursor, (1, 4));
    assert_eq!(focused.scroll, 1);
    assert_eq!(focused.editor_selection, Some((1, 2)));
    assert_eq!(focused.narrowed_passage, Some((17, 24)));
    let scratch = state
        .pane_states
        .panes
        .iter()
        .find(|pane| pane.source_key.starts_with("scratch-buffer:"))
        .unwrap();
    assert_ne!(scratch.pane_id, state.pane_states.focused_id());
    assert!(
        state
            .pane_layout
            .as_ref()
            .unwrap()
            .panes()
            .contains(&scratch.pane_id)
    );
    assert_eq!(
        state.pane_states.get(scratch.pane_id).unwrap().pane_id,
        scratch.pane_id
    );
    assert!(scratch.source_key.starts_with("scratch-buffer:"));
    assert!(
        state.pane_states.panes.iter().all(|pane| {
            pane.pane_id == scratch.pane_id || pane.source_key != scratch.source_key
        })
    );
    let scratch_buffer = state.editor.get_buffer(&scratch.source_key).unwrap();
    assert_eq!(scratch_buffer.as_slice(), [""]);
    assert!(!scratch_buffer.dirty);
    assert_eq!(
        state.pane_states.get(1).unwrap().source_key,
        format!("scene:{scene}")
    );
}

#[test]
fn pane_focus_does_not_write_and_conflicts_keep_the_document_buffer_dirty() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "First scene.")
        .unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "Second scene.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    let second_pane = state.focused_registered_pane().unwrap().pane_id;
    {
        let pane = state.focused_registered_pane_mut().unwrap();
        pane.source_key = format!("scene:{second}");
        pane.scene_id = Some(second);
        pane.title = "Scene Two".into();
        pane.content = "Second scene.".into();
        pane.shared_scene = false;
    }
    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();
    state.editor[0].push_str(" Unsaved edit.");
    state.editor.dirty = true;
    let (_, hash) = state.app.load_scene_text(second).unwrap();
    state
        .app
        .save_scene_text(second, Some(&hash), "External edit.")
        .unwrap();

    assert!(state.focus_manual_pane(1));
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "External edit.",
        "focus changes must not write over external changes"
    );
    assert!(state.focus_manual_pane(second_pane));
    assert_eq!(state.focused_scene_id(), Some(second));
    assert!(state.editor.dirty);
    assert!(state.editor.join("\n").contains("Unsaved edit."));
    assert!(state.save_all_dirty_buffers().is_err());
    assert!(state.editor.dirty);
}

#[test]
fn render_context_tracks_focused_pane_identity_not_secondary_position() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();

    let first_pane = state.focused_pane_id();
    let first_context = render_context_key(&state);
    assert_eq!(first_context.focused_pane_id, first_pane);
    assert_eq!(first_context.pane_count, 2);

    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    let second_context = render_context_key(&state);
    assert_eq!(second_context.focused_pane_id, second_pane);
    assert_eq!(second_context.pane_count, 2);
    assert_ne!(first_context, second_context);
}

#[test]
fn scene_navigation_and_view_switches_keep_unsaved_buffers_independent() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    let first_buffer_id = format!("scene:{first}");
    let first_buffer = state.editor.get_buffer_mut(&first_buffer_id).unwrap();
    first_buffer.replace_lines(vec!["Unsaved first scene".into()]);
    first_buffer.dirty = true;

    state.scene_open_picker = Some(SceneOpenPicker {
        scenes: vec![(first, "First".into()), (second, "Second".into())],
        selected: 1,
    });
    state.finish_scene_open_picker().unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "");
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);

    let second_buffer_id = format!("scene:{second}");
    let second_buffer = state.editor.get_buffer_mut(&second_buffer_id).unwrap();
    second_buffer.replace_lines(vec!["Unsaved second scene".into()]);
    second_buffer.dirty = true;
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    assert!(state.editor.get_buffer(&second_buffer_id).unwrap().dirty);
    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(
        state.editor.get_buffer(&second_buffer_id).unwrap().lines(),
        ["Unsaved second scene"]
    );
    assert!(state.editor.get_buffer(&second_buffer_id).unwrap().dirty);

    state.open_scene(first).unwrap();
    assert_eq!(state.editor.join("\n"), "Unsaved first scene");
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);
}

#[test]
fn switch_view_search_reuses_the_focused_window_and_restores_its_source() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 120,
        height: 40,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));

    let view_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    state.open_menu_category(view_menu);
    let switch_view = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "window.switch-view")
        .expect("View menu exposes Switch View");
    state.menu.as_mut().unwrap().selected = switch_view;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.pane_states.focused_id(), 2);
    let palette = state.command_palette.as_mut().unwrap();
    assert!(palette.view_only);
    palette.query = "reference-timeline".into();
    let candidates = scoped_palette_candidates(palette);
    let timeline_index = candidates
        .iter()
        .position(|command| command.id == "view.reference-timeline")
        .expect("the timeline reference is searchable");
    state.command_palette.as_mut().unwrap().selected = timeline_index;
    handle_command_palette_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), 2);
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), vec![1, 2]);
    assert_eq!(state.pane_states.additional().len(), 1);
    assert_eq!(state.pane_states.additional()[0].pane_id, 2);
    assert_eq!(
        state.pane_states.additional()[0].source_key,
        "workspace:Timeline"
    );
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_layout, state.pane_layout);
    assert_eq!(reopened.pane_states.additional().len(), 1);
    assert_eq!(
        reopened.pane_states.additional()[0].source_key,
        "workspace:Timeline"
    );
}

#[test]
fn refocusing_a_cached_document_uses_the_focused_panes_identity() {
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
    // Opening content follows the registered focused pane, independent of
    // the legacy "selected additional pane" slot.
    state.pane_states.preferred_other_pane_id = None;
    assert!(state.focus_manual_pane(second_pane));
    state.pane_states.preferred_other_pane_id = None;
    state.open_scene(second).unwrap();

    assert_eq!(state.pane_states.preferred_other_pane_id, None);
    assert!(state.focus_manual_pane(1));
    assert_eq!(state.focused_scene_id(), Some(first));
    assert!(state.focused_pane_shares_open_scene());
    assert!(state.focus_manual_pane(second_pane));
    assert_eq!(state.focused_scene_id(), Some(second));
    assert!(state.focused_pane_shares_open_scene());
    assert_eq!(
        state.pane_buffer_identity(second_pane),
        Some(format!("scene:{second}").as_str())
    );
    assert_eq!(state.editor.active_id(), format!("scene:{second}"));

    assert!(state.focus_manual_pane(1));
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.editor.active_id(), format!("scene:{first}"));
}

#[test]
fn non_scene_editor_buffer_does_not_fall_back_to_an_unrelated_scene() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    state.open_pane_buffer(
        "scratch-buffer:notes".into(),
        None,
        "Notes".into(),
        "Scratch text".into(),
        PaneOwnership::Author,
        true,
    );

    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), None);
    assert_eq!(state.active_scene(), None);
}

#[test]
fn non_manuscript_pane_uses_explicit_scene_context_not_its_row_index() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    let pane_id = state.focused_pane_id();
    let second_index = state.scenes.iter().position(|row| row.0 == second).unwrap();
    let pane = state.pane_states.get_mut(pane_id).unwrap();
    pane.workspace = Workspace::Research;
    pane.source_key = "workspace:Research".into();
    pane.scene_id = Some(first);
    pane.selected = second_index;

    assert_eq!(state.active_scene(), Some(first));

    state.pane_states.get_mut(pane_id).unwrap().scene_id = None;
    assert_eq!(state.active_scene(), None);
}

#[test]
fn focus_editor_pane_prefers_the_registered_focused_view_over_active_facade() {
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
    let first_pane = state.pane_layout.as_ref().unwrap().panes()[0];
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    assert!(state.focus_manual_pane(first_pane));
    state.editor.activate(format!("scene:{second}"));

    state.focus_editor_pane();

    assert_eq!(state.focused_pane_id(), first_pane);
    assert_eq!(state.focused_scene_id(), Some(first));
}

#[test]
fn stale_focused_pane_recovery_discards_the_ambiguous_editing_event() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "First document")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Second document")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    state.cursor = (0, 0);
    state.pane_states.set_invalid_focus_for_test(u64::MAX);

    // The normal renderer repairs stale focus before the next terminal
    // event arrives. That recovery must leave a one-key guard so the
    // following physical character cannot be redirected into pane 1.
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(state.pane_states.focused_id(), 1);
    assert_ne!(state.pane_states.focused_id(), second_pane);
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{first}"))
            .unwrap()
            .lines(),
        ["First document"],
        "the event that discovers stale focus must not edit the fallback document"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{second}"))
            .unwrap()
            .lines(),
        ["Second document"],
        "the formerly focused document must remain unchanged"
    );
    assert!(state.message.contains("focus was recovered"));
}

#[test]
fn backup_failure_override_precedes_stale_focus_key_guard() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_states.set_invalid_focus_for_test(u64::MAX);
    state.repair_focused_pane_identity();
    assert_eq!(state.pane_states.focused_id(), 1);
    assert!(state.message.contains("focus was recovered"));

    state.mode = Some('b');
    state.prompt = "Retry Backup (r) · Close Anyway (x) · Cancel Close (Esc)".into();
    let should_quit = handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();

    assert!(!should_quit, "project close is a transition, not app quit");
    assert_eq!(state.mode, None);
    assert!(state.prompt.is_empty());
    assert!(state.abandon_unsaved_project_changes);
    assert!(!state.pane_states.take_repaired_focus_key_guard());
    assert!(
        state
            .message
            .contains("Closing project without a verified backup")
    );
}

#[test]
fn reference_actions_follow_pane_content_not_original_pane_position() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let panes = state.pane_layout.as_ref().unwrap().panes();
    assert!(state.focus_manual_pane(panes[1]));
    state.open_scene(scene).unwrap();
    assert!(state.focus_manual_pane(panes[0]));
    state.open_pane_buffer(
        "outline:test".into(),
        None,
        "Outline".into(),
        "Reference".into(),
        PaneOwnership::Author,
        true,
    );
    assert_eq!(state.focused_pane_id(), panes[0]);
    assert_eq!(
        state.focused_registered_pane().unwrap().source_key,
        "outline:test"
    );

    state.open_menu_category(VIEW_MENU_INDEX);
    let entries = state.menu_visible_entries();
    assert!(entries.iter().any(|entry| entry.id == "view.pin-reference"));
    let return_index = entries
        .iter()
        .position(|entry| entry.id == "window.return-to-writing")
        .unwrap();
    state.menu.as_mut().unwrap().selected = return_index;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.focused_pane_id(), panes[1]);
    assert_eq!(state.focused_scene_id(), Some(scene));

    state.open_menu_category(VIEW_MENU_INDEX);
    assert!(
        !state
            .menu_visible_entries()
            .iter()
            .any(|entry| matches!(entry.id, "view.pin-reference" | "window.return-to-writing"))
    );
}

#[test]
fn focus_transitions_leave_both_cached_panes_view_state_untouched() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(
            scene,
            Some(&hash),
            "First long line\nSecond long line\nThird long line",
        )
        .unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let second_pane = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();

    let first_view = state.pane_states.get_mut(1).unwrap();
    first_view.cursor = (0, 3);
    first_view.scroll = 7;
    first_view.editor_selection = Some((1, 4));
    first_view.narrowed_passage = Some((2, 9));
    first_view.extra_cursors = vec![(0, 1), (0, 5)];
    let second_view = state.pane_states.get_mut(second_pane).unwrap();
    second_view.cursor = (0, 8);
    second_view.scroll = 11;
    second_view.editor_selection = Some((2, 6));
    second_view.narrowed_passage = Some((3, 12));
    second_view.extra_cursors = vec![(0, 2), (0, 7)];

    assert!(state.focus_manual_pane(1));
    let first_view = state.pane_states.get(1).unwrap();
    assert_eq!(first_view.cursor, (0, 3));
    assert_eq!(first_view.scroll, 7);
    assert_eq!(first_view.editor_selection, Some((1, 4)));
    assert_eq!(first_view.narrowed_passage, Some((2, 9)));
    assert_eq!(first_view.extra_cursors, [(0, 1), (0, 5)]);
    let second_view = state.pane_states.get(second_pane).unwrap();
    assert_eq!(second_view.cursor, (0, 8));
    assert_eq!(second_view.scroll, 11);
    assert_eq!(second_view.editor_selection, Some((2, 6)));
    assert_eq!(second_view.narrowed_passage, Some((3, 12)));
    assert_eq!(second_view.extra_cursors, [(0, 2), (0, 7)]);

    assert!(state.focus_manual_pane(second_pane));
    assert_eq!(state.pane_states.get(1).unwrap().cursor, (0, 3));
    assert_eq!(state.pane_states.get(second_pane).unwrap().cursor, (0, 8));
    assert_eq!(state.pane_states.get(second_pane).unwrap().scroll, 11);
}

#[test]
fn focused_dirty_state_uses_registered_pane_buffer_not_legacy_active_identity() {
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

    state.editor.activate(format!("scene:{second}"));
    state.editor.dirty = true;
    state.editor.activate(format!("scene:{first}"));
    state.editor.dirty = false;
    assert!(
        state.focused_pane_buffer_is_dirty(),
        "the focused document remains dirty when the active-buffer facade points elsewhere"
    );

    state
        .editor
        .mark_saved(&format!("scene:{second}"), "saved-second".into());
    state.editor.dirty = true;
    assert!(
        !state.focused_pane_buffer_is_dirty(),
        "another pane's dirty buffer cannot make the focused document appear dirty"
    );
}

#[test]
fn tutorial_restores_target_scene_without_discarding_other_dirty_buffer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Saved lesson text.")
            .unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved tutorial edit".into()]);
    state.editor.dirty = true;

    assert!(
        state
            .restore_tutorial_context(Some("write"), Some(&second.to_string()))
            .unwrap()
    );

    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{first}"))
            .unwrap()
            .join("\n"),
        "Unsaved tutorial edit"
    );
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{first}"))
            .unwrap()
            .dirty
    );
    assert_eq!(
        state.app.load_scene_text(first).unwrap().0,
        "Saved lesson text."
    );
}

#[test]
fn editor_keeps_dirty_document_buffers_when_opening_another_scene() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let scenes = app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .map(|s| (s.scene.id, s.scene.title, s.scene.status, s.actual_words))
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
        pane_navigation: PaneNavigationState::default(),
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
    state.open_scene(second).unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.editor[0], "");
    let first_buffer = state
        .editor
        .get_buffer(&format!("scene:{first}"))
        .expect("first scene remains cached");
    assert_eq!(first_buffer[0], "A");
    assert!(first_buffer.dirty);
    state.save_all_dirty_buffers().unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "");
    assert!(!state.editor.dirty);
    state.mode = Some(':');
    state.prompt = "query-save ideas status=idea".into();
    state.command().unwrap();
    assert_eq!(state.app.list_saved_queries().unwrap()[0].name, "ideas");
    state.mode = Some(':');
    state.prompt = "query-list".into();
    state.command().unwrap();
    assert!(state.message.contains("ideas"));
    state.mode = Some(':');
    state.prompt = format!("link scene {first} scene {second} related note");
    state.command().unwrap();
    state.mode = Some(':');
    state.prompt = format!("outgoing scene {first}");
    state.command().unwrap();
    assert!(state.message.contains(&second.to_string()));
    state.mode = Some(':');
    state.prompt = format!("backlinks scene {second}");
    state.command().unwrap();
    assert!(state.message.contains(&first.to_string()));
    state.mode = Some(':');
    state.prompt = "character Mara".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Characters);
    assert_eq!(state.app.list_characters().unwrap()[0].name, "Mara");
    let character_id = state.app.list_characters().unwrap()[0].id;
    state.mode = Some(':');
    state.prompt = format!("character-link {first} {character_id} pov");
    state.command().unwrap();
    let character_matrix = character_matrix_rows(&state);
    assert!(character_matrix.iter().any(|row| row == "Mara"));
    let associations = state.app.scene_character_analytics(first).unwrap();
    assert!(
        associations
            .iter()
            .any(|(_, name, role)| { name == "Mara" && role.eq_ignore_ascii_case("pov") })
    );
    state.mode = Some(':');
    state.prompt = "location Observatory".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::StoryBible);
    assert!(workspace_items(&state)[state.selected].contains("Observatory"));
    state.mode = Some(':');
    state.prompt = "plotline Political intrigue".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::StoryBible);
    assert_eq!(
        state.app.list_plotlines().unwrap()[0].name,
        "Political intrigue"
    );
    let plot_id = state.app.list_plotlines().unwrap()[0].id;
    state.mode = Some(':');
    state.prompt = format!("plotline-link {first} {plot_id} overlap advances");
    state.command().unwrap();
    let other_character = story_core::CharacterId::new();
    let other_plotline = story_core::PlotlineId::new();
    state.mode = Some(':');
    state.prompt = format!(
        "query-save mixed character-any={character_id},{other_character} plotline-any={plot_id},{other_plotline} not-status=complete"
    );
    state.command().unwrap();
    let query = state
        .app
        .list_saved_queries()
        .unwrap()
        .into_iter()
        .find(|query| query.name == "mixed")
        .unwrap();
    assert_eq!(state.app.run_scene_query(query.id).unwrap(), vec![first]);
    let expression = story_core::QueryExpression::All(vec![
        story_core::QueryExpression::Any(vec![
            story_core::QueryExpression::Filter(story_core::SceneQueryFilter::Character(
                character_id,
            )),
            story_core::QueryExpression::Filter(story_core::SceneQueryFilter::Character(
                other_character,
            )),
        ]),
        story_core::QueryExpression::Not(Box::new(story_core::QueryExpression::Filter(
            story_core::SceneQueryFilter::Status(SceneStatus::Complete),
        ))),
    ]);
    state.mode = Some(':');
    state.prompt = format!(
        "query-expression-set {} {}",
        query.id,
        serde_json::to_string(&expression).unwrap()
    );
    state.command().unwrap();
    assert_eq!(state.app.run_scene_query(query.id).unwrap(), vec![first]);
    let grid = plot_grid_rows(&state);
    assert!(grid[0].contains("Political intrigue"));
    assert!(
        grid.iter()
            .any(|row| row.contains("First") && row.contains('●'))
    );
    state.mode = Some(':');
    state.prompt = format!("plotline-shares {first} {plot_id}=10000");
    state.command().unwrap();
    assert_eq!(
        state.app.scene_plotline_links(first).unwrap()[0].share_basis_points,
        Some(10000)
    );
    state.mode = Some(':');
    state.prompt = "issue Clarify the timeline".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Issues);
    assert_eq!(
        state.app.list_issues().unwrap()[0].title,
        "Clarify the timeline"
    );
    let issue_id = state.app.list_issues().unwrap()[0].id;
    state.mode = Some(':');
    state.prompt = format!("issue-link {first} {issue_id}");
    state.command().unwrap();
    state.mode = Some(':');
    state.prompt = format!("issue-status {issue_id} in_progress");
    state.command().unwrap();
    assert_eq!(state.app.list_issues().unwrap()[0].status, "in_progress");
    state.mode = Some(':');
    state.prompt = format!("scene-field {first} purpose | Reveal the betrayal");
    state.command().unwrap();
    assert_eq!(
        state.app.get_scene(first).unwrap().scene.purpose,
        "Reveal the betrayal"
    );
    state.mode = Some(':');
    state.prompt = "event Bridge collapses | Day 2, 09:00".into();
    state.command().unwrap();
    let event_id = story_core::EventId(
        state
            .message
            .split_whitespace()
            .last()
            .unwrap()
            .parse()
            .unwrap(),
    );
    state.mode = Some(':');
    state.prompt = format!("event-link {first} {event_id} causes");
    state.command().unwrap();
    assert_eq!(
        state.app.scene_event_links(first).unwrap(),
        vec![(event_id, "causes".into())]
    );
    state.mode = Some(':');
    state.prompt = "research City history | Founding records".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Research);
    assert_eq!(
        state.app.list_research_items().unwrap()[0].title,
        "City history"
    );
    state.mode = Some(':');
    state.prompt = "search-all founding records".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Search);
    assert_eq!(state.search_hits.len(), 1);
    assert!(workspace_items(&state)[0].contains("City history"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Research);
    assert!(state.search_hits.is_empty());
}

#[test]
fn keyboard_save_is_not_a_quit_or_workspace_command() {
    let directory = tempfile::tempdir().unwrap();
    let mut state = AppState {
        app: WriterApp::create_project(directory.path().join("N"), "N").unwrap(),
        temporary_project: false,
        project_persistence_failed: false,
        session_revision: None,
        scratch_guard: None,
        pending_close_start_screen: None,
        pending_project_close_check: None,
        pending_system_print: None,
        scenes: Vec::new(),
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
        pane_navigation: PaneNavigationState::default(),
        pane_states: PaneStates::for_workspace(Workspace::Dashboard),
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
    state.app.ensure_explicit_save().unwrap();
    assert!(
        !handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)
        )
        .unwrap()
    );
    assert_eq!(state.workspace, Workspace::Dashboard);
}

#[test]
fn revisions_workspace_restores_only_the_selected_changed_hunk() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let other_scene = app.create_scene(chapter, "Other scene", 1).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "first\nold\nlast\n")
        .unwrap();
    let snapshot = app.create_snapshot(scene, "Old middle").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "first\nnew\nlast\n")
        .unwrap();
    let (_, other_hash) = app.load_scene_text(other_scene).unwrap();
    app.save_scene_text(other_scene, Some(&other_hash), "other scene text")
        .unwrap();
    let other_snapshot = app
        .create_snapshot(other_scene, "Other scene snapshot")
        .unwrap();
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
        width: 100,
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
        pane_navigation: PaneNavigationState::default(),
        pane_states: PaneStates::for_workspace(Workspace::Revisions),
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
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.revision_index, 1);
    assert_eq!(
        state.selected, 1,
        "revision browsing must preserve scene selection"
    );
    state.revision_index = 0;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.revision_diff, Some(snapshot));
    assert_eq!(state.revision_scene, Some(scene));
    let diff = state.app.diff_snapshot(scene, snapshot).unwrap();
    let hunks = revision_hunks(&diff);
    assert_eq!(hunks.len(), 1);
    assert_eq!(hunks[0].selection.current_start, 1);
    assert_eq!(hunks[0].selection.current_end, 2);
    assert_eq!(hunks[0].selection.snapshot_start, 1);
    assert_eq!(hunks[0].selection.snapshot_end, 2);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('V'));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "first\nnew\nlast\n",
        "requesting restoration must not mutate the manuscript"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, None);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "first\nnew\nlast\n",
        "cancelling restoration must leave current text intact"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('V'));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "first\nold\nlast\n"
    );
    assert_eq!(
        state.app.load_scene_text(other_scene).unwrap().0,
        "other scene text"
    );
    assert!(state.message.contains("Selected revision hunk restored"));
    assert!(state.app.list_snapshots(scene).unwrap().len() >= 2);
    assert!(
        state
            .app
            .list_snapshots(other_scene)
            .unwrap()
            .iter()
            .any(|snapshot| snapshot.id == other_snapshot)
    );

    let whole_document_snapshot = state
        .app
        .create_snapshot(scene, "Complete version")
        .unwrap();
    let (_, current_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(
            scene,
            Some(&current_hash),
            "replacement text\nwith two lines",
        )
        .unwrap();
    state.revision_scene = Some(scene);
    state.revision_diff = Some(whole_document_snapshot);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('R'), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.mode, Some('W'));
    assert!(state.prompt.contains("Complete version"));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "replacement text\nwith two lines",
        "requesting whole-document restoration must not mutate the manuscript"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, None);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "replacement text\nwith two lines",
        "cancelling whole-document restoration must leave current text intact"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('R'), KeyModifiers::SHIFT),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "first\nold\nlast\n"
    );
    assert!(state.message.contains("Entire document restored"));
    assert!(
        state
            .app
            .list_snapshots(scene)
            .unwrap()
            .iter()
            .any(|snapshot| snapshot.label == "Before restore: Complete version")
    );
}

#[test]
fn writing_progress_counts_unsaved_scene_and_prose_buffers_once() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let unopened = app.create_scene(chapter, "Unopened", 1).unwrap();
    let unit = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "old scene")
        .unwrap();
    let (_, hash) = app.load_scene_text(unopened).unwrap();
    app.save_scene_text(unopened, Some(&hash), "saved unopened words")
        .unwrap();
    let (_, hash) = app.load_content_unit_text(unit).unwrap();
    app.save_content_unit_text(unit, Some(&hash), "old prose")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 0);
    state.insert_text_at_cursor("new ").unwrap();
    state.open_content_unit(unit).unwrap();
    state.cursor = (0, 0);
    state.insert_text_at_cursor("extra new ").unwrap();
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["not counted here".into()]);

    state
        .dispatch_registered_command_id("writing.stats")
        .unwrap();
    let rows = workspace_items(&state);
    assert!(
        rows.iter().any(|row| row.starts_with("10 actual words")),
        "{rows:?}"
    );
    assert!(
            rows.iter()
                .any(|row| row.contains("Chapter progress · Chapter · 3 documents · 10 words · target incomplete (0/3 documents set)")),
            "{rows:?}"
        );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "old scene");
    assert_eq!(
        state.app.load_content_unit_text(unit).unwrap().0,
        "old prose"
    );
}

#[test]
fn project_search_routes_each_story_entity_to_its_record_workspace() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let character = app.create_character("Mara").unwrap();
    let location = app.create_location("Observatory").unwrap();
    let plotline = app.create_plotline("Rebellion").unwrap();
    let event = app.add_event("The signal", "Day 2").unwrap();
    let issue = app.create_issue("Check the map").unwrap();
    let mut state = AppState {
        app,
        temporary_project: false,
        project_persistence_failed: false,
        session_revision: None,
        scratch_guard: None,
        pending_close_start_screen: None,
        pending_project_close_check: None,
        pending_system_print: None,
        scenes: Vec::new(),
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
        pane_navigation: PaneNavigationState::default(),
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
    let hit = |kind: &str, id: String, title: &str| story_storage::ProjectSearchHit {
        entity_kind: kind.into(),
        entity_id: id,
        title: title.into(),
        excerpt: title.into(),
    };
    for (kind, id, title, workspace, expected_index) in [
        (
            "character",
            character.to_string(),
            "Mara",
            Workspace::StoryBible,
            0,
        ),
        (
            "location",
            location.to_string(),
            "Observatory",
            Workspace::StoryBible,
            1,
        ),
        (
            "plotline",
            plotline.to_string(),
            "Rebellion",
            Workspace::StoryBible,
            2,
        ),
        (
            "event",
            event.to_string(),
            "The signal",
            Workspace::StoryBible,
            3,
        ),
        (
            "issue",
            issue.to_string(),
            "Check the map",
            Workspace::Issues,
            0,
        ),
    ] {
        state.workspace = Workspace::Search;
        state.selected = 0;
        state.search_hits = vec![hit(kind, id, title)];
        state.open_selected().unwrap();
        assert_eq!(state.workspace, workspace);
        assert_eq!(state.selected, expected_index);
        let row = workspace_items(&state)[expected_index].clone();
        assert!(row.contains(title));
        state.open_selected().unwrap();
        assert_eq!(state.workspace, workspace);
        assert_eq!(state.message, row);
        assert_eq!(state.focused_scene_id(), None);
    }
    let chapter = state.app.create_chapter(None, "One", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Evidence", 0).unwrap();
    let source = "Mara carries the silver key.";
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), source)
        .unwrap();
    let proposal = story_ollama::attach_provenance(
        "scene",
        &scene.to_string(),
        source,
        "fixture",
        story_ollama::ExtractionResult {
            claims: vec![story_ollama::CandidateClaim {
                kind: "object_possession".into(),
                name: "silver key".into(),
                claim: "Mara carries the key.".into(),
                evidence_quote: "Mara carries the silver key.".into(),
                approximate_story_time: None,
            }],
        },
    );
    let knowledge = state.app.approve_extraction_claim(&proposal, 0).unwrap();
    state.workspace = Workspace::Search;
    state.selected = 0;
    state.search_hits = vec![hit("knowledge_claim", knowledge.to_string(), "silver key")];
    state.open_selected().unwrap();
    assert_eq!(state.workspace, Workspace::StoryBible);
    assert_eq!(state.selected, 4);
    assert!(workspace_items(&state)[4].contains("Mara carries the key"));
}

#[test]
fn tutorial_modal_uses_enter_for_progress_and_never_leaks_f6_to_workspace() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Original"), "Original").unwrap();
    let demo_path = directory.path().join("Tutorial");
    let preferences_path = directory.path().join("prefs/tutorial.json");
    let mut state = AppState::new(app, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path,
            preferences_path.clone(),
        )
        .unwrap();

    let mut preferences = onboarding::load(&preferences_path).unwrap();
    let progress = preferences.active_tutorial.as_mut().unwrap();
    progress.verified_actions = [
        "menu",
        "navigate-menu",
        "outline-select",
        "outline",
        "scene",
        "write",
        "save",
        "show-outline",
        "resume",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    onboarding::store(&preferences_path, &preferences).unwrap();
    state.help_panel = Some(tutorial_panel_at(
        onboarding::TutorialTrack::GuidedTour,
        0,
        &preferences_path,
    ));
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| line.contains("Navigation lesson complete"))
    );

    let workspace_before_f6 = state.workspace;
    handle(&mut state, KeyEvent::new(KeyCode::F(6), KeyModifiers::NONE)).unwrap();

    let progress = onboarding::load(&preferences_path)
        .unwrap()
        .active_tutorial
        .unwrap();
    assert_eq!(progress.step, 0);
    assert_eq!(state.workspace, workspace_before_f6);
    assert!(state.help_panel.is_some());
    assert!(
        state.message.contains("press Enter to continue"),
        "the completed tutorial modal should explain how to continue, got {:?}",
        state.message
    );

    for (width, height) in [(80, 24), (236, 60)] {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(screen.contains("Navigation lesson complete · Enter continues"));
    }

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let progress = onboarding::load(&preferences_path)
        .unwrap()
        .active_tutorial
        .unwrap();
    assert_eq!(progress.step, 1);
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .contains("Your sample book")
    );
    assert_ne!(state.workspace, Workspace::Characters);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .step,
        1,
        "the tutorial cannot advance until the card presentation has been opened"
    );
    assert!(state.message.contains("Scene Cards"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    for _ in 0..5 {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    let cards = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "view.cards")
        .expect("View menu exposes the outline card presentation");
    for _ in 0..cards {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .step,
        2,
        "tutorial state: {:?}; workspace: {:?}; menu: {:?}; message: {}",
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions,
        state.workspace,
        state.menu,
        state.message
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .contains("Write and save")
    );
}

#[test]
fn q_remains_manuscript_text_while_tutorial_panel_is_open() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.help_panel = Some(tutorial_panel_at(
        onboarding::TutorialTrack::GuidedTour,
        0,
        &user_tutorial_preferences_path(),
    ));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(state.editor.join("\n"), "q");
    assert!(state.editor.dirty);
    assert!(
        state.help_panel.is_some(),
        "tutorial guidance remains visible"
    );
}

#[test]
fn help_commands_are_registered_without_claiming_the_f1_workspace_key() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    let help = command_by_id("help.context").unwrap();
    assert!(help.default_shortcuts.is_empty());
    assert!(effective_command_shortcuts(&state, help).is_empty());
    for id in [
        "help.show-welcome",
        "help.resume-tutorial",
        "help.restart-tutorial",
        "help.search",
    ] {
        assert_eq!(command_by_id(id).unwrap().category, "Help");
    }
    assert!(
        command_by_id("help.resume-tutorial")
            .unwrap()
            .default_shortcuts
            .is_empty()
    );

    handle(&mut state, KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)).unwrap();

    assert_eq!(state.workspace, Workspace::Dashboard);
    assert!(state.help_panel.is_none());

    state.workspace = Workspace::Editor;
    state.command_bindings = vec![(parse_shortcut("F1").unwrap(), "help.context".to_owned())];
    handle(&mut state, KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());
}

#[test]
fn focused_review_actions_can_mutate_the_first_registered_pane() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    let finding = ProofreadingAction {
        scene_id: Some(SceneId(uuid::Uuid::new_v4())),
        content_unit_id: None,
        scene_title: "Opening".into(),
        language: "en-GB".into(),
        source_hash: "source-hash".into(),
        byte_range: 0..4,
        expected_text: "teh".into(),
        context_before: String::new(),
        context_after: String::new(),
        suggestion: Some("the".into()),
        accepted_text: None,
        category: "spelling".into(),
        severity: "suggestion".into(),
        message: "Possible spelling mistake".into(),
        status: ProofreadingActionStatus::Pending,
    };
    state.pane_states.get_mut(1).unwrap().proofreading = Some(ProofreadingReview {
        findings: vec![finding.clone(), finding],
        selected: 0,
        notes: Vec::new(),
    });

    assert_eq!(state.focused_pane_id(), 1);
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state
            .focused_registered_pane()
            .unwrap()
            .proofreading
            .as_ref()
            .unwrap()
            .selected,
        1
    );
    assert!(state.ignore_selected_proofreading_finding());
    assert_eq!(
        state
            .focused_registered_pane()
            .unwrap()
            .proofreading
            .as_ref()
            .unwrap()
            .findings[1]
            .status,
        ProofreadingActionStatus::Ignored
    );
}

#[test]
fn file_browser_tab_and_shift_tab_cycle_focus_in_opposite_directions() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().focus, 2);

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().focus, 4);
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().focus, 5);
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().focus, 4);
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT))
        .unwrap();
    assert_eq!(state.file_browser.as_ref().unwrap().focus, 2);
}

#[test]
fn file_browser_active_region_uses_double_border_for_both_focus_targets() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::OpenProject)
        .unwrap();

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    let area = diagnostics::workspace_area(Rect::new(0, 0, 100, 30));
    let popup = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };
    let outer = Block::default().borders(Borders::ALL);
    let inner = outer.inner(popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .split(inner);
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
        .split(chunks[0]);

    for (focused, expected_left, expected_right) in [(0, "╔", "┌"), (1, "┌", "╔")] {
        state.file_browser.as_mut().unwrap().focus = focused;
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(
            buffer[(columns[0].x, columns[0].y)].symbol(),
            expected_left,
            "focus {focused} must be visually distinct on the directory tree"
        );
        assert_eq!(
            buffer[(columns[1].x, columns[1].y)].symbol(),
            expected_right,
            "focus {focused} must be visually distinct on folder contents"
        );
    }
}

#[test]
fn edit_menu_selection_and_copy_work_in_read_only_external_text_panes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&expected_hash), "BASE")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.open_reference_buffer(
        "external-text:/tmp/reference.txt".into(),
        None,
        "External · reference.txt · read-only".into(),
        "REFERENCE TEXT".into(),
    );
    state.focus_other_pane();

    let select_all = command_by_id("edit.select-all").unwrap();
    let copy = command_by_id("edit.copy-selection").unwrap();
    let cut = command_by_id("edit.cut-selection").unwrap();
    assert_eq!(state.command_disabled_reason(select_all), None);
    assert!(state.command_disabled_reason(copy).is_some());
    assert!(state.command_disabled_reason(cut).is_some());

    state
        .dispatch_registered_command_id("edit.select-all")
        .unwrap();
    assert_eq!(state.command_disabled_reason(copy), None);
    assert_eq!(
        state.focused_selection_text().as_deref(),
        Some("REFERENCE TEXT")
    );
    state
        .dispatch_registered_command_id("edit.copy-selection")
        .unwrap();
    assert_eq!(state.clipboard, "REFERENCE TEXT");
    assert!(state.message.contains("Copied 14 characters"));

    state.focus_editor_pane();
    state.cursor = (0, 4);
    state
        .dispatch_registered_command_id("edit.paste-clipboard")
        .unwrap();
    assert_eq!(state.editor.join("\n"), "BASEREFERENCE TEXT");
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "BASE");
}

#[test]
fn split_workspace_identity_and_selection_survive_project_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    app.create_chapter(None, "First Chapter", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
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
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.selected = 0;
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.workspace, Workspace::Outline);
    assert_eq!(reopened.pane_states.focused_id(), 2);
    assert_eq!(
        reopened.pane_states.additional()[0].workspace,
        Workspace::Outline
    );
    assert_eq!(reopened.pane_states.additional()[0].selected, 0);

    assert!(reopened.focus_manual_pane(1));
    assert_eq!(reopened.workspace, Workspace::Dashboard);
    assert!(reopened.focus_manual_pane(2));
    assert_eq!(reopened.workspace, Workspace::Outline);
    assert_eq!(reopened.selected, 0);
    assert!(
        reopened
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.title == "First Chapter")
    );
}

#[test]
fn editor_status_uses_the_focused_buffer_instead_of_the_active_facade() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A focused sentence.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state.editor.dirty = true;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("focused sentence"), "{screen}");
    assert!(!screen.contains("Other text"), "{screen}");
    assert!(screen.contains("[SAVED]"), "{screen}");
    assert!(!screen.contains("[UNSAVED]"), "{screen}");
    assert!(screen.contains("buffers UNSAVED"), "{screen}");
}

#[test]
fn named_window_layouts_persist_split_tree_and_reconnect_views_by_source_key() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout = None;
    state.open_scene(scene).unwrap();
    state.pane_states.get_mut(1).unwrap().pane_id = 17;
    state.pane_states.focus(17).unwrap();

    let mut layout = pane_layout::PaneLayout::default();
    layout.remap_panes(&[(1, 17)]).unwrap();
    let reference_id = layout
        .split(
            17,
            pane_layout::Orientation::Vertical,
            6_500,
            state.pane_bounds,
            18,
            6,
        )
        .unwrap();
    state.pane_states.push(PaneState {
        pane_id: reference_id,
        insertion_format: pane_registry::InlineFormatState::default(),
        collapsed_outline_nodes: BTreeSet::new(),
        collapsed_outline_scenes: BTreeSet::new(),
        outline_book_collapsed: false,
        selected_card_chapter: None,
        selected_scenes: BTreeSet::new(),
        selected_structural_nodes: BTreeSet::new(),
        removed_scenes_list: false,
        removed_scenes_return: None,
        removed_content_units_list: false,
        removed_structural_nodes_list: false,
        outline_root: None,
        scene_search_ids: None,
        display: EditorDisplay::default(),
        workspace: Workspace::Editor,
        selected: 0,
        analytics_expanded_categories: BTreeSet::new(),
        analytics_results_focused: false,
        analytics_selected_result: None,
        custom_analytics_report: None,
        analytics_selection_snapshot: None,
        selection_key: None,
        outline_detail_focused: false,
        outline_detail_field: 0,
        character_group_by: "role".into(),
        character_collapsed_groups: BTreeSet::new(),
        character_search_query: String::new(),
        character_search_restore_id: None,
        outliner_columns: OutlinerColumn::default_columns(),
        outliner_column_widths: Vec::new(),
        scene_presentation_sort: ScenePresentationSort::default(),
        outline_filter_query: None,
        source_key: "outline:project".into(),
        continuous_edit: None,
        scene_id: None,
        title: "Field Notes".into(),
        content: "A persistent reference view.".into(),
        editor_viewport_width: 78,
        editor_viewport_height: 18,
        editor_screen_area: Rect::default(),
        scroll: 3,
        follow_context: false,
        shared_scene: false,
        cursor: (2, 4),
        selection_anchor: None,
        text_selection_anchor: None,
        proofreading: None,
        proofreading_highlight: None,
        spelling: None,
        unicode: None,
        thesaurus: None,
        editor_selection: None,
        narrowed_passage: None,
        extra_cursors: Vec::new(),
        ownership: PaneOwnership::Author,
        reading_document: None,
        reading_offset: 0,
        reading_focus: false,
        reading_selection_start: None,
        reading_removed_list: false,
        planning_board_id: None,
        planning_board_view: None,
        planning_board_area: None,
        planning_drag: None,
        planning_connector_source: None,
        search_hits: Vec::new(),
        search_locations: Vec::new(),
        search_result_rows: Vec::new(),
        search_location_index: 0,
        query_view: None,
        revision_diff: None,
        revision_scene: None,
        revision_index: 0,
        revision_hunk: 0,
        last_compile_diagnostic: None,
        proposal_review_active: false,
        proposal_review_rows: Vec::new(),
        proposal_review_index: 0,
        history: vec![Workspace::Editor],
        history_index: 0,
        location_history: Vec::new(),
        forward_location_history: Vec::new(),
        selected_series_root: None,
        series_reference_view: false,
        series_removed_books_view: false,
        series_references: Vec::new(),
    });
    state.pane_states.focus(reference_id).unwrap();
    state.pane_layout = Some(layout.clone());
    assert!(state.focus_manual_pane(reference_id));

    state
        .save_named_window_layout("  Writing + Research  ")
        .unwrap();
    assert_eq!(
        state.named_window_layout_names().unwrap(),
        ["Writing + Research"]
    );
    let saved_layouts =
        read_named_window_layouts(&project.join(".writers-ide/window-layouts.json")).unwrap();
    assert_eq!(
        saved_layouts.layouts[0].panes[0].source_key,
        format!("scene:{scene}")
    );

    // Runtime pane IDs can change as views are reopened. Restore by source
    // identity while retaining the saved split tree and its focused view.
    let mut current = pane_layout::PaneLayout::single(17).unwrap();
    current
        .split_with_existing_id(
            17,
            pane_layout::Orientation::Vertical,
            5_000,
            state.pane_bounds,
            18,
            6,
            reference_id,
        )
        .unwrap();
    state.pane_states.focus(17).unwrap();
    state.pane_layout = Some(current);
    // The layout already addresses the registered stable pane identity.
    assert!(state.focus_manual_pane(17));
    state
        .load_named_window_layout("writing + research")
        .unwrap();
    let restored = state.pane_layout.as_ref().unwrap();
    assert_eq!(restored.panes(), [17, reference_id]);
    assert_eq!(state.pane_states.focused_id(), reference_id);
    assert_eq!(
        state.pane_states.get(reference_id).unwrap().pane_id,
        reference_id
    );
    assert_eq!(state.pane_states.focused_id(), reference_id);
    assert_eq!(
        state.pane_states.get(reference_id).unwrap().source_key,
        "outline:project"
    );
    assert_eq!(state.pane_states.get(reference_id).unwrap().scroll, 3);

    let reopened_app = WriterApp::open_project(&project).unwrap();
    let mut reopened = AppState::new(reopened_app, default_bindings());
    reopened.restore_session().unwrap();
    assert_eq!(
        reopened.pane_layout.as_ref().unwrap().panes(),
        [17, reference_id]
    );
    assert_eq!(reopened.pane_states.focused_id(), reference_id);
    assert_eq!(reopened.pane_states.get(17).unwrap().pane_id, 17);
    assert_eq!(
        reopened.pane_states.get(17).unwrap().source_key,
        format!("scene:{scene}")
    );
    assert_eq!(
        reopened.pane_states.get(reference_id).unwrap().source_key,
        "outline:project"
    );
}

#[test]
fn named_window_layout_load_missing_view_or_invalid_name_leaves_layout_unchanged() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let mut saved = pane_layout::PaneLayout::default();
    let reference_id = saved
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            state.pane_bounds,
            18,
            6,
        )
        .unwrap();
    state.pane_states.push(PaneState {
        pane_id: reference_id,
        insertion_format: pane_registry::InlineFormatState::default(),
        collapsed_outline_nodes: BTreeSet::new(),
        collapsed_outline_scenes: BTreeSet::new(),
        outline_book_collapsed: false,
        selected_card_chapter: None,
        selected_scenes: BTreeSet::new(),
        selected_structural_nodes: BTreeSet::new(),
        removed_scenes_list: false,
        removed_scenes_return: None,
        removed_content_units_list: false,
        removed_structural_nodes_list: false,
        outline_root: None,
        scene_search_ids: None,
        display: EditorDisplay::default(),
        workspace: Workspace::Editor,
        selected: 0,
        analytics_expanded_categories: BTreeSet::new(),
        analytics_results_focused: false,
        analytics_selected_result: None,
        custom_analytics_report: None,
        analytics_selection_snapshot: None,
        selection_key: None,
        outline_detail_focused: false,
        outline_detail_field: 0,
        character_group_by: "role".into(),
        character_collapsed_groups: BTreeSet::new(),
        character_search_query: String::new(),
        character_search_restore_id: None,
        outliner_columns: OutlinerColumn::default_columns(),
        outliner_column_widths: Vec::new(),
        scene_presentation_sort: ScenePresentationSort::default(),
        outline_filter_query: None,
        source_key: "research:missing-later".into(),
        continuous_edit: None,
        scene_id: None,
        title: "Reference".into(),
        content: "Reference text.".into(),
        editor_viewport_width: 78,
        editor_viewport_height: 18,
        editor_screen_area: Rect::default(),
        scroll: 0,
        follow_context: false,
        shared_scene: false,
        cursor: (0, 0),
        selection_anchor: None,
        text_selection_anchor: None,
        proofreading: None,
        proofreading_highlight: None,
        spelling: None,
        unicode: None,
        thesaurus: None,
        editor_selection: None,
        narrowed_passage: None,
        extra_cursors: Vec::new(),
        ownership: PaneOwnership::Author,
        reading_document: None,
        reading_offset: 0,
        reading_focus: false,
        reading_selection_start: None,
        reading_removed_list: false,
        planning_board_id: None,
        planning_board_view: None,
        planning_board_area: None,
        planning_drag: None,
        planning_connector_source: None,
        search_hits: Vec::new(),
        search_locations: Vec::new(),
        search_result_rows: Vec::new(),
        search_location_index: 0,
        query_view: None,
        revision_diff: None,
        revision_scene: None,
        revision_index: 0,
        revision_hunk: 0,
        last_compile_diagnostic: None,
        proposal_review_active: false,
        proposal_review_rows: Vec::new(),
        proposal_review_index: 0,
        history: vec![Workspace::Editor],
        history_index: 0,
        location_history: Vec::new(),
        forward_location_history: Vec::new(),
        selected_series_root: None,
        series_reference_view: false,
        series_removed_books_view: false,
        series_references: Vec::new(),
    });
    state.pane_layout = Some(saved);
    state.save_named_window_layout("Research").unwrap();

    assert!(validate_window_layout_name("../outside").is_err());
    let before = state.pane_layout.clone();
    state.pane_states.panes.truncate(1);
    assert!(state.load_named_window_layout("Research").is_err());
    assert_eq!(state.pane_layout, before);
}

#[test]
fn editor_viewport_state_is_owned_by_the_focused_pane() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (empty, hash) = app.load_scene_text(scene).unwrap();
    assert!(empty.is_empty());
    let text = (0..12)
        .map(|row| format!("line {row:02} with readable manuscript text"))
        .collect::<Vec<_>>()
        .join("\n");
    app.save_scene_text(scene, Some(&hash), &text).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 2);
    state.scroll = 0;
    state.editor_selection = Some((0, 1));
    state.editor_viewport_width = 70;
    state.editor_viewport_height = 12;
    state.editor_screen_area = Rect::new(1, 2, 77, 15);

    let mut layout = pane_layout::PaneLayout::default();
    let peer_id = layout
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            state.pane_bounds,
            18,
            6,
        )
        .unwrap();
    state.pane_states.push(PaneState {
        pane_id: peer_id,
        insertion_format: pane_registry::InlineFormatState::default(),
        collapsed_outline_nodes: BTreeSet::new(),
        collapsed_outline_scenes: BTreeSet::new(),
        outline_book_collapsed: false,
        selected_card_chapter: None,
        selected_scenes: BTreeSet::new(),
        selected_structural_nodes: BTreeSet::new(),
        removed_scenes_list: false,
        removed_scenes_return: None,
        removed_content_units_list: false,
        removed_structural_nodes_list: false,
        outline_root: None,
        scene_search_ids: None,
        display: EditorDisplay::default(),
        workspace: Workspace::Editor,
        selected: 0,
        analytics_expanded_categories: BTreeSet::new(),
        analytics_results_focused: false,
        analytics_selected_result: None,
        custom_analytics_report: None,
        analytics_selection_snapshot: None,
        selection_key: None,
        outline_detail_focused: false,
        outline_detail_field: 0,
        character_group_by: "role".into(),
        character_collapsed_groups: BTreeSet::new(),
        character_search_query: String::new(),
        character_search_restore_id: None,
        outliner_columns: OutlinerColumn::default_columns(),
        outliner_column_widths: Vec::new(),
        scene_presentation_sort: ScenePresentationSort::default(),
        outline_filter_query: None,
        source_key: format!("scene:{scene}"),
        continuous_edit: None,
        scene_id: Some(scene),
        title: "Scene".into(),
        content: String::new(),
        editor_viewport_width: 42,
        editor_viewport_height: 5,
        editor_screen_area: Rect::new(2, 4, 50, 8),
        scroll: 9,
        follow_context: false,
        shared_scene: true,
        cursor: (9, 6),
        selection_anchor: None,
        text_selection_anchor: None,
        proofreading: None,
        proofreading_highlight: None,
        spelling: None,
        unicode: None,
        thesaurus: None,
        editor_selection: Some((0, 4)),
        narrowed_passage: None,
        extra_cursors: Vec::new(),
        ownership: PaneOwnership::Author,
        reading_document: None,
        reading_offset: 0,
        reading_focus: false,
        reading_selection_start: None,
        reading_removed_list: false,
        planning_board_id: None,
        planning_board_view: None,
        planning_board_area: None,
        planning_drag: None,
        planning_connector_source: None,
        search_hits: Vec::new(),
        search_locations: Vec::new(),
        search_result_rows: Vec::new(),
        search_location_index: 0,
        query_view: None,
        revision_diff: None,
        revision_scene: None,
        revision_index: 0,
        revision_hunk: 0,
        last_compile_diagnostic: None,
        proposal_review_active: false,
        proposal_review_rows: Vec::new(),
        proposal_review_index: 0,
        history: vec![Workspace::Editor],
        history_index: 0,
        location_history: Vec::new(),
        forward_location_history: Vec::new(),
        selected_series_root: None,
        series_reference_view: false,
        series_removed_books_view: false,
        series_references: Vec::new(),
    });
    state.pane_layout = Some(layout);

    assert!(state.focus_manual_pane(peer_id));
    assert_eq!(state.cursor, (9, 6));
    assert_eq!(state.scroll, 9);
    assert_eq!(state.editor_selection, Some((0, 4)));
    assert_eq!(state.editor_viewport_width, 42);
    assert_eq!(state.editor_viewport_height, 5);
    assert_eq!(state.editor_screen_area, Rect::new(2, 4, 50, 8));
    assert!(state.focus_manual_pane(1));
    assert_eq!(state.cursor, (0, 2));
    assert_eq!(state.scroll, 0);
    assert_eq!(state.editor_selection, Some((0, 1)));
    assert_eq!(state.editor_viewport_width, 70);
    assert_eq!(state.editor_viewport_height, 12);
    assert_eq!(state.editor_screen_area, Rect::new(1, 2, 77, 15));
    assert_eq!(state.editor.join("\n"), text);
    assert_eq!(state.pane_states.get(peer_id).unwrap().cursor, (9, 6));
}
