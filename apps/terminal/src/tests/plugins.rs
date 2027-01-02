use super::*;

#[test]
fn plugin_ai_request_preview_exposes_local_provider_and_explicit_consent() {
    let preview = PluginAiRequestPreview {
        plugin_name: "example.ai".into(),
        command_label: "Summarise Selection".into(),
        model: "author-model".into(),
        instruction: "Summarise the source".into(),
        source_text: "first line\nsecond line".into(),
    };
    let panel = plugin_ai_request_panel(&preview);
    assert_eq!(panel.title, "Plugin AI Request");
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.contains("127.0.0.1:11434"))
    );
    assert!(panel.lines.iter().any(|line| line.contains("author-model")));
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.contains("not sent until you confirm"))
    );
    assert!(panel.lines.iter().any(|line| line.contains("Esc cancels")));
    assert!(panel.lines.iter().any(|line| line == "second line"));
}

#[test]
fn plugin_ai_provider_runs_off_the_terminal_event_loop() {
    let preview = PluginAiRequestPreview {
        plugin_name: "example.ai".into(),
        command_label: "Summarise Selection".into(),
        model: "author-model".into(),
        instruction: "Summarise the source".into(),
        source_text: "A short passage.".into(),
    };
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let launch_started = Instant::now();
    let mut worker = launch_plugin_ai_worker_with(preview, move |_| {
        let _ = started_tx.send(());
        release_rx
            .recv_timeout(Duration::from_secs(2))
            .map_err(|error| error.to_string())?;
        Ok("A provisional summary.".into())
    })
    .expect("provider worker starts");
    assert!(launch_started.elapsed() < Duration::from_millis(500));
    started_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("provider request began in the worker");
    assert!(matches!(
        worker.receiver.try_recv(),
        Err(mpsc::TryRecvError::Empty)
    ));
    release_tx.send(()).expect("release provider fixture");
    let completion = worker
        .receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("worker returns its result without blocking the UI");
    assert_eq!(completion.result.unwrap(), "A provisional summary.");
    if let Some(join) = worker.join.take() {
        join.join().expect("provider worker exits cleanly");
    }
}

#[test]
fn plugin_ai_provider_worker_returns_failures_without_panicking() {
    let preview = PluginAiRequestPreview {
        plugin_name: "example.ai".into(),
        command_label: "Summarise Selection".into(),
        model: "author-model".into(),
        instruction: "Summarise the source".into(),
        source_text: "A short passage.".into(),
    };
    let mut worker =
        launch_plugin_ai_worker_with(preview, |_| Err("synthetic provider unavailable".into()))
            .expect("provider worker starts");
    let completion = worker
        .receiver
        .recv_timeout(Duration::from_secs(1))
        .expect("provider error returns through the worker channel");
    assert_eq!(
        completion.result.unwrap_err(),
        "synthetic provider unavailable"
    );
    if let Some(join) = worker.join.take() {
        join.join().expect("provider worker exits cleanly");
    }
}

#[test]
fn wide_local_ai_model_preference_overrides_plugin_model_suggestion() {
    assert_eq!(
        resolve_local_ai_model(Some("author-model"), "plugin-model"),
        "author-model"
    );
    assert_eq!(resolve_local_ai_model(None, "plugin-model"), "plugin-model");
}

#[test]
fn plugin_manager_is_discoverable_from_tools_and_opens_without_running_plugins() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let plugin_root = app.project_root().join(".writers-ide/plugins/example");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::write(plugin_root.join("main.py"), "raise SystemExit(99)\n").unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.words"
name = "Example Words"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "main.py"

[configuration_schema]
type = "object"

[configuration_schema.properties.locale]
type = "string"
title = "Locale"
default = "en-GB"

[[commands]]
id = "count-selection"
label = "Count Selection"
contexts = ["manuscript"]
requires = ["selection.read"]

[[commands]]
id = "about"
label = "Plugin Information"
contexts = ["project"]

[[commands]]
id = "generate-character"
label = "Generate Character"
contexts = ["characters"]
menu = "characters"

