use super::*;

#[test]
fn multiline_editor_wrap_maps_cursor_to_visible_display_cells() {
    let (lines, row, column) = wrap_multiline_editor_text("abcdefghij", 9, 4);
    assert_eq!(lines, ["abcd", "efgh", "ij"]);
    assert_eq!((row, column), (2, 1));

    // A cursor at a hard wrap belongs at the beginning of the next row,
    // not clipped onto the final cell of the previous row.
    let (lines, row, column) = wrap_multiline_editor_text("abcdx", 4, 4);
    assert_eq!(lines, ["abcd", "x"]);
    assert_eq!((row, column), (1, 0));

    let (lines, row, column) = wrap_multiline_editor_text("abcd", 4, 4);
    assert_eq!(lines, ["abcd", ""]);
    assert_eq!((row, column), (1, 0));

    let (lines, row, column) = wrap_multiline_editor_text("ab界e\nxy", 3, 4);
    assert_eq!(lines, ["ab界", "e", "xy"]);
    assert_eq!((row, column), (1, 0));

    let (_, row, column) = wrap_multiline_editor_text("a界b", 2, 8);
    assert_eq!((row, column), (0, 3));

    let at_character = wrap_multiline_editor_selection("alpha", 2, None, 20);
    let caret = at_character[0]
        .spans
        .iter()
        .find(|span| span.content == "p")
        .expect("the grapheme at the insertion point is rendered with a block caret");
    assert_eq!(caret.style.bg, Some(Color::Yellow));
    assert!(caret.style.add_modifier.contains(Modifier::BOLD));

    let at_end = wrap_multiline_editor_selection("", 0, None, 20);
    assert_eq!(at_end[0].spans[0].content, " ");
    assert_eq!(at_end[0].spans[0].style.bg, Some(Color::Yellow));
}

#[test]
fn shared_multiline_field_editor_selects_across_lines_and_undoes_edits() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.mode = Some('Y');
    state.prompt = "alpha\nbeta".into();
    state.prompt_cursor = 0;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.prompt_selection_anchor, Some(0));
    assert_eq!(state.clipboard, "");
    let rendered = wrap_multiline_editor_selection(
        &state.prompt,
        state.prompt_cursor,
        state.prompt_selection_anchor,
        40,
    );
    let highlighted = rendered
        .iter()
        .flat_map(|line| line.spans.iter())
        .filter(|span| span.style.bg == Some(Color::Blue))
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert_eq!(highlighted, "alpha");

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.clipboard, "alpha\n");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.prompt, "beta");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.prompt, "alpha\nbeta");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.prompt, "beta");

    state.prompt = "alpha beta".into();
    state.prompt_cursor = grapheme_count(&state.prompt);
    state.prompt_selection_anchor = Some(6);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.clipboard, "beta");
    state.prompt_selection_anchor = None;
    handle(&mut state, KeyEvent::new(KeyCode::End, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.prompt, "alpha betabeta");

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    state.mode = Some('Y');
    state.prompt = "a different field".into();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.prompt, "a different field");
    assert!(state.message.contains("No field edits to undo"));
}

#[test]
fn context_labels_name_the_selected_content_and_tab_destination() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Labels"), "Labels").unwrap();
    let mut state = AppState::new(project, default_bindings());

    state.workspace = Workspace::Outline;
    assert_eq!(detail_panel_title(&state), "Selected outline item");
    assert_eq!(
        workspace_action_hint(&state),
        "↑↓ select · Enter open · Ins scene · ⇧Ins chapter · Ctrl⇧Ins section · ⇧↑↓ move · ⇧←→ nest · Ctrl+R rename · Space include · Del remove"
    );

    state.workspace = Workspace::StoryBible;
    assert_eq!(detail_panel_title(&state), "Selected story record");
    state.workspace = Workspace::Issues;
    assert_eq!(detail_panel_title(&state), "Selected issue");
    state.workspace = Workspace::Research;
    assert_eq!(detail_panel_title(&state), "Selected research item");
    state.proposal_review_active = true;
    assert_eq!(detail_panel_title(&state), "Proposed story information");

    state.workspace = Workspace::Editor;
    assert_eq!(
        workspace_action_hint(&state),
        "Esc cancels pending action · idle Esc keeps this view"
    );
}

#[test]
fn scene_synopsis_preserves_paragraphs_and_keeps_later_fields_aligned() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let mut metadata = app.get_scene_metadata(scene).unwrap();
    metadata.synopsis =
        "A lantern appears at the headland.\n\nThe keeper recognizes its signal.".into();
    app.update_scene_metadata(&metadata).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    let selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Scene(id) if *id == scene))
        .unwrap();
    state.selected = selected;

    let mut pane = state.pane_states.panes[0].clone();
    pane.workspace = Workspace::Outline;
    pane.selected = selected;
    pane.outline_detail_focused = true;
    pane.outline_detail_field = 6; // Purpose follows the multi-line synopsis.

    let detail = selected_outline_detail_for_pane(&state, &pane);
    assert_eq!(outline_detail_rendered_field(&state, &pane, &detail), 8);
    assert!(
            detail.contains(
                "Synopsis: A lantern appears at the headland.\n\n          The keeper recognizes its signal."
            ),
            "{detail}"
        );

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal
        .draw(|frame| draw_selected_outline_item_panel(frame, &state, &pane, frame.area()))
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .chunks(120)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        rendered.contains("Synopsis: A lantern appears at the headland."),
        "{rendered}"
    );
    assert!(
        rendered.contains("The keeper recognizes its signal."),
        "{rendered}"
    );
    assert!(rendered.contains("› Purpose:"), "{rendered}");
}

#[test]
fn keybinding_manager_captures_context_sequence_and_persists_it() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .execute_legacy_palette_command("keybinding-manager")
        .unwrap();
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        .unwrap();
    // The first context is global; Tab selects the editor context.
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE))
        .unwrap();
    for character in "menu.main".chars() {
        state
            .handle_keybinding_manager_key(KeyEvent::new(
                KeyCode::Char(character),
                KeyModifiers::NONE,
            ))
            .unwrap();
    }
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL))
        .unwrap();
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_keybinding_manager_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    let bindings = load_context_command_bindings(state.app.project_root()).unwrap();
    assert!(bindings.iter().any(|binding| {
        binding.context == "editor"
            && binding.command_id == "menu.main"
            && binding.sequence.len() == 2
    }));
    assert!(state.keybinding_manager.is_some());
}

#[test]
fn context_sequences_allow_configured_menu_chords_but_reject_unknowns_and_prefix_conflicts() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let config = project.project_root().join(".writers-ide/keybindings.toml");
    fs::write(
        &config,
        "[contexts.unknown]\n\"Ctrl+X Ctrl+S\" = \"file.save\"\n",
    )
    .unwrap();
    assert!(load_context_command_bindings(project.project_root()).is_err());
    fs::write(
        &config,
        "[contexts.editor]\n\"Ctrl+X Ctrl+/\" = \"file.save\"\n",
    )
    .unwrap();
    assert!(load_context_command_bindings(project.project_root()).is_ok());
    fs::write(
        &config,
        "[contexts.editor]\n\"Ctrl+X\" = \"file.save\"\n\"Ctrl+X Ctrl+S\" = \"view.analytics\"\n",
    )
    .unwrap();
    assert!(load_context_command_bindings(project.project_root()).is_err());
    let mut user = KeymapFile::default();
    user.contexts.insert(
        "editor".into(),
        BTreeMap::from([("Ctrl+X".into(), "file.save".into())]),
    );
    let mut project_scope = KeymapFile::default();
    project_scope.contexts.insert(
        "editor".into(),
        BTreeMap::from([("Ctrl+X Ctrl+S".into(), "view.analytics".into())]),
    );
    assert!(merge_context_keymap_configs(vec![user, project_scope]).is_err());
    assert!(parse_key_sequence("Ctrl+X Ctrl+S Ctrl+T Ctrl+O Ctrl+P").is_err());
}

#[test]
fn command_palette_shortcut_works_in_a_blank_editor_and_colon_remains_text() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.command_palette.is_some());
    assert!(state.editor.iter().all(String::is_empty));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    let chapter = state.app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Scene", 0).unwrap();
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(':'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.command_palette.is_none());
    assert_eq!(state.editor.join("\n"), ":");
    assert!(state.editor.dirty);
}

#[test]
fn kamikaze_uses_two_grace_pauses_and_penalties_are_not_undoable() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.prompt = "challenge-idle 2".into();
    state.command().unwrap();
    assert_eq!(
        load_challenge_config(state.app.project_root())
            .unwrap()
            .kamikaze_idle_seconds,
        2
    );
    state.prompt = "challenge-start 10 60 kamikaze".into();
    state.command().unwrap();
    let challenge_buffer_id = state.active_challenge.as_ref().unwrap().buffer_id.clone();
    state
        .editor
        .get_buffer_mut(&challenge_buffer_id)
        .unwrap()
        .replace_lines(vec!["one two three".into()]);
    let unrelated_buffer_id = "scratch-buffer:unrelated";
    state
        .editor
        .seed_loaded_buffer(unrelated_buffer_id, vec!["Unrelated text.".into()]);
    state.editor.activate(unrelated_buffer_id);
    state.cursor = (0, 13);
    for remaining in [1, 0] {
        state.active_challenge.as_mut().unwrap().last_activity =
            Instant::now() - Duration::from_secs(3);
        assert!(!state.tick_challenge().unwrap());
        assert_eq!(
            state
                .active_challenge
                .as_ref()
                .unwrap()
                .grace_pauses_remaining,
            remaining
        );
        assert_eq!(
            state
                .editor
                .get_buffer(&challenge_buffer_id)
                .unwrap()
                .lines(),
            ["one two three"]
        );
    }
    state.active_challenge.as_mut().unwrap().last_activity =
        Instant::now() - Duration::from_secs(3);
    assert!(state.tick_challenge().unwrap());
    assert_eq!(
        state
            .editor
            .get_buffer(&challenge_buffer_id)
            .unwrap()
            .lines(),
        ["one two "]
    );
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["Unrelated text."]
    );
    assert!(state.message.contains("after 2s"));
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&challenge_buffer_id)
            .unwrap()
            .lines(),
        ["one two "]
    );

    state.active_challenge.as_mut().unwrap().last_activity =
        Instant::now() - Duration::from_secs(3);
    state.tick_challenge().unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&challenge_buffer_id)
            .unwrap()
            .lines(),
        ["one "]
    );
    assert_eq!(state.active_challenge.as_ref().unwrap().words_deleted, 2);

    state.cursor = (0, 5);
    state.insert_text_char('x');
    assert_eq!(
        state
            .editor
            .get_buffer(&challenge_buffer_id)
            .unwrap()
            .lines(),
        ["one x"]
    );
    assert!(!state.tick_challenge().unwrap());
    state.active_challenge.as_mut().unwrap().last_activity =
        Instant::now() - Duration::from_secs(3);
    assert!(state.tick_challenge().unwrap());
    assert_eq!(
        state
            .editor
            .get_buffer(&challenge_buffer_id)
            .unwrap()
            .lines(),
        ["one "]
    );
    assert_eq!(state.active_challenge.as_ref().unwrap().words_deleted, 3);

    state.prompt = "challenge-finish".into();
    state.command().unwrap();
    state.prompt = "challenge-start 10 60 kamikaze".into();
    state.command().unwrap();
    let consecutive = state.active_challenge.as_ref().unwrap();
    assert_eq!(consecutive.grace_pauses_remaining, 2);
    assert_eq!(consecutive.penalties_applied, 0);
    assert_eq!(consecutive.words_deleted, 0);

    let footer = challenge_footer(
        state.active_challenge.as_ref().unwrap(),
        "one two three",
        story_core::WordCountPolicy::default(),
    );
    assert!(footer.contains("3/10"));
    assert!(footer.contains("pause in 2s"));
    assert!(footer.contains("[·····]"));
    let challenge = state.active_challenge.as_mut().unwrap();
    challenge.last_activity = Instant::now() - Duration::from_secs(1);
    assert_eq!(
        challenge_idle_progress_percent(challenge, Instant::now()),
        50
    );
    assert_eq!(
        challenge_warning_background(challenge, Instant::now()),
        Color::Red
    );
    assert_eq!(challenge_warning_bar(50), "[██···]");
    challenge.last_activity = Instant::now() - Duration::from_secs(2);
    assert_eq!(
        challenge_idle_progress_percent(challenge, Instant::now()),
        100
    );
    assert_eq!(
        challenge_warning_background(challenge, Instant::now()),
        Color::LightRed
    );
}

#[test]
fn challenge_penalty_deletes_progressively_and_respects_unicode_graphemes() {
    let unicode = story_core::WordCountPolicy::UnicodeWords;
    assert_eq!(
        remove_last_words("Élodie met 🌙", 1, unicode),
        "Élodie met "
    );
    assert_eq!(remove_last_words("one two three", 2, unicode), "one ");
    assert_eq!(
        remove_last_words("<em>one two</em>", 1, unicode),
        "<em>one </em>"
    );
    assert_eq!(
        remove_last_words("<em>one</em> two", 1, unicode),
        "<em>one</em> "
    );
    assert_eq!(remove_last_words("", 3, unicode), "");
    assert_eq!(
        remove_last_words(
            "한국어",
            2,
            story_core::WordCountPolicy::UnspacedScriptGraphemes
        ),
        "한"
    );
    let short = parse_challenge_command("challenge-preset short kamikaze")
        .unwrap()
        .unwrap();
    assert_eq!((short.target_words, short.duration_seconds), (250, 300));
    assert_eq!(short.mode, "kamikaze");
    let custom = parse_challenge_command("challenge-start 100 120 pressure")
        .unwrap()
        .unwrap();
    assert_eq!((custom.target_words, custom.duration_seconds), (100, 120));
    assert_eq!(custom.mode, "pressure");
    assert_eq!(custom.destination_scene, None);
    let scene = SceneId(uuid::Uuid::nil());
    let associated =
        parse_challenge_command(&format!("challenge-start 100 120 kamikaze scene={scene}"))
            .unwrap()
            .unwrap();
    assert_eq!(associated.destination_scene, Some(scene));
}

#[test]
fn editor_tools_persist_and_native_extra_cursors_edit_together() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .editor
        .replace_active(vec!["ab".into(), "cd".into(), "".into(), "".into()]);
    state.cursor = (0, 1);
    state.prompt = "cursor-add 1 1".into();
    state.command().unwrap();
    state.push_undo();
    state.insert('X');
    assert_eq!(state.editor, ["aXb", "cXd", "", ""]);
    state.prompt = "snippet greeting Hello ${name}.${cursor}".into();
    state.command().unwrap();
    state.prompt = "macro-define shout upper|insert:!".into();
    state.command().unwrap();
    state.registers.insert("a".into(), "Saved text".into());
    state.persist_editor_tools().unwrap();
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    let loaded = AppState::new(reopened, default_bindings());
    assert!(loaded.snippets.contains_key("greeting"));
    assert_eq!(
        loaded.macros["shout"],
        [
            story_core::EditMacroOp::UppercaseSelection,
            story_core::EditMacroOp::Insert("!".into())
        ]
    );
    assert_eq!(loaded.registers["a"], "Saved text");
}

#[test]
fn snippet_preview_is_cancelable_stale_safe_and_undoable() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .snippets
        .insert("greeting".into(), "Project: ${name}!${cursor}".into());
    state
        .user_snippets
        .insert("greeting".into(), "Personal: ${name}!${cursor}".into());

    state
        .execute_legacy_palette_command("snippet-preview greeting name=Hana")
        .unwrap();
    assert_eq!(state.editor.join("\n"), "");
    assert_eq!(
        state.snippet_preview.as_ref().unwrap().proposed,
        "Project: Hana!"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu.is_some());
    assert!(state.snippet_preview.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.snippet_preview.is_none());
    assert_eq!(state.editor.join("\n"), "");

    state
        .execute_legacy_palette_command("snippet-preview greeting name=Hana")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "Project: Hana!");
    assert_eq!(state.cursor, (0, "Project: Hana!".graphemes(true).count()));
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "");

    state
        .execute_legacy_palette_command("snippet-user-preview greeting name=Hana")
        .unwrap();
    assert_eq!(
        state.snippet_preview.as_ref().unwrap().proposed,
        "Personal: Hana!"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "Personal: Hana!");
    state.undo_edit();

    state
        .execute_legacy_palette_command("snippet-preview greeting name=Hana")
        .unwrap();
    state.insert('x');
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.message.contains("preview expired"));
    assert_eq!(state.editor.join("\n"), "x");
}

#[test]
fn recorded_edit_macro_persists_insertions_and_cursor_edits() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.prompt = "macro-record punctuate".into();
    state.command().unwrap();
    state.paste_text("private pasted passage");
    assert!(state.recording_macro.as_ref().unwrap().1.is_empty());
    state.insert('!');
    state.record_macro_op(story_core::EditMacroOp::MoveLeft);
    state.backspace();
    state.prompt = "macro-stop".into();
    state.command().unwrap();
    assert_eq!(
        state.macros["punctuate"],
        [
            story_core::EditMacroOp::Insert("!".into()),
            story_core::EditMacroOp::MoveLeft,
            story_core::EditMacroOp::Backspace,
        ]
    );
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    let state = AppState::new(reopened, default_bindings());
    assert_eq!(state.macros["punctuate"].len(), 3);
}

#[test]
fn command_macros_record_registry_ids_persist_and_replay_via_dispatcher() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Book");
    let project = WriterApp::create_project(&project_path, "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.prompt = "command-macro-record add_character".into();
    state.command().unwrap();
    state.prompt = "character Mara".into();
    state.command().unwrap();
    assert_eq!(state.app.list_characters().unwrap().len(), 1);
    assert_eq!(state.recording_command_macro.as_ref().unwrap().1.len(), 1);
    assert_eq!(
        state.recording_command_macro.as_ref().unwrap().1[0].command_id,
        "character.create"
    );
    drop(state);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    let mut state = AppState::new(reopened, default_bindings());
    assert_eq!(
        state.recording_command_macro.as_ref().unwrap().1.len(),
        1,
        "in-progress command recording is recovered after reopening"
    );
    state.prompt = "command-macro-stop".into();
    state.command().unwrap();
    drop(state);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    let mut state = AppState::new(reopened, default_bindings());
    assert_eq!(state.command_macros["add_character"].len(), 1);
    state.prompt = "command-macro-run add_character".into();
    state.command().unwrap();
    assert_eq!(state.app.list_characters().unwrap().len(), 2);
    assert!(
        state
            .message
            .contains("Replayed command macro add_character")
    );
}