[[commands]]
id = "greet"
label = "Greet"
contexts = ["project"]
default_shortcuts = ["Alt+G"]

[[commands.parameters]]
id = "name"
label = "Name"
kind = "text"
required = true

[[permissions]]
capability = "selection.read"
scope = "selection"
reason = "Read the selected passage to count its words"
"#,
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.plugin_host = Some(
        PluginHost::open(
            vec![plugin_root.parent().unwrap().to_path_buf()],
            root.path().join("plugin-state.toml"),
            root.path().join("plugin-data"),
        )
        .unwrap(),
    );
    assert!(
        !visible_menu_category_indices(&state).contains(&PLUGIN_MENU_INDEX),
        "a disabled plugin must not create a Plugins menu"
    );
    state.open_menu_category(PLUGIN_MENU_INDEX);
    assert!(state.menu_state.is_closed());
    assert!(state.message.contains("No enabled plugin commands"));
    state.open_menu_category(
        MENU_CATEGORIES
            .iter()
            .position(|category| *category == "Tools")
            .unwrap(),
    );
    assert!(
        state
            .menu_visible_entries()
            .iter()
            .any(|command| command.id == "plugin.manager")
    );
    assert!(
        command_palette_candidates("plugin manager")
            .iter()
            .any(|command| command.id == "plugin.manager")
    );

    state
        .dispatch_registered_command_id("plugin.manager")
        .unwrap();
    let panel = state.help_panel.as_ref().unwrap();
    assert_eq!(panel.title, "Plugin Manager");
    assert!(panel.lines[0].contains("Example Words"));
    assert!(
        state
            .plugin_host
            .as_ref()
            .unwrap()
            .settings("example.words")
            .is_none()
    );
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.help_panel.as_ref().unwrap().title, "Local AI Model");
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    for character in "qwen2.5:14b".chars() {
        state
            .handle_plugin_parameter_dialog_key(KeyEvent::new(
                KeyCode::Char(character),
                KeyModifiers::NONE,
            ))
            .unwrap();
    }
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state.plugin_host.as_ref().unwrap().local_ai_model(),
        Some("qwen2.5:14b")
    );
    state.open_plugin_manager();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| { line.contains("WIDE local AI model") && line.contains("qwen2.5:14b") })
    );
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Review Plugin Permissions")
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| line.contains("selection.read") && line.contains("selected passage"))
    );
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.help_panel.as_ref().unwrap().title, "Plugin Manager");
    assert!(
        state
            .plugin_host
            .as_ref()
            .unwrap()
            .settings("example.words")
            .is_none()
    );
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.plugin_command_ui.permission_review().is_some());
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .plugin_host
            .as_ref()
            .unwrap()
            .settings("example.words")
            .is_some_and(|settings| settings.enabled),
        "plugin was not enabled: {}",
        state.message
    );
    assert!(visible_menu_category_indices(&state).contains(&PLUGIN_MENU_INDEX));
    state.workspace = Workspace::Analytics;
    state.open_menu_category(PLUGIN_MENU_INDEX);
    let plugin_menu = state.menu_visible_entries();
    assert_eq!(plugin_menu.len(), 2);
    assert_eq!(
        displayed_command_label(&state, plugin_menu[0]),
        "Example Words · Plugin Information"
    );
    assert_eq!(
        displayed_command_label(&state, plugin_menu[1]),
        "Example Words · Greet"
    );
    assert!(menu_command_row(&state, plugin_menu[1], 56).contains("Alt+G"));
    state.workspace = Workspace::Characters;
    state.open_menu_category(PLUGIN_MENU_INDEX);
    assert!(state.menu_visible_entries().iter().any(|command| {
        displayed_command_label(&state, *command) == "Example Words · Generate Character"
    }));
    state.open_menu_category(OUTLINE_MENU_INDEX);
    let character_menu = state.menu_visible_entries();
    assert!(character_menu.iter().any(|command| {
        matches!(command.action, CommandAction::PluginCommandAt(_))
            && displayed_command_label(&state, *command) == "Example Words · Generate Character"
    }));
    assert_eq!(character_menu[0].id, CHARACTER_MENU_COMMANDS[0]);
    assert!(
        character_menu
            .iter()
            .any(|command| command.id == "character.relationship-matrix"),
        "plugin placement must preserve built-in character commands"
    );
    state.workspace = Workspace::Analytics;
    state.open_menu_category(PLUGIN_MENU_INDEX);
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Plugin Parameters")
    );
    assert!(state.plugin_command_ui.parameter_dialog().is_some());
    state.plugin_command_ui.clear_parameter_dialog();
    state.open_plugin_manager();
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Plugin Configuration")
    );
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    for _ in 0.."en-GB".len() {
        state
            .handle_plugin_parameter_dialog_key(KeyEvent::new(
                KeyCode::Backspace,
                KeyModifiers::NONE,
            ))
            .unwrap();
    }
    for character in "fr-FR".chars() {
        state
            .handle_plugin_parameter_dialog_key(KeyEvent::new(
                KeyCode::Char(character),
                KeyModifiers::NONE,
            ))
            .unwrap();
    }
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state
            .plugin_host
            .as_ref()
            .unwrap()
            .settings("example.words")
            .unwrap()
            .configuration["locale"],
        "fr-FR"
    );
    state.open_plugin_shortcuts("example.words");
    state
        .handle_plugin_shortcut_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_shortcut_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_shortcut_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL))
        .unwrap();
    assert!(state.message.contains("reserved"));
    state
        .handle_plugin_shortcut_key(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::ALT))
        .unwrap();
    assert_eq!(
        state
            .plugin_host
            .as_ref()
            .unwrap()
            .settings("example.words")
            .unwrap()
            .command_shortcuts["about"],
        "Alt+K"
    );
    assert_eq!(
        state
            .plugin_command_for_shortcut(KeyEvent::new(KeyCode::Char('k'), KeyModifiers::ALT,))
            .unwrap()
            .command_id,
        "about"
    );
    assert_eq!(
        state
            .available_plugin_command_choices("greet")
            .iter()
            .map(|choice| choice.command_id.as_str())
            .collect::<Vec<_>>(),
        ["greet"]
    );
    state.open_command_palette(false);
    state.command_palette_state.current_mut().unwrap().query = "Example Words Greet".into();
    handle_command_palette_key(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Plugin Parameters"),
        "a palette-selected plugin command should enter the shared parameter workflow"
    );
    state.plugin_command_ui.clear_parameter_dialog();
    state.help_panel = None;
    state.open_plugin_command_picker();
    assert_eq!(state.help_panel.as_ref().unwrap().title, "Plugin Commands");
    assert_eq!(state.plugin_command_ui.command_choices().len(), 2);
    assert!(
        state.plugin_command_ui.command_choices()[0]
            .label
            .contains("Plugin Information")
    );
    state
        .handle_plugin_command_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state
            .plugin_invocation_state
            .pending()
            .map(|run| run.command_id.as_str()),
        Some("about")
    );
    state.plugin_invocation_state.clear_pending();
    state.open_plugin_command_picker();
    state
        .handle_plugin_command_picker_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_command_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Plugin Parameters")
    );
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    for character in "Mara".chars() {
        state
            .handle_plugin_parameter_dialog_key(KeyEvent::new(
                KeyCode::Char(character),
                KeyModifiers::NONE,
            ))
            .unwrap();
    }
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_plugin_parameter_dialog_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    let request = state.plugin_invocation_state.take_pending().unwrap();
    assert_eq!(request.command_id, "greet");
    assert_eq!(request.parameters["name"], "Mara");
    assert!(!request.terminal_access);
    state.open_plugin_manager();
    state
        .handle_plugin_manager_key(KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE))
        .unwrap();
    let revoked = state
        .plugin_host
        .as_ref()
        .unwrap()
        .settings("example.words")
        .unwrap();
    assert!(!revoked.enabled);
    assert!(revoked.grants.is_empty());
    assert!(!revoked.trusted_unsandboxed);
    assert!(state.message.contains("Revoked every capability"));
    assert!(
        !visible_menu_category_indices(&state).contains(&PLUGIN_MENU_INDEX),
        "revoking the last enabled plugin must remove the Plugins menu"
    );
}