#[test]
fn command_macro_rejects_a_stale_registry_invocation_before_running_steps() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.command_macros.insert(
        "stale".into(),
        vec![RecordedCommand {
            command_id: "character.create".into(),
            invocation: "location Hidden Place".into(),
        }],
    );
    state.prompt = "command-macro-run stale".into();
    assert!(state.command().is_err());
    assert!(state.app.list_characters().unwrap().is_empty());
    assert!(state.app.list_locations().unwrap().is_empty());
}

#[test]
fn destructive_repeated_macros_preview_then_apply_as_one_undoable_edit() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Macro"), "Macro").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["word".into()]);
    state.editor.dirty = true;
    state
        .macros
        .insert("trim".into(), vec![story_core::EditMacroOp::Backspace]);
    state.prompt = "macro-run trim 2".into();
    state.command().unwrap();
    assert_eq!(state.editor, ["word"]);
    assert_eq!(state.macro_preview.as_ref().unwrap().proposed, "wo");
    let backend = ratatui::backend::TestBackend::new(100, 20);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(visible.contains("Current manuscript"));
    assert!(visible.contains("Proposed macro result"));
    assert!(visible.contains("word"));
    assert!(visible.contains("wo"));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.macro_preview.is_none());
    assert_eq!(state.editor, ["word"]);

    state.prompt = "macro-run trim 2".into();
    state.command().unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor, ["wo"]);
    assert!(
        state
            .app
            .git_history(5)
            .unwrap()
            .iter()
            .any(|commit| { commit.subject == "Before repeated macro trim" })
    );
    state.undo_edit();
    assert_eq!(state.editor, ["word"]);
    assert_eq!(
        parse_macro_run_arguments("trim 101"),
        Err("use macro-run NAME [REPETITIONS], with repetitions from 1 to 100".into())
    );
}

#[test]
fn text_expansion_is_configurable_undoable_contextual_and_not_applied_to_paste() {
    let root = tempfile::tempdir().unwrap();
    let app =
        WriterApp::create_project(root.path().join("Text Expansion"), "Text Expansion").unwrap();
    let mut config = TextExpansionConfig::default();
    config.triggers.push("tab".into());
    config
        .mappings
        .insert("%DWAP%".into(), "Department of Work and Pensions".into());
    config.mappings.insert("%D%".into(), "short".into());
    save_text_expansion(app.project_root(), &config).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.user_text_expansion = TextExpansionConfig::default();
    state
        .user_text_expansion
        .mappings
        .insert("%DWAP%".into(), "personal override".into());
    state
        .user_text_expansion
        .mappings
        .insert("%USER%".into(), "personal dictionary".into());

    state.editor.replace_active(vec!["%DWAP%".into()]);
    state.cursor = (0, 6);
    state.push_undo();
    state.insert(' ');
    assert_eq!(state.editor, ["Department of Work and Pensions "]);
    state.undo_edit();
    assert_eq!(state.editor, ["%DWAP%"]);

    state.editor.replace_active(vec!["word%D%".into()]);
    state.cursor = (0, 7);
    state.push_undo();
    state.insert(' ');
    assert_eq!(state.editor, ["word%D% "]);

    state.editor.replace_active(vec!["%D%".into()]);
    state.cursor = (0, 3);
    state.paste_text(" ");
    assert_eq!(state.editor, ["%D% "]);

    state.editor.replace_active(vec!["%D%".into()]);
    state.cursor = (0, 3);
    state.push_undo();
    state.insert('\t');
    assert_eq!(state.editor, ["short\t"]);

    state.editor.replace_active(vec!["%USER%".into()]);
    state.cursor = (0, 6);
    state.insert(' ');
    assert_eq!(state.editor, ["personal dictionary "]);

    state.user_text_expansion.enabled = false;
    state.editor.replace_active(vec!["%USER%".into()]);
    state.cursor = (0, 6);
    state.insert(' ');
    assert_eq!(state.editor, ["%USER% "]);
    state.user_text_expansion.enabled = true;

    state.editor.replace_active(vec!["%D%".into()]);
    state.cursor = (0, 3);
    assert!(state.expand_text_before_cursor("", "", true));
    assert_eq!(state.editor, ["short"]);

    state.editor.replace_active(vec!["%DWAP%".into()]);
    state.cursor = (0, 6);
    state.enter();
    assert_eq!(state.editor, ["Department of Work and Pensions", ""]);
    let reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    assert_eq!(
        reopened.text_expansion.mappings["%DWAP%"],
        "Department of Work and Pensions"
    );
}

#[test]
fn kill_ring_persists_and_yank_pop_is_undoable() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Kill Ring"), "Kill Ring").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.remember_kill("first passage".into()).unwrap();
    state.remember_kill("second passage".into()).unwrap();
    state.editor.replace_active(vec!["Before: ".into()]);
    state.cursor = (0, 8);
    state.insert_kill_ring_entry(0).unwrap();
    assert_eq!(state.editor, ["Before: second passage"]);
    state.yank_pop().unwrap();
    assert_eq!(state.editor, ["Before: first passage"]);
    state.undo_edit();
    assert_eq!(state.editor, ["Before: second passage"]);

    let reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    assert_eq!(reopened.kill_ring, ["second passage", "first passage"]);
}

#[test]
fn recorded_shift_selection_replays_as_a_text_replacement() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.switch(Workspace::Editor);
    state.editor.replace_active(vec!["abc".into()]);
    state.cursor = (0, 3);
    state.prompt = "macro-record replace-last".into();
    state.command().unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT),
    )
    .unwrap();
    state.insert('X');
    state.prompt = "macro-stop".into();
    state.command().unwrap();
    assert_eq!(
        state.macros["replace-last"],
        [
            story_core::EditMacroOp::SelectLeft,
            story_core::EditMacroOp::Insert("X".into())
        ]
    );

    state.editor.replace_active(vec!["def".into()]);
    state.cursor = (0, 3);
    state.editor_selection = None;
    state
        .apply_edit_macro(&state.macros["replace-last"].clone())
        .unwrap();
    assert_eq!(state.editor, ["deX"]);
}

#[test]
fn multi_cursors_move_and_delete_graphemes_across_lines_together() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .editor
        .replace_active(vec!["ab".into(), "cd".into(), "".into(), "".into()]);
    state.cursor = (0, 2);
    state.extra_cursors = vec![(1, 2)];
    state.move_editor_cursors(CursorMotion::Left, false);
    assert_eq!(state.cursor, (0, 1));
    assert_eq!(state.extra_cursors, [(1, 1)]);
    state.backspace();
    assert_eq!(state.editor, ["b", "d", "", ""]);
    assert_eq!(state.cursor, (0, 0));
    assert_eq!(state.extra_cursors, [(1, 0)]);
    state.undo_edit();
    assert_eq!(state.editor, ["ab", "cd", "", ""]);
}

#[test]
fn multi_selection_replace_is_grapheme_safe_undoable_and_scene_local() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Book");
    let mut project = WriterApp::create_project(&project_path, "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let first = project.create_scene(chapter, "First", 0).unwrap();
    let second = project.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [
        (first, "É🙂e\u{301} here\nÉ🙂 there"),
        (second, "other scene"),
    ] {
        let (_, hash) = project.load_scene_text(scene).unwrap();
        project.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(first).unwrap();
    let original = state.editor.join("\n");
    let selections = original
        .match_indices("É🙂")
        .map(|(start, value)| format!("{start}:{}", start + value.len()))
        .collect::<Vec<_>>()
        .join(",");
    state.prompt = format!("multi-replace {selections} Hero");
    state.command().unwrap();
    assert_eq!(state.editor.join("\n"), original);
    assert!(state.multi_replace_preview.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor, ["Heroe\u{301} here", "Hero there"]);
    assert!(
        state
            .message
            .contains("pre-change project snapshot created")
    );
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), original);

    let split_grapheme = original.find('e').unwrap() + 1;
    state.prompt = format!("multi-replace {split_grapheme}:{} x", split_grapheme + 1);
    assert!(state.command().is_err());
    assert_eq!(state.editor.join("\n"), original);

    state.prompt = format!("multi-replace {selections} Hero");
    state.command().unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    state.save().unwrap();
    drop(state);
    let reopened = WriterApp::open_project(project_path).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "Heroe\u{301} here\nHero there"
    );
    assert_eq!(reopened.load_scene_text(second).unwrap().0, "other scene");
}

#[test]
fn matching_passages_preview_cancel_and_apply_as_one_undoable_edit() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Matches"), "Matches").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    let scratch_id = "scratch-buffer:unrelated";
    state
        .editor
        .get_buffer_mut(&buffer_id)
        .unwrap()
        .replace_lines(vec!["🙂 cat, cat and e\u{301} cat".into()]);
    state.editor.get_buffer_mut(&buffer_id).unwrap().dirty = true;
    let original = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    state
        .editor
        .seed_loaded_buffer(scratch_id, vec!["Scratch remains.".into()]);
    state.editor.get_buffer_mut(scratch_id).unwrap().dirty = true;
    state.editor.activate(scratch_id);

    state.prompt = "multi-replace-matches cat => feline".into();
    state.command().unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );
    assert_eq!(
        state.multi_replace_preview.as_ref().unwrap().ranges.len(),
        3
    );
    let backend = ratatui::backend::TestBackend::new(100, 20);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(visible.contains("Current manuscript"));
    assert!(visible.contains("Proposed replacement"));
    assert!(visible.contains("feline"));
    state.editor.activate(scratch_id);
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.multi_replace_preview.is_none());
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.prompt = "multi-replace-matches cat => feline".into();
    state.command().unwrap();
    state.editor.activate(scratch_id);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().lines(),
        ["🙂 feline, feline and e\u{301} feline"]
    );
    assert_eq!(
        state.editor.get_buffer(scratch_id).unwrap().lines(),
        ["Scratch remains."]
    );
    assert!(state.editor.get_buffer(scratch_id).unwrap().dirty);
    assert_eq!(state.editor.active_id(), scratch_id);
    assert!(
        state
            .app
            .git_history(5)
            .unwrap()
            .iter()
            .any(|commit| commit.subject == "Before simultaneous selection replacement")
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.prompt = "multi-replace-matches cat => feline".into();
    state.command().unwrap();
    state.editor.activate(scratch_id);
    state.editor.get_buffer_mut(&buffer_id).unwrap()[0].push_str(" changed");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.editor.get_buffer(&buffer_id).unwrap().lines(),
        ["🙂 cat, cat and e\u{301} cat changed"]
    );
    assert!(state.message.contains("preview expired"));
}

#[test]
fn pasted_text_is_reviewed_before_unicode_cleanup_and_preserves_literal_code() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Paste Review");
    let mut app = WriterApp::create_project(&project, "Paste Review").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let source = "safe\u{00A0}space\u{200B}\n    literal\u{00A0}value";
    state.clipboard = source.to_owned();
    state.paste_clipboard();

    assert!(state.unicode_paste_review.is_some());
    assert_eq!(state.editor.join("\n"), "");
    let review = state.unicode_paste_review.as_ref().unwrap();
    assert_eq!(
        review.safe_text.as_deref(),
        Some("safe space\n    literal\u{00A0}value")
    );
    assert!(review.findings.iter().any(|finding| {
        finding.name == "no-break space" && finding.suggested_replacement.is_none()
    }));

    state.handle_unicode_paste_review_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    state.handle_unicode_paste_review_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(state.unicode_paste_review.is_none());
    assert_eq!(
        state.editor.join("\n"),
        "safe space\n    literal\u{00A0}value",
        "normalisation should change only safe prose whitespace, not indentation or literal code"
    );
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "");

    state.clipboard = source.to_owned();
    state.paste_clipboard();
    state.handle_unicode_paste_review_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(state.editor.join("\n"), source);
    state.save().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, source);
}

#[test]
fn keybinding_manager_selects_and_persists_wordstar_profile_with_editor_navigation() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["one two".into(), "three".into()]);
    state.cursor = (0, 2);
    state
        .execute_legacy_palette_command("keybinding-manager")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        effective_editor_keymap_profile(state.app.project_root()),
        EditorKeymapProfile::WordStar
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state.cursor,
        (0, 2),
        "global Ctrl+S must not be shadowed by WordStar"
    );
    assert!(state.message.contains("saved") || state.message.contains("Save"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.cursor.0, 0, "WordStar Ctrl+E moves up");
    state.cursor = (0, 3);
    state.editor_selection = Some((0, 0));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor[0], " two", "global Ctrl+X cuts selected text");
    assert_eq!(state.clipboard, "one");
}

#[test]
fn ctrl_backslash_notation_round_trips_through_toml_and_menu_shortcut_formatting() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let config = app.project_root().join(".writers-ide/keybindings.toml");
    fs::write(
        &config,
        r#"[commands]
"Ctrl+\\" = "window.prefix"
"#,
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.command_bindings = load_command_bindings(state.app.project_root()).unwrap();
    let prefix = KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL);
    assert!(
        state
            .command_bindings
            .contains(&(prefix, "window.prefix".into()))
    );
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("window.prefix").unwrap()),
        vec![r"Ctrl+\"]
    );
    assert_eq!(
        command_by_id("window.prefix").unwrap().label,
        "Pane Commands…"
    );

    state
        .execute_legacy_palette_command(r"keybinding-set Ctrl+\ window.prefix")
        .unwrap();
    state.command_bindings = load_command_bindings(state.app.project_root()).unwrap();
    assert!(
        state
            .command_bindings
            .contains(&(prefix, "window.prefix".into()))
    );
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("window.prefix").unwrap()),
        vec![r"Ctrl+\"]
    );
}

#[test]
fn editor_slash_is_text_and_menu_invocation_preserves_edit_state() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let saved_hash = app.load_scene_text(scene).unwrap().1;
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
        editor: DocumentBuffers::from(vec!["text".into()]),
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
        pane_states: PaneStates::for_workspace(Workspace::Editor),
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
    state.set_focused_scene_identity(scene);
    state.editor.saved_hash = saved_hash;
    state.editor.dirty = true;
    state.editor.undo_stack = Vec::new();
    state.editor.redo_stack = Vec::new();
    state.cursor = (0, 4);
    state.scroll = 0;
    state.editor_selection = None;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor, vec!["text/".to_owned()]);
    assert_eq!(state.cursor, (0, 5));
    state.editor_selection = Some((0, 1));
    let selection = state.editor_selection;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor, vec!["text/".to_owned()]);
    assert_eq!(state.cursor, (0, 5));
    assert_eq!(state.editor_selection, selection);
    assert!(state.editor.dirty);
    assert!(state.menu.is_some());
    assert_eq!(
        state.command_disabled_reason(command_by_id("file.save").unwrap()),
        None
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.menu.unwrap().top, 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.menu.unwrap().top, 2);
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.menu.is_none());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor, vec!["text/".to_owned()]);
    assert_eq!(state.cursor, (0, 5));
    assert_eq!(state.editor_selection, selection);
    assert!(state.menu.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(MENU_CATEGORIES[state.menu.unwrap().top], "File");
    assert!(state.message.contains("Save all manuscript buffers"));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.menu.is_none());
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.editor, vec!["text/".to_owned()]);
    assert_eq!(state.cursor, (0, 5));

    state.toggle_menu();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(MENU_CATEGORIES[state.menu.unwrap().top], "Insert");
    let ids = state
        .menu_commands()
        .into_iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(!ids.contains(&"scene.create"));
    assert!(!ids.contains(&"structure.chapter"));
    assert!(ids.contains(&"edit.snippet-insert"));
    state.menu = None;
    state.workspace = Workspace::Outline;
    state.open_menu_category(OUTLINE_MENU_INDEX);
    let ids = state
        .menu_commands()
        .into_iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(ids.contains(&"scene.create"));
    assert!(ids.contains(&"structure.chapter"));
    state.menu.as_mut().unwrap().selected =
        ids.iter().position(|id| *id == "scene.create").unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu.is_none());
    assert_eq!(state.mode, Some('N'));
    assert!(state.prompt.is_empty());
    assert_eq!(state.editor, vec!["text/".to_owned()]);
    assert_eq!(state.focused_scene_id(), Some(scene));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, None);
    assert_eq!(state.editor, vec!["text/".to_owned()]);
    state
        .execute_legacy_palette_command("writing-stats on")
        .unwrap();
    state.insert('é');
    state.paste_text("α\nβ");
    assert_eq!(state.typed_characters, 1);
    assert_eq!(state.pasted_characters, 3);
    state
        .execute_legacy_palette_command("writing-stats off")
        .unwrap();
    state.insert('x');
    assert_eq!(state.typed_characters, 1);
    state.workspace = Workspace::Editor;
    state.editor_focus_mode = true;
    state.horizontal_split_ratio = 55;
    state.vertical_split_ratio = 65;
    state.scroll = 13;
    state.save_session().unwrap();
    state.workspace = Workspace::Dashboard;
    state.scroll = 0;
    state.horizontal_split_ratio = default_split_ratio();
    state.vertical_split_ratio = default_split_ratio();
    state.typed_characters = 0;
    state.pasted_characters = 0;
    state.restore_session().unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert!(state.editor_focus_mode);
    assert_eq!(state.scroll, 13);
    assert_eq!(state.horizontal_split_ratio, 55);
    assert_eq!(state.vertical_split_ratio, 65);
    state.mode = None;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Down, KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.horizontal_split_ratio, 60);
    assert_eq!(state.vertical_split_ratio, 70);
    assert!(!state.writing_stats_enabled);
    assert_eq!(state.typed_characters, 1);
    assert_eq!(state.pasted_characters, 3);
    let mut stale =
        serde_json::from_slice::<SessionSnapshot>(&fs::read(state.session_path()).unwrap())
            .unwrap();
    let saved_pane = stale
        .pane_view_states
        .first_mut()
        .expect("modern session snapshot stores pane-local state");
    saved_pane.reading_document = Some(uuid::Uuid::new_v4().to_string());
    fs::write(state.session_path(), serde_json::to_vec(&stale).unwrap()).unwrap();
    state.restore_session().unwrap();
    assert!(
        state
            .message
            .contains("removed scene or reading reference was skipped")
    );
    assert_eq!(state.focused_scene_id(), Some(scene));

    let chapter = state.app.create_chapter(None, "Board chapter", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Board scene", 0).unwrap();
    let board = state.app.create_planning_board("Canvas").unwrap();
    let card = state
        .app
        .add_planning_board_item(board, "scene", &scene.to_string(), 3.0, 4.0, "beat")
        .unwrap();
    state.refresh().unwrap();
    state.planning_board_id = Some(board);
    state.workspace = Workspace::PlanningBoards;
    state.selected = 0;
    state.mode = None;
    state.editor.dirty = false;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL),
    )
    .unwrap();
    let moved = state
        .app
        .list_planning_board_items(board)
        .unwrap()
        .into_iter()
        .find(|item| item.id == card)
        .unwrap();
    assert_eq!((moved.x, moved.y), (4.0, 4.0));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::CONTROL | KeyModifiers::SHIFT),
    )
    .unwrap();
    let resized = state
        .app
        .list_planning_board_items(board)
        .unwrap()
        .into_iter()
        .find(|item| item.id == card)
        .unwrap();
    assert_eq!(resized.width, 25.0);
    let export = format_planning_board_markdown(
        "Canvas",
        &state.app.list_planning_board_items(board).unwrap(),
    );
    assert!(export.contains("# Canvas"));
    assert!(export.contains("| scene |"));
    state
        .execute_legacy_palette_command(&format!("board-export-svg {board}"))
        .unwrap();
    let svg = fs::read_to_string(
        state
            .app
            .project_root()
            .join("exports")
            .join(format!("board-{board}.svg")),
    )
    .unwrap();
    assert!(svg.contains(&scene.to_string()));
    assert!(state.message.contains("Exported SVG"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(scene));
}