#[test]
fn plugin_selection_read_receives_only_the_explicit_current_selection() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "Selected passage and private remainder.",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 0));
    state.cursor = (0, 16);
    let request = PendingPluginInvocation {
        plugin_id: "example.selection".into(),
        command_id: "summarize-selection".into(),
        context_name: "manuscript".into(),
        command_label: "Summarize Selection".into(),
        parameters: serde_json::Value::Object(serde_json::Map::new()),
        requires: vec!["selection.read".into()],
        terminal_access: false,
    };
    let captured = capture_plugin_buffer(&state, &request).unwrap().unwrap();
    let context = plugin_context_for_capture(Some(&captured), &request.requires);
    assert_eq!(context.values["selected_text"], "Selected passage");
    assert!(context.project_id.is_none());
    assert!(context.buffer_id.is_none());
    assert!(!context.values.contains_key("cursor_byte"));

    let replace_request = PendingPluginInvocation {
        plugin_id: "example.selection".into(),
        command_id: "rewrite-selection".into(),
        context_name: "manuscript".into(),
        command_label: "Rewrite Selection".into(),
        parameters: serde_json::Value::Object(serde_json::Map::new()),
        requires: vec!["selection.read".into(), "manuscript.replace".into()],
        terminal_access: false,
    };
    let replace_capture = capture_plugin_buffer(&state, &replace_request)
        .unwrap()
        .unwrap();
    assert_eq!(replace_capture.selection_range, Some((0, 16)));
    let replace_context =
        plugin_context_for_capture(Some(&replace_capture), &replace_request.requires);
    assert_eq!(replace_context.values["selected_text"], "Selected passage");
    assert_eq!(replace_context.values["selection_start_byte"], 0);
    assert_eq!(replace_context.values["selection_end_byte"], 16);
    assert!(replace_context.buffer_id.is_some());
}