#[test]
fn passage_narrowing_edits_only_the_selection_and_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Passage"), "Passage").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "before middle after")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 7));
    state.cursor = (0, 13);
    state
        .execute_legacy_palette_command("narrow-passage")
        .unwrap();
    assert_eq!(state.narrowed_passage, Some((7, 13)));
    let backend = ratatui::backend::TestBackend::new(100, 20);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(visible.contains("middle"));
    assert!(!visible.contains("before"));
    assert!(!visible.contains("after"));
    state.backspace();
    assert_eq!(state.editor.join("\n"), "before middle after");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('!'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "before !middle after");
    assert_eq!(state.narrowed_passage, Some((7, 14)));
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "before middle after");
    assert_eq!(
        state.narrowed_passage,
        Some((7, 14)),
        "undo changes shared document text but preserves pane-local narrowing"
    );
    state.redo_edit();
    assert_eq!(state.editor.join("\n"), "before !middle after");
    assert_eq!(state.narrowed_passage, Some((7, 14)));
    state.save().unwrap();
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.editor.join("\n"), "before !middle after");
    assert_eq!(reopened.narrowed_passage, Some((7, 14)));
    reopened.execute_legacy_palette_command("widen").unwrap();
    assert_eq!(reopened.narrowed_passage, None);
    assert_eq!(reopened.editor.join("\n"), "before !middle after");
}

#[test]
fn replace_preview_shows_proposed_text_without_mutating_manuscript() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Replace"), "Replace").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Cats", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A cat waits.\nThe cat leaves.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("replace-preview normal all cat => fox")
        .unwrap();
    let preview = state.pending_replace.as_ref().unwrap();
    assert_eq!(preview[0].replacements, 2);
    assert!(preview[0].original.contains("A cat waits."));
    assert!(preview[0].proposed.contains("A fox waits."));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A cat waits.\nThe cat leaves."
    );
    assert!(state.pending_replace.is_some());
    state
        .execute_legacy_palette_command("replace-cancel")
        .unwrap();
    assert!(state.pending_replace.is_none());
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A cat waits.\nThe cat leaves."
    );
}

#[test]
fn confirmed_replace_preview_applies_to_multiple_scenes() {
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
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("replace-preview normal all cat => fox")
        .unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A cat waits.");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "A cat waits.");
    state
        .execute_legacy_palette_command("replace-apply")
        .unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A fox waits.");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "A fox waits.");
    assert!(state.pending_replace.is_none());
    assert!(state.message.contains("2 replacement(s)"));
}

#[test]
fn stale_replace_preview_rejects_all_writes() {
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
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("replace-preview normal all cat => fox")
        .unwrap();
    let (_, hash) = state.app.load_scene_text(second).unwrap();
    state
        .app
        .save_scene_text(second, Some(&hash), "An external edit.")
        .unwrap();
    assert!(
        state
            .execute_legacy_palette_command("replace-apply")
            .is_err()
    );
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "A cat waits.");
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        "An external edit."
    );
}

#[test]
fn direct_multi_scene_replace_requires_a_preview() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Replace"), "Replace").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    for index in 0..2 {
        let scene = app
            .create_scene(chapter, &format!("Scene {index}"), index)
            .unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "A cat waits.")
            .unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    assert!(
        state
            .execute_legacy_palette_command("replace normal all cat => fox")
            .is_err()
    );
    assert!(
        state
            .app
            .list_scenes(false)
            .unwrap()
            .iter()
            .all(|record| state.app.load_scene_text(record.scene.id).unwrap().0 == "A cat waits.")
    );
}

#[test]
fn legacy_replace_refreshes_a_hidden_loaded_scene() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Replace"), "Replace").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "line\r\ncat")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.line_ending = "crlf".into();
    state.open_scene(first).unwrap();
    state.open_scene(second).unwrap();
    state
        .execute_legacy_palette_command(&format!("replace normal {first} cat => fox"))
        .unwrap();
    let buffer = state.editor.get_buffer(&format!("scene:{first}")).unwrap();
    assert_eq!(buffer.join("\n"), "line\nfox");
    assert_eq!(
        buffer.saved_hash,
        state.app.load_scene_text(first).unwrap().1
    );
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "line\r\nfox");
    assert_eq!(state.focused_scene_id(), Some(second));
}

#[test]
fn mention_preview_at_cursor_shows_confirmed_profile_without_creating_participation() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Mentions"), "Mentions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let object = app
        .create_story_object("Silver Key", "A small brass key with a red thread.")
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Café\r\ne\u{301} Silver Key.")
        .unwrap();
    let mention = app
        .list_scene_mentions(scene)
        .unwrap()
        .into_iter()
        .find(|row| row.quote == "Silver Key")
        .unwrap();
    app.confirm_scene_mention(
        mention.id,
        story_core::MentionEntityKind::Object,
        &object.to_string(),
    )
    .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let text = state.editor.join("\n");
    let ranges = state.editor_mention_ranges().unwrap();
    let mention_start = text.find("Silver Key").unwrap();
    assert_eq!(
        ranges,
        vec![(
            mention_start as u64,
            (mention_start + "Silver Key".len()) as u64
        )]
    );
    assert_eq!(state.editor_mention_ranges().unwrap(), ranges);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let highlighted = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .filter(|cell| cell.fg == Color::Cyan && cell.modifier.contains(Modifier::UNDERLINED))
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(highlighted.contains("Silver Key"), "{highlighted}");
    let scene_cursor = editor_position_from_byte(&text, text.find("Silver Key").unwrap()).unwrap();
    let focused_pane_id = state.focused_pane_id();
    state.pane_states.get_mut(focused_pane_id).unwrap().cursor = scene_cursor;
    assert_eq!(
        state.pane_states.get(focused_pane_id).unwrap().cursor,
        scene_cursor,
        "focused pane id {focused_pane_id}; registered panes: {:?}",
        state
            .pane_states
            .panes
            .iter()
            .map(|pane| (pane.pane_id, pane.cursor))
            .collect::<Vec<_>>()
    );
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(
        state.focused_registered_pane().unwrap().cursor,
        scene_cursor
    );
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec![String::new()]);
    state.editor.activate("scratch-buffer:unrelated");
    state
        .execute_legacy_palette_command("mention-preview")
        .unwrap();
    assert!(
        state.message.contains("confirmed object: Silver Key"),
        "{}",
        state.message
    );
    assert!(
        state
            .message
            .contains("A small brass key with a red thread")
    );
    assert!(state.message.contains("participation is separate"));
    state
        .execute_legacy_palette_command(&format!("mention-jump {}", mention.id))
        .unwrap();
    assert_eq!(state.cursor, (1, 2));
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "Changed outside the open buffer.")
        .unwrap();
    state
        .execute_legacy_palette_command("mention-preview")
        .unwrap();
    assert!(
        state.message.contains("changed on disk"),
        "{}",
        state.message
    );
    assert!(
        state
            .execute_legacy_palette_command(&format!("mention-jump {}", mention.id))
            .is_err()
    );
}

#[test]
fn editor_positions_follow_extended_grapheme_boundaries() {
    let line = "e\u{301}👩‍🚀字";
    assert_eq!(grapheme_count(line), 3);
    assert_eq!(&line[..grapheme_byte(line, 1)], "e\u{301}");
    assert_eq!(&line[..grapheme_byte(line, 2)], "e\u{301}👩‍🚀");
    assert_eq!(grapheme_byte(line, 99), line.len());
}

#[test]
fn same_scene_reference_uses_shared_text_with_an_independent_cursor() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Shared", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "abcdef").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::End, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.cursor, (0, 6));
    state
        .execute_legacy_palette_command(&format!("reference-scene {scene}"))
        .unwrap();
    assert!(state.pane_states.additional()[0].shared_scene);
    state.pane_states.get_mut(2).unwrap().cursor = (0, 1);

    state.toggle_reference_focus();
    assert_eq!(state.cursor, (0, 1));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "aXbcdef");
    let secondary_cursor = state.cursor;
    state.focus_editor_pane();
    assert_eq!(state.cursor, secondary_cursor);
    assert_eq!(state.pane_states.get(1).unwrap().cursor, (0, 6));
    assert_eq!(state.pane_states.additional()[0].cursor, secondary_cursor);
    assert!(
        state.editor.dirty,
        "changing focus between views of one document must retain its dirty shared buffer"
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "abcdef",
        "focus alone must not persist or reload a shared document"
    );
    assert_eq!(state.editor.join("\n"), "aXbcdef");
    state.save().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "aXbcdef");
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert!(reopened.pane_states.focused_id() != 1);
    assert_eq!(reopened.cursor, secondary_cursor);
    assert_eq!(reopened.pane_states.get(1).unwrap().cursor, (0, 6));
    assert_eq!(
        reopened.pane_states.additional()[0].cursor,
        secondary_cursor
    );
    reopened.focus_editor_pane();
    assert_eq!(reopened.cursor, secondary_cursor);
    assert_eq!(reopened.editor.join("\n"), "aXbcdef");
}

#[test]
fn editor_display_preferences_preserve_peer_modes_and_migrate_legacy_sessions() {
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
    state.open_editor_preferences_dialog();
    for code in [
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Char(' '),
        KeyCode::Down,
        KeyCode::Char(' '),
        KeyCode::Enter,
    ] {
        state
            .handle_editor_preferences_dialog_key(KeyEvent::new(code, KeyModifiers::NONE))
            .unwrap();
    }
    assert_eq!(
        state.editor_display(),
        EditorDisplay {
            rendered_markdown: false,
            show_formatting_marks: true,
        }
    );
    state.focus_window_number(2).unwrap();
    assert_eq!(state.editor_display(), EditorDisplay::default());
    state.save_session().unwrap();
    let mut snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    for pane in snapshot["pane_view_states"].as_array_mut().unwrap() {
        pane.as_object_mut().unwrap().remove("display");
    }
    fs::write(state.session_path(), serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let mut restored = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    restored.restore_session().unwrap();
    for number in [1, 2] {
        restored.focus_window_number(number).unwrap();
        assert!(!restored.editor_display().rendered_markdown);
        assert!(restored.editor_display().show_formatting_marks);
    }
}

#[test]
fn maximized_peer_editor_keeps_semantic_formatting_and_its_caret() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    let source = "**Meaningful**\n\nSecond paragraph.";
    app.save_scene_text(second, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.editor_preferences.rendered_markdown = true;
    state.open_scene(first).unwrap();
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
    state.open_scene(second).unwrap();

    state
        .execute_legacy_palette_command("window-maximize")
        .unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let cells = &terminal.backend().buffer().content;
    let rendered = cells.iter().map(|cell| cell.symbol()).collect::<String>();

    assert!(rendered.contains("Meaningful"), "{rendered}");
    assert!(!rendered.contains("**Meaningful**"), "{rendered}");
    assert!(cells.iter().any(|cell| {
        cell.symbol() == "M"
            && cell.modifier.contains(Modifier::BOLD)
            && cell.modifier.contains(Modifier::REVERSED)
    }));
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.focused_registered_buffer_text().unwrap(), source);
    assert_eq!(state.pane_states.panes.len(), 2);
}

#[test]
fn editor_deletes_and_inserts_whole_combining_and_emoji_graphemes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Unicode", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "e\u{301}👩‍🚀字")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    state.cursor = (0, 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "👩‍🚀字");
    assert_eq!(state.cursor, (0, 0));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "字");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('\u{301}'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "e\u{301}字");
    assert_eq!(state.cursor, (0, 1));
}

#[test]
fn text_revision_mapping_handles_replacement_boundaries_and_long_unmatched_regions() {
    let old = format!("{}tail", "x".repeat(5_000));
    let new = format!("{}tail", "y".repeat(5_000));
    let old_suffix_boundary = old.len() - "tail".len();
    let new_suffix_boundary = new.len() - "tail".len();
    assert_eq!(
        map_text_offset_between_revisions(&old, &new, old_suffix_boundary, false),
        new_suffix_boundary
    );

    assert_eq!(
        map_text_offset_between_revisions("abc", "aXbc", 1, false),
        1
    );
    assert_eq!(map_text_offset_between_revisions("abc", "aXbc", 1, true), 2);

    let old = "A **bold** and *italic* line.";
    let new = "A ***bold*** and *italic* line.";
    let start = old.find("bold").unwrap();
    let end = start + "bold".len();
    let new_start = new.find("bold").unwrap();
    assert_eq!(
        map_text_offset_between_revisions(old, new, start, true),
        new_start
    );
    assert_eq!(
        map_text_offset_between_revisions(old, new, end, false),
        new_start + "bold".len()
    );
}

#[test]
fn contextual_editor_resolution_prefers_origin_or_requested_document_identity() {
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
    assert_eq!(
        state.contextual_editor_pane_id(Some(second)),
        Some(second_pane)
    );

    state.focus_manual_pane(1);
    let existing_panes = state.pane_layout.as_ref().unwrap().panes().to_vec();
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let context_pane = *state
        .pane_layout
        .as_ref()
        .unwrap()
        .panes()
        .iter()
        .find(|pane_id| !existing_panes.contains(pane_id))
        .unwrap();
    let context = state.pane_states.get_mut(context_pane).unwrap();
    context.workspace = Workspace::Outline;
    context.scene_id = Some(second);
    assert!(state.focus_manual_pane(context_pane));

    assert_eq!(
        state.contextual_editor_pane_id(Some(second)),
        Some(second_pane)
    );
    assert_eq!(state.contextual_editor_pane_id(Some(first)), Some(1));

    let empty_editor = state.pane_states.get_mut(context_pane).unwrap();
    empty_editor.workspace = Workspace::Editor;
    empty_editor.scene_id = None;
    empty_editor.source_key = "editor:empty".into();
    assert!(state.focus_manual_pane(context_pane));
    assert_eq!(state.contextual_editor_pane_id(None), Some(1));
}

#[test]
fn deleting_multiline_selection_is_one_undoable_editor_operation() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let original = "Opening line\nselected passage\nclosing line";
    app.save_scene_text(scene, Some(&hash), original).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 8));
    state.cursor = (2, 0);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()
            .join("\n"),
        "Opening closing line"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .undo_stack
            .len(),
        1
    );

    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()
            .join("\n"),
        original
    );
}

#[test]
fn deleting_last_note_reference_removes_complete_multiline_definition_and_undoes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let reference = "[^wide-note-1]";
    let original = format!(
        "A fact.{reference}\n\n{reference}: Source detail.\n    Continued source detail.\n\n    A second paragraph."
    );
    app.save_scene_text(scene, Some(&hash), &original).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, grapheme_count("A fact.")));
    state.cursor = (0, grapheme_count(&format!("A fact.{reference}")));
    assert!(state.delete_selection());
    let buffer_id = format!("scene:{scene}");
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "A fact."
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    assert_eq!(
            remove_unreferenced_note_definition(
                "A fact.\n\n[^wide-note-3]: Remove this note.\n    Continued text.\n\n    A second paragraph.\n\nAnother paragraph.",
                "wide-note-3"
            )
            .as_deref(),
            Some("A fact.\n\nAnother paragraph.")
        );
    assert!(
        remove_unreferenced_note_definition(
            "A [^wide-note-2].\n\n[^wide-note-2]: Keep this note.",
            "wide-note-2"
        )
        .is_none()
    );
}

#[test]
fn paragraph_indentation_changes_rendered_columns_and_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Indent");
    let mut app = WriterApp::create_project(&project, "Indent").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "QZX paragraph wraps across the narrow editor viewport and remains prose.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_preferences.indent_width = 4;
    let indent = "\u{00a0}".repeat(4);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let find_x = |terminal: &ratatui::Terminal<ratatui::backend::TestBackend>| {
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .position(|cell| cell.symbol() == "Q")
            .map(|index| index % 100)
            .unwrap()
    };
    let before_x = find_x(&terminal);
    state.adjust_paragraph_indentation(true);
    assert!(state.message.contains("Paragraph indented"));
    let indented = state.editor.join("\n");
    assert!(indented.starts_with("\u{00a0}\u{00a0}\u{00a0}\u{00a0}QZX"));
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let after_x = find_x(&terminal);
    assert_eq!(
        after_x,
        before_x + 4,
        "rendered text must move right by four terminal cells"
    );

    state.adjust_paragraph_indentation(false);
    assert_eq!(state.editor.join("\n"), source);
    state.adjust_paragraph_indentation(true);
    state.save_all_dirty_buffers().unwrap();
    let (persisted, _) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(persisted, indented);
    let compiled = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled_text = String::from_utf8(compiled.bytes).unwrap();
    assert!(
        compiled_text.contains(&format!("{indent}QZX")),
        "compiled Markdown must preserve the indentation semantics: {compiled_text:?}"
    );
    assert!(
        !compiled_text.contains("\n    QZX"),
        "indentation must not convert prose into a Markdown code block"
    );
    drop(state);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, indented);

    let projection = story_document::SemanticDocument::parse(&indented).rendered_projection();
    assert!(
        projection
            .text
            .starts_with("\u{00a0}\u{00a0}\u{00a0}\u{00a0}QZX")
    );
    assert_eq!(projection.mode, story_document::ProjectionMode::Rendered);
}