#[test]
fn plugin_replacement_preview_replaces_only_captured_selection_and_is_undoable() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate was open.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 4));
    state.cursor = (0, 8);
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
            command_label: "Replace selected phrase".into(),
            buffer_id: buffer_id.clone(),
            buffer_revision: buffer.revision,
            project_id: state.app.get_project().unwrap().id.to_string(),
            project_revision: format!("{}:{}", cache.0, cache.1),
            byte_offset: 4,
            replace_range: Some((4, 8)),
            cursor: state.cursor,
            source,
            text: "door stood closed".into(),
        });
    state.help_panel = Some(plugin_proposal_panel(
        state.plugin_proposal_state.proposal().unwrap(),
    ));
    state
        .handle_plugin_proposal_preview_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.editor.join("\n"), "The door stood closed was open.");
    state.dispatch_registered_command_id("edit.undo").unwrap();
    assert_eq!(state.editor.join("\n"), "The gate was open.");
}

#[test]
fn plugin_replace_preview_rejects_a_changed_selection_without_editing() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate was open.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 4));
    state.cursor = (0, 8);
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
            command_label: "Replace selected phrase".into(),
            buffer_id,
            buffer_revision: buffer.revision,
            project_id: state.app.get_project().unwrap().id.to_string(),
            project_revision: format!("{}:{}", cache.0, cache.1),
            byte_offset: 4,
            replace_range: Some((4, 8)),
            cursor: state.cursor,
            source: buffer.lines().join("\n"),
            text: "closed".into(),
        });
    state.editor_selection = Some((0, 9));
    state.cursor = (0, 13);
    state
        .handle_plugin_proposal_preview_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.editor.join("\n"), "The gate was open.");
    assert!(state.message.contains("proposal expired"));
}