#[test]
fn format_only_clipboard_applies_combined_style_with_one_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let original = "**_source_** and destination and **bold text**";
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.clipboard = "ordinary manuscript clipboard".into();

    let source_start = original.find("source").unwrap();
    let source_end = source_start + "source".len();
    state.editor_selection = Some(editor_position_from_byte(original, source_start).unwrap());
    state.cursor = editor_position_from_byte(original, source_end).unwrap();
    state.copy_formatting().unwrap();
    assert_eq!(
        state.format_clipboard,
        Some(pane_registry::InlineFormatState {
            bold: true,
            italic: true,
            ..pane_registry::InlineFormatState::default()
        })
    );

    let target_start = original.find("destination").unwrap();
    let target_end = target_start + "destination".len();
    state.editor_selection = Some(editor_position_from_byte(original, target_start).unwrap());
    state.cursor = editor_position_from_byte(original, target_end).unwrap();
    state.paste_formatting().unwrap();
    assert_eq!(
        state.editor.join("\n"),
        "**_source_** and ***destination*** and **bold text**"
    );
    let combined = state.editor.join("\n");
    let styled = inline_format_state_for_range(
        &combined,
        combined.find("destination").unwrap()
            ..combined.find("destination").unwrap() + "destination".len(),
    )
    .unwrap();
    assert!(styled.bold && styled.italic);
    assert_eq!(state.clipboard, "ordinary manuscript clipboard");

    state.undo_edit();
    assert_eq!(state.editor.join("\n"), original);

    let plain_start = original.find("and").unwrap();
    state.editor_selection = Some(editor_position_from_byte(original, plain_start).unwrap());
    state.cursor = editor_position_from_byte(original, plain_start + 3).unwrap();
    state.copy_formatting().unwrap();
    let bold_start = original.find("bold text").unwrap();
    state.editor_selection = Some(editor_position_from_byte(original, bold_start).unwrap());
    state.cursor = editor_position_from_byte(original, bold_start + "bold text".len()).unwrap();
    state.paste_formatting().unwrap();
    assert_eq!(
        state.editor.join("\n"),
        "**_source_** and destination and bold text"
    );
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), original);
}

#[test]
fn format_only_clipboard_uses_first_rendered_style_for_mixed_source_selection() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "**bold** plain _italic_";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let selection_start = source.find("bold").unwrap();
    let selection_end = source.find("italic").unwrap() + "italic".len();
    state.editor_selection = Some(editor_position_from_byte(source, selection_start).unwrap());
    state.cursor = editor_position_from_byte(source, selection_end).unwrap();
    state.copy_formatting().unwrap();

    assert_eq!(
        state.format_clipboard,
        Some(pane_registry::InlineFormatState {
            bold: true,
            ..pane_registry::InlineFormatState::default()
        })
    );
    assert!(state.message.contains("Copied formatting [B]"));
}

#[test]
fn format_only_clipboard_copies_from_selection_spanning_continuous_documents() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let third = app.create_scene(chapter, "Third", 2).unwrap();
    for (scene, text) in [(first, "**bold**"), (second, "plain"), (third, "draft")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    let references = state.app.list_manuscript_documents(Some(chapter)).unwrap();
    assert!(
        state
            .open_continuous_documents(Some(chapter), "Chapter".into(), references)
            .unwrap()
    );
    let pane_id = state.focused_pane_id();
    let first_key = format!("scene:{first}");
    let second_key = format!("scene:{second}");
    let third_key = format!("scene:{third}");
    if let Some(pane) = state.pane_states.get_mut(pane_id) {
        pane.continuous_edit.as_mut().unwrap().selection_anchor =
            Some(pane_registry::ContinuousSelectionAnchor {
                source_key: first_key,
                byte_offset: 0,
            });
        pane.source_key = third_key.clone();
        pane.scene_id = Some(third);
        pane.cursor = (0, "draft".len());
    }
    state.cursor = (0, "draft".len());
    state.editor.activate(&third_key);

    state.copy_formatting().unwrap();
    assert_eq!(
        state.format_clipboard,
        Some(pane_registry::InlineFormatState {
            bold: true,
            ..pane_registry::InlineFormatState::default()
        })
    );
    state.paste_formatting().unwrap();
    assert_eq!(
        state.editor.get_buffer(&second_key).unwrap().lines(),
        ["**plain**"],
        "{}",
        state.message
    );
    assert_eq!(
        state.editor.get_buffer(&third_key).unwrap().lines(),
        ["**draft**"]
    );
    assert!(state.message.contains("across continuous documents"));
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&second_key).unwrap().lines(),
        ["plain"]
    );
    assert_eq!(
        state.editor.get_buffer(&third_key).unwrap().lines(),
        ["draft"]
    );

    state
        .editor
        .get_buffer_mut(&second_key)
        .unwrap()
        .replace_lines(vec!["plain **bold**".into()]);
    state.editor.get_buffer_mut(&second_key).unwrap().dirty = true;
    let mixed_before = state
        .editor
        .get_buffer(&second_key)
        .unwrap()
        .lines()
        .to_vec();
    state.paste_formatting().unwrap();
    assert!(
        state
            .message
            .contains("cannot safely change mixed bold styles")
    );
    assert_eq!(
        state.editor.get_buffer(&second_key).unwrap().lines(),
        mixed_before,
        "an unsupported mixed continuous span must remain unchanged"
    );
}

#[test]
fn format_only_clipboard_normalizes_mixed_target_runs_in_one_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "**source** and plain _italic_ text";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let source_start = source.find("source").unwrap();
    state.editor_selection = Some(editor_position_from_byte(source, source_start).unwrap());
    state.cursor = editor_position_from_byte(source, source_start + "source".len()).unwrap();
    state.copy_formatting().unwrap();
    let target_start = source.find("plain").unwrap();
    let target_end = source.find("text").unwrap() + "text".len();
    state.editor_selection = Some(editor_position_from_byte(source, target_start).unwrap());
    state.cursor = editor_position_from_byte(source, target_end).unwrap();

    state.paste_formatting().unwrap();
    let updated = state.editor.join("\n");
    for word in ["plain", "italic", "text"] {
        let start = updated.find(word).unwrap();
        let format = inline_format_state_for_range(&updated, start..start + word.len()).unwrap();
        assert!(
            format.bold,
            "{word} should receive the copied bold style: {updated}"
        );
    }
    let italic_start = updated.find("italic").unwrap();
    let italic_format =
        inline_format_state_for_range(&updated, italic_start..italic_start + "italic".len())
            .unwrap();
    assert!(italic_format.bold && italic_format.italic, "{updated}");

    state.undo_edit();
    assert_eq!(state.editor.join("\n"), source);
}

#[test]
fn find_and_replace_can_filter_matches_by_semantic_formatting() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "plain word and **bold word** and *italic word*",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);
    let panel = state.find_panel.as_mut().unwrap();
    panel.pattern = "word".into();
    panel.format_filter = Some(story_document::InlineFormatting::Bold);

    state.run_find_panel_search().unwrap();

    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(state.selected_text().as_deref(), Some("word"));
    assert_eq!(
        find_format_filter_label(state.find_panel.as_ref().unwrap().format_filter),
        "Bold"
    );

    state
        .stage_replace_preview_with_format(
            "current",
            "word",
            "phrase",
            story_core::FindOptions::default(),
            false,
            Some(story_document::InlineFormatting::Bold),
        )
        .unwrap();
    let target = &state.pending_replace.as_ref().unwrap()[0];
    assert_eq!(target.replacements, 1);
    assert_eq!(
        target.proposed,
        "plain word and **bold phrase** and *italic word*"
    );
}

#[test]
fn find_navigates_to_unopened_crlf_scene_at_the_correct_position() {
    for use_panel in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let first = app.create_scene(chapter, "First", 0).unwrap();
        let second = app.create_scene(chapter, "Second", 1).unwrap();
        let (_, hash) = app.load_scene_text(second).unwrap();
        app.save_scene_text(second, Some(&hash), "first\r\ncafé needle")
            .unwrap();
        let mut state = AppState::new(app, default_bindings());
        state.refresh().unwrap();
        state.open_scene(first).unwrap();
        if use_panel {
            open_find_panel(&mut state, false);
            let panel = state.find_panel.as_mut().unwrap();
            panel.pattern = "needle".into();
            panel.scope = "all".into();
            state.run_find_panel_search().unwrap();
        } else {
            state
                .execute_legacy_palette_command("find normal all needle")
                .unwrap();
        }
        assert_eq!(state.focused_scene_id(), Some(second));
        assert_eq!(state.selected_text().as_deref(), Some("needle"));
        assert_eq!(state.cursor, (1, 11));
        assert_eq!(
            state.app.load_scene_text(second).unwrap().0,
            "first\r\ncafé needle"
        );
    }
}

#[test]
fn find_navigation_rejects_results_after_the_source_changes() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "needle one needle")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .execute_legacy_palette_command("find normal all needle")
        .unwrap();
    assert_eq!(state.selected_text().as_deref(), Some("needle"));
    let id = format!("scene:{scene}");
    let buffer = state.editor.get_buffer_mut(&id).unwrap();
    buffer.replace_lines(vec!["changed one needle".into()]);
    buffer.dirty = true;
    let cursor = state.cursor;
    let selection = state.editor_selection;
    let error = state.navigate_search_match(true).unwrap_err();
    assert!(error.to_string().contains("stale"));
    assert_eq!(state.cursor, cursor);
    assert_eq!(state.editor_selection, selection);
}

#[test]
fn find_navigation_rejects_an_unopened_changed_source() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "needle").unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state
        .execute_legacy_palette_command("find normal all needle")
        .unwrap();
    let (_, hash) = state.app.load_scene_text(second).unwrap();
    state
        .app
        .save_scene_text(second, Some(&hash), "new needle")
        .unwrap();
    let error = state.navigate_search_match(true).unwrap_err();
    assert!(error.to_string().contains("stale"));
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.selected_text().as_deref(), Some("needle"));
}

#[test]
fn manuscript_editor_offset_rejects_split_crlf_and_utf8_boundaries() {
    let text = "é\r\nneedle";
    assert_eq!(manuscript_editor_offset(text, 4), Some(3));
    assert_eq!(manuscript_editor_offset(text, 3), None);
    assert_eq!(manuscript_editor_offset(text, 1), None);
    assert_eq!(manuscript_editor_offset(text, text.len() + 1), None);
}

#[test]
fn previous_and_next_positions_preserve_crlf_editor_coordinates() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [(first, "Café\r\nline"), (second, "Other\r\ntarget")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.cursor = (1, 4);
    state.run_named_text_search("target", "all").unwrap();
    state.find_panel = None;
    state.return_to_previous_location().unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.cursor, (1, 4));
    state.return_to_next_location().unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.cursor, (1, 6));
}

#[test]
fn find_scope_respects_included_assembly_order() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let omitted = app.create_scene(chapter, "Omitted", 1).unwrap();
    let last = app.create_scene(chapter, "Last", 2).unwrap();
    for scene in [first, omitted, last] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Mara arrives.")
            .unwrap();
    }
    let assembly = app.create_assembly("Reading order").unwrap();
    app.add_assembly_scene(assembly, last, 0).unwrap();
    let omitted_item = app.add_assembly_scene(assembly, omitted, 1).unwrap();
    app.set_assembly_item_included(omitted_item, false).unwrap();
    app.add_assembly_scene(assembly, first, 2).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.mode = Some(':');
    state.prompt = format!("find normal assembly:{assembly} Mara");
    state.command().unwrap();
    assert_eq!(
        state
            .search_locations
            .iter()
            .map(|(scene, _, _, _)| *scene)
            .collect::<Vec<_>>(),
        [last, first]
    );
}

#[test]
fn find_replace_fields_are_editable_before_search_and_wildcard_mode_is_explicit() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "cat cot cut")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, true);

    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.find_panel.as_ref().unwrap().field,
        FindPanelField::Replacement
    );
    for character in "replacement first".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE),
    )
    .unwrap();
    for character in "missing".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(
        state.find_panel.as_ref().unwrap().replacement,
        "replacement first"
    );
    assert_eq!(state.find_panel.as_ref().unwrap().pattern, "missing");
    assert!(state.search_locations.is_empty());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.find_panel.is_some());
    assert!(state.pending_replace.is_none());
    assert_eq!(
        state.find_panel.as_ref().unwrap().replacement,
        "replacement first"
    );

    handle(&mut state, KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.find_panel.as_ref().unwrap().mode,
        story_core::FindMode::Wildcard
    );
    for character in "c?t".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Wildcards (*, ?)") || rendered.contains("Wildcards"));
    assert!(rendered.contains("Tab/Shift+Tab: fields"));
    assert!(rendered.contains("Alt+R: Replace This"));
    assert!(rendered.contains("Enter: Preview all"));
}

#[test]
fn find_replace_case_toggle_is_visible_and_changes_search_options() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);

    let render = |state: &mut AppState| {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
        terminal.draw(|frame| draw(frame, state)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
    };
    let before = state.find_panel.as_ref().unwrap().case_sensitive;
    assert!(render(&mut state).contains("Case-sensitive matching:"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.find_panel.as_ref().unwrap().case_sensitive, !before);
    let after = render(&mut state);
    assert!(after.contains("Case-sensitive matching:"));
    assert!(after.contains(if before { "[ ]" } else { "[x]" }));
}

#[test]
fn find_replace_shows_a_visible_caret_and_moves_it_by_unicode_grapheme() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, true);
    {
        let panel = state.find_panel.as_mut().unwrap();
        panel.pattern = "café".into();
        panel.pattern_cursor = 3;
        panel.field = FindPanelField::Pattern;
    }

    let render = |state: &mut AppState| {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| draw(frame, state)).unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
    };
    assert!(render(&mut state).contains("Find: caf▏é"));

    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_panel.as_ref().unwrap().pattern, "caXfé");
    assert_eq!(state.find_panel.as_ref().unwrap().pattern_cursor, 3);
    assert!(render(&mut state).contains("caX▏fé"));

    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert!(render(&mut state).contains("Replace with: ▏"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('é'), KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.find_panel.as_ref().unwrap().replacement, "xé");
    assert!(render(&mut state).contains("Replace with: x▏é"));
}

#[test]
fn terminal_find_and_replace_use_each_scenes_locale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("tr-TR").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "İSTANBUL and Iskenderun.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, false);
    {
        let panel = state.find_panel.as_mut().unwrap();
        panel.pattern = "istanbul".into();
        panel.case_sensitive = false;
    }
    state.run_find_panel_search().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert_eq!(
        &state.app.load_scene_text(scene).unwrap().0
            [state.search_locations[0].1..state.search_locations[0].2],
        "İSTANBUL"
    );

    state
        .stage_replace_preview(
            "current",
            "istanbul",
            "Ankara",
            story_core::FindOptions {
                mode: story_core::FindMode::Normal,
                case_sensitive: false,
                whole_word: false,
            },
            false,
        )
        .unwrap();
    assert_eq!(
        state.pending_replace.as_ref().unwrap()[0].proposed,
        "Ankara and Iskenderun."
    );
    state
        .execute_legacy_palette_command("replace-apply")
        .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Ankara and Iskenderun."
    );
}

#[test]
fn regex_replace_preview_uses_capture_groups_and_keeps_invalid_patterns_editable() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "color=blue")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, true);
    {
        let panel = state.find_panel.as_mut().unwrap();
        panel.mode = story_core::FindMode::Regex;
        panel.pattern = r"color=(\w+)".into();
        panel.replacement = "shade=$1".into();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.pending_replace.as_ref().unwrap()[0].proposed,
        "shade=blue"
    );
    handle(&mut state, KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)).unwrap();
    assert!(state.find_panel.is_none());
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "shade=blue");

    open_find_panel(&mut state, true);
    {
        let panel = state.find_panel.as_mut().unwrap();
        panel.mode = story_core::FindMode::Regex;
        panel.pattern = "(".into();
        panel.replacement = "still editable".into();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.find_panel.is_some());
    assert!(state.pending_replace.is_none());
    assert_eq!(
        state.find_panel.as_ref().unwrap().replacement,
        "still editable"
    );
    assert!(!state.message.is_empty());
}

#[test]
fn scene_planning_editor_is_reachable_from_search_all_commands_without_arguments() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();
    state.open_command_palette(false);
    state.command_palette.as_mut().unwrap().query = "Edit Metadata".into();
    state.command_palette.as_mut().unwrap().selected = 0;
    handle_command_palette_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().map(|panel| panel.title.as_str()),
        Some("Edit Scene Metadata")
    );
    assert!(state.mode.is_none());
}

#[test]
fn table_command_inserts_semantic_table_and_supports_undo_and_reopen() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "A Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A fact.").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, "A fact.".chars().count());

    state
        .dispatch_registered_command_id("edit.insert-table")
        .unwrap();
    assert_eq!(state.mode, Some('t'));
    state.prompt = "51x3".into();
    state.command().unwrap();
    assert_eq!(state.mode, Some('t'));
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        ["A fact."],
        "invalid dimensions must not modify manuscript content"
    );
    state.prompt = "3x3".into();
    state.command().unwrap();
    let buffer_id = format!("scene:{scene}");
    let expected = "A fact.\n\n| Heading 1 | Heading 2 | Heading 3 |\n| --- | --- | --- |\n| Cell 1.1 | Cell 1.2 | Cell 1.3 |\n| Cell 2.1 | Cell 2.2 | Cell 2.3 |";
    let inserted = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert_eq!(inserted, expected);
    assert!(state.editor_selection.is_some(), "first header is selected");
    let semantic = story_document::SemanticDocument::parse(inserted.clone());
    assert!(
        semantic
            .nodes
            .iter()
            .any(|node| { matches!(node.kind, story_document::SemanticKind::Table) })
    );
    assert_eq!(
        semantic
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, story_document::SemanticKind::TableCell))
            .count(),
        9
    );
    let cells = semantic
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, story_document::SemanticKind::TableCell))
        .map(|node| node.source)
        .collect::<Vec<_>>();
    state.editor_selection = None;
    state.cursor = editor_position_from_byte(&inserted, cells[0].end).unwrap();
    assert!(state.move_table_cell(true));
    let second_value = &inserted[cells[1].start..cells[1].end];
    let second_start = cells[1].start + second_value.len() - second_value.trim_start().len();
    let second_end = second_start + second_value.trim().len();
    assert_eq!(
        state.editor_selection.map(|position| editor_position_byte(
            state.editor.get_buffer(&buffer_id).unwrap().lines(),
            position.0,
            position.1
        )),
        Some(second_start),
        "Tab selects the following cell for replacement"
    );
    assert_eq!(
        editor_position_byte(
            state.editor.get_buffer(&buffer_id).unwrap().lines(),
            state.cursor.0,
            state.cursor.1
        ),
        second_end
    );
    assert!(state.move_table_cell(false));
    assert!(
        state.editor_selection.is_some(),
        "Shift+Tab selects the prior cell"
    );
    assert!(
        state.move_table_cell(false),
        "boundary navigation is consumed"
    );
    assert!(
        state.message.contains("First table cell"),
        "the first-cell boundary is explained without inserting a tab"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        inserted,
        "navigation is not a manuscript edit"
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "A fact."
    );
    state.redo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        expected
    );
    state.save_buffer(false).unwrap();
    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, expected);
}

#[test]
fn table_menu_edits_rows_and_columns_atomically_with_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "| Name | Value |\n| --- | --- |\n| Ada | 42 |\n| Bob | 51 |";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let buffer_id = format!("scene:{scene}");
    state.cursor = editor_position_from_byte(original, original.find("Ada").unwrap()).unwrap();
    assert!(state.cursor_is_table_row());

    state.menu = Some(MenuState {
        top: TABLE_MENU_INDEX,
        selected: 0,
    });
    let table_menu = state
        .menu_commands()
        .iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert_eq!(
        table_menu,
        [
            "table.insert-row-above",
            "table.insert-row-below",
            "table.insert-column-left",
            "table.insert-column-right",
            "table.delete-row",
            "table.delete-column",
            "table.delete",
            "table.align-column-left",
            "table.align-column-center",
            "table.align-column-right",
        ]
    );
    assert_eq!(
        command_by_id("menu.table").unwrap().default_shortcuts,
        &["Alt+A"],
        "the contextual Table menu has a direct keyboard entry point"
    );
    state.menu = None;

    state.cursor = editor_position_from_byte(original, original.find("42").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.align-column-center")
        .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "| Name | Value |\n| --- | :---: |\n| Ada | 42 |\n| Bob | 51 |"
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );
    state
        .dispatch_registered_command_id("table.align-column-right")
        .unwrap();
    let right_aligned = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert!(
        right_aligned.contains("---:"),
        "right alignment marker was not stored: {right_aligned}"
    );
    state.undo_edit();
    state
        .dispatch_registered_command_id("table.align-column-left")
        .unwrap();
    let left_aligned = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert!(
        left_aligned.contains(":---"),
        "left alignment marker was not stored: {left_aligned}"
    );
    state.undo_edit();

    state
        .dispatch_registered_command_id("table.insert-row-below")
        .unwrap();
    let with_row = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert!(with_row.contains("| Ada | 42 |\n|  |  |\n| Bob | 51 |"));
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.cursor = editor_position_from_byte(original, original.find("Bob").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.insert-row-above")
        .unwrap();
    let with_row_above = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert!(with_row_above.contains("| Ada | 42 |\n|  |  |\n| Bob | 51 |"));
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.cursor = editor_position_from_byte(original, original.find("Ada").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.insert-column-right")
        .unwrap();
    let with_column = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert_eq!(
        with_column,
        "| Name |  | Value |\n| --- | --- | --- |\n| Ada |  | 42 |\n| Bob |  | 51 |"
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.cursor = editor_position_from_byte(original, original.find("42").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.insert-column-left")
        .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "| Name |  | Value |\n| --- | --- | --- |\n| Ada |  | 42 |\n| Bob |  | 51 |"
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.cursor = editor_position_from_byte(original, original.find("Bob").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.delete-row")
        .unwrap();
    let without_bob = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert!(!without_bob.contains("Bob"));
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.cursor = editor_position_from_byte(original, original.find("42").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.delete-column")
        .unwrap();
    let without_value = state
        .editor
        .get_buffer(&buffer_id)
        .unwrap()
        .lines()
        .join("\n");
    assert_eq!(without_value, "| Name |\n| --- |\n| Ada |\n| Bob |");
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );

    state.cursor = editor_position_from_byte(original, original.find("Ada").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("table.delete")
        .unwrap();
    assert!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n")
            .is_empty()
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        original
    );
}

#[test]
fn continuous_find_navigates_and_replaces_matches_in_each_source_document() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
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
    let (_, body_hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&body_hash), "A signal before the scene.")
        .unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, scene_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&scene_hash), "The signal sounds again.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    state.run_named_text_search("signal", "current").unwrap();
    let pane_id = state.focused_pane_id();
    let view = state
        .pane_states
        .get(pane_id)
        .unwrap()
        .continuous_edit
        .as_ref()
        .unwrap();
    assert_eq!(view.find_matches.len(), 2);
    assert_eq!(
        state.pane_buffer_identity(pane_id),
        Some(format!("content-unit:{body}").as_str())
    );
    assert_eq!(state.selected_text().as_deref(), Some("signal"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(
        state.pane_buffer_identity(pane_id),
        Some(format!("scene:{scene}").as_str())
    );
    assert_eq!(state.selected_text().as_deref(), Some("signal"));
    assert!(state.replace_continuous_selection("warning").unwrap());
    state.save_all_dirty_buffers().unwrap();
    assert_eq!(
        state.app.load_content_unit_text(body).unwrap().0,
        "A signal before the scene."
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "The warning sounds again."
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "The signal sounds again."
    );
}

#[test]
fn continuous_cross_document_replacement_undoes_and_redoes_as_one_edit() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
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
    app.save_content_unit_text(body, Some(&body_hash), "Direct chapter prose")
        .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let scene_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&scene_hash), "Opening scene text")
        .unwrap();
    let later_scene = app.create_scene(chapter, "Later", 1).unwrap();
    let later_hash = app.load_scene_text(later_scene).unwrap().1;
    app.save_scene_text(later_scene, Some(&later_hash), "Unrelated later source")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    let body_key = format!("content-unit:{body}");
    let scene_key = format!("scene:{scene}");
    let later_key = format!("scene:{later_scene}");
    assert_eq!(
        state
            .focused_registered_pane()
            .unwrap()
            .continuous_edit
            .as_ref()
            .unwrap()
            .sources
            .len(),
        3
    );
    // A source after the selected range need not be loaded or copied to
    // replace prose between the chapter body and its first scene.
    state.editor.activate(body_key.clone());
    state.editor.remove_buffer(&later_key).unwrap();
    state.move_editor_cursors(CursorMotion::Down, true);
    assert_eq!(
        state.pane_buffer_identity(state.focused_pane_id()),
        Some(scene_key.as_str())
    );
    for _ in 0..7 {
        state.move_editor_cursors(CursorMotion::Right, true);
    }
    assert_eq!(
        state.selected_text().as_deref(),
        Some("Direct chapter prose\n\nOpening")
    );
    assert!(state.replace_continuous_selection("Replacement").unwrap());
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Replacement"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        " scene text"
    );

    state.push_undo_for_buffer(&scene_key);
    let scene_buffer = state.editor.get_buffer_mut(&scene_key).unwrap();
    scene_buffer.lines_mut()[0].push_str(" later edit");
    scene_buffer.dirty = true;
    state.undo_edit();
    assert!(state.message.contains("later edits"));
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Replacement"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        " scene text later edit"
    );
    {
        let pane = state.pane_states.get_mut(state.focused_pane_id()).unwrap();
        pane.source_key = scene_key.clone();
        pane.scene_id = Some(scene);
        pane.shared_scene = true;
    }
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        " scene text"
    );
    {
        let pane = state.pane_states.get_mut(state.focused_pane_id()).unwrap();
        pane.source_key = body_key.clone();
        pane.scene_id = None;
        pane.shared_scene = false;
    }

    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Direct chapter prose"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "Opening scene text"
    );
    state.redo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Replacement"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        " scene text"
    );

    state.save_all_dirty_buffers().unwrap();
    assert_eq!(
        state.app.load_content_unit_text(body).unwrap().0,
        "Replacement"
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, " scene text");
}

#[test]
fn continuous_cross_document_formatting_preserves_sources_and_undoes_as_one_edit() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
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
    app.save_content_unit_text(body, Some(&body_hash), "Direct chapter prose")
        .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let scene_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&scene_hash), "Opening scene text")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    let body_key = format!("content-unit:{body}");
    let scene_key = format!("scene:{scene}");
    let pane_id = state.focused_pane_id();
    {
        let pane = state.pane_states.get_mut(pane_id).unwrap();
        pane.source_key = scene_key.clone();
        pane.scene_id = Some(scene);
        pane.shared_scene = true;
        pane.cursor = (0, 4);
        pane.continuous_edit.as_mut().unwrap().selection_anchor =
            Some(pane_registry::ContinuousSelectionAnchor {
                source_key: body_key.clone(),
                byte_offset: 0,
            });
    }
    state.cursor = (0, 4);

    state.toggle_inline_format("**", "bold").unwrap();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "**Direct chapter prose**"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "**Open**ing scene text"
    );
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Direct chapter prose"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "Opening scene text"
    );
    state.redo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "**Direct chapter prose**"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "**Open**ing scene text"
    );

    state.toggle_inline_format("**", "bold").unwrap();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Direct chapter prose"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "Opening scene text"
    );
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "**Direct chapter prose**"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "**Open**ing scene text"
    );
    state.redo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Direct chapter prose"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "Opening scene text"
    );
    {
        let pane = state.pane_states.get_mut(pane_id).unwrap();
        pane.source_key = scene_key.clone();
        pane.scene_id = Some(scene);
        pane.shared_scene = true;
        pane.cursor = (0, 4);
        pane.continuous_edit.as_mut().unwrap().selection_anchor =
            Some(pane_registry::ContinuousSelectionAnchor {
                source_key: body_key.clone(),
                byte_offset: 0,
            });
    }
    state.cursor = (0, 4);
    state.toggle_block_quote_selection().unwrap();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "> Direct chapter prose"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "> Opening scene text"
    );
    state.undo_edit();
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().join("\n"),
        "Direct chapter prose"
    );
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        "Opening scene text"
    );
}

#[test]
fn find_replace_preview_escape_returns_to_editable_fields_without_losing_values() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A cat waits.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    open_find_panel(&mut state, true);
    for character in "cat".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(
        state.find_panel.as_ref().unwrap().field,
        FindPanelField::Pattern
    );
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.find_panel.as_ref().unwrap().field,
        FindPanelField::Replacement
    );
    for character in "fox".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }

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
    assert!(rendered.contains("Find:"), "{rendered:?}");
    assert!(rendered.contains("Replace with:"), "{rendered:?}");
    assert!(
        rendered.contains("Search in: Current scene"),
        "{rendered:?}"
    );
    assert!(rendered.contains("Enter: Preview all"), "{rendered:?}");

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pending_replace.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.pending_replace.is_none());
    assert_eq!(state.find_panel.as_ref().unwrap().pattern, "cat");
    assert_eq!(state.find_panel.as_ref().unwrap().replacement, "fox");
    assert!(state.message.contains("values kept"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "A cat waits.");
}

#[test]
fn replacement_preview_can_skip_individual_matches_and_whole_files() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "cat cat").unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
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
    state.replace_preview_match = 0;
    state.toggle_replace_preview_match();
    state.replace_preview_target = 1;
    state.toggle_replace_preview_file();
    state
        .execute_legacy_palette_command("replace-apply")
        .unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "cat fox");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "cat cat");
    assert_eq!(state.message, "Applied 1 replacement(s) to 1 scene(s)");
    state.workspace = Workspace::Editor;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "cat cat");
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "cat cat");
}

#[test]
fn replacement_review_highlights_and_scrolls_each_occurrence_before_apply() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "first cat\nsecond cat\nthird cat")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.find_panel = Some(FindPanel {
        replacing: true,
        mode: story_core::FindMode::Normal,
        case_sensitive: true,
        whole_word: true,
        accent_sensitive: false,
        scope: "current".into(),
        pattern: "cat".into(),
        replacement: "fox".into(),
        pattern_cursor: 3,
        replacement_cursor: 3,
        scope_cursor: 7,
        field: FindPanelField::Pattern,
        history_position: None,
        history_draft: None,
        format_filter: None,
        last_enter_search_signature: None,
    });
    state
        .stage_replace_preview(
            "current",
            "cat",
            "fox",
            story_core::FindOptions {
                mode: story_core::FindMode::Normal,
                case_sensitive: true,
                whole_word: true,
            },
            false,
        )
        .unwrap();

    let draw = |state: &mut AppState| {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 12)).unwrap();
        terminal.draw(|frame| draw(frame, state)).unwrap();
        let buffer = terminal.backend().buffer();
        (0..buffer.area.height)
            .filter_map(|y| {
                let cells = (0..buffer.area.width)
                    .map(|x| buffer.cell((x, y)).unwrap())
                    .collect::<Vec<_>>();
                cells
                    .iter()
                    .any(|cell| cell.bg == Color::Yellow)
                    .then(|| cells.iter().map(|cell| cell.symbol()).collect::<String>())
            })
            .collect::<Vec<_>>()
    };

    assert_eq!(state.scroll, 4, "first match is scrolled into view");
    let first_highlight = draw(&mut state);
    assert!(
        first_highlight.iter().any(|line| line.contains("cat")),
        "first occurrence should be highlighted: {first_highlight:?}"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.replace_preview_match, 1, "{}", state.message);
    assert_eq!(state.scroll, 5, "next match scrolls into view");
    let highlighted = draw(&mut state);
    assert!(
        highlighted.iter().any(|line| line.contains("cat")),
        "second occurrence should be highlighted: {highlighted:?}"
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::ALT),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "first fox\nsecond cat\nthird fox"
    );
}

#[test]
fn scoped_replace_preserves_crlf_for_loaded_and_unopened_scenes_and_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "Café\r\ncat")
            .unwrap();
    }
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
    for scene in [first, second] {
        assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Café\r\nfox");
    }
    state.undo_last_scoped_replace().unwrap();
    for scene in [first, second] {
        assert_eq!(state.app.load_scene_text(scene).unwrap().0, "Café\r\ncat");
    }
    assert_eq!(state.editor.join("\n"), "Café\ncat");
}

#[test]
fn interrupted_replace_group_recovers_by_rolling_forward_files_to_originals() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    let first_hash = app
        .save_scene_text(first, Some(&first_hash), "line\r\ncat")
        .unwrap();
    let second_hash = app
        .save_scene_text(second, Some(&second_hash), "line\r\ncat")
        .unwrap();
    let new_first_hash = app
        .save_scene_text(first, Some(&first_hash), "line\r\nfox")
        .unwrap();
    let operation = ReplaceRecoveryFile {
        version: 1,
        operation_id: "interrupted".into(),
        entries: vec![
            ReplaceRecoveryEntry {
                scene_id: first,
                title: "First".into(),
                original: "line\r\ncat".into(),
                expected_hash: first_hash,
                proposed: "line\r\nfox".into(),
            },
            ReplaceRecoveryEntry {
                scene_id: second,
                title: "Second".into(),
                original: "line\r\ncat".into(),
                expected_hash: second_hash,
                proposed: "line\r\nfox".into(),
            },
        ],
    };
    persist_replace_undo(
        app.project_root(),
        &ReplaceUndoFile {
            version: 1,
            operation_id: "interrupted".into(),
            entries: vec![ReplaceUndoEntry {
                scene_id: first,
                title: "First".into(),
                before: "line\r\ncat".into(),
                after: "line\r\nfox".into(),
                after_hash: new_first_hash,
            }],
        },
    )
    .unwrap();
    let path = persist_replace_recovery(app.project_root(), &operation).unwrap();
    let notices = recover_replace_groups(&mut app).unwrap();
    assert!(notices[0].contains("rolled back safely"));
    assert_eq!(app.load_scene_text(first).unwrap().0, "line\r\ncat");
    assert_eq!(app.load_scene_text(second).unwrap().0, "line\r\ncat");
    assert!(!path.exists());
    assert!(!replace_undo_path(app.project_root()).exists());
}

#[test]
fn replace_next_changes_only_the_next_current_scene_match_and_is_undoable() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Current", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "cat cat").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state.cursor = (0, 0);
    state.find_panel = Some(FindPanel {
        replacing: true,
        mode: story_core::FindMode::Normal,
        case_sensitive: true,
        whole_word: false,
        accent_sensitive: false,
        scope: "current".into(),
        pattern: "cat".into(),
        replacement: "fox".into(),
        pattern_cursor: 3,
        replacement_cursor: 3,
        scope_cursor: 7,
        field: FindPanelField::Pattern,
        history_position: None,
        history_draft: None,
        format_filter: None,
        last_enter_search_signature: None,
    });
    state.replace_next_in_current_scene().unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "fox cat"
    );
    assert!(state.editor.get_buffer(&scene_buffer).unwrap().dirty);
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .lines(),
        ["Other text"]
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "cat cat"
    );
    assert!(state.editor.get_buffer(&scene_buffer).unwrap().dirty);
}

#[test]
fn scoped_replace_undo_checks_dirty_documents_and_reloads_by_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Current", 0).unwrap();
    let second = app.create_scene(chapter, "Other", 1).unwrap();
    let (_, before_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&before_hash), "before")
        .unwrap();
    let (_, after_hash) = app.load_scene_text(first).unwrap();
    let after_hash = app
        .save_scene_text(first, Some(&after_hash), "after")
        .unwrap();
    persist_replace_undo(
        app.project_root(),
        &ReplaceUndoFile {
            version: 1,
            operation_id: "scoped-undo".into(),
            entries: vec![ReplaceUndoEntry {
                scene_id: first,
                title: "Current".into(),
                before: "before".into(),
                after: "after".into(),
                after_hash,
            }],
        },
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    let first_buffer = format!("scene:{first}");
    let second_buffer = format!("scene:{second}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state
        .editor
        .seed_loaded_buffer(second_buffer.clone(), vec!["Unsaved other scene".into()]);
    state.editor.get_buffer_mut(&second_buffer).unwrap().dirty = true;

    assert!(state.undo_last_scoped_replace().is_err());
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "after");
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .lines(),
        ["Scratch"]
    );

    state.editor.get_buffer_mut(&second_buffer).unwrap().dirty = false;
    state.undo_last_scoped_replace().unwrap();
    assert_eq!(state.app.load_scene_text(first).unwrap().0, "before");
    let restored = state.editor.get_buffer(&first_buffer).unwrap();
    assert_eq!(restored.lines(), ["before"]);
    assert!(!restored.dirty);
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .lines(),
        ["Scratch"]
    );
}

#[test]
fn editor_selection_copy_cut_and_paste_preserve_multiline_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("N"), "N").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let saved_hash = app.load_scene_text(scene).unwrap().1;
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
        editor: DocumentBuffers::from(vec!["alpha".into(), "beta".into()]),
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
        pane_states: PaneStates::for_workspace(Workspace::Editor),
        pane_layout: None,
        restore_pane_layout: None,
        pane_bounds: pane_layout::PaneRect {
            x: 0,
            y: 1,
            width: 80,
            height: 18,
        },
    };
    state.set_focused_scene_identity(scene);
    state.editor.saved_hash = saved_hash;
    state.editor.dirty = false;
    state.editor.undo_stack = Vec::new();
    state.editor.redo_stack = Vec::new();
    state.cursor = (1, 2);
    state.scroll = 0;
    state.editor_selection = Some((0, 2));
    assert_eq!(state.selected_text().as_deref(), Some("pha\nbe"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.clipboard, "pha\nbe");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor, vec!["alta"]);
    assert_eq!(state.cursor, (0, 2));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor, vec!["alpha", "beta"]);
    assert!(state.editor.dirty);
}

#[test]
fn editor_shift_arrows_extend_and_plain_arrows_clear_selection() {
    let mut state = AppState {
        app: WriterApp::create_project(tempfile::tempdir().unwrap().path().join("N"), "N").unwrap(),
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
        editor: DocumentBuffers::from(vec!["hello".into()]),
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
        pane_states: PaneStates::for_workspace(Workspace::Editor),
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
    state.cursor = (0, 1);
    state.scroll = 0;
    state.editor_selection = None;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.selected_text().as_deref(), Some("e"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor_selection, None);
    assert_eq!(state.cursor, (0, 3));

    state
        .editor
        .replace_active(vec!["alpha".into(), "beta".into(), "gamma".into()]);
    state.cursor = (0, 0);
    state.select_all_text();
    let original = state.editor.to_vec();
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.editor_selection, None);
    assert_eq!(state.cursor, (1, 4));
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.cursor, (0, 4));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.cursor, (0, 5));
    assert_eq!(state.editor, original);
    assert!(!state.editor.dirty);
    assert!(state.editor.undo_stack.is_empty());
}

#[test]
fn editor_caret_remains_visible_after_select_all_and_arrow_navigation() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    let original = "alpha\nbeta\ngamma";
    app.save_scene_text(scene, Some(&expected_hash), original)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.select_all_text();
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();

    assert_eq!(state.cursor, (1, 4));
    assert_eq!(state.editor_selection, None);
    let area = state.editor_screen_area;
    let buffer = terminal.backend().buffer();
    let prose = (area.x + 3..area.x + 7)
        .map(|column| buffer[(column, area.y + 2)].symbol())
        .collect::<String>();
    assert_eq!(prose, "beta", "{screen}");
    let caret = &buffer[(area.x + 7, area.y + 2)];
    assert!(caret.symbol().chars().all(char::is_whitespace));
    assert_eq!(UnicodeWidthStr::width(caret.symbol()), 1);
    assert!(caret.modifier.contains(Modifier::REVERSED));
    assert!(
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .any(|cell| cell.modifier.contains(Modifier::REVERSED))
    );
    assert_eq!(state.editor.join("\n"), original);
    assert!(!state.editor.dirty);
    assert!(state.editor.undo_stack.is_empty());
}

#[test]
fn blank_editor_has_no_unattached_text_and_menu_survives_terminal_resizing() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.workspace = Workspace::Editor;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor, [""]);
    assert!(state.message.contains("No document is selected"));
    state.toggle_menu();
    for (width, height) in [(20, 6), (40, 10), (80, 24), (93, 36), (142, 60)] {
        let backend = ratatui::backend::TestBackend::new(width, height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    }
}

#[test]
fn insert_menu_offers_a_snippet_chooser_and_moves_configuration_to_tools() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.snippets.insert("greeting".into(), "Hello".into());
    state.user_snippets.insert("greeting".into(), "Hi".into());

    let insert = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Insert")
        .unwrap();
    state.menu = Some(MenuState {
        top: insert,
        selected: 0,
    });
    let insert_ids = state
        .menu_commands()
        .iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(insert_ids.contains(&"edit.snippet-insert"));
    assert!(
        !insert_ids
            .iter()
            .any(|id| id.starts_with("edit.snippet-") && *id != "edit.snippet-insert")
    );
    assert!(
        !insert_ids
            .iter()
            .any(|id| id.starts_with("edit.text-expansion"))
    );
    assert_eq!(
        displayed_command_label(&state, command_by_id("edit.snippet-insert").unwrap()),
        "Insert Snippet…"
    );

    let tools = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Tools")
        .unwrap();
    state.menu = Some(MenuState {
        top: tools,
        selected: 0,
    });
    let tool_ids = state
        .menu_commands()
        .iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(tool_ids.contains(&"edit.text-expansion"));
    assert!(tool_ids.contains(&"edit.text-expansion-user"));
    assert!(tool_ids.contains(&"edit.preferences"));
    assert!(tool_ids.contains(&"edit.snippet-list"));

    state
        .dispatch_registered_command_id("edit.snippet-list")
        .unwrap();
    let palette = state.command_palette.as_ref().unwrap();
    assert_eq!(palette.query, "snippet");
    assert!(
        palette
            .exclude_command_id
            .is_some_and(|id| id == "edit.snippet-list")
    );
    let palette_commands = command_palette_candidates(&palette.query);
    assert!(
        palette_commands
            .iter()
            .any(|command| command.id == "edit.snippet-save")
    );

    state.menu = None;
    state
        .dispatch_registered_command_id("edit.snippet-insert")
        .unwrap();
    assert_eq!(state.snippet_chooser.as_ref().unwrap().choices.len(), 2);
    state.handle_snippet_chooser_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE));
    state.handle_snippet_chooser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(state.snippet_chooser.is_none());
    assert_eq!(state.prompt, "snippet-user-insert greeting ");
    assert!(state.editor.iter().all(String::is_empty));
    state
        .execute_legacy_palette_command("snippet-user-insert greeting")
        .unwrap();
    assert_eq!(state.editor.join(""), "Hi");
}

#[test]
fn manuscript_and_reference_text_stay_contiguous_across_resizes_and_view_changes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let manuscript = "Maqrara opened the old book and found a note inside.\nA longer paragraph wraps without separating individual words or leaking past its pane.\n\nThe final paragraph remains visible after the blank line.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), manuscript).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let editor_surface = render_context_key(&state);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(201, 60)).unwrap();
    for (width, height) in [(177, 60), (80, 24), (201, 60)] {
        terminal.backend_mut().resize(width, height);
        terminal.clear().unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        // Narrow side-by-side layouts legitimately wrap sentences between words.
        // Check that words remain contiguous in terminal cells, which catches the
        // reported letter-spacing corruption without assuming a particular pane width.
        for word in [
            "Maqrara",
            "opened",
            "book",
            "found",
            "inside.",
            "longer",
            "paragraph",
            "wraps",
            "separating",
            "individual",
            "words",
            "leaking",
            "pane.",
        ] {
            assert!(
                screen.contains(word),
                "{width}x{height}, missing {word}: {screen:?}"
            );
        }

        state.open_reference_buffer(
            "test:reference-render".into(),
            None,
            "Reference Test".into(),
            "Reference text remains together on resize.".into(),
        );
        state.focus_other_pane();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let reference_screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(
            reference_screen.contains("Reference text")
                && reference_screen.contains("together")
                && reference_screen.contains("resize."),
            "{width}x{height}: {reference_screen:?}"
        );

        state.focus_editor_pane();
        state.workspace = Workspace::Reading;
        state.set_reading_text("Library-only text appears in its own reading pane.".into());
        state.message.clear();
        assert_ne!(render_context_key(&state), editor_surface);
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let reading_screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        for word in ["Library-only", "appears", "own", "reading", "pane."] {
            assert!(
                reading_screen.contains(word),
                "{width}x{height}, missing {word}: {reading_screen:?}"
            );
        }
        assert!(
            !reading_screen.contains(manuscript),
            "{width}x{height}: {reading_screen:?}"
        );

        state.workspace = Workspace::Editor;
        state.set_reading_text(String::new());
        state.help_panel = Some(HelpPanel {
            title: "Tutorial · Find your way around · 1/6".into(),
            lines: vec![
                "Lesson 1 complete".into(),
                "▶ Continue to Lesson 2 · press Enter".into(),
                "Esc: return to navigation".into(),
            ],
            scroll: 0,
        });
        assert_ne!(render_context_key(&state), editor_surface);
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let tutorial_screen = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(tutorial_screen.contains("Lesson 1 complete"));
        assert!(tutorial_screen.contains("▶ Continue to Lesson 2 · press Enter"));
        state.help_panel = None;
        state.menu = Some(MenuState {
            top: 0,
            selected: 0,
        });
        assert_ne!(render_context_key(&state), editor_surface);
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        state.menu = None;
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let after_menu_close = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        for word in ["Maqrara", "opened", "book", "found", "note"] {
            assert!(
                after_menu_close.contains(word),
                "{width}x{height}, missing {word}: {after_menu_close:?}"
            );
        }
    }

    let (_, saved_hash) = state.app.load_scene_text(scene).unwrap();
    assert_eq!(saved_hash, state.editor.saved_hash);
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, manuscript);
}

#[test]
fn removed_scenes_view_has_an_empty_state_and_returns_to_prior_selection() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Cards;
    state.refresh().unwrap();
    state.selected = scene_card_ids(&state)
        .iter()
        .position(|scene| *scene == second)
        .unwrap();

    state.toggle_removed_scenes().unwrap();
    assert!(state.removed_scenes_list);
    assert_eq!(scene_card_ids(&state), Vec::<SceneId>::new());
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("No removed scenes"));
    assert!(rendered.contains("Return to Outline"));
    assert!(!rendered.contains("Insert > New Scene"));

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(
        state.removed_scenes_list,
        "idle Esc leaves this view unchanged"
    );

    let scene_menu = OUTLINE_MENU_INDEX;
    state.open_menu_category(scene_menu);
    let return_command = state
        .menu_commands()
        .iter()
        .position(|command| {
            command.id == "scene.removed-list" && command.label == "Return to Outline"
        })
        .unwrap();
    state.menu.as_mut().unwrap().selected = return_command;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(!state.removed_scenes_list);
    assert_eq!(selected_scene_for_workspace(&state), Some(second));

    state.toggle_removed_scenes().unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(
        state.removed_scenes_list,
        "repeated idle Esc still leaves the view unchanged"
    );
    state
        .dispatch_registered_command_id("scene.removed-list")
        .unwrap();
    assert!(!state.removed_scenes_list);
    assert_eq!(selected_scene_for_workspace(&state), Some(second));
    assert_ne!(first, second);
}

#[test]
fn delete_key_routes_to_recoverable_list_removal_but_edits_text_in_editor() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pending_structural_node_removal.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(!state.app.get_content_unit(prose).unwrap().archived);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pending_scene_removal.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pending_scene_removal.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.pending_scene_removal.is_none());
    assert_eq!(state.app.get_scene(scene).unwrap().scene.title, "Opening");

    state.workspace = Workspace::Cards;
    state.refresh().unwrap();
    state.selected = scene_card_ids(&state)
        .iter()
        .position(|candidate| *candidate == scene)
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pending_scene_removal.is_some());

    state.pending_scene_removal = None;
    state.open_scene(scene).unwrap();
    state.editor.replace_active(vec!["abc".into()]);
    state.cursor = (0, 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor, vec!["ac"]);
    assert!(state.pending_scene_removal.is_none());
}

#[test]
fn external_text_file_opens_read_only_and_copies_selected_text_into_manuscript() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let external = directory.path().join("outside.org");
    let external_text = "* Research note\n\nA copied paragraph stays external.";
    fs::write(&external, external_text).unwrap();
    let original = fs::read(&external).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 48,
    };
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let external_pane_id = *state
        .pane_layout
        .as_ref()
        .unwrap()
        .panes()
        .iter()
        .find(|id| **id != 1)
        .unwrap();
    assert!(state.focus_manual_pane(external_pane_id));
    state
        .start_file_browser(FileBrowserPurpose::OpenTextFile)
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|(name, is_dir)| name == "outside.org" && !is_dir)
        .unwrap();

    assert_eq!(
        state.file_browser.as_ref().unwrap().target_pane_id,
        Some(external_pane_id),
        "Open Text File must retain the pane identity from command invocation"
    );
    // Simulate a focus change while the modal browser is active. Even if
    // a terminal event or future UI path changes workspace focus, the
    // selected file must return to the pane that invoked the browser.
    assert!(state.focus_manual_pane(1));

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();

    assert!(state.file_browser.is_none());
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.pane_states.focused_id(), external_pane_id);
    assert_eq!(state.pane_states.panes.len(), 2);
    state.menu = Some(MenuState {
        top: 0,
        selected: 0,
    });
    assert!(
        state
            .menu_commands()
            .iter()
            .any(|command| command.id == "file.close-reference")
    );
    assert!(state.focus_manual_pane(1));
    assert!(
        !state
            .menu_commands()
            .iter()
            .any(|command| command.id == "file.close-reference")
    );
    let manuscript_buffer = state.focused_registered_pane().unwrap().source_key.clone();
    state
        .dispatch_registered_command_id("file.close-reference")
        .unwrap();
    assert_eq!(
        state.focused_registered_pane().unwrap().source_key,
        manuscript_buffer,
        "invoking the contextual palette command from a manuscript pane must not close it"
    );
    assert!(
        state
            .message
            .contains("Focus a read-only external reference")
    );
    assert!(state.focus_manual_pane(external_pane_id));
    state.menu = None;
    let external_pane = state.focused_registered_pane().unwrap();
    assert!(external_pane.content.is_empty());
    assert_eq!(
        state
            .editor
            .get_buffer(&external_pane.source_key)
            .unwrap()
            .join("\n"),
        external_text
    );
    assert_eq!(
        state.last_file_browser_directory.as_deref(),
        Some(directory.path()),
        "the successful open should remember the shared file-browser directory"
    );
    state.save_session().unwrap();
    let saved_session: SessionSnapshot =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert_eq!(
        saved_session.last_file_browser_directory.as_deref(),
        Some(directory.path().to_str().unwrap()),
        "the shared file-browser directory should persist in the project session"
    );
    let mut reopened_state = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened_state.restore_session().unwrap();
    assert_eq!(
        reopened_state.last_file_browser_directory.as_deref(),
        Some(directory.path()),
        "file browser dialogs should retain the last directory after reopening WIDE"
    );
    state
        .start_file_browser(FileBrowserPurpose::OpenTextFile)
        .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().current_dir,
        directory.path(),
        "the next Open Text File browser should start in the last external directory"
    );
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    state
        .start_file_browser(FileBrowserPurpose::InsertPicture)
        .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().current_dir,
        directory.path(),
        "Insert Picture must share the last location selected in Open Text File"
    );
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    state
        .start_file_browser(FileBrowserPurpose::SaveBufferAs)
        .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().current_dir,
        directory.path(),
        "save/export-style dialogs must share the last used file-browser directory"
    );
    state.file_browser = None;
    state.last_file_browser_directory = Some(directory.path().join("removed-folder"));
    state
        .start_file_browser(FileBrowserPurpose::OpenTextFile)
        .unwrap();
    let expected_fallback = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_dir())
        .unwrap_or(std::env::current_dir().unwrap());
    assert_eq!(
        state.file_browser.as_ref().unwrap().current_dir,
        expected_fallback,
        "a missing remembered directory should fall back to the home directory safely"
    );
    state.file_browser = None;
    assert_eq!(state.app.list_reading_documents().unwrap().len(), 0);
    assert!(!state.editor.dirty);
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
    assert_eq!(
        state.clipboard,
        "* Research note\n\nA copied paragraph stays external."
    );
    assert_eq!(
        state.pending_terminal_clipboard.as_deref(),
        Some("* Research note\n\nA copied paragraph stays external.")
    );
    assert_eq!(
        terminal_clipboard_sequence_for("A ✓", false),
        Some("\x1b]52;c;QSDinJM=\x07".into())
    );
    assert_eq!(
        terminal_clipboard_sequence_for("A ✓", true),
        Some("\x1bPtmux;\x1b\x1b]52;c;QSDinJM=\x07\x1b\\".into())
    );
    assert!(
        terminal_clipboard_sequence_for(&"x".repeat(MAX_OSC52_PAYLOAD_BYTES * 3 / 4 + 1), false)
            .is_none()
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(
        state
            .editor
            .join("\n")
            .contains("* Research note\n\nA copied paragraph stays external.")
    );
    state.save().unwrap();
    assert_eq!(fs::read(&external).unwrap(), original);

    // External text is a pane buffer, not a secondary-pane feature. Open
    // the same source in Pane 1 and keep its focus, selection and read-only
    // behavior through the common focused-pane path.
    assert!(state.focus_manual_pane(1));
    let pane_count = state.pane_states.panes.len();
    let primary_reference = directory.path().join("primary-reference.org");
    fs::write(&primary_reference, external_text).unwrap();
    state
        .open_external_text_file(&primary_reference, state.pane_states.focused_id())
        .unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.pane_states.panes.len(), pane_count);
    let external_pane = state.focused_external_text_pane().unwrap();
    let external_key = external_pane.source_key.clone();
    assert_eq!(
        state.editor.get_buffer(&external_key).unwrap().join("\n"),
        external_text
    );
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
    assert_eq!(state.clipboard, external_text);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.editor.get_buffer(&external_key).unwrap().join("\n"),
        external_text,
        "external reference text stays read-only in every pane"
    );
    assert_eq!(
        fs::read_to_string(primary_reference).unwrap(),
        external_text
    );
}

#[test]
fn edit_menu_exposes_working_selection_clipboard_and_undo_actions() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "alpha beta")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let run_edit_menu = |state: &mut AppState, command_id: &str| {
        state.open_menu_category(1);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == command_id)
            .unwrap_or_else(|| panic!("{command_id} is absent from the Edit menu"));
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    run_edit_menu(&mut state, "edit.select-all");
    assert_eq!(state.selected_text().as_deref(), Some("alpha beta"));
    run_edit_menu(&mut state, "edit.copy-selection");
    assert_eq!(state.clipboard, "alpha beta");
    run_edit_menu(&mut state, "edit.cut-selection");
    assert_eq!(state.editor.join("\n"), "");
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), "alpha beta");
    run_edit_menu(&mut state, "edit.redo");
    assert_eq!(state.editor.join("\n"), "");
    run_edit_menu(&mut state, "edit.undo");
    run_edit_menu(&mut state, "edit.select-all");
    state.editor_selection = None;
    state.cursor = (0, 0);
    run_edit_menu(&mut state, "edit.paste-clipboard");
    assert_eq!(state.editor.join("\n"), "alpha betaalpha beta");
}

#[test]
fn edit_menu_selects_unicode_words_and_multiline_paragraphs_without_editing_text() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "Café's story continues. On this line!\ncontinues here.\n\nA second paragraph.";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let run_edit_menu = |state: &mut AppState, command_id: &str| {
        state.open_menu_category(1);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == command_id)
            .unwrap_or_else(|| panic!("{command_id} is absent from the Edit menu"));
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    state.cursor = (0, 2);
    run_edit_menu(&mut state, "edit.select-word");
    assert_eq!(state.selected_text().as_deref(), Some("Café's"));
    assert!(state.message.starts_with("Selected word"));

    state.editor_selection = None;
    state.cursor = (0, "Café's story continues. ".graphemes(true).count());
    run_edit_menu(&mut state, "edit.select-sentence");
    assert_eq!(state.selected_text().as_deref(), Some("On this line!"));

    state.editor_selection = None;
    state.cursor = (1, 2);
    run_edit_menu(&mut state, "edit.select-paragraph");
    assert_eq!(
        state.selected_text().as_deref(),
        Some("Café's story continues. On this line!\ncontinues here.")
    );
    assert!(state.message.starts_with("Selected paragraph"));
    assert_eq!(state.editor.join("\n"), source);

    state.editor_selection = None;
    state.cursor = (2, 0);
    run_edit_menu(&mut state, "edit.select-paragraph");
    assert!(state.selected_text().is_none());
    assert!(state.message.contains("non-empty paragraph"));

    state.editor_selection = None;
    state.cursor = (0, 0);
    state.narrowed_passage = Some((0, "Café's".len()));
    run_edit_menu(&mut state, "edit.select-paragraph");
    assert!(state.selected_text().is_none());
    assert!(state.message.contains("outside the narrowed passage"));
    assert_eq!(state.editor.join("\n"), source);
}

#[test]
fn edit_menu_deletes_word_sentence_and_paragraph_with_undo() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "The quick fox. Another sentence.\n\nSecond paragraph.\n\nLast.";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let run_edit_menu = |state: &mut AppState, command_id: &str| {
        state.open_menu_category(1);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == command_id)
            .unwrap_or_else(|| panic!("{command_id} is absent from the Edit menu"));
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    state.cursor = (0, 4);
    run_edit_menu(&mut state, "edit.delete-word");
    assert_eq!(
        state.editor.join("\n"),
        "The fox. Another sentence.\n\nSecond paragraph.\n\nLast."
    );
    assert!(state.message.starts_with("Selection deleted"));
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);

    state.cursor = (0, 18);
    run_edit_menu(&mut state, "edit.delete-sentence");
    assert_eq!(
        state.editor.join("\n"),
        "The quick fox.\n\nSecond paragraph.\n\nLast."
    );
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);

    state.cursor = (2, 2);
    run_edit_menu(&mut state, "edit.delete-paragraph");
    assert_eq!(
        state.editor.join("\n"),
        "The quick fox. Another sentence.\n\nLast."
    );
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);

    state.cursor = (0, 2);
    run_edit_menu(&mut state, "edit.delete-paragraph");
    assert_eq!(state.editor.join("\n"), "Second paragraph.\n\nLast.");
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);

    state.cursor = (4, 2);
    run_edit_menu(&mut state, "edit.delete-paragraph");
    assert_eq!(
        state.editor.join("\n"),
        "The quick fox. Another sentence.\n\nSecond paragraph."
    );
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);
}

#[test]
fn edit_menu_joins_adjacent_paragraphs_undoably_and_persists() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "First paragraph.\n\nSecond paragraph with é.\n\nLast.";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let run_edit_menu = |state: &mut AppState, command_id: &str| {
        state.open_menu_category(1);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == command_id)
            .unwrap_or_else(|| panic!("{command_id} is absent from the Edit menu"));
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    state.cursor = (0, 2);
    run_edit_menu(&mut state, "edit.join-paragraphs");
    let joined_next = "First paragraph. Second paragraph with é.\n\nLast.";
    assert_eq!(state.editor.join("\n"), joined_next);
    assert!(state.message.starts_with("Paragraphs joined"));
    state.dispatch_registered(CommandAction::Save).unwrap();
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        joined_next
    );
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);

    state.cursor = (4, 2);
    run_edit_menu(&mut state, "edit.join-paragraphs");
    assert_eq!(
        state.editor.join("\n"),
        "First paragraph.\n\nSecond paragraph with é. Last."
    );
    run_edit_menu(&mut state, "edit.undo");
    assert_eq!(state.editor.join("\n"), source);

    state.editor.replace_active(vec!["Only paragraph.".into()]);
    state.cursor = (0, 2);
    run_edit_menu(&mut state, "edit.join-paragraphs");
    assert_eq!(state.editor.join("\n"), "Only paragraph.");
    assert!(state.message.contains("no adjacent paragraph"));
}

#[test]
fn edit_menu_duplicates_selection_or_paragraph_with_undo_and_persistence() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "alpha beta\n\ngamma")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let run_duplicate = |state: &mut AppState| {
        state.open_menu_category(1);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == "edit.duplicate-selection")
            .unwrap();
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    state.editor_selection = Some((0, 6));
    state.cursor = (0, 10);
    run_duplicate(&mut state);
    assert_eq!(state.editor.join("\n"), "alpha betabeta\n\ngamma");
    assert!(state.message.starts_with("Duplicated selection"));
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "alpha beta\n\ngamma");

    state.editor_selection = None;
    state.cursor = (0, 2);
    run_duplicate(&mut state);
    assert_eq!(state.editor.join("\n"), "alpha beta\nalpha beta\n\ngamma");
    assert!(state.message.starts_with("Duplicated paragraph"));
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "alpha beta\n\ngamma");

    state.cursor = (2, 2);
    run_duplicate(&mut state);
    assert_eq!(state.editor.join("\n"), "alpha beta\n\ngamma\ngamma");
    let saved_hash = state.app.load_scene_text(scene).unwrap().1;
    state
        .app
        .save_scene_text(scene, Some(&saved_hash), &state.editor.join("\n"))
        .unwrap();
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "alpha beta\n\ngamma\ngamma"
    );

    state.editor.replace_active(vec![String::new()]);
    state.cursor = (0, 0);
    state.editor_selection = None;
    state.editor.dirty = false;
    run_duplicate(&mut state);
    assert_eq!(state.editor.join("\n"), "");
    assert!(!state.editor.dirty);
    assert!(state.message.contains("non-empty paragraph"));
}

#[test]
fn sentence_selection_keeps_common_abbreviations_quotes_and_paragraph_boundaries() {
    let source = "Dr. Moss replied, ‘I agree.’ Next!\n\nFinal sentence.";
    let ranges = editor_sentence_ranges(source);
    let sentences = ranges
        .iter()
        .map(|range| &source[range.clone()])
        .collect::<Vec<_>>();
    assert_eq!(
        sentences,
        ["Dr. Moss replied, ‘I agree.’", "Next!", "Final sentence."]
    );
}

#[test]
fn format_menu_actions_indent_unwrap_change_case_and_undo() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(
        scene,
        Some(&hash),
        "the FIRST line wraps\nacross lines but keeps its words",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let run_menu = |state: &mut AppState, menu_index: usize, command_id: &str| {
        state.open_menu_category(menu_index);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == command_id)
            .unwrap_or_else(|| panic!("{command_id} is absent from menu {menu_index}"));
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    state.cursor = (0, 0);
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.indent");
    assert!(
        state.editor[0].starts_with("\u{00a0}\u{00a0}\u{00a0}\u{00a0}the FIRST"),
        "{} / {:?}",
        state.message,
        state.editor
    );
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.unindent");
    assert_eq!(state.editor[0], "the FIRST line wraps");

    state.editor_selection = Some((0, 0));
    state.cursor = (0, 9);
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.uppercase");
    assert_eq!(state.editor[0], "THE FIRST line wraps");
    run_menu(&mut state, 1, "edit.undo");
    assert_eq!(state.editor[0], "the FIRST line wraps");

    state.editor_selection = None;
    state.cursor = (0, 0);
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.title-case");
    assert_eq!(state.editor[0], "The FIRST line wraps");
    assert_eq!(state.cursor, (0, 4));
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.lowercase");
    assert_eq!(state.editor[0], "The first line wraps");

    let wrapped = format!("{}\nsecond line", "word ".repeat(18).trim_end());
    let unwrapped = format!("{} second line", "word ".repeat(18).trim_end());
    state.editor.replace_active(vec![wrapped.clone()]);
    state.cursor = (0, 0);
    state.editor_selection = None;
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.reflow-paragraph");
    assert_eq!(state.editor.join("\n"), unwrapped);
    run_menu(&mut state, 1, "edit.undo");
    assert_eq!(state.editor.join("\n"), wrapped);

    state.editor.replace_active(vec![
        "First imported line".into(),
        "continues here.".into(),
        String::new(),
        "Second paragraph".into(),
        "continues too.".into(),
    ]);
    state.editor_selection = Some((0, 0));
    state.cursor = (4, grapheme_count("continues too."));
    run_menu(&mut state, FORMAT_MENU_INDEX, "edit.reflow-paragraph");
    assert_eq!(
        state.editor.join("\n"),
        "First imported line continues here.\n\nSecond paragraph continues too."
    );
    run_menu(&mut state, 1, "edit.undo");
    assert_eq!(
        state.editor.join("\n"),
        "First imported line\ncontinues here.\n\nSecond paragraph\ncontinues too."
    );
}

#[test]
fn unwrap_paragraph_preserves_boundaries_explicit_breaks_and_words() {
    let source = concat!(
        "A hard-wrapped line ends\n",
        "with a hyphen-\n",
        "ated word,\n",
        "and punctuation.\n\n",
        "# A heading\n",
        "## A subheading\n",
        "\tpreserve tab-indented code\n",
        "- first list item\n",
        "continued on this line\n",
        "- second list item\n\n",
        "An intentional break  \n",
        "stays on a new line.\n\n",
        "A fenced block follows:\n",
        "```text\n",
        "keep\n",
        "these lines\n",
        "```\n",
        "| A | B |\n",
        "| --- | --- |\n",
        "| x | y |\n\n",
        "A final soft\n",
        "wrap ends here."
    );
    let expected = concat!(
        "A hard-wrapped line ends with a hyphen- ated word, and punctuation.\n\n",
        "# A heading\n",
        "## A subheading\n",
        "\tpreserve tab-indented code\n",
        "- first list item continued on this line\n",
        "- second list item\n\n",
        "An intentional break  \n",
        "stays on a new line.\n\n",
        "A fenced block follows:\n",
        "```text\n",
        "keep\n",
        "these lines\n",
        "```\n",
        "| A | B |\n",
        "| --- | --- |\n",
        "| x | y |\n\n",
        "A final soft wrap ends here."
    );
    assert_eq!(unwrap_hard_wrapped_prose(source), expected);
}

#[test]
fn case_conversion_changes_current_word_and_advances_without_losing_undo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "élan ßETa! next")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 1);

    state.transform_text_case("upper");
    assert_eq!(state.editor.join("\n"), "ÉLAN ßETa! next");
    assert_eq!(state.cursor, (0, 5));

    state.transform_text_case("title");
    assert_eq!(state.editor.join("\n"), "ÉLAN SSeta! next");
    assert_eq!(state.cursor, (0, 12));
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "ÉLAN ßETa! next");

    state.cursor = (0, 0);
    state.transform_text_case("upper");
    assert_eq!(state.cursor, (0, 5));
    assert!(state.message.contains("no changes needed"));

    state.cursor = (0, 4);
    state.transform_text_case("lower");
    assert_eq!(state.editor.join("\n"), "ÉLAN ßETa! next");
    assert_eq!(state.cursor, (0, 4));
    assert!(state.message.contains("cursor on a word"));

    state.cursor = (0, 5);
    state.narrowed_passage = Some((0, "ÉLAN".len()));
    state.transform_text_case("title");
    assert_eq!(state.editor.join("\n"), "ÉLAN ßETa! next");
    assert_eq!(state.cursor, (0, 5));
    assert!(state.message.contains("outside the narrowed passage"));

    state.narrowed_passage = None;
    state
        .editor
        .replace_active(vec!["THis HAppens-with WORDS".into()]);
    state.editor_selection = Some((0, 0));
    state.cursor = (0, 23);
    state.transform_text_case("title");
    assert_eq!(state.editor.join("\n"), "This Happens-With Words");
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "THis HAppens-with WORDS");
}

#[test]
fn insert_date_time_and_file_are_menu_driven_undoable_and_leave_sources_unchanged() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "Opening").unwrap();

    let source = directory.path().join("inserted.md");
    let source_text = "\nImported quotation, kept in its source file.";
    fs::write(&source, source_text).unwrap();
    let original_source = fs::read(&source).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, "Opening".graphemes(true).count());
    state.editor_preferences.time_zone = "utc".into();
    state.open_menu_category(2);
    let date_time = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "edit.insert-date-time")
        .unwrap();
    state.menu.as_mut().unwrap().selected = date_time;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.editor.join("\n").contains(" UTC"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "Opening");

    for (command_id, expected_label) in [
        ("edit.insert-date", "Inserted date"),
        ("edit.insert-time", "Inserted time"),
    ] {
        state.open_menu_category(2);
        let selected = state
            .menu_visible_entries()
            .iter()
            .position(|command| command.id == command_id)
            .unwrap();
        state.menu.as_mut().unwrap().selected = selected;
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
        assert!(state.message.contains(expected_label));
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
        )
        .unwrap();
        assert_eq!(state.editor.join("\n"), "Opening");
    }

    state.open_menu_category(2);
    let insert_file = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "edit.insert-file")
        .unwrap();
    state.menu.as_mut().unwrap().selected = insert_file;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|(name, is_dir)| name == "inserted.md" && !is_dir)
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(state.file_browser.is_none());
    assert_eq!(
        state.editor.join("\n"),
        "Opening\nImported quotation, kept in its source file."
    );
    assert_eq!(fs::read(&source).unwrap(), original_source);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "Opening");
}

#[test]
fn regional_date_time_formats_are_deterministic_and_custom_patterns_validate() {
    let date = time::Date::from_calendar_date(2026, time::Month::November, 6).unwrap();
    let stamp = date.with_hms(13, 5, 0).unwrap().assume_utc();
    let mut preferences = EditorPreferences {
        time_zone: "utc".into(),
        ..EditorPreferences::default()
    };
    assert_eq!(
        format_insert_date_time(
            stamp,
            &preferences,
            "en-GB",
            None,
            DateTimeInsertion::DateAndTime
        )
        .unwrap(),
        "06/11/2026 13:05 UTC"
    );
    preferences.date_format = "en-US".into();
    preferences.time_format = "12-hour".into();
    assert_eq!(
        format_insert_date_time(
            stamp,
            &preferences,
            "en-US",
            None,
            DateTimeInsertion::DateAndTime
        )
        .unwrap(),
        "11/06/2026 1:05 pm UTC"
    );
    preferences.date_format = "european".into();
    assert_eq!(
        format_insert_date_time(stamp, &preferences, "de", None, DateTimeInsertion::Date).unwrap(),
        "06.11.2026"
    );
    preferences.date_format = "korean".into();
    assert_eq!(
        format_insert_date_time(stamp, &preferences, "ko", None, DateTimeInsertion::Date).unwrap(),
        "2026.11.06"
    );
    preferences.date_format = "iso".into();
    assert_eq!(
        format_insert_date_time(stamp, &preferences, "en-GB", None, DateTimeInsertion::Date)
            .unwrap(),
        "2026-11-06"
    );
    preferences.date_format = "long".into();
    assert_eq!(
        format_insert_date_time(stamp, &preferences, "fr", None, DateTimeInsertion::Date).unwrap(),
        "6 novembre 2026"
    );
    preferences.date_format = "custom".into();
    preferences.custom_date_format = "d MMM yy".into();
    assert_eq!(
        format_insert_date_time(stamp, &preferences, "en-GB", None, DateTimeInsertion::Date)
            .unwrap(),
        "6 Nov 26"
    );
    assert!(validate_custom_date_format("dd/MM/yyyy").is_ok());
    assert!(validate_custom_date_format("yyyy-MM").is_err());
    assert!(validate_custom_date_format("dd/MM/yyyy/QQ").is_err());
}

#[test]
fn view_menu_keeps_switch_view_available_outside_the_editor() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Cards);
    let view_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    state.open_menu_category(view_index);
    let ids = state
        .menu_commands()
        .iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    // The retained authoring pane still owns manuscript display options
    // while its current view is Scene Cards.
    assert!(ids.contains(&"view.formatting-marks"));
    assert!(ids.contains(&"view.reference-outline"));
    assert!(ids.contains(&"window.maximize"));
    assert!(ids.contains(&"window.split-side-by-side"));
    assert!(ids.contains(&"window.split-top-bottom"));
    assert!(ids.contains(&"window.switch-view"));
    assert!(ids.contains(&"command.palette-open"));

    state.menu.as_mut().unwrap().selected = ids
        .iter()
        .position(|id| *id == "window.switch-view")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.command_palette.as_ref().unwrap().view_only);
    let view_candidates = scoped_palette_candidates(state.command_palette.as_ref().unwrap())
        .into_iter()
        .map(|command| command.id)
        .collect::<BTreeSet<_>>();
    for workspace in Workspace::ALL {
        if let Some(command) = command_for_workspace(workspace) {
            assert!(
                view_candidates.contains(command.id),
                "Switch View omitted the registered {} workspace",
                workspace.title()
            );
        } else {
            // Character Reference is context-specific rather than a
            // generic workspace destination: it requires a selected
            // character and is opened from that character's workspace.
            assert_eq!(workspace, Workspace::CharacterReference);
            let reference = command_by_id("view.character-reference").unwrap();
            assert_eq!(reference.action, CommandAction::OpenCharacterReference);
        }
    }
    state.command_palette.as_mut().unwrap().query = "Outline".into();
    let palette = state.command_palette.as_ref().unwrap();
    let outline = scoped_palette_candidates(palette)
        .iter()
        .position(|command| command.id == "view.outline")
        .unwrap();
    state.command_palette.as_mut().unwrap().selected = outline;
    handle_command_palette_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
}

#[test]
fn older_editor_preferences_default_to_rendered_manuscript_view() {
    let directory = tempfile::tempdir().unwrap();
    let config_dir = directory.path().join(".writers-ide");
    fs::create_dir_all(&config_dir).unwrap();
    fs::write(
            config_dir.join("editor-preferences.toml"),
            "[editor]\nline_ending = 'lf'\nindentation = 'tabs'\nindent_width = 4\ncontextual_help = true\n",
        )
        .unwrap();

    let loaded = load_editor_preferences(directory.path()).unwrap();
    assert!(loaded.rendered_markdown);

    fs::write(
            config_dir.join("editor-preferences.toml"),
            "[editor]\nline_ending = 'lf'\nindentation = 'tabs'\nindent_width = 4\ncontextual_help = true\nrendered_markdown = false\n",
        )
        .unwrap();
    assert!(
        !load_editor_preferences(directory.path())
            .unwrap()
            .rendered_markdown
    );
    let loaded = load_editor_preferences(directory.path()).unwrap();
    assert!(loaded.automatic_backups);
    assert_eq!(loaded.backup_interval_minutes, 15);
    assert_eq!(loaded.backup_retention, 24);
    assert!(loaded.backup_on_exit);
    assert!(loaded.backup_on_close);
    assert!(loaded.backup_changed_only);
}

#[test]
fn formatting_marks_are_display_only_toggle_and_persist() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["A line".into(), String::new(), "\tB line".into()]);
    state.editor.dirty = true;
    let original = state.editor.to_vec();

    let view_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    assert!(MENU_COMMON_COMMANDS[view_menu].contains(&"view.formatting-marks"));
    let command = command_by_id("view.formatting-marks").unwrap();
    assert_eq!(command.category, "View");
    assert_eq!(
        displayed_command_label(&state, command),
        "Show Formatting Marks"
    );
    assert_eq!(formatting_line_marker("A line", Some("")), Some("¶"));
    assert_eq!(formatting_line_marker("", Some("B line")), Some("¶"));
    assert_eq!(formatting_line_marker("A line", Some("B line")), Some("↵"));
    assert_eq!(formatting_line_marker("last line", None), None);

    state
        .dispatch_registered(CommandAction::ToggleFormattingMarks)
        .unwrap();
    assert!(state.editor_display().show_formatting_marks);
    assert_eq!(
        displayed_command_label(&state, command),
        "Hide Formatting Marks"
    );
    assert_eq!(state.editor, original);
    assert!(state.editor.dirty);
    assert!(!state.message.contains("unsaved"));

    let stored = load_editor_preferences(state.app.project_root()).unwrap();
    assert!(!stored.show_formatting_marks);
    let session: SessionSnapshot =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert!(
        session.pane_view_states[0]
            .display
            .unwrap()
            .show_formatting_marks
    );
    state
        .dispatch_registered(CommandAction::ToggleFormattingMarks)
        .unwrap();
    assert!(!state.editor_display().show_formatting_marks);
    assert_eq!(state.editor, original);
    assert!(state.editor.dirty);
    assert!(
        !load_editor_preferences(state.app.project_root())
            .unwrap()
            .show_formatting_marks
    );
}

#[test]
fn editor_coalesces_adjacent_graphemes_without_crossing_style_boundaries() {
    let normal = Style::default();
    let cursor = normal.add_modifier(Modifier::REVERSED);
    let mut spans = Vec::new();

    push_coalesced_editor_span(&mut spans, "  ", normal);
    push_coalesced_editor_span(&mut spans, "The ", normal);
    push_coalesced_editor_span(&mut spans, "é", cursor);
    push_coalesced_editor_span(&mut spans, "lan", normal);

    assert_eq!(spans.len(), 3);
    assert_eq!(spans[0].content, "  The ");
    assert_eq!(spans[0].style, normal);
    assert_eq!(spans[1].content, "é");
    assert_eq!(spans[1].style, cursor);
    assert_eq!(spans[2].content, "lan");
    assert_eq!(spans[2].style, normal);
}

#[test]
fn pasted_text_with_unsupported_syntax_keeps_inline_formatting_in_rendered_editor() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Pasted text", 0).unwrap();
    let source = "Pasted &amp; Org text with **bold** and *italic* formatting.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.dirty = false;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let cells = terminal.backend().buffer().content();
    let screen = cells.iter().map(|cell| cell.symbol()).collect::<String>();
    assert!(screen.contains("Pasted &amp; Org text with bold and italic formatting."));
    assert!(!screen.contains("**bold**"));
    assert!(!screen.contains("*italic*"));
    let styled_word = |word: &str| {
        cells
            .windows(word.len())
            .find(|window| window.iter().map(|cell| cell.symbol()).collect::<String>() == word)
            .unwrap_or_else(|| panic!("rendered terminal did not contain {word:?}"))
    };
    assert!(styled_word("bold")[0].modifier.contains(Modifier::BOLD));
    assert!(styled_word("italic")[0].modifier.contains(Modifier::ITALIC));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, source);
}

#[test]
fn editor_wrap_metrics_match_the_rendered_caret_and_word_wrapping() {
    let prefs = EditorPreferences::default();
    for (text, cursor, width) in [
        ("one two three four five", (0, 17), 10),
        ("12345678", (0, 8), 10),
        ("12345678 abc", (0, 8), 10),
        ("wide 界界 words", (0, 7), 8),
        ("\tindent words", (0, 8), 8),
    ] {
        let lines = render_editor_lines(EditorRenderOptions {
            text,
            start: 0,
            projection: None,
            cursor,
            selection: None,
            diagnostic_highlight: None,
            spelling: None,
            mentions: &[],
            preferences: &prefs,
            display: EditorDisplay::from(&prefs),
            focused: true,
            line_marker: true,
            scroll: 0,
        });
        let (height, caret_row) = editor_wrapped_line_metrics(&lines[0], width, true);
        let area = Rect::new(0, 0, width as u16, height as u16);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        ratatui::widgets::Widget::render(
            Paragraph::new(lines).wrap(Wrap { trim: false }),
            area,
            &mut buffer,
        );
        assert!(
            buffer
                .content()
                .chunks(width)
                .nth(caret_row)
                .unwrap()
                .iter()
                .any(|cell| cell.modifier.contains(Modifier::REVERSED)),
            "{text:?}"
        );
    }
}

#[test]
fn editor_scroll_follows_wrapped_semantic_text_and_empty_rows() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "**alpha beta gamma delta**\n\n\nlast";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_viewport_width = 10;
    state.editor_viewport_height = 2;
    state.cursor = (3, 4);
    state.ensure_editor_cursor_visible();
    let projection = story_document::SemanticDocument::parse(source).editable_projection();
    let lines = render_editor_lines(EditorRenderOptions {
        text: &projection.text,
        start: 0,
        projection: Some(&projection),
        cursor: (3, 4),
        selection: None,
        diagnostic_highlight: None,
        spelling: None,
        mentions: &[],
        preferences: &state.editor_preferences,
        display: state.editor_display(),
        focused: true,
        line_marker: true,
        scroll: 0,
    });
    let area = Rect::new(0, 0, 10, 2);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    ratatui::widgets::Widget::render(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((state.scroll as u16, 0)),
        area,
        &mut buffer,
    );
    assert!(
        buffer
            .content()
            .iter()
            .any(|cell| cell.modifier.contains(Modifier::REVERSED))
    );
    assert!(
        state.scroll >= 4,
        "wrapped prose and empty paragraphs must count as visual rows"
    );
}

#[test]
fn rendered_editor_navigation_and_typing_map_to_canonical_markdown_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "**bold** and *café* 🙂";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_preferences.rendered_markdown = true;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), source);
    assert!(
        !state.editor.dirty,
        "backspace at the visible start is a no-op"
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('X'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "**Xbold** and *café* 🙂");
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), source);

    state.editor_selection = None;
    state.cursor = (0, 0);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        editor_position_byte(&state.editor, state.cursor.0, state.cursor.1),
        3
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        editor_position_byte(&state.editor, state.cursor.0, state.cursor.1),
        4
    );
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        editor_position_byte(&state.editor, state.cursor.0, state.cursor.1),
        3
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.selected_text().as_deref(), Some("o"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.clipboard, "o");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "**bld** and *café* 🙂");
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), source);

    state.editor_selection = None;
    state.cursor = (0, 0);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "**old** and *café* 🙂");
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), source);

    state.cursor = (0, 0);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('Y'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "**boYld** and *café* 🙂");
    assert!(state.editor.dirty);
}

#[test]
fn semantic_format_commands_edit_selected_prose_and_remain_undoable_in_rendered_view() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "A **bold** and *italic* line.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.dirty = false;
    state.editor_preferences.rendered_markdown = true;

    let bold = command_by_id("edit.bold-selection").unwrap();
    let italic = command_by_id("edit.italic-selection").unwrap();
    assert_eq!(bold.category, "Format");
    assert_eq!(italic.category, "Format");
    let format_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Format")
        .unwrap();
    assert!(MENU_COMMON_COMMANDS[format_menu].contains(&bold.id));
    assert!(MENU_COMMON_COMMANDS[format_menu].contains(&italic.id));
    assert!(bold.default_shortcuts.is_empty());
    assert!(italic.default_shortcuts.is_empty());

    let start = source.find("bold").unwrap();
    let end = start + "bold".len();
    state.editor_selection = Some(editor_position_from_byte(source, start).unwrap());
    state.cursor = editor_position_from_byte(source, end).unwrap();
    state
        .dispatch_registered(CommandAction::ToggleItalicSelection)
        .unwrap();
    assert_eq!(state.editor.join("\n"), "A ***bold*** and *italic* line.");
    assert_eq!(state.selection_bounds(), Some(((0, 5), (0, 9))));
    state.editor_selection = None;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("bold"));
    assert!(!screen.contains("***"));
    let cells = terminal.backend().buffer().content();
    let rendered_bold = cells
        .windows(4)
        .find(|window| window.iter().map(|cell| cell.symbol()).collect::<String>() == "bold");
    let rendered_bold = rendered_bold.expect("formatted text is rendered in the editor");
    assert!(rendered_bold[0].modifier.contains(Modifier::BOLD));
    assert!(rendered_bold[0].modifier.contains(Modifier::ITALIC));
    state.editor_selection = Some(editor_position_from_byte(&state.editor.join("\n"), 5).unwrap());

    state.undo_edit();
    assert_eq!(state.editor.join("\n"), source);
    assert!(
        state.editor.dirty,
        "undo remains an unsaved manuscript change"
    );
    state
        .dispatch_registered(CommandAction::ToggleItalicSelection)
        .unwrap();
    state.save().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A ***bold*** and *italic* line."
    );

    state
        .dispatch_registered(CommandAction::ToggleItalicSelection)
        .unwrap();
    assert_eq!(state.editor.join("\n"), source);
    state.save().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, source);

    state
        .dispatch_registered(CommandAction::ToggleBoldSelection)
        .unwrap();
    assert_eq!(state.editor.join("\n"), "A bold and *italic* line.");
    state.save().unwrap();

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "A bold and *italic* line."
    );
}

#[test]
fn collapsed_caret_formatting_persists_combines_toggles_and_follows_cursor() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "plain **bold** and *italic*";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, 0);

    state
        .dispatch_registered(CommandAction::ToggleBoldSelection)
        .unwrap();
    state.insert_text_at_cursor("A").unwrap();
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .insertion_format
            .armed
    );

    state
        .dispatch_registered(CommandAction::ToggleItalicSelection)
        .unwrap();
    state.insert_text_at_cursor("B").unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    state.editor_preferences.rendered_markdown = true;
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let projection =
        story_document::SemanticDocument::parse(state.editor.join("\n")).rendered_projection();
    let style_of = |needle: &str| {
        let start = projection.text.find(needle).unwrap();
        projection
            .graphemes
            .iter()
            .find(|grapheme| grapheme.display.start == start)
            .unwrap()
            .style
    };
    assert!(style_of("A").bold, "source={:?}", state.editor.join("\\n"));
    assert!(
        style_of("B").bold && style_of("B").italic,
        "source={:?}",
        state.editor.join("\\n")
    );

    state
        .dispatch_registered(CommandAction::ToggleBoldSelection)
        .unwrap();
    state.insert_text_at_cursor("C").unwrap();
    let after_toggle =
        story_document::SemanticDocument::parse(state.editor.join("\n")).rendered_projection();
    let c_start = after_toggle.text.find('C').unwrap();
    let c_style = after_toggle
        .graphemes
        .iter()
        .find(|grapheme| grapheme.display.start == c_start)
        .unwrap()
        .style;
    assert!(!c_style.bold);
    assert!(c_style.italic);

    state
        .dispatch_registered(CommandAction::ToggleItalicSelection)
        .unwrap();
    state.insert_text_at_cursor("D").unwrap();
    let after_all_off =
        story_document::SemanticDocument::parse(state.editor.join("\n")).rendered_projection();
    let d_start = after_all_off.text.find('D').unwrap();
    let d_style = after_all_off
        .graphemes
        .iter()
        .find(|grapheme| grapheme.display.start == d_start)
        .unwrap()
        .style;
    assert!(!d_style.bold && !d_style.italic);

    let pane_id = state.focused_pane_id();
    assert!(
        state
            .pane_states
            .get(pane_id)
            .unwrap()
            .insertion_format
            .armed
    );
    let source_after_typing = state.editor.join("\n");
    let destination_offset = source_after_typing.find("bold").unwrap();
    let destination_position =
        editor_position_from_byte(&source_after_typing, destination_offset).unwrap();
    assert_ne!(destination_position, state.cursor);
    state.move_cursor(destination_position.0, destination_position.1, false);
    assert!(
        !state
            .pane_states
            .get(pane_id)
            .unwrap()
            .insertion_format
            .armed
    );
    let destination = state.inline_format_at_cursor();
    assert!(destination.bold && !destination.italic);
}

#[test]
fn editor_position_from_lines_matches_joined_utf8_and_grapheme_offsets() {
    let lines = vec!["café".to_owned(), String::new(), "🖋️ end".to_owned()];
    let joined = lines.join("\n");
    for byte in 0..=joined.len() {
        if joined.is_char_boundary(byte) {
            assert_eq!(
                editor_position_from_lines(&lines, byte),
                editor_position_from_byte(&joined, byte),
                "byte offset {byte}"
            );
        } else {
            assert_eq!(editor_position_from_lines(&lines, byte), None);
        }
    }
    assert_eq!(editor_position_from_lines(&[], 0), None);
    assert_eq!(editor_position_from_lines(&lines, joined.len() + 1), None);
}

#[test]
fn continuous_editor_view_renders_only_the_visible_large_manuscript_rows() {
    let source = "scene:00000000-0000-0000-0000-000000000099";
    let lines = (0..100_000)
        .map(|index| format!("Paragraph {index:05}"))
        .collect::<Vec<_>>();
    let mut buffers = DocumentBuffers::default();
    buffers.seed_loaded_buffer(source, lines);
    let mut pane = PaneState::new(9);
    pane.source_key = source.into();
    pane.cursor = (99_999, 0);
    pane.continuous_edit = Some(pane_registry::ContinuousEditPane {
        root: Some(story_core::NodeId(uuid::Uuid::new_v4())),
        sources: vec![pane_registry::ContinuousEditSource {
            key: source.into(),
            title: "Long chapter".into(),
        }],
        selection_anchor: None,
        find_matches: Vec::new(),
        find_index: 0,
    });

    let detection_started = Instant::now();
    assert_eq!(buffers.may_contain_rendered_markdown(source), Some(false));
    let detection_elapsed = detection_started.elapsed();
    let started = Instant::now();
    let view = continuous_editor_view(
        &mut buffers,
        &pane,
        &EditorPreferences::default(),
        true,
        0,
        10,
    )
    .unwrap();
    let elapsed = started.elapsed();
    assert!(
        !buffers.has_rendered_projection(source),
        "plain text should not build a full semantic projection"
    );
    let visible = view
        .lines
        .iter()
        .flat_map(|line| line.spans.iter().map(|span| span.content.as_ref()))
        .collect::<String>();
    assert_eq!(view.lines.len(), 10);
    assert!(visible.contains("Paragraph 99999"));
    assert!(!visible.contains("Paragraph 00000"));
    let mut edit_redraws = Vec::new();
    for character in ['a', 'b', 'c'] {
        buffers
            .get_buffer_mut(source)
            .unwrap()
            .edit_lines(false, |lines| lines.last_mut().unwrap().push(character));
        let edit_started = Instant::now();
        let edited_view = continuous_editor_view(
            &mut buffers,
            &pane,
            &EditorPreferences::default(),
            true,
            0,
            10,
        )
        .unwrap();
        edit_redraws.push(edit_started.elapsed());
        assert_eq!(edited_view.lines.len(), 10);
        assert!(!buffers.has_rendered_projection(source));
    }
    eprintln!(
        "100,000-row continuous view: syntax scan {detection_elapsed:?}; cached 10-row render {elapsed:?}; edit redraws {edit_redraws:?}"
    );
}
