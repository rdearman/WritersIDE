use super::*;

#[test]
fn custom_numeric_query_input_parses_comparison_prefixes() {
    use story_core::MetadataComparison as Comparison;

    for (input, expected, operand) in [
        (">= 12", Comparison::GreaterThanOrEqual, "12"),
        ("<=12", Comparison::LessThanOrEqual, "12"),
        ("!=12", Comparison::NotEqual, "12"),
        (">12", Comparison::GreaterThan, "12"),
        ("<12", Comparison::LessThan, "12"),
        ("=12", Comparison::Equal, "12"),
        ("12", Comparison::Equal, "12"),
    ] {
        assert_eq!(
            parse_custom_numeric_query_operand(input).unwrap(),
            (expected, operand)
        );
    }
    assert!(parse_custom_numeric_query_operand(">=").is_err());
    assert!(parse_custom_numeric_query_operand("").is_err());
}

#[test]
fn custom_metadata_presentation_sort_uses_typed_values() {
    let integer = story_core::CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "Budget".into(),
        field_type: story_core::FieldType::Integer,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    assert_eq!(
        compare_custom_field_sort_values(
            Some(&story_core::FieldValue::Integer(8)),
            Some(&story_core::FieldValue::Integer(12)),
            &integer,
        ),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        compare_custom_field_sort_values(None, Some(&story_core::FieldValue::Integer(0)), &integer,),
        std::cmp::Ordering::Less
    );

    let enumeration = story_core::CustomFieldDefinition {
        field_type: story_core::FieldType::Enum,
        enum_values: vec!["Draft".into(), "Revised".into(), "Final".into()],
        ..integer
    };
    assert_eq!(
        compare_custom_field_sort_values(
            Some(&story_core::FieldValue::Enum("Revised".into())),
            Some(&story_core::FieldValue::Enum("Final".into())),
            &enumeration,
        ),
        std::cmp::Ordering::Less
    );
}

#[test]
fn series_commands_are_registered_in_the_shared_dispatcher() {
    let commands = command_registry();
    for id in [
        "series.open",
        "series.create",
        "series.select",
        "series.add-current",
        "series.import-scrivener",
        "series.new-book",
        "series.references",
    ] {
        let command = commands.iter().find(|command| command.id == id).unwrap();
        assert_eq!(command.category, "Series");
        assert!(matches!(command.action, CommandAction::LegacyPalette));
    }
}

#[test]
fn scene_menu_is_contextual_and_exposes_reversible_scene_actions() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let pov_character = app.create_character("Mara").unwrap();
    let harbour = app.create_location("Harbour").unwrap();
    let main_plot = app.create_plotline("The Main Plot").unwrap();
    let subplot = app.create_plotline("Mara's Subplot").unwrap();
    let mut second_record = app.get_scene(second).unwrap().scene;
    second_record.synopsis = "Mara finds the station empty".into();
    second_record.purpose = "Introduce the missing informant".into();
    second_record.goal = "Find the coded message".into();
    second_record.outcome = "A clue points to the harbour".into();
    app.update_scene_metadata(&second_record).unwrap();
    let custom_field = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: custom_field,
        name: "Emotional beat".into(),
        field_type: story_core::FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        second,
        custom_field,
        &story_core::FieldValue::Text("Make the reunion joyful".into()),
    )
    .unwrap();
    let integer_field = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: integer_field,
        name: "Zed score".into(),
        field_type: story_core::FieldType::Integer,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);

    let regular_menus = visible_menu_category_indices(&state);
    assert!(
        regular_menus.contains(&OUTLINE_MENU_INDEX),
        "Outline actions are available in manuscript outliners"
    );
    assert!(
        regular_menus.contains(&6),
        "Publish remains in manuscript workspaces"
    );

    state.open_menu_category(OUTLINE_MENU_INDEX);
    assert_eq!(state.workspace, Workspace::Outline);
    let outline_menus = visible_menu_category_indices(&state);
    assert!(outline_menus.contains(&OUTLINE_MENU_INDEX));
    assert!(
        outline_menus.contains(&6),
        "Publish remains available from the hierarchical outline"
    );
    let bar = menu_bar_line(&state, 160)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(bar.contains("Outline"), "{bar}");

    state
        .switch_view_in_focused_window(Workspace::Characters)
        .unwrap();
    assert!(visible_menu_category_indices(&state).contains(&OUTLINE_MENU_INDEX));
    let bar = menu_bar_line(&state, 160)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(bar.contains("Characters"), "{bar}");
    state.open_menu_category(OUTLINE_MENU_INDEX);
    let character_commands = state
        .menu_visible_entries()
        .into_iter()
        .map(|command| (command.id, command.label))
        .collect::<Vec<_>>();
    for command in [
        "character.create",
        "character.edit-selected",
        "character.relationship-matrix",
        "character.relationship-edit",
        "character.show-profiles",
    ] {
        assert!(character_commands.iter().any(|(id, _)| *id == command));
    }
    assert!(
        character_commands
            .iter()
            .all(|(_, label)| !label.contains("field | value"))
    );
    state.switch(Workspace::Outline);

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(second))
        .unwrap();
    let metadata_detail = selected_outline_detail(&state);
    for value in [
        "Mara finds the station empty",
        "Introduce the missing informant",
        "Find the coded message",
        "A clue points to the harbour",
        "Included",
        "Emotional beat: Make the reunion joyful",
    ] {
        assert!(
            metadata_detail.contains(value),
            "missing {value}: {metadata_detail}"
        );
    }
    let entries = state.menu_visible_entries();
    for label in [
        "New Scene",
        "Open Item",
        "Rename",
        "Edit Metadata…",
        "Move Item Earlier",
        "Move Item Later",
        "Move To…",
        "Include / Exclude",
        "Set Status…",
        "Delete",
    ] {
        assert!(
            entries.iter().any(|entry| entry.label == label),
            "missing {label}"
        );
    }
    let labels = entries.iter().map(|entry| entry.label).collect::<Vec<_>>();
    assert_eq!(labels.iter().filter(|label| **label == "Rename").count(), 1);
    assert!(!labels.contains(&"Rename Selected Scene"));
    let inclusion = entries
        .iter()
        .find(|entry| entry.id == "scene.toggle-inclusion")
        .copied()
        .unwrap();
    assert!(menu_command_row(&state, inclusion, 48).contains("Space"));
    assert!(
        workspace_action_hint(&state)
            .to_lowercase()
            .contains("space include"),
        "{}",
        workspace_action_hint(&state)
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
    assert!(screen.contains("Include / Exclude"), "{screen}");
    assert!(screen.contains("(Space)"), "{screen}");

    state.menu_state.set_selected(
        entries
            .iter()
            .position(|entry| entry.id == "scene.toggle-inclusion")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(!state.app.scene_is_included(second).unwrap());
    assert!(state.app.scene_is_included(first).unwrap());

    state.open_menu_category(OUTLINE_MENU_INDEX);
    let entries = state.menu_visible_entries();
    state.menu_state.set_selected(
        entries
            .iter()
            .position(|entry| entry.id == "document.rename-heading")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('T'));
    assert_eq!(state.prompt, "Second");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
    )
    .unwrap();
    for character in "Renamed Second".chars() {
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
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.title,
        "Renamed Second"
    );

    state.open_menu_category(OUTLINE_MENU_INDEX);
    let entries = state.menu_visible_entries();
    state.menu_state.set_selected(
        entries
            .iter()
            .position(|entry| entry.id == "scene.field")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state.help_panel.as_ref().map(|panel| panel.title.as_str()),
        Some("Edit Scene Metadata")
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.help_panel.as_ref().unwrap().scroll, 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('A'));
    state.prompt = "Keep the opening chapter focused".into();
    state.command().unwrap();
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.purpose,
        "Keep the opening chapter focused"
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..4 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('Q'));
    state.prompt = "0".into();
    state.command().unwrap();
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.target_words,
        Some(0)
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..4 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    state.prompt = "-1".into();
    state.command().unwrap();
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.target_words,
        Some(0)
    );
    assert!(state.message.contains("non-negative whole number"));

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..4 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    state.prompt.clear();
    state.command().unwrap();
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.target_words,
        None
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..5 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose POV Character"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.pov_character,
        Some(pov_character)
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..6 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose Start Location"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let scene = state.app.get_scene(second).unwrap().scene;
    assert_eq!(scene.start_location, Some(harbour));
    let detail = selected_outline_detail(&state);
    assert!(detail.contains("POV: Mara"), "{detail}");
    assert!(detail.contains("Locations: Harbour → —"), "{detail}");

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..7 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose End Location"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(second).unwrap().scene.end_location,
        Some(harbour)
    );
    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..7 {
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
        state.app.get_scene(second).unwrap().scene.end_location,
        None
    );
    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..8 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Edit Scene Plotlines"
    );
    assert_eq!(
        state.help_panel.as_ref().unwrap().lines,
        [
            "[ ] Mara's Subplot",
            "[ ] The Main Plot",
            "Create new plotline…"
        ]
    );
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
    let links = state.app.scene_plotline_links(second).unwrap();
    assert_eq!(
        links
            .iter()
            .map(|link| link.plotline_id)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([main_plot, subplot])
    );
    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..8 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state
            .app
            .scene_plotline_links(second)
            .unwrap()
            .iter()
            .map(|link| link.plotline_id)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([main_plot, subplot]),
        "cancelling plotline selection must preserve saved associations"
    );

    let mut shared_links = state.app.scene_plotline_links(second).unwrap();
    for link in &mut shared_links {
        link.share_basis_points = Some(5_000);
    }
    state
        .app
        .set_scene_plotlines(
            second,
            &shared_links,
            story_core::WordAttributionPolicy::AuthorShares,
        )
        .unwrap();
    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..8 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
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
    assert!(
        state
            .message
            .contains("Plotline associations were not saved"),
        "unexpected plotline save result: {}",
        state.message
    );
    assert_eq!(state.app.scene_plotline_links(second).unwrap().len(), 2);
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Edit Scene Plotlines"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..10 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Edit Custom Metadata Value"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('E'));
    state.prompt = "A revised emotional beat".into();
    state.command().unwrap();
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == custom_field)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Text(
            "A revised emotional beat".into()
        ))
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..10 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == custom_field)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Text(String::new()))
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..10 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == custom_field)
            .unwrap()
            .1,
        None
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..11 {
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
    assert_eq!(state.mode, Some('E'));
    state.prompt = "0".into();
    state.command().unwrap();
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == integer_field)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Integer(0))
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..11 {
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
    state.prompt = "not a number".into();
    state.command().unwrap();
    assert_eq!(state.mode, Some('E'));
    assert!(state.message.contains("whole number"));
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == integer_field)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Integer(0))
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.custom_metadata_state.pending_scene_value(), None);
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == integer_field)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Integer(0))
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..11 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == integer_field)
            .unwrap()
            .1,
        None
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..12 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose Custom Metadata Type"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('D'));
    state.prompt = "Author Mood".into();
    state.command().unwrap();
    let added = state
        .app
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "Author Mood")
        .unwrap();
    assert_eq!(added.field_type, story_core::FieldType::Text);
    assert!(!added.required);
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == added.id)
            .unwrap()
            .1,
        None
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..13 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    for _ in 0..6 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    state.prompt = "Beat".into();
    state.command().unwrap();
    assert_eq!(state.mode, Some('D'));
    state.prompt = "Setup;Resolution".into();
    state.command().unwrap();
    let choice_field = state
        .app
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "Beat")
        .unwrap();
    assert_eq!(choice_field.field_type, story_core::FieldType::Enum);
    assert_eq!(choice_field.enum_values, ["Setup", "Resolution"]);
    state
        .app
        .set_custom_field(
            second,
            choice_field.id,
            &story_core::FieldValue::Enum("Setup".into()),
        )
        .unwrap();
    state
        .open_scene_custom_field_actions(second, choice_field.id)
        .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .contains(&"Edit choices…".into())
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, Some('D'));
    assert_eq!(state.prompt, "Setup; Resolution");
    state.prompt = "Resolution; Revision".into();
    state.command().unwrap();
    assert!(state.mode.is_some());
    assert!(state.message.contains("currently used"));
    assert_eq!(
        state
            .app
            .list_custom_field_definitions()
            .unwrap()
            .into_iter()
            .find(|definition| definition.id == choice_field.id)
            .unwrap()
            .enum_values,
        ["Setup", "Resolution"]
    );
    state.prompt = "Setup; Resolution; Revision".into();
    state.command().unwrap();
    assert_eq!(state.mode, None);
    assert_eq!(
        state
            .app
            .list_custom_field_definitions()
            .unwrap()
            .into_iter()
            .find(|definition| definition.id == choice_field.id)
            .unwrap()
            .enum_values,
        ["Setup", "Resolution", "Revision"]
    );
    assert_eq!(
        state
            .app
            .scene_custom_field_values(second)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == choice_field.id)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Enum("Setup".into()))
    );

    state.dispatch_registered_command_id("scene.field").unwrap();
    for _ in 0..14 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    for _ in 0..7 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    state.prompt = "Lead".into();
    state.command().unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose Custom Metadata Reference Type"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let linked_field = state
        .app
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "Lead")
        .unwrap();
    assert_eq!(linked_field.field_type, story_core::FieldType::EntityRef);
    assert_eq!(linked_field.reference_kind.as_deref(), Some("character"));

    state.command_bindings.push((
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
        "scene.toggle-inclusion".into(),
    ));
    assert!(workspace_action_hint(&state).contains("I include"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!state.app.scene_is_included(second).unwrap());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.app.scene_is_included(second).unwrap());

    state.open_menu_category(OUTLINE_MENU_INDEX);
    let entries = state.menu_visible_entries();
    state.menu_state.set_selected(
        entries
            .iter()
            .position(|entry| entry.id == "scene.create")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('N'));
    state.prompt = "A new arrival".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    let created = state
        .app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|scene| scene.scene.title == "A new arrival")
        .unwrap();
    assert_eq!(created.chapter_id, Some(chapter));
    assert_eq!(selected_scene_for_workspace(&state), Some(created.scene.id));
    state
        .dispatch_registered_command_id("scene.removed-list")
        .unwrap();
    assert!(state.removed_scenes_list);
    state
        .dispatch_registered_command_id("scene.removed-list")
        .unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(selected_scene_for_workspace(&state), Some(created.scene.id));

    state.open_menu_category(OUTLINE_MENU_INDEX);
    let entries = state.menu_visible_entries();
    state.menu_state.set_selected(
        entries
            .iter()
            .position(|entry| entry.id == "document.delete-selected")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.destructive_actions.scene().is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.destructive_actions.scene().is_none());
    assert!(state.app.get_scene(created.scene.id).is_ok());
}

#[test]
fn creating_scene_from_a_nested_scene_uses_the_selected_scene_as_parent() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let opening = app.create_book_scene("Opening", 0).unwrap();
    let first = app
        .create_scene_under_scene(opening, "First subscene", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(first))
        .unwrap();

    state.start_scene_creation().unwrap();
    assert!(state.message.contains("beneath the selected Scene"));
    state.prompt = "Second subscene".into();
    state.command().unwrap();

    let created = state
        .app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.scene.title == "Second subscene")
        .unwrap();
    assert_eq!(created.parent_scene_id, Some(first));
    assert_eq!(created.chapter_id, None);
    assert_eq!(created.position, Some(0));
    assert_eq!(
        state.app.get_scene(first).unwrap().parent_scene_id,
        Some(opening),
        "existing legacy Scene nesting is preserved"
    );
    assert_eq!(selected_scene_for_workspace(&state), Some(created.scene.id));
}

#[test]
fn generic_duplicate_action_copies_a_prose_document_and_selects_the_copy() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let source = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Author's Note",
            None,
            0,
            Some(700),
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(source).unwrap();
    app.save_content_unit_text(source, Some(&hash), "The chapter's prose is preserved.")
        .unwrap();
    app.set_content_unit_included(source, false).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::ContentUnit(source))
        .unwrap();

    let duplicate_command = command_by_id("document.duplicate-selected").unwrap();
    assert_eq!(state.command_disabled_reason(duplicate_command), None);
    state.open_menu_category(OUTLINE_MENU_INDEX);
    let commands = state.menu_visible_entries();
    state.menu_state.set_selected(
        commands
            .iter()
            .position(|command| command.id == "document.duplicate-selected")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    let copied = state
        .app
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.title == "Author's Note (copy)")
        .unwrap();
    assert_ne!(copied.id, source);
    assert_eq!(copied.parent_id, None);
    assert_eq!(copied.target_words, Some(700));
    assert!(!copied.included);
    assert_eq!(
        state.app.load_content_unit_text(copied.id).unwrap().0,
        "The chapter's prose is preserved."
    );
    assert_eq!(
        outline_rows(&state).get(state.selected),
        Some(&OutlineRow::ContentUnit(copied.id))
    );
}

#[test]
fn title_field_edits_a_selected_unicode_word_and_preserves_its_suffix() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app
        .create_chapter(Some(section), "Old Cafe\u{301} Chapter", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.start_selected_outline_rename().unwrap();

    for _ in 0..2 {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL),
        )
        .unwrap();
    }
    for _ in 0..4 {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT),
        )
        .unwrap();
    }
    assert_eq!(
        single_line_selection(
            &state.prompt,
            state.prompt_cursor,
            state.prompt_selection_anchor
        ),
        Some((4, 8))
    );
    for character in "Poème".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    assert_eq!(state.prompt, "Old Poème Chapter");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .title,
        "Old Poème Chapter"
    );
}

#[test]
fn application_can_request_exit_while_start_screen_preparation_is_pending() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Project");
    let app = WriterApp::create_project(&project, "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.complete_project_close_transition().unwrap();
    assert!(state.project_transition.close_start_screen_pending());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL),
    )
    .unwrap();

    assert!(!state.project_transition.close_start_screen_pending());
    assert_eq!(state.app.project_root(), project.as_path());
    assert!(state.project_transition.quit_requested());
    assert!(state.project_transition.discarding_project_changes());
}

#[test]
fn author_move_to_destinations_include_valid_scene_parents_and_exclude_cycles() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let chapter = app
        .create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let nested_section = app
        .create_structural_node(
            Some(first_section),
            story_core::NodeKind::Section,
            "Nested Section",
            1,
        )
        .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let nested_scene = app
        .create_scene_under_scene(scene, "Legacy child", 0)
        .unwrap();
    let destination_scene = app.create_book_scene("Other branch", 1).unwrap();
    let state = AppState::new(app, default_bindings());

    let chapter_destinations = state.author_structural_move_destinations(chapter).unwrap();
    assert!(
        chapter_destinations
            .iter()
            .any(|(destination, _)| *destination == OutlineDestination::Book)
    );
    assert!(chapter_destinations.iter().any(|(destination, _)| {
        *destination == OutlineDestination::Structural(second_section)
    }));
    assert!(
        chapter_destinations.iter().any(|(destination, _)| {
            *destination == OutlineDestination::Scene(destination_scene)
        })
    );

    let section_destinations = state
        .author_structural_move_destinations(nested_section)
        .unwrap();
    assert!(
        section_destinations
            .iter()
            .any(|(destination, _)| { *destination == OutlineDestination::Structural(chapter) })
    );
    assert!(
        section_destinations
            .iter()
            .any(|(destination, _)| { *destination == OutlineDestination::Scene(scene) })
    );

    let scene_destinations = state.author_scene_move_destinations(nested_scene).unwrap();
    assert!(
        scene_destinations.iter().any(|(destination, _)| {
            *destination == OutlineDestination::Structural(first_section)
        })
    );
    assert!(
        scene_destinations
            .iter()
            .any(|(destination, _)| { *destination == OutlineDestination::Scene(scene) })
    );
}

#[test]
fn move_to_offers_scene_parents_and_preserves_recursive_branch_identity() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Recursive Move");
    let mut app = WriterApp::create_project(&project, "Recursive Move").unwrap();
    let moving_section = app.create_section("Moving section", 0).unwrap();
    let chapter = app
        .create_chapter(Some(moving_section), "Moving chapter", 0)
        .unwrap();
    let child = app.create_scene(chapter, "Child scene", 0).unwrap();
    let grandchild = app
        .create_scene_under_scene(child, "Grandchild scene", 0)
        .unwrap();
    let destination = app.create_book_scene("Destination scene", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();

    let destinations = state.structural_move_destinations(moving_section).unwrap();
    assert!(destinations.iter().any(|(parent, label)| {
        *parent == OutlineDestination::Scene(destination) && label == "Scene: Destination scene"
    }));
    state
        .app
        .move_structural_node_to_scene(moving_section, destination, 0)
        .unwrap();

    let moved = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == moving_section)
        .unwrap();
    assert_eq!(moved.parent_scene_id, Some(destination));
    assert_eq!(
        state.app.get_scene(child).unwrap().chapter_id,
        Some(chapter)
    );
    assert!(state.app.load_scene_text(child).is_ok());

    state.refresh().unwrap();
    let scene_destinations = state.scene_move_destinations(child).unwrap();
    assert!(
        scene_destinations
            .iter()
            .any(|(parent, _)| { *parent == OutlineDestination::Scene(destination) })
    );
    assert!(
        !scene_destinations
            .iter()
            .any(|(parent, _)| *parent == OutlineDestination::Scene(grandchild))
    );
    state
        .app
        .move_scene_to_scene(child, destination, 0)
        .unwrap();
    assert_eq!(
        state.app.get_scene(child).unwrap().parent_scene_id,
        Some(destination)
    );
    assert_eq!(
        state.app.get_scene(grandchild).unwrap().parent_scene_id,
        Some(child)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == moving_section)
            .unwrap()
            .parent_scene_id,
        Some(destination)
    );
    assert_eq!(reopened.get_scene(child).unwrap().chapter_id, None);
    assert_eq!(
        reopened.get_scene(child).unwrap().parent_scene_id,
        Some(destination)
    );
    assert_eq!(
        reopened.get_scene(grandchild).unwrap().parent_scene_id,
        Some(child)
    );
}

#[test]
fn series_menu_commands_create_select_and_open_a_new_book() {
    let root = tempfile::tempdir().unwrap();
    let initial = WriterApp::create_project(root.path().join("Initial"), "Initial").unwrap();
    let mut state = AppState::new(initial, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    let series_path = root.path().join("Series");
    state
        .execute_legacy_palette_command(&format!(
            "series-create {} | The Example Series",
            series_path.display()
        ))
        .unwrap();
    assert!(series_path.join("series.db").is_file());
    state
        .execute_legacy_palette_command("series-new-book Book-03 | Book 3")
        .unwrap();
    assert_eq!(state.app.get_project().unwrap().title, "Book 3");
    assert_eq!(state.app.project_root(), series_path.join("Book-03"));
    state.workspace = Workspace::Series;
    let rows = workspace_items(&state);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains("Book 3"));
}

#[test]
fn edit_menu_creates_story_link_from_named_entities_without_uuid_syntax() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let character = app.create_character("Mara").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let top = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Insert")
        .unwrap();
    state.menu_state.set(MenuState { top, selected: 0 });
    let selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "link.create")
        .unwrap();
    state.menu_state.set(MenuState { top, selected });
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu_state.is_closed());
    assert_eq!(
        state.project_action_dialogs.series_form().unwrap().kind,
        SeriesFormKind::CreateStoryLink
    );
    enter_series_form_values(
        &mut state,
        &["Opening", "Mara", "related", "Opening witness"],
    )
    .unwrap();
    let links = state
        .app
        .outgoing_links(story_core::EntityRef::Scene(scene))
        .unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].target, story_core::EntityRef::Character(character));
    assert_eq!(links[0].label, "Opening witness");
    assert!(state.message.contains("Created related relationship"));
    state.menu_state.set(MenuState { top, selected: 0 });
    let selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "link.delete")
        .unwrap();
    state.menu_state.set(MenuState { top, selected });
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    enter_series_form_values(&mut state, &["Opening", "Mara", "related"]).unwrap();
    assert!(
        state
            .app
            .outgoing_links(story_core::EntityRef::Scene(scene))
            .unwrap()
            .is_empty()
    );
    assert!(state.message.contains("Removed related relationship"));
}

#[test]
fn mention_highlighting_uses_utf8_byte_ranges_and_does_not_mark_adjacent_text() {
    let text = "Éowyn met Éomer";
    let start = text.find("Éomer").unwrap() as u64;
    let end = start + "Éomer".len() as u64;
    assert!(editor_grapheme_is_mentioned(
        start,
        "É".len() as u64,
        &[(start, end)]
    ));
    assert!(!editor_grapheme_is_mentioned(start - 1, 1, &[(start, end)]));
    assert!(!editor_grapheme_is_mentioned(end, 1, &[(start, end)]));
}

#[test]
fn command_shortcuts_load_from_registry_and_dispatch_without_replacing_slash_input() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let config = project.project_root().join(".writers-ide/keybindings.toml");
    fs::write(&config, "[commands]\n\"Ctrl+Alt+A\" = \"view.analytics\"\n").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_scene(scene).unwrap();
    state.command_bindings = load_command_bindings(state.app.project_root()).unwrap();
    handle(
        &mut state,
        KeyEvent::new(
            KeyCode::Char('a'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor.join("\n").contains('/'));
}

#[test]
fn menu_shortcut_cancels_a_pending_sequence_and_remains_reserved() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.workspace = Workspace::Editor;
    state.context_command_bindings = vec![ContextCommandBinding {
        context: "editor".into(),
        sequence: parse_key_sequence("Ctrl+X Ctrl+S").unwrap(),
        command_id: "view.timeline".into(),
    }];
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.keybinding_interaction.pending_sequence().is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.menu_state.is_open());
    assert!(state.keybinding_interaction.pending_sequence().is_none());
}

#[test]
fn keybinding_manager_shows_author_facing_command_names() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .execute_legacy_palette_command("keybinding-manager")
        .unwrap();
    let manager = state.keybinding_interaction.manager_mut().unwrap();
    manager.filter = "Timeline".into();
    manager.filtering = true;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Timeline"));
    assert!(!screen.contains("view.timeline"), "{screen:?}");
}

#[test]
fn keybinding_manager_search_accepts_shifted_letters_in_command_titles() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .execute_legacy_palette_command("keybinding-manager")
        .unwrap();

    for key in [
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('N'), KeyModifiers::SHIFT),
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('w'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('C'), KeyModifiers::SHIFT),
        KeyEvent::new(KeyCode::Char('h'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('t'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE),
    ] {
        state.handle_keybinding_manager_key(key).unwrap();
    }

    let manager = state.keybinding_interaction.manager().unwrap();
    assert_eq!(manager.filter, "New Chapter");
    let matches = keybinding_manager_commands(manager);
    assert_eq!(matches.len(), 2);
    assert_eq!(
        matches
            .iter()
            .map(|command| command.label)
            .collect::<Vec<_>>(),
        ["New Chapter", "New Chapter at Selected Location"]
    );
    assert!(
        matches
            .iter()
            .all(|command| keybinding_manager_group(command) == "Manuscript Structure"),
        "{:?}",
        matches
            .iter()
            .map(|command| (
                command.id,
                command.task_group,
                keybinding_manager_group(command)
            ))
            .collect::<Vec<_>>()
    );
}

#[test]
fn documented_keybinding_example_parses_and_resolves_registry_commands() {
    let config: KeymapFile = toml::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/keybindings.example.toml"
    )))
    .unwrap();
    let bindings = validate_command_binding_config(&config).unwrap();
    assert_eq!(bindings.len(), 6);
    let contexts = merge_context_keymap_configs(vec![config]).unwrap();
    assert_eq!(contexts.len(), 3);
    assert!(contexts.iter().any(|binding| {
        binding.context == "editor"
            && binding.command_id == "file.save"
            && binding.sequence.len() == 2
    }));
    assert!(
        contexts
            .iter()
            .all(|binding| command_by_id(&binding.command_id).is_some())
    );
}

#[test]
fn command_shortcuts_allow_function_keys_and_reject_duplicates_reserved_keys_and_unknown_commands()
{
    assert!(parse_shortcut("A").is_err());
    assert_eq!(parse_shortcut("F10").unwrap().code, KeyCode::F(10));
    assert_eq!(parse_shortcut("Ctrl+Alt+F10").unwrap().code, KeyCode::F(10));
    assert_eq!(
        parse_shortcut("Shift+Insert").unwrap().code,
        KeyCode::Insert
    );
    assert_eq!(
        parse_shortcut("Shift+Down").unwrap(),
        KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)
    );
    assert_eq!(
        parse_shortcut("Ctrl+Shift+Left").unwrap(),
        KeyEvent::new(KeyCode::Left, KeyModifiers::CONTROL | KeyModifiers::SHIFT)
    );
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Keys"), "Keys").unwrap();
    let config = project.project_root().join(".writers-ide/keybindings.toml");
    fs::write(&config, "[commands]\n\"Ctrl+/\" = \"view.editor\"\n").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.command_bindings = load_command_bindings(state.app.project_root()).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert!(state.menu_state.is_closed());
    let project = state.app;
    let config = project.project_root().join(".writers-ide/keybindings.toml");
    fs::write(
        &config,
        "[commands]\n\"Ctrl+Alt+A\" = \"unknown.command\"\n",
    )
    .unwrap();
    assert!(load_command_bindings(project.project_root()).is_err());
    fs::write(
        &config,
        "[commands]\n\"Ctrl+Alt+A\" = \"compile.selected\"\n",
    )
    .unwrap();
    assert_eq!(
        load_command_bindings(project.project_root()).unwrap().len(),
        1
    );
    fs::write(
        &config,
        "[commands]\n\"Ctrl+Alt+A\" = \"view.editor\"\n\"Ctrl+Alt+a\" = \"view.analytics\"\n",
    )
    .unwrap();
    assert!(load_command_bindings(project.project_root()).is_err());
}

#[test]
fn command_palette_filters_registry_and_dispatches_the_selected_action() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(':'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.command_palette_state.is_open());

    for character in "timeline".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    let matches = command_palette_candidates("timeline");
    assert_eq!(
        matches.first().map(|command| command.id),
        Some("view.timeline")
    );
    assert!(
        command_palette_candidates("vwtim")
            .iter()
            .any(|command| command.id == "view.timeline")
    );
    assert!(
        !command_palette_candidates("+++")
            .iter()
            .any(|command| command.id == "view.timeline")
    );
    let snippet_results = command_palette_candidates("snippet");
    assert!(
        snippet_results
            .iter()
            .any(|command| command.id == "edit.snippet-list")
    );
    assert!(
        snippet_results
            .iter()
            .all(|command| { command.id.starts_with("edit.snippet-") }),
        "snippet search returned unrelated commands: {:?}",
        snippet_results
            .iter()
            .map(|command| command.id)
            .collect::<Vec<_>>()
    );
    let backend = ratatui::backend::TestBackend::new(80, 24);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Command Palette"));
    assert!(screen.contains("Timeline"));
    assert!(
        screen.contains("Navigate"),
        "palette result should show its menu location: {screen:?}"
    );
    assert!(
        screen.contains("F8"),
        "palette result should show its effective shortcut: {screen:?}"
    );
    assert!(!screen.contains("view.timeline"), "{screen:?}");
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.command_palette_state.current().unwrap().query,
        "Timeline"
    );
    for (width, height) in [(20, 6), (40, 10), (80, 24), (93, 36), (142, 60)] {
        let mut resized =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        resized.draw(|frame| draw(frame, &mut state)).unwrap();
    }

    state
        .dispatch_registered_command_id("help.context")
        .unwrap();
    assert!(state.help_panel.is_some());
    assert!(state.command_palette_state.is_open());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());
    assert!(state.command_palette_state.is_open());

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Timeline);
    assert!(!state.command_palette_state.is_open());

    state
        .execute_legacy_palette_command("keybinding-set Ctrl+Alt+P command.palette-open")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(!state.command_palette_state.is_open());
    handle(
        &mut state,
        KeyEvent::new(
            KeyCode::Char('p'),
            KeyModifiers::CONTROL | KeyModifiers::ALT,
        ),
    )
    .unwrap();
    assert!(state.command_palette_state.is_open());
}

#[test]
fn command_palette_searches_aliases_and_preserves_argument_prompts() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    assert!(
        command_palette_candidates("selected processing stages")
            .iter()
            .any(|command| command.id == "compile.selected")
    );
    assert!(
        command_palette_candidates("compile-results")
            .iter()
            .any(|command| command.id == "compile.results")
    );

    state.command_palette_state.set(CommandPaletteState {
        query: "scene.create".into(),
        selected: 0,
        recent_commands: Vec::new(),
        exclude_command_id: None,
        view_only: false,
        buffer_only: false,
        buffer_choices: Vec::new(),
    });
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!state.command_palette_state.is_open());
    assert_eq!(state.mode, Some('N'));
    assert!(state.prompt.is_empty());
    assert!(state.message.contains("Unplaced"));

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, None);
    assert!(state.prompt.is_empty());
}

#[test]
fn command_palette_explains_why_a_contextual_action_is_unavailable() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let mut palette = CommandPaletteState {
        query: "group outline".into(),
        selected: 0,
        recent_commands: Vec::new(),
        exclude_command_id: None,
        view_only: false,
        buffer_only: false,
        buffer_choices: Vec::new(),
    };
    palette.selected = scoped_palette_candidates(&palette)
        .iter()
        .position(|command| command.id == "outline.group")
        .expect("ordinary grouping search should expose the contextual action");
    state.command_palette_state.set(palette);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        screen.contains("Unavailable: Open Outline first"),
        "{screen:?}"
    );
}

#[test]
fn recent_commands_persist_and_precede_default_palette_suggestions() {
    let root = tempfile::tempdir().unwrap();
    let project_root = root.path().join("Novel");
    let app = WriterApp::create_project(&project_root, "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("view.timeline")
        .unwrap();
    state
        .dispatch_registered_command_id("view.characters")
        .unwrap();

    let history = load_command_history(&project_root).unwrap();
    assert_eq!(history, ["view.characters", "view.timeline"]);
    let reopened = WriterApp::open_project(&project_root).unwrap();
    let mut reopened_state = AppState::new(reopened, default_bindings());
    reopened_state
        .dispatch_registered_command_id("command.palette-open")
        .unwrap();
    let palette = reopened_state.command_palette_state.current().unwrap();
    assert_eq!(palette.recent_commands, history);
    let candidates = command_palette_candidates_with_history("", &palette.recent_commands);
    assert_eq!(candidates[0].id, "view.characters");
    assert_eq!(candidates[1].id, "view.timeline");
    assert_eq!(
        command_palette_candidates_with_history("view.timeline", &palette.recent_commands)[0].id,
        "view.timeline"
    );
}

#[test]
fn terminal_creates_reviews_and_revokes_diagnostic_suppressions() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "TODO: review.")
        .unwrap();
    let finding = app
        .compile_diagnostics()
        .unwrap()
        .iter()
        .position(|item| item.code == "PUB004")
        .unwrap()
        + 1;
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command(&format!(
            "compile-suppress {finding} finding intentional draft marker"
        ))
        .unwrap();
    assert!(state.message.contains("Suppressed PUB004 by finding"));
    let id = state.app.diagnostic_suppressions().unwrap()[0].id.clone();
    let diagnostics = state.app.compile_diagnostics().unwrap();
    assert!(
        diagnostics
            .iter()
            .find(|item| item.code == "PUB004")
            .unwrap()
            .suppressed
    );
    state
        .execute_legacy_palette_command("compile-suppressions")
        .unwrap();
    assert!(state.pane_states.focused_id() != 1);
    assert!(
        state.pane_states.additional()[state.pane_states.focused_additional_index()]
            .content
            .contains("intentional draft marker")
    );
    state
        .execute_legacy_palette_command(&format!("compile-unsuppress {id}"))
        .unwrap();
    assert_eq!(
        state.app.diagnostic_suppressions().unwrap()[0].status,
        "revoked"
    );
    assert!(
        state
            .app
            .compile_diagnostics()
            .unwrap()
            .iter()
            .find(|item| item.code == "PUB004")
            .is_some_and(|item| !item.suppressed)
    );
}

#[test]
fn recovered_challenge_can_be_explicitly_appended_to_associated_scene() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "existing prose")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.prompt = format!("challenge-start 10 60 pressure scene={scene}");
    state.command().unwrap();
    state.editor[0] = "challenge addition".into();
    state.prompt = "challenge-finish".into();
    state.command().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "existing prose"
    );

    let id = state.app.list_writing_challenges().unwrap()[0].id.clone();
    state.prompt = format!("challenge-save-target {id}");
    state.command().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "existing prose\n\nchallenge addition"
    );
    assert!(
        !challenge_draft_path(&state.app.project_root().join(".writers-ide/recovery"), &id)
            .exists()
    );
}

#[test]
fn challenge_target_completion_waits_for_a_word_boundary_and_quiet_input() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.prompt = "challenge-start 2 60 pressure".into();
    state.command().unwrap();

    let challenge_buffer_id = state.writing_challenge.active().unwrap().buffer_id.clone();
    state
        .editor
        .get_buffer_mut(&challenge_buffer_id)
        .unwrap()
        .replace_lines(vec!["one two".into()]);
    state.writing_challenge.active_mut().unwrap().last_activity =
        Instant::now() - Duration::from_secs(1);
    state.tick_challenge().unwrap();
    assert!(
        state.writing_challenge.is_active(),
        "a partially typed final word must remain in the isolated challenge buffer"
    );

    state
        .editor
        .get_buffer_mut(&challenge_buffer_id)
        .unwrap()
        .replace_lines(vec!["one two ".into()]);
    state.writing_challenge.active_mut().unwrap().last_activity = Instant::now();
    state.tick_challenge().unwrap();
    assert!(
        state.writing_challenge.is_active(),
        "the input burst must remain isolated until the brief completion quiet period"
    );

    state.writing_challenge.active_mut().unwrap().last_activity =
        Instant::now() - CHALLENGE_SUCCESS_IDLE_GRACE - Duration::from_millis(1);
    state.tick_challenge().unwrap();
    assert!(state.writing_challenge.is_idle());
    let challenges = state.app.list_writing_challenges().unwrap();
    assert_eq!(challenges.len(), 1);
    assert_eq!(challenges[0].outcome, "success");
    assert_eq!(challenges[0].words_written, Some(2));
}

#[test]
fn interface_navigation_and_resize_pause_kamikaze_inactivity_clock() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.prompt = "challenge-start 10 600 kamikaze".into();
    state.command().unwrap();
    state.editor[0] = "keep this draft".into();
    state.workspace = Workspace::Dashboard;
    state.writing_challenge.active_mut().unwrap().last_activity =
        Instant::now() - Duration::from_secs(30);
    assert!(!state.tick_challenge().unwrap());
    assert_eq!(state.editor[0], "keep this draft");
    assert_eq!(
        state
            .writing_challenge
            .active()
            .unwrap()
            .grace_pauses_remaining,
        2
    );

    state.pause_challenge_inactivity();
    assert!(
        state
            .writing_challenge
            .active()
            .unwrap()
            .last_activity
            .elapsed()
            < Duration::from_secs(1)
    );
}

#[test]
fn challenge_grace_and_progressive_deletion_settings_are_captured_per_session() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.prompt = "challenge-pauses 0".into();
    state.command().unwrap();
    state.prompt = "challenge-delete-rate 2".into();
    state.command().unwrap();
    state.prompt = "challenge-taunt {words} retained; {deleted} lost".into();
    state.command().unwrap();
    state.prompt = "challenge-start 20 600 kamikaze".into();
    state.command().unwrap();
    assert_eq!(
        state
            .writing_challenge
            .active()
            .unwrap()
            .grace_pauses_remaining,
        0
    );
    assert_eq!(
        state
            .writing_challenge
            .active()
            .unwrap()
            .deletion_words_per_penalty,
        2
    );
    assert_eq!(
        state.writing_challenge.active().unwrap().failure_taunt,
        "{words} retained; {deleted} lost"
    );
    assert_eq!(render_challenge_taunt("{words}/{deleted}", 9, 4), "9/4");
    state.editor.replace_active(vec!["one two three".into()]);
    state.writing_challenge.active_mut().unwrap().last_activity =
        Instant::now() - Duration::from_secs(11);
    state.tick_challenge().unwrap();
    assert_eq!(state.editor[0], "one ");
}

#[test]
fn named_manuscript_bookmark_survives_restart_and_scene_move() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Bookmarks"), "Bookmarks").unwrap();
    let first_chapter = app.create_chapter(None, "First", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Second", 1).unwrap();
    let scene = app.create_scene(first_chapter, "Road", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The old road bends.\nA gate stands.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 4));
    state.cursor = (0, 12);
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Scratch".into()]);
    state
        .editor
        .get_buffer_mut("scratch-buffer:unrelated")
        .unwrap()
        .dirty = true;
    state.editor.activate("scratch-buffer:unrelated");
    state
        .execute_legacy_palette_command("manuscript-bookmark-save old-road")
        .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .lines(),
        ["Scratch"]
    );
    assert!(
        state
            .editor
            .get_buffer("scratch-buffer:unrelated")
            .unwrap()
            .dirty
    );
    state.app.move_scene(scene, second_chapter, 0).unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened
        .execute_legacy_palette_command("manuscript-bookmark-jump old-road")
        .unwrap();
    assert_eq!(reopened.focused_scene_id(), Some(scene));
    assert_eq!(reopened.cursor, (0, 4));
    assert_eq!(reopened.editor[0], "The old road bends.");
    reopened
        .execute_legacy_palette_command("manuscript-bookmark-list")
        .unwrap();
    assert!(reopened.message.contains("old-road"));
}

#[test]
fn bookmarks_and_temporary_marks_resolve_unopened_crlf_documents() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Marks"), "Marks").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Café\r\nsame\r\nsame")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.cursor = (2, 0);
    state
        .execute_legacy_palette_command("manuscript-bookmark-save place")
        .unwrap();
    state
        .execute_legacy_palette_command("mark-set place")
        .unwrap();
    state.open_scene(second).unwrap();
    assert!(
        state
            .editor
            .remove_buffer(&format!("scene:{first}"))
            .is_some()
    );
    state
        .execute_legacy_palette_command("mark-jump place")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.cursor, (2, 0));

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened
        .execute_legacy_palette_command("manuscript-bookmark-jump place")
        .unwrap();
    assert_eq!(reopened.focused_scene_id(), Some(first));
    assert_eq!(reopened.cursor, (2, 0));
}

#[test]
fn named_registers_rotate_transactionally_and_persist() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.editor_automation.registers_mut().extend([
        ("a".into(), "one".into()),
        ("b".into(), "two".into()),
        ("c".into(), "three".into()),
    ]);
    state.prompt = "register-rotate a b c".into();
    state.command().unwrap();
    assert_eq!(state.editor_automation.registers()["a"], "three");
    assert_eq!(state.editor_automation.registers()["b"], "one");
    assert_eq!(state.editor_automation.registers()["c"], "two");
    state.prompt = "register-rotate a a".into();
    assert!(state.command().is_err());
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    let state = AppState::new(reopened, default_bindings());
    assert_eq!(state.editor_automation.registers()["a"], "three");
    assert_eq!(state.editor_automation.registers()["b"], "one");
    assert_eq!(state.editor_automation.registers()["c"], "two");
}

#[test]
fn writing_challenge_graph_is_bounded_and_exposes_target_progress() {
    let rows = challenge_progress_rows(&[
        story_storage::WritingChallengeRecord {
            id: "a".into(),
            started_at: 1,
            deadline_at: 60,
            target_words: 10,
            mode: "steady".into(),
            ended_at: Some(30),
            words_written: Some(5),
            status: "completed".into(),
            words_deleted: 2,
            pauses_consumed: 2,
            outcome: "timeout".into(),
        },
        story_storage::WritingChallengeRecord {
            id: "b".into(),
            started_at: 2,
            deadline_at: 60,
            target_words: 10,
            mode: "steady".into(),
            ended_at: Some(30),
            words_written: Some(100),
            status: "completed".into(),
            words_deleted: 0,
            pauses_consumed: 0,
            outcome: "success".into(),
        },
    ]);
    assert!(rows[0].contains("5/10 words"));
    assert!(rows[0].contains("██████████░░░░░░░░░░"));
    assert!(rows[1].contains("████████████████████"));
}

#[test]
fn daily_writing_graph_groups_sessions_and_accumulates_words_by_utc_date() {
    let record = |id: &str, started_at: i64, words_written| story_storage::WritingChallengeRecord {
        id: id.into(),
        started_at,
        deadline_at: started_at + 60,
        target_words: 100,
        mode: "steady".into(),
        ended_at: Some(started_at + 30),
        words_written,
        status: "completed".into(),
        words_deleted: 0,
        pauses_consumed: 0,
        outcome: "success".into(),
    };
    let rows = daily_writing_rows(&[
        record("first", 1_700_000_000, Some(120)),
        record("second", 1_700_000_500, Some(80)),
        record("third", 1_700_086_400, Some(100)),
        record("active", 1_700_086_500, None),
    ]);
    assert_eq!(rows.len(), 2);
    assert!(rows[0].contains("200 words · 2 sessions · 200 cumulative"));
    assert!(rows[1].contains("100 words · 1 session · 300 cumulative"));
}

#[test]
fn challenge_streaks_track_success_days_and_ignore_failures() {
    let today = 20_000i64;
    let record = |id: &str, day: i64, outcome: &str, words| story_storage::WritingChallengeRecord {
        id: id.into(),
        started_at: day * 86_400,
        deadline_at: day * 86_400 + 600,
        target_words: 100,
        mode: "steady".into(),
        ended_at: Some(day * 86_400 + 300),
        words_written: words,
        status: "completed".into(),
        words_deleted: 0,
        pauses_consumed: 0,
        outcome: outcome.into(),
    };
    let challenges = [
        record("a", today - 5, "success", Some(100)),
        record("b", today - 4, "success", Some(100)),
        record("failure", today - 3, "timeout", Some(50)),
        record("c", today - 1, "success", Some(100)),
        record("d", today, "success", Some(100)),
        record("zero", today, "success", Some(0)),
    ];
    let rows = challenge_streak_rows(&challenges, today);
    assert!(rows[0].contains("current 2 days"));
    assert!(rows[0].contains("best 2 days"));
    assert!(challenge_streak_rows(&challenges, today + 3)[0].contains("current 0 days"));
    assert!(challenge_streak_rows(&[], today)[0].contains("no successful"));
}

#[test]
fn custom_goal_commands_create_events_and_show_daily_progress() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let today = time::OffsetDateTime::now_utc().date();
    let date = format!(
        "{:04}-{:02}-{:02}",
        today.year(),
        u8::from(today.month()),
        today.day()
    );
    state
        .execute_legacy_palette_command(&format!(
            "goal-create {date} {date} 500 100 UTC real project Drafting sprint"
        ))
        .unwrap();
    let goal = state.app.list_writing_goals(false).unwrap().remove(0);
    assert_eq!(goal.title, "Drafting sprint");
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    state
        .execute_legacy_palette_command(&format!(
            "goal-record {} {now} manual fixture-source abc123 none 90 75 Hand-entered count",
            goal.id
        ))
        .unwrap();
    assert_eq!(
        state.app.list_writing_goal_events(&goal.id).unwrap().len(),
        1
    );
    state
        .execute_legacy_palette_command(&format!("goal-progress {}", goal.id))
        .unwrap();
    assert!(state.message.contains("target=500"));
    assert!(state.message.contains("real=175"));
}

#[test]
fn writing_streaks_count_distinct_positive_completed_days() {
    let today = 20_000i64;
    let sessions = [today - 6, today - 5, today - 4, today - 1, today]
        .into_iter()
        .enumerate()
        .map(|(index, day)| story_storage::WritingSessionRecord {
            id: format!("session-{index}"),
            started_at: day * 86_400,
            ended_at: Some(day * 86_400 + 60),
            scene_id: None,
            start_words: 0,
            end_words: Some(10),
            words_delta: Some(10),
            status: "completed".into(),
        })
        .chain(std::iter::once(story_storage::WritingSessionRecord {
            id: "abandoned".into(),
            started_at: (today - 2) * 86_400,
            ended_at: Some((today - 2) * 86_400 + 60),
            scene_id: None,
            start_words: 0,
            end_words: Some(50),
            words_delta: Some(50),
            status: "abandoned".into(),
        }))
        .collect::<Vec<_>>();

    let rows = writing_streak_rows(&sessions, today);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains("current 2 days"));
    assert!(rows[0].contains("best 3 days"));
    assert!(writing_streak_rows(&[], today)[0].contains("no completed"));
    assert!(writing_streak_rows(&sessions, today + 3)[0].contains("current 0 days"));
}

#[test]
fn terminal_manages_and_checks_event_dependency_assertions() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    let first = state.app.add_event("Message", "").unwrap();
    let second = state.app.add_event("Response", "").unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "event-dependency-add {first} {second} precedes delivery comes first"
        ))
        .unwrap();
    assert!(state.message.contains("Added event dependency"));
    state
        .execute_legacy_palette_command("event-dependency-list")
        .unwrap();
    assert!(state.message.contains("delivery comes first"));
    state
        .execute_legacy_palette_command("event-dependency-check")
        .unwrap();
    assert!(state.message.contains("Unknown"));
    state
        .execute_legacy_palette_command(&format!(
            "event-dependency-update {first} {second} precedes order revised"
        ))
        .unwrap();
    assert_eq!(
        state.app.list_event_dependencies().unwrap()[0].notes,
        "order revised"
    );
    state
        .execute_legacy_palette_command(&format!(
            "event-dependency-remove {first} {second} precedes"
        ))
        .unwrap();
    assert!(state.app.list_event_dependencies().unwrap().is_empty());
}

#[test]
fn terminal_updates_event_story_time_without_changing_event_identity_or_title() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let id = story_core::EventId::new();
    project
        .add_story_event(&story_core::StoryEvent {
            id,
            title: "Crossing the bridge".into(),
            description: "They leave before dawn".into(),
            start: story_core::StoryTime::exact(1),
            end: story_core::StoryTime::exact(2),
            source_time_text: "first day".into(),
        })
        .unwrap();
    let mut state = AppState::new(project, default_bindings());
    state
        .execute_legacy_palette_command(&format!(
            "event-time-set {id} | ~6,4,8 | 9..12 | during the storm"
        ))
        .unwrap();
    let event = state
        .app
        .list_events()
        .unwrap()
        .into_iter()
        .find(|event| event.id == id)
        .unwrap();
    assert_eq!(event.title, "Crossing the bridge");
    assert_eq!(event.start.nominal, Some(6));
    assert_eq!(event.start.lower, Some(4));
    assert_eq!(event.start.upper, Some(8));
    assert_eq!(event.end.lower, Some(9));
    assert_eq!(event.end.upper, Some(12));
    assert_eq!(event.source_time, "during the storm");
}

#[test]
fn tools_inspect_unicode_opens_navigable_results_and_previews_one_safe_normalisation() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unicode");
    let mut app = WriterApp::create_project(&project, "Unicode").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "An\u{00A0}odd\u{200B}space and emoji 👩‍💻.\n\n",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let original = state.editor.join("\n");
    let command = command_by_id("analysis.inspect-unicode").unwrap();
    assert_eq!(command.category, "Tools");
    let tools = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Tools")
        .unwrap();
    state.open_menu_category(tools);
    let entries = state.menu_visible_entries();
    state.menu_state.set_selected(
        entries
            .iter()
            .position(|entry| entry.id == command.id)
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.unicode_dialog_state.scope_picker().is_some());
    state.finish_unicode_scope_picker().unwrap();
    assert!(state.pane_states.focused_id() != 1);
    assert_eq!(state.editor.join("\n"), original);
    let review = state
        .focused_registered_pane()
        .and_then(|pane| pane.unicode.as_ref())
        .unwrap();
    assert_eq!(review.findings.len(), 3);
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .content
            .contains("U+00A0")
    );
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .content
            .contains("U+200B")
    );
    state.editor_preferences.contextual_help = false;
    let review_index = state
        .pane_states
        .panes()
        .iter()
        .position(|pane| pane.pane_id == state.pane_states.focused_id())
        .unwrap();
    for put_review_first in [false, true, false] {
        if put_review_first || state.pane_states.focused_is_root() {
            state.pane_states.swap_order(0, review_index);
        }
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(180, 30)).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let footer = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .skip(180 * 28)
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(footer.contains("3 finding(s)"), "{footer}");
        assert!(footer.contains("Current document"), "{footer}");
        assert!(footer.contains("manuscript unchanged"), "{footer}");
        state.pane_navigation.set_prefix_active(true);
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let footer = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .skip(180 * 28)
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(footer.contains("Pane prefix"), "{footer}");
        assert!(footer.contains("1–4"), "{footer}");
        assert!(footer.contains("Tab/Shift+Tab"), "{footer}");
        assert!(!footer.contains("↑↓←→ focus"), "{footer}");
        state.pane_navigation.set_prefix_active(false);
    }

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.selected_text().as_deref(), Some("\u{00A0}"));
    state.focus_other_pane();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .content
            .contains("Proposed: \" \"")
    );
    assert_eq!(state.editor.join("\n"), original);
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.editor.join("\n"), original);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_ne!(
        state.pane_states.focused_id(),
        1,
        "review pane retains focus after applying the source edit"
    );
    assert_eq!(
        state.editor.join("\n"),
        "An odd\u{200B}space and emoji 👩‍💻.\n\n"
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        state.editor.join("\n")
    );
}

#[test]
fn terminal_query_command_filters_datetime_metadata() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let field = story_core::FieldId::new();
    project
        .define_custom_field(&story_core::CustomFieldDefinition {
            id: field,
            name: "Deadline".into(),
            field_type: story_core::FieldType::DateTime,
            required: false,
            default_value: None,
            enum_values: vec![],
            reference_kind: None,
        })
        .unwrap();
    project
        .set_custom_field(
            scene,
            field,
            &story_core::FieldValue::DateTime("2026-11-20T13:45:00Z".into()),
        )
        .unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.prompt = format!("query-save deadlines meta-text={field}:2026-11");
    state.command().unwrap();
    let query = state.app.list_saved_queries().unwrap()[0].id;
    assert_eq!(state.app.run_scene_query(query).unwrap(), vec![scene]);
}

#[test]
fn custom_reference_list_field_offers_recoverable_deletion() {
    let root = tempfile::tempdir().unwrap();
    let mut project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = project.create_chapter(None, "Chapter", 0).unwrap();
    let scene = project.create_scene(chapter, "Scene", 0).unwrap();
    let field = story_core::FieldId::new();
    project
        .define_custom_field(&story_core::CustomFieldDefinition {
            id: field,
            name: "Participants".into(),
            field_type: story_core::FieldType::EntityRefs,
            required: false,
            default_value: None,
            enum_values: vec![],
            reference_kind: Some("character".into()),
        })
        .unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_scene_custom_field_actions(scene, field).unwrap();
    let panel = state.help_panel.as_ref().unwrap();
    let index = panel
        .lines
        .iter()
        .position(|line| line == "Delete field…")
        .unwrap();
    state.help_panel = None;
    state.handle_scene_custom_field_action(index).unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Delete Custom Field?"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.list_archived_custom_field_definitions().unwrap()[0].id,
        field
    );
}

#[test]
fn terminal_review_merge_applies_non_overlapping_changes_and_leaves_conflicts_unmodified() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let base = "One.\nTwo.\nThree.\n";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "One local.\nTwo.\nThree.\n")
        .unwrap();
    let base_file = directory.path().join("base.txt");
    let review_file = directory.path().join("review.txt");
    fs::write(&base_file, base).unwrap();
    fs::write(&review_file, "One.\nTwo.\nThree reviewed.\n").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.mode = Some(':');
    state.prompt = format!(
        "review-merge {scene} {} {}",
        base_file.display(),
        review_file.display()
    );
    state.command().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "One local.\nTwo.\nThree reviewed.\n"
    );
    fs::write(&review_file, "One external.\nTwo.\nThree.\n").unwrap();
    state.mode = Some(':');
    state.prompt = format!(
        "review-merge {scene} {} {}",
        base_file.display(),
        review_file.display()
    );
    state.command().unwrap();
    assert!(state.message.contains("conflict"));
    let review = state
        .pane_states
        .additional()
        .iter()
        .find(|pane| pane.title == "Editorial conflict review")
        .unwrap_or_else(|| {
            panic!(
                "conflict review remains in its own pane; message={:?}, panes={:?}",
                state.message,
                state.pane_states.additional()
            )
        });
    assert_eq!(review.title, "Editorial conflict review");
    assert!(matches!(
        review.ownership,
        PaneOwnership::ApplicationTemporary { .. }
    ));
    assert!(review.content.contains("BASE"));
    assert!(review.content.contains("LOCAL"));
    assert!(review.content.contains("REVIEWED"));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "One local.\nTwo.\nThree reviewed.\n"
    );
    let unrelated_buffer_id = "scratch-buffer:900";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);
    state.mode = Some(':');
    state.prompt = format!(
        "review-resolve {scene} {} {} external",
        base_file.display(),
        review_file.display()
    );
    state.command().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "One external.\nTwo.\nThree reviewed.\n"
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "One external.\nTwo.\nThree reviewed.\n"
    );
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
fn history_command_opens_revision_browser_at_current_scene() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let empty = app.create_scene(chapter, "No revisions", 2).unwrap();
    app.create_snapshot(first, "First revision").unwrap();
    let snapshot = app.create_snapshot(second, "Second revision").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(second).unwrap();
    state.mode = Some(':');
    state.prompt = "history".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Revisions);
    assert_eq!(revision_items(&state)[state.revision_index].1.id, snapshot);
    state
        .editor
        .get_buffer_mut(&format!("scene:{second}"))
        .unwrap()
        .dirty = true;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.revision_diff, Some(snapshot));
    assert!(state.message.contains("saved version, not unsaved edits"));
    assert!(state.request_revision_document_restore().is_err());
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Saved version only"), "{rendered}");

    state.open_scene(empty).unwrap();
    state.mode = Some(':');
    state.prompt = "history".into();
    state.command().unwrap();
    assert!(state.message.contains("No snapshots for this scene"));
}

#[test]
fn menu_shortcuts_are_registry_driven_and_plain_slash_remains_prose() {
    let bindings = default_bindings();
    assert!(!bindings.iter().any(|(key, _)| *key == 10));
    assert!(
        bindings
            .iter()
            .any(|(key, workspace)| *key == 9 && *workspace == Workspace::Analytics)
    );
    assert!(
        bindings
            .iter()
            .any(|(key, workspace)| *key == 11 && *workspace == Workspace::Issues)
    );
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, bindings);
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.menu_state.is_open());
    state.menu_state.close();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu_state.is_open());
    state.menu_state.close();
    // Slash is ordinary manuscript input when the editor owns focus.
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "/");
}

#[test]
fn function_key_override_and_menu_chord_sequence_are_registry_driven() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.function_bindings.push((10, Workspace::Analytics));
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("menu.main").unwrap()),
        vec!["Ctrl+/", "Alt+M"]
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);
    assert!(state.menu_state.is_closed());

    state.workspace = Workspace::Editor;
    handle(&mut state, KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    state.workspace = Workspace::Editor;
    state.context_command_bindings = vec![ContextCommandBinding {
        context: "editor".into(),
        sequence: parse_key_sequence("Ctrl+/, F").unwrap(),
        command_id: "menu.main".into(),
    }];
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("menu.main").unwrap()),
        vec!["Ctrl+/, F", "Alt+M"]
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.keybinding_interaction.pending_sequence().is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('f'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu_state.is_open());
    assert!(state.keybinding_interaction.pending_sequence().is_none());

    state.menu_state.close();
    state.command_bindings = vec![(parse_shortcut("Alt+F").unwrap(), "menu.file".to_owned())];
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("menu.file").unwrap()),
        vec!["Alt+F"]
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('f'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.menu_state.current().map(|menu| menu.top), Some(0));

    state.menu_state.close();
    state.command_bindings = vec![(parse_shortcut("F1").unwrap(), "view.analytics".to_owned())];
    assert!(effective_command_shortcuts(&state, command_by_id("help.context").unwrap()).is_empty());
    handle(&mut state, KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);
    assert!(state.help_panel.is_none());
}

#[test]
fn contextual_help_preserves_dialog_state_and_returns_to_it() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.mode = Some('q');
    state.prompt = "quit".into();
    state.message = "Unsaved changes".into();
    let original_prompt = state.prompt.clone();
    let original_message = state.message.clone();

    state
        .dispatch_registered_command_id("help.context")
        .unwrap();
    assert_eq!(state.mode, Some('q'));
    assert_eq!(state.prompt, original_prompt);
    assert_eq!(state.message, original_message);
    let panel = state.help_panel.as_ref().unwrap();
    assert!(panel.title.contains("dialogue"));
    assert!(panel.lines.iter().any(|line| line.contains("Quit choices")));

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());
    assert_eq!(state.mode, Some('q'));
    assert_eq!(state.prompt, original_prompt);
}

#[test]
fn window_prefix_p_opens_a_selectable_layout_dialog_and_enter_loads_it() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 160,
        height: 50,
    });
    state.save_named_window_layout("Writing").unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().pane_count(), 2);
    let scratch_pane_id = state
        .pane_layout
        .as_ref()
        .unwrap()
        .panes()
        .into_iter()
        .find(|pane_id| {
            state
                .pane_states
                .get(*pane_id)
                .is_some_and(|pane| pane.source_key.starts_with("scratch-buffer:"))
        })
        .unwrap();
    assert!(state.focus_manual_pane(scratch_pane_id));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE),
    )
    .unwrap();
    let scratch_key = state
        .pane_states
        .get(scratch_pane_id)
        .unwrap()
        .source_key
        .clone();
    assert_eq!(
        state.editor.get_buffer(&scratch_key).unwrap().join("\n"),
        "n"
    );
    assert!(state.editor.get_buffer(&scratch_key).unwrap().dirty);
    assert!(state.focus_manual_pane(1));
    state.save_named_window_layout("Split").unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL),
    )
    .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('p'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.pane_navigation.layout_picker().unwrap().names(),
        ["Split", "Writing"]
    );
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .chunks(120)
        .map(|cells| cells.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(rendered.contains("Workspace Layouts"), "{rendered}");
    assert!(rendered.contains("Writing"), "{rendered}");
    state.pane_navigation.move_layout_selection(1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pane_navigation.layout_picker().is_none());
    assert_eq!(state.pane_layout.as_ref().unwrap().pane_count(), 1);
    assert!(state.message.contains("Loaded workspace layout"));
    assert_eq!(state.pane_states.panes().len(), 2);
    assert_eq!(
        state.editor.get_buffer(&scratch_key).unwrap().join("\n"),
        "n"
    );
    assert!(state.editor.get_buffer(&scratch_key).unwrap().dirty);
    state.load_named_window_layout("Split").unwrap();
    assert_eq!(state.pane_layout.as_ref().unwrap().pane_count(), 2);
    assert_eq!(state.pane_states.panes().len(), 2);
    assert_eq!(
        state.pane_states.get(scratch_pane_id).unwrap().source_key,
        scratch_key
    );
}

#[test]
fn ctrl_backslash_prefix_is_keymap_configurable_and_does_not_override_user_bindings() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Existing draft text".into()]);

    let prefix = KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL);
    assert_eq!(parse_shortcut(r"Ctrl+\").unwrap(), prefix);
    assert_eq!(parse_shortcut("Ctrl+4").unwrap(), prefix);
    assert_eq!(format_key_event(prefix), r"Ctrl+\");
    assert_eq!(
        parse_shortcut("Ctrl+/").unwrap(),
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL)
    );
    assert!(parse_shortcut("Ctrl++").is_err());

    let enhanced_prefix = KeyEvent::new(KeyCode::Char('\\'), KeyModifiers::CONTROL);
    assert_eq!(
        normalize_standard_terminal_key(&state, enhanced_prefix),
        prefix
    );
    assert_eq!(pane_navigation_debug_key_label(enhanced_prefix), r"Ctrl+\");
    handle(&mut state, enhanced_prefix).unwrap();
    assert!(state.pane_navigation.prefix_active());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    state.command_bindings = vec![(prefix, "edit.select-all".into())];
    handle(&mut state, prefix).unwrap();
    assert!(!state.pane_navigation.prefix_active());
    assert_eq!(state.editor.join("\n"), "Existing draft text");
    assert_eq!(
        state.message,
        "Selected all text in the current manuscript document"
    );
    assert_eq!(
        state.selected_text().as_deref(),
        Some("Existing draft text")
    );

    state.command_bindings.clear();
    state.command_bindings = vec![(parse_shortcut("Ctrl+F").unwrap(), "window.prefix".into())];
    assert_eq!(
        effective_command_shortcuts(&state, command_by_id("window.prefix").unwrap()),
        vec!["Ctrl+F"]
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.pane_navigation.prefix_active());
}

#[test]
fn prefix_sequence_notation_uses_comma_for_sequential_keys_and_plus_only_for_modifiers() {
    let prefix_then_one = parse_key_sequence(r"Ctrl+\, 1").unwrap();
    assert_eq!(prefix_then_one.len(), 2);
    assert_eq!(
        prefix_then_one[0],
        KeyEvent::new(KeyCode::Char('4'), KeyModifiers::CONTROL)
    );
    assert_eq!(
        prefix_then_one[1],
        KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE)
    );
    assert_eq!(format_key_sequence(&prefix_then_one), r"Ctrl+\, 1");
    let simultaneous = parse_shortcut("Ctrl+Shift+O").unwrap();
    assert_eq!(
        simultaneous.modifiers,
        KeyModifiers::CONTROL | KeyModifiers::SHIFT
    );
    assert_eq!(format_key_event(simultaneous), "Ctrl+Shift+O");
    assert_eq!(
        format_key_event(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::SHIFT)),
        "Shift+Plus"
    );
    assert_eq!(
        parse_shortcut("Shift+Plus").unwrap().code,
        KeyCode::Char('+')
    );
}

#[test]
fn help_overlay_routes_to_menu_without_consuming_plain_slash() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    state
        .dispatch_registered_command_id("help.context")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.help_panel.is_none());
    assert!(state.menu_state.is_open());
}

#[test]
fn conventional_ctrl_slash_terminal_byte_opens_menu_from_its_decoded_ctrl_seven_event() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    let decoded_control_slash = KeyEvent::new(KeyCode::Char('7'), KeyModifiers::CONTROL);
    assert_eq!(
        registered_global_command_for_key(&state, decoded_control_slash).map(|command| command.id),
        Some("menu.main")
    );
    handle(&mut state, decoded_control_slash).unwrap();
    assert!(state.menu_state.is_open());
}

#[test]
fn escape_prefixed_ctrl_slash_opens_menu_without_overriding_explicit_binding() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    let ambiguous = KeyEvent::new(
        KeyCode::Char('7'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    );
    let menu_key = KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL);
    assert_eq!(normalize_standard_terminal_key(&state, ambiguous), menu_key);
    handle(&mut state, ambiguous).unwrap();
    assert!(state.menu_state.is_open());

    state.menu_state.close();
    state.command_bindings = vec![(ambiguous, "help.context".into())];
    assert_eq!(
        normalize_standard_terminal_key(&state, ambiguous),
        ambiguous
    );
    handle(&mut state, ambiguous).unwrap();
    assert!(state.menu_state.is_closed());
    assert!(state.help_panel.is_some());
}

#[test]
fn question_mark_remains_manuscript_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "?");
    assert!(state.editor.dirty);
}

#[test]
fn planning_board_mouse_click_and_drag_move_only_the_selected_card() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let board = app.create_planning_board("Board").unwrap();
    let card = app
        .add_planning_board_item(board, "scene", &scene.to_string(), 3.0, 4.0, "beat")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::PlanningBoards;
    state.planning_board_id = Some(board);
    state.planning_board_area = Some(Rect::new(0, 0, 80, 24));
    let before = state.app.list_planning_board_items(board).unwrap();
    let item = before.iter().find(|item| item.id == card).unwrap();
    let bounds = planning_board_bounds(&before);
    let center = (item.x + item.width / 2.0, item.y + item.height / 2.0);
    let (column, row) = planning_world_to_canvas(
        state.planning_board_area.unwrap(),
        bounds.0,
        bounds.1,
        center.0,
        center.1,
    )
    .unwrap();
    handle_planning_board_mouse(
        &mut state,
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column,
            row,
            modifiers: KeyModifiers::NONE,
        },
    )
    .unwrap();
    assert_eq!(state.selected, 0);
    assert!(state.planning_drag.is_some());
    handle_planning_board_mouse(
        &mut state,
        MouseEvent {
            kind: MouseEventKind::Drag(MouseButton::Left),
            column: column + 6,
            row: row.saturating_sub(3),
            modifiers: KeyModifiers::NONE,
        },
    )
    .unwrap();
    handle_planning_board_mouse(
        &mut state,
        MouseEvent {
            kind: MouseEventKind::Up(MouseButton::Left),
            column: column + 6,
            row: row.saturating_sub(3),
            modifiers: KeyModifiers::NONE,
        },
    )
    .unwrap();
    let after = state.app.list_planning_board_items(board).unwrap();
    let moved = after.iter().find(|item| item.id == card).unwrap();
    assert!(moved.x > item.x);
    assert!(moved.y > item.y);
    assert!(state.planning_drag.is_none());
    assert_eq!(state.app.list_scenes(false).unwrap()[0].scene.id, scene);
}

#[test]
fn planning_board_mouse_wheel_pans_and_control_wheel_zooms() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let board = app.create_planning_board("Board").unwrap();
    app.add_planning_board_item(board, "scene", &scene.to_string(), 3.0, 4.0, "beat")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::PlanningBoards;
    state.planning_board_id = Some(board);
    state.planning_board_area = Some(Rect::new(0, 0, 80, 24));
    let initial = planning_board_bounds(&state.app.list_planning_board_items(board).unwrap());
    handle_planning_board_mouse(
        &mut state,
        MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 40,
            row: 12,
            modifiers: KeyModifiers::NONE,
        },
    )
    .unwrap();
    let panned = state.planning_board_view.as_ref().unwrap();
    assert!(panned.y_bounds[0] > initial.1[0]);
    let panned_y = panned.y_bounds;
    let previous_width = panned.x_bounds[1] - panned.x_bounds[0];
    let previous_height = panned_y[1] - panned_y[0];
    handle_planning_board_mouse(
        &mut state,
        MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 40,
            row: 12,
            modifiers: KeyModifiers::CONTROL,
        },
    )
    .unwrap();
    let zoomed = state.planning_board_view.as_ref().unwrap();
    assert!(zoomed.x_bounds[1] - zoomed.x_bounds[0] < previous_width);
    assert!(zoomed.y_bounds[1] - zoomed.y_bounds[0] < previous_height);
}

#[test]
fn planning_board_keyboard_connector_creates_and_renders_edge() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first_scene = app.create_scene(chapter, "First", 0).unwrap();
    let second_scene = app.create_scene(chapter, "Second", 1).unwrap();
    let board = app.create_planning_board("Board").unwrap();
    app.add_planning_board_item(board, "scene", &first_scene.to_string(), 0.0, 0.0, "first")
        .unwrap();
    app.add_planning_board_item(
        board,
        "scene",
        &second_scene.to_string(),
        40.0,
        0.0,
        "second",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::PlanningBoards;
    state.planning_board_id = Some(board);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.planning_connector_source.is_some());
    state.selected = 1;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.planning_connector_source.is_none());
    let connectors = state.app.list_planning_board_connectors(board).unwrap();
    assert_eq!(connectors.len(), 1);
    assert_eq!(connectors[0].label, "related");

    let backend = ratatui::backend::TestBackend::new(100, 28);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert!(state.planning_board_area.is_some());
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        rendered
            .chars()
            .any(|character| ('\u{2800}'..='\u{28ff}').contains(&character)),
        "Canvas connector should render using a Braille pattern marker"
    );
}

#[test]
fn entity_mention_command_lists_confirmed_cross_scene_appearances() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Mentions"), "Mentions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let object = app
        .create_story_object("Silver Key", "A small key.")
        .unwrap();
    for (scene, text) in [
        (first, "Café\r\nMara found the Silver Key."),
        (second, "The Silver Key was missing."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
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
    }
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command(&format!("entity-mentions object {object}"))
        .unwrap();
    assert!(state.message.contains("First"));
    assert!(state.message.contains("Second"));
    assert!(
        state
            .message
            .contains("narrative participation is tracked separately")
    );
    assert_eq!(state.search_locations.len(), 2);
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.selected_text().as_deref(), Some("Silver Key"));
}

#[test]
fn entity_mention_navigation_skips_a_loaded_externally_changed_scene() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Mentions"), "Mentions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let object = app.create_story_object("Silver Key", "A key.").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Silver Key")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "Another Silver Key")
        .unwrap();
    let mention = state
        .app
        .list_scene_mentions(scene)
        .unwrap()
        .into_iter()
        .find(|row| row.quote == "Silver Key")
        .unwrap();
    state
        .app
        .confirm_scene_mention(
            mention.id,
            story_core::MentionEntityKind::Object,
            &object.to_string(),
        )
        .unwrap();
    state
        .execute_legacy_palette_command(&format!("entity-mentions object {object}"))
        .unwrap();
    assert!(state.search_locations.is_empty());
    assert!(state.message.contains("No safe jump"), "{}", state.message);
    assert_eq!(state.editor.join("\n"), "Silver Key");
}

#[test]
fn direct_prose_live_counts_roll_up_without_saving_or_creating_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Prose section", 0).unwrap();
    let chapter = app
        .create_chapter(Some(section), "Prose chapter", 0)
        .unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Prose chapter",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_content_unit(prose).unwrap();
    let _ = outline_workspace_items(&state);
    state.clipboard_state.set_text("Direct prose\n\n".into());
    state.paste_clipboard();
    let rows = outline_workspace_items(&state);
    for title in ["Prose section", "Prose chapter"] {
        assert!(
            rows.iter()
                .any(|row| row.contains(title) && row.contains("[2 / —]")),
            "{rows:?}"
        );
    }
    assert_eq!(state.app.load_content_unit_text(prose).unwrap().0, "");
    assert!(state.app.list_scenes(false).unwrap().is_empty());
    state.undo_edit();
    let rows = outline_workspace_items(&state);
    assert!(
        rows.iter()
            .filter(|row| !row.contains("Book ·"))
            .all(|row| row.contains("[0 / —]")),
        "undo must immediately restore live aggregate word counts: {rows:?}"
    );
}

#[test]
fn inactive_semantic_view_uses_its_own_scroll_offset() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "first line\n**second line**\nthird line",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let peer = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(peer));
    state.open_scene(scene).unwrap();
    let first = state.pane_states.get_mut(1).unwrap();
    first.scroll = 1;
    let lines = inactive_editor_render_lines(
        &mut state.editor,
        &state.editor_preferences,
        state.pane_states.get(1).unwrap(),
    )
    .unwrap();
    let area = Rect::new(0, 0, 40, 2);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    ratatui::widgets::Widget::render(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((1, 0)),
        area,
        &mut buffer,
    );
    let first = &buffer.content()[..40];
    assert_eq!(
        first
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
            .trim(),
        "second line"
    );
    assert!(
        first
            .iter()
            .any(|cell| cell.modifier.contains(Modifier::BOLD))
    );
}

#[test]
fn manual_layout_operations_reject_unregistered_layout_leaves_atomically() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let mut layout = pane_layout::PaneLayout::default();
    layout
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            state.pane_layout_state.bounds(),
            18,
            6,
        )
        .unwrap();
    let original = layout.clone();
    state.pane_layout = Some(layout);

    assert!(state.ensure_manual_pane_layout().is_err());
    assert_eq!(state.pane_layout.as_ref(), Some(&original));
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.pane_states.panes().len(), 1);
}

#[test]
fn custom_metadata_picker_does_not_repeat_standard_scene_fields() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.select_scene_in_current_outliner(scene);
    state.open_scene_custom_metadata_picker();
    let panel = state.help_panel.as_ref().unwrap();
    assert_eq!(panel.title, "Scene Custom Metadata");
    assert!(panel.lines.iter().any(|line| line == "Add Custom Field…"));
    assert!(!panel.lines.iter().any(|line| line.contains("Goal")));
    assert!(!panel.lines.iter().any(|line| line.contains("Synopsis")));
}

#[test]
fn manuscript_note_manager_navigates_and_removes_all_references_atomically() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "First [^source] and second [^source].\n\n[^source]: Archive record.\n    Second paragraph.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    state.open_manuscript_note_manager().unwrap();
    let panel = state.help_panel.as_ref().unwrap();
    let panel_title = panel.title.clone();
    assert!(panel_title.starts_with("Manuscript Notes · scene:"));
    assert_eq!(panel.lines, ["source · Archive record. Second paragraph."]);
    state
        .handle_manuscript_note_manager_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &panel_title,
        )
        .unwrap();
    assert_eq!(
        state.cursor,
        editor_position_from_byte(original, original.find("Archive record.").unwrap()).unwrap()
    );
    assert!(state.help_panel.is_none());

    state.open_manuscript_note_manager().unwrap();
    let title = state.help_panel.as_ref().unwrap().title.clone();
    state
        .handle_manuscript_note_manager_key(
            KeyEvent::new(KeyCode::Delete, KeyModifiers::NONE),
            &title,
        )
        .unwrap();
    let title = state.help_panel.as_ref().unwrap().title.clone();
    assert!(title.starts_with("Confirm Note Removal · "));
    state
        .handle_manuscript_note_manager_key(
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            &title,
        )
        .unwrap();
    state
        .handle_manuscript_note_manager_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &title,
        )
        .unwrap();
    let buffer_id = format!("scene:{scene}");
    assert_eq!(
        state
            .editor
            .get_buffer(&buffer_id)
            .unwrap()
            .lines()
            .join("\n"),
        "First and second."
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
fn previous_and_next_manuscript_positions_form_a_safe_bidirectional_history() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "The Station", 0).unwrap();
    let second = app.create_scene(chapter, "The Market", 1).unwrap();
    for (scene, text) in [
        (first, "Thomas waits beside the station clock."),
        (second, "A unique lantern-marker glows above the market."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first).unwrap();
    state.cursor = (0, 5);

    state.return_to_next_location().unwrap();
    assert_eq!(state.message, "No next manuscript position");
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.cursor, (0, 5));

    state
        .run_named_text_search("lantern-marker", "all")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.location_history.len(), 1);
    state.find_replace_state.close_panel();
    state.return_to_previous_location().unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.cursor, (0, 5));
    assert_eq!(state.forward_location_history.len(), 1);

    state.return_to_next_location().unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.forward_location_history.len(), 0);
    assert_eq!(state.location_history.len(), 1);

    state.return_to_previous_location().unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert!(state.forward_location_history.len() == 1);
    assert_eq!(state.location_history.len(), 0);
}

#[test]
fn ex_style_percent_substitution_uses_line_anchors_without_touching_embedded_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Codes", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "CH12\nCH34\nxCH56")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unrelated", vec!["Other text".into()]);
    state.editor.activate("scratch-buffer:unrelated");
    state.mode = Some(':');
    state.prompt = ":%s/^CH/Ch/g".into();
    state.command().unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_buffer)
            .unwrap()
            .lines()
            .join("\n"),
        "Ch12\nCh34\nxCH56"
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
    assert!(state.message.contains("all matches per line"));
}

#[test]
fn ex_substitution_parser_accepts_escaped_delimiters_and_rejects_unknown_flags() {
    let substitution = parse_ex_substitution(r":%s/a\/b/x\/y/gi").unwrap().unwrap();
    assert!(!substitution.current_line_only);
    assert_eq!(substitution.pattern, "a/b");
    assert_eq!(substitution.replacement, "x/y");
    assert!(substitution.global_per_line);
    assert!(!substitution.case_sensitive);
    assert!(parse_ex_substitution(":%s/a/b/z").is_err());
}

#[test]
fn ctrl_home_and_ctrl_end_navigate_to_document_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "First line\nLast line")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (1, 4);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Home, KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.cursor, (0, 0));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::End, KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.cursor, (1, 9));
}

#[test]
fn registered_argument_prompt_hides_internal_command_name() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let command = command_by_id("search.query-assert-save").unwrap();
    state.prompt_for_registered_command(command).unwrap();
    assert_eq!(state.mode, Some(':'));
    assert!(state.command_input.has_hidden_command_prefix());
    assert!(state.prompt.starts_with("query-assert-save "));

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
    let initial = render(&mut state);
    assert!(!initial.contains("query-assert-save"), "{initial}");
    assert!(initial.contains("Persist count assertions"), "{initial}");

    for character in "ideas exactly:1".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
        )
        .unwrap();
    }
    let entered = render(&mut state);
    assert!(entered.contains("ideas exactly:1"), "{entered}");
    assert!(!entered.contains("query-assert-save"), "{entered}");
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.mode, None);
    assert_eq!(state.command_input.has_hidden_command_prefix(), false);
}

#[test]
fn table_dimension_prompt_validates_bounds_and_keeps_two_by_two_default() {
    assert_eq!(parse_table_dimensions("").unwrap(), (2, 2));
    assert_eq!(parse_table_dimensions("3x4").unwrap(), (3, 4));
    assert_eq!(parse_table_dimensions(" 5 × 2 ").unwrap(), (5, 2));
    assert!(parse_table_dimensions("51x2").is_err());
    assert!(parse_table_dimensions("2x13").is_err());
    assert!(parse_table_dimensions("2x2x2").is_err());
}

#[test]
fn selected_scenes_open_as_ordered_live_continuous_documents() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let middle = app.create_scene(chapter, "Middle", 1).unwrap();
    let last = app.create_scene(chapter, "Last", 2).unwrap();
    for (scene, text) in [
        (first, "First text"),
        (middle, "Middle text"),
        (last, "Last text"),
    ] {
        let hash = app.load_scene_text(scene).unwrap().1;
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.selected_scenes = [last, first].into_iter().collect();
    state.menu_state.set(MenuState {
        top: OUTLINE_MENU_INDEX,
        selected: 0,
    });
    let command = command_by_id("document.open-selected-continuous").unwrap();
    assert_eq!(state.command_disabled_reason(command), None);
    assert!(
        state
            .menu_commands()
            .iter()
            .any(|entry| entry.id == "document.open-selected-continuous")
    );

    state
        .dispatch_registered_command_id_with_args(command.id, None)
        .unwrap();
    let pane_id = state.focused_pane_id();
    let pane = state.pane_states.get(pane_id).unwrap();
    let continuous = pane.continuous_edit.as_ref().unwrap();
    assert_eq!(continuous.root, None);
    assert_eq!(
        continuous
            .sources
            .iter()
            .map(|source| source.key.clone())
            .collect::<Vec<_>>(),
        vec![format!("scene:{first}"), format!("scene:{last}")]
    );
    assert_eq!(pane.title, "Selected Items (2)");
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{middle}"))
            .is_none()
    );

    state.insert_text_at_cursor("Edited: ").unwrap();
    state.save_all_dirty_buffers().unwrap();
    assert_eq!(
        state.app.load_scene_text(first).unwrap().0,
        "Edited: First text"
    );
    assert_eq!(state.app.load_scene_text(last).unwrap().0, "Last text");
}

#[test]
fn continuous_cross_document_delete_uses_only_grouped_history() {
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
    state.move_editor_cursors(CursorMotion::Down, true);
    for _ in 0..7 {
        state.move_editor_cursors(CursorMotion::Right, true);
    }
    assert_eq!(
        state.selected_text().as_deref(),
        Some("Direct chapter prose\n\nOpening")
    );

    state.delete_selected_text();
    assert_eq!(state.editor.get_buffer(&body_key).unwrap().join("\n"), "");
    assert_eq!(
        state.editor.get_buffer(&scene_key).unwrap().join("\n"),
        " scene text"
    );
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().undo_stack.len(),
        1
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_key)
            .unwrap()
            .undo_stack
            .len(),
        1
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
    assert!(
        state
            .editor
            .get_buffer(&body_key)
            .unwrap()
            .undo_stack
            .is_empty()
    );
    assert!(
        state
            .editor
            .get_buffer(&scene_key)
            .unwrap()
            .undo_stack
            .is_empty()
    );
    assert_eq!(
        state.editor.get_buffer(&body_key).unwrap().redo_stack.len(),
        1
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&scene_key)
            .unwrap()
            .redo_stack
            .len(),
        1
    );
}

#[test]
fn continuous_cross_document_dirty_sources_recover_independently() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Continuous Recovery");
    let mut app = WriterApp::create_project(&project_path, "Continuous Recovery").unwrap();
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
    app.save_scene_text(scene, Some(&scene_hash), "Original scene passage")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_outline_container(chapter).unwrap();
    state.move_editor_cursors(CursorMotion::Down, true);
    for _ in 0..8 {
        state.move_editor_cursors(CursorMotion::Right, true);
    }
    assert!(
        state
            .replace_continuous_selection("Recovered revision")
            .unwrap()
    );
    assert_eq!(
        state.app.load_content_unit_text(body).unwrap().0,
        "Original direct prose"
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Original scene passage"
    );
    state.save_session().unwrap();
    drop(state);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    let mut restored = AppState::new(reopened, default_bindings());
    restored.restore_session().unwrap();
    assert!(restored.message.contains(RECOVERED_MANUSCRIPT_NOTICE));
    assert_eq!(
        restored.app.load_content_unit_text(body).unwrap().0,
        "Original direct prose"
    );
    assert_eq!(
        restored.app.load_scene_text(scene).unwrap().0,
        "Original scene passage"
    );
    let recovered = restored
        .editor
        .loaded_buffer_ids()
        .into_iter()
        .filter(|id| id.starts_with("scratch-buffer:recovered-manuscript:"))
        .filter_map(|id| {
            restored
                .editor
                .get_buffer(&id)
                .map(|buffer| buffer.join("\n"))
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(recovered.len(), 2);
    assert!(recovered.contains("Recovered revision"));
    assert!(recovered.contains(" scene passage"));
}

#[test]
fn delete_sentence_uses_safe_line_fallback_for_unpunctuated_multiline_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "First thought\nSecond thought\nThird thought\nFourth thought";
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&expected_hash), original)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (2, 4);

    state
        .dispatch_registered_command_id("edit.delete-sentence")
        .unwrap();

    assert_eq!(
        state.editor.join("\n"),
        "First thought\nSecond thought\nFourth thought"
    );
    assert!(state.message.contains("Unpunctuated line deleted"));
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), original);
}

#[test]
fn delete_sentence_removes_only_the_current_punctuated_line() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "First sentence.\nSecond sentence.\nThird sentence.\nFourth sentence.";
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&expected_hash), original)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (2, 5);

    state
        .dispatch_registered_command_id("edit.delete-sentence")
        .unwrap();

    assert_eq!(
        state.editor.join("\n"),
        "First sentence.\nSecond sentence.\nFourth sentence."
    );
    state.undo_edit();
    assert_eq!(state.editor.join("\n"), original);
}

#[test]
fn review_menu_conflict_actions_preserve_both_versions_and_are_explicit() {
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
    state.editor.replace_active(vec!["In-memory copy".into()]);
    state.editor.dirty = true;
    let (_, current_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&current_hash), "Newer disk copy")
        .unwrap();

    assert_eq!(
        state.command_disabled_reason(command_by_id("edit.resolve-save-conflict").unwrap()),
        None
    );
    state.open_menu_category(
        MENU_CATEGORIES
            .iter()
            .position(|category| *category == "Review")
            .unwrap(),
    );
    assert!(
        state
            .menu_commands()
            .iter()
            .any(|command| command.id == "edit.resolve-save-conflict")
    );
    state.menu_state.close();
    state
        .dispatch_registered_command_id("edit.resolve-save-conflict")
        .unwrap();
    assert_eq!(state.mode, Some('R'));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.mode, None);
    assert!(state.editor.dirty);
    let recovery = project.join(".writers-ide/recovery");
    let copies = fs::read_dir(&recovery)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 1);
    assert_eq!(fs::read_to_string(&copies[0]).unwrap(), "In-memory copy");
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Newer disk copy"
    );

    state
        .dispatch_registered_command_id("edit.resolve-save-conflict")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.pane_states.focused_id() != 1);
    let review =
        &state.pane_states.additional()[state.pane_states.focused_additional_index()].content;
    assert!(review.contains("Newer disk copy"));
    assert!(review.contains("In-memory copy"));
    assert!(state.editor.dirty);

    state.focus_editor_pane();
    state
        .dispatch_registered_command_id("edit.resolve-save-conflict")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('u'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!state.editor.dirty);
    assert_eq!(state.editor.join("\n"), "Newer disk copy");
}

#[test]
fn main_menu_uses_compact_writer_familiar_menu_roots_and_blank_dashboard_has_actions() {
    assert_eq!(
        MENU_CATEGORIES,
        [
            "File", "Edit", "Insert", "Format", "Navigate", "View", "Review", "Publish", "Tools",
            "Help", "Outline", "Research", "Buffer", "Analysis", "Plugins", "Table",
        ]
    );
    for category in MENU_CATEGORIES {
        if category == "Outline" {
            assert!(command_by_id("menu.scene").is_some());
            continue;
        }
        let commands = command_registry()
            .into_iter()
            .filter(|command| command.id != "menu.main" && menu_category(command) == category)
            .collect::<Vec<_>>();
        assert!(!commands.is_empty(), "empty menu group: {category}");
    }
    assert_eq!(
        menu_category(&command_by_id("scene.create").unwrap()),
        "Outline"
    );
    assert_eq!(
        menu_category(&command_by_id("help.context").unwrap()),
        "Help"
    );
    let file = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    assert_eq!(
        MENU_COMMON_COMMANDS[file],
        [
            "file.new-project",
            "file.open-project",
            "file.book-type",
            "file.recent-projects",
            "file.close-project",
            "file.import-scrivener",
            "file.import-scrivener-current",
            "series.import-scrivener",
            "series.create",
            "series.select",
            "series.open",
            "series.new-book",
            "series.add-current",
            "series.references",
            "file.open-text",
            "file.new-external-text",
            "file.export-current-scene",
            "file.export-manuscript-markdown",
            "file.close-reference",
            "file.import-document",
            "series.remove-selected-book",
            "series.removed-books",
            "series.restore-selected-book",
            "file.save",
            "file.save-as",
            "file.backup-archive",
            "file.backup-preferences",
            "file.backup-status",
            "file.restore-backup",
            "file.quit",
        ]
    );

    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let state = AppState::new(project, default_bindings());
    let items = workspace_items(&state);
    assert!(items.iter().any(|item| item.contains("create a chapter")));
    assert!(items.iter().any(|item| item.contains("Open or Import")));
    assert!(items.iter().any(|item| item.contains("Guided Tutorial")));
    assert!(items.iter().any(|item| item.contains("Advanced Tools")));
}

#[test]
fn menus_are_flat_curated_lists_and_keep_all_commands_searchable() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let registered_ids = command_registry()
        .iter()
        .map(|command| command.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        command_registry().len(),
        registered_ids.len(),
        "command registry IDs must remain unique for a complete menu inventory"
    );
    assert!(!registered_ids.contains("view.reference-layout"));
    assert!(!registered_ids.contains("view.toggle-references"));
    assert!(registered_ids.contains("window.split-side-by-side"));
    assert!(registered_ids.contains("window.split-top-bottom"));
    for (query, command_id) in [
        ("worldbuilding", "view.story-bible"),
        ("plot board", "view.planning-boards"),
        ("compile review copy", "compile.quick"),
        ("cross-reference", "xref.create"),
        ("chronology", "view.timeline"),
        ("analysis dashboard", "view.analytics"),
        ("plot distribution", "view.analytics"),
        ("character participation", "view.analytics"),
        ("word budget", "view.analytics"),
        ("continuity report", "view.analytics"),
        ("save bookmark", "edit.bookmark-save"),
        ("list bookmarks", "edit.bookmark-list"),
        ("jump to bookmark", "edit.bookmark-jump"),
        ("automation", "edit.macro-define"),
        ("record keystrokes", "edit.macro-record"),
        ("replay command sequence", "command-macro.run"),
        ("grammar engine", "proofread.grammar-settings"),
        ("proofreading language", "proofread.grammar-settings"),
        ("grammar rules", "proofread.grammar-rules"),
        ("inspect tracked changes", "review.inspect-docx-dialog"),
    ] {
        assert!(
            command_palette_candidates(query)
                .iter()
                .any(|command| command.id == command_id),
            "ordinary author query {query:?} must find {command_id}"
        );
    }
    assert_eq!(
        command_by_id("view.story-bible").unwrap().mnemonic,
        Some('b')
    );
    assert_eq!(
        command_by_id("view.planning-boards").unwrap().mnemonic,
        Some('p')
    );
    assert_eq!(command_by_id("compile.quick").unwrap().mnemonic, Some('q'));
    assert_eq!(
        command_by_id("edit.bookmark-save").unwrap().mnemonic,
        Some('s')
    );
    assert_eq!(
        command_by_id("edit.bookmark-list").unwrap().mnemonic,
        Some('l')
    );
    assert_eq!(
        command_by_id("edit.bookmark-jump").unwrap().mnemonic,
        Some('j')
    );
    for (command_id, mnemonic) in [
        ("series.create", 'c'),
        ("series.select", 'u'),
        ("series.open", 'b'),
        ("series.new-book", 'w'),
        ("series.add-current", 'a'),
        ("series.references", 'e'),
        ("view.timeline", 't'),
        ("view.analytics", 'a'),
        ("edit.macro-define", 'd'),
        ("edit.macro-run", 'r'),
        ("edit.macro-preview", 'v'),
        ("edit.macro-record", 'm'),
        ("edit.macro-stop", 'x'),
        ("edit.macro", 'a'),
        ("review.inspect-docx-dialog", 'n'),
        ("command-macro.record", 'c'),
        ("command-macro.stop", 's'),
        ("command-macro.run", 'u'),
        ("command-macro.list", 'l'),
    ] {
        let command = command_by_id(command_id).unwrap();
        assert_eq!(command.mnemonic, Some(mnemonic));
        assert!(
            MENU_COMMON_COMMANDS
                .iter()
                .any(|ids| ids.contains(&command_id))
        );
        assert!(
            command_menu_route(&state, command)
                .is_some_and(|route| route.ends_with(&mnemonic.to_string())),
            "menu mnemonic route for {command_id} was not unique; requested {mnemonic}"
        );
    }

    for (top, category) in MENU_CATEGORIES.iter().enumerate() {
        for id in MENU_COMMON_COMMANDS[top] {
            if top == OUTLINE_MENU_INDEX {
                assert!(
                    command_by_id(id).is_some(),
                    "Scene action {id} is unregistered"
                );
                continue;
            }
            assert!(
                command_by_id(id).is_some_and(|command| {
                    menu_category(&command) == *category
                        || (id == &"view.analytics" && *category == "Analysis")
                }),
                "{category} curated action {id} is unregistered or miscategorized"
            );
        }
        if top == OUTLINE_MENU_INDEX {
            state.workspace = Workspace::Cards;
        }
        state.menu_state.set(MenuState { top, selected: 0 });
        let entries = state.menu_visible_entries();
        let ids = entries.iter().map(|command| command.id).collect::<Vec<_>>();
        let mut expected = MENU_COMMON_COMMANDS[top]
            .iter()
            .copied()
            .filter(|id| {
                !matches!(
                    *id,
                    "series.remove-selected-book"
                        | "series.removed-books"
                        | "series.restore-selected-book"
                )
            })
            .collect::<Vec<_>>();
        if !state
            .focused_registered_pane()
            .is_some_and(|pane| pane.source_key.starts_with("external-text:"))
        {
            expected.retain(|id| *id != "file.close-reference");
        }
        if top == VIEW_MENU_INDEX {
            expected.retain(|id| {
                matches!(
                    *id,
                    "view.cards"
                        | "search.save-query"
                        | "view.formatting-marks"
                        | "view.rendered-markdown"
                        | "view.follow-scene-card"
                        | "view.character-reference"
                        | "view.reference-outline"
                        | "view.reference-scene-metadata"
                        | "view.reference-timeline"
                        | "view.reference-diagnostics"
                        | "window.prefix"
                        | "window.switch-view"
                        | "window.switch-buffer"
                        | "window.list-buffers"
                        | "window.next-buffer"
                        | "window.previous-buffer"
                        | "window.split-side-by-side"
                        | "window.split-top-bottom"
                        | "window.grow"
                        | "window.shrink"
                        | "window.next"
                        | "window.previous"
                        | "window.close"
                        | "window.close-buffer"
                        | "window.close-buffer-and-pane"
                        | "window.only"
                        | "window.maximize"
                        | "window.save-layout"
                        | "window.load-layout"
                )
            });
        }
        if top != OUTLINE_MENU_INDEX
            && top != TABLE_MENU_INDEX
            && category != &"Tools"
            && category != &"Help"
        {
            expected.push("command.palette-open");
        }
        if top == PLUGIN_MENU_INDEX && !menu_category_available(&state, top) {
            expected.clear();
        }
        assert_eq!(
            ids, expected,
            "{category} should keep common actions directly accessible"
        );
        if *category == "Review" {
            for id in [
                "analysis.spellcheck",
                "analysis.thesaurus",
                "proofread.grammar-check",
                "proofread.grammar-settings",
                "review.inspect-docx-dialog",
                "comment.create",
                "comment.list",
            ] {
                assert!(ids.contains(&id), "Review menu must expose {id}");
            }
        }
        if *category == "Analysis" {
            assert!(
                ids.contains(&"view.analytics"),
                "Analysis menu must open its reports workspace"
            );
        }
        if *category == "Edit" {
            assert!(!ids.contains(&"comment.create"));
            assert!(!ids.contains(&"research.remove-reference"));
        }
        if *category == "Research" {
            assert!(ids.contains(&"research.remove-reference"));
            assert!(ids.contains(&"reading.list-annotations"));
            assert!(ids.contains(&"reading.list-bookmarks"));
        }
        assert!(
            entries.iter().all(|command| !command.id.is_empty()),
            "{category} contains a non-command menu row"
        );
        if *category == "Publish" {
            assert_eq!(
                ids.iter().filter(|id| **id == "compile.run").count(),
                1,
                "Publish should offer Compile once"
            );
        }

        let all_commands = command_registry()
            .into_iter()
            .filter(|command| {
                !command.id.starts_with("menu.") && menu_category(command) == *category
            })
            .collect::<Vec<_>>();
        let palette_ids = command_palette_candidates("")
            .iter()
            .map(|command| command.id)
            .collect::<BTreeSet<_>>();
        for command in all_commands {
            assert!(
                palette_ids.contains(command.id),
                "{} must remain discoverable in Search All Commands",
                command.id
            );
        }

        let before_tab = state.menu_visible_entries();
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
            .unwrap();
        state
            .handle_menu_key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE))
            .unwrap();
        assert_eq!(
            state.menu_visible_entries(),
            before_tab,
            "Tab must not change menu views"
        );
    }
}

#[test]
fn research_menu_root_appears_only_in_research_and_reference_contexts() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let research_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Research")
        .unwrap();

    state.workspace = Workspace::Editor;
    assert!(!visible_menu_category_indices(&state).contains(&research_index));
    state.open_menu_category(research_index);
    assert!(state.menu_state.is_closed());
    assert!(
        state
            .message
            .contains("Open Research or the Reference Library")
    );

    for workspace in [Workspace::Research, Workspace::Reading] {
        state.workspace = workspace;
        assert!(visible_menu_category_indices(&state).contains(&research_index));
        state.open_menu_category(research_index);
        let entries = state.menu_commands();
        let ids = entries.iter().map(|command| command.id).collect::<Vec<_>>();
        for expected in [
            "research.create",
            "research.import",
            "research.open",
            "research.annotation",
            "reading.list-annotations",
        ] {
            assert!(
                ids.contains(&expected),
                "{expected} should be in {workspace:?}"
            );
        }
        assert!(
            entries
                .iter()
                .all(|command| !command.label.contains("UUID"))
        );
        state.menu_state.close();
    }

    state.workspace = Workspace::Outline;
    assert!(!visible_menu_category_indices(&state).contains(&research_index));
}

#[test]
fn menu_rows_fit_compact_terminals_and_keep_effective_shortcuts_visible() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.menu_state.set(MenuState {
        top: 0,
        selected: 0,
    });

    for command in state.menu_commands() {
        let row = menu_command_row(&state, command, 36);
        assert!(
            UnicodeWidthStr::width(row.as_str()) <= 36,
            "{} exceeds the menu row width: {row:?}",
            command.id
        );
    }

    let save = command_by_id("file.save").unwrap();
    let save_row = menu_command_row(&state, save, 36);
    assert!(save_row.contains("Ctrl+S"), "{save_row}");
    assert!(save_row.starts_with("Save Project"), "{save_row}");

    state.menu_state.set_top(1);
    for (id, shortcut) in [
        ("edit.undo", "Ctrl+Z"),
        ("edit.redo", "Ctrl+Y"),
        ("edit.cut-selection", "Ctrl+X"),
        ("edit.copy-selection", "Ctrl+C"),
        ("edit.paste-clipboard", "Ctrl+V"),
        ("edit.select-all", "Ctrl+A"),
        ("search.find-next", "F3"),
        ("search.find-previous", "Shift+F3"),
    ] {
        let command = command_by_id(id).unwrap();
        let row = menu_command_row(&state, command, 48);
        assert!(row.contains(shortcut), "{id}: {row}");
    }

    let clipped = truncate_display_cells("e\u{301}😀Novel", 4);
    assert!(UnicodeWidthStr::width(clipped.as_str()) <= 4);
    assert!(!clipped.starts_with('\u{301}'));
}

#[test]
fn menu_dropdown_is_compact_and_anchors_to_the_active_menu_root() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let menu = MenuState {
        top: 4,
        selected: 0,
    };
    // Use a width that actually displays effective shortcuts alongside
    // the menu roots; at 160 cells this many roots hides those labels.
    let menu_width = 220;
    let _bar = menu_bar_line(&state, menu_width);
    let expected_x = 1 + visible_menu_category_indices(&state)
        .into_iter()
        .take_while(|index| *index != menu.top)
        .map(|index| UnicodeWidthStr::width(MENU_CATEGORIES[index]) + 1)
        .sum::<usize>();
    assert_eq!(
        menu_category_x(&state, menu.top, menu_width) as usize,
        expected_x
    );

    let wide = menu_dropdown_rect(Rect::new(0, 0, menu_width as u16, 24), &state, menu, 30);
    assert_eq!(wide.x as usize, expected_x);
    assert_eq!(wide.y, 1);
    assert_eq!(wide.width, 48);
    assert!(wide.height <= 16);
    assert!(wide.height < 20);

    let narrow = menu_dropdown_rect(Rect::new(0, 0, 40, 24), &state, menu, 30);
    assert_eq!(narrow.x, 0);
    assert_eq!(narrow.width, 40);
    assert!(narrow.width <= 48);

    let resized = menu_dropdown_rect(Rect::new(0, 0, 30, 6), &state, menu, 1);
    assert_eq!(resized.width, 30);
    assert!(resized.height <= 5);
    assert!(resized.y + resized.height <= 6);

    state.command_bindings = vec![(
        KeyEvent::new(
            KeyCode::Char('f'),
            KeyModifiers::ALT | KeyModifiers::CONTROL,
        ),
        "menu.file".into(),
    )];
    let remapped_x = menu_category_x(&state, menu.top, menu_width);
    assert_eq!(
        remapped_x, wide.x,
        "mnemonic reassignment highlights a different character without widening menu roots"
    );
}

#[test]
fn menu_is_flat_and_enter_runs_a_direct_action() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let file_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    state.menu_state.set(MenuState {
        top: file_menu,
        selected: 0,
    });
    let entries = state.menu_visible_entries();
    assert!(
        entries
            .iter()
            .any(|command| command.id == "file.new-project")
    );
    assert!(entries.iter().all(|command| !command.id.is_empty()));

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Enter run"));
    assert!(!screen.contains("> "));
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state.menu_state.current().unwrap().top,
        (file_menu + 1) % MENU_CATEGORIES.len()
    );
    assert!(state.menu_state.is_open());
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE))
        .unwrap();
    assert!(state.menu_state.is_closed());

    state.open_menu_category(file_menu);
    state.menu_state.set_selected(
        entries
            .iter()
            .position(|command| command.id == "command.palette-open")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.command_palette_state.is_open());
}

#[test]
fn primary_menu_shows_action_labels_without_redundant_descriptions() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let file = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "File")
        .unwrap();
    state.menu_state.set(MenuState {
        top: file,
        selected: 2,
    });

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Recent Projects"));
    assert!(!screen.contains("Open a project from a portable list of recently used projects"));
}

#[test]
fn persistent_menu_bar_adapts_to_available_width_and_effective_menu_keymap() {
    let dir = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let wide = menu_bar_line(&state, 160)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    for category in MENU_CATEGORIES {
        if category == "Outline" {
            assert!(
                !wide.contains(category),
                "Outline is contextual to manuscript outliners"
            );
            continue;
        }
        if category == "Research" {
            assert!(
                !wide.contains(category),
                "Research is contextual to Research and Reference Library workspaces"
            );
            continue;
        }
        assert!(wide.contains(category), "missing menu root {category}");
    }
    let standard = menu_bar_line(&state, 80);
    let standard_text = standard
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(standard_text.contains("File"));
    assert!(standard_text.contains("Analysis"));
    assert!(standard_text.contains("Help"));
    assert!(UnicodeWidthStr::width(standard_text.as_str()) <= 80);
    let analysis = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Analysis")
        .unwrap();
    let expected = standard_text.find("Analysis").unwrap();
    assert_eq!(menu_category_x(&state, analysis, 80) as usize, expected);
    let chapter = state.app.create_chapter(None, "Chapter", 0).unwrap();
    state.app.create_scene(chapter, "Scene", 0).unwrap();
    state.refresh().unwrap();
    state.workspace = Workspace::Cards;
    let cards = menu_bar_line(&state, 160)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(cards.contains("Outline"), "{cards}");
    assert!(!cards.contains("Publish"), "{cards}");
    assert!(!cards.contains("Research"), "{cards}");
    state.workspace = Workspace::Research;
    let research = menu_bar_line(&state, 160)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(research.contains("Research"), "{research}");
    state.workspace = Workspace::Dashboard;
    let narrow = menu_bar_line(&state, 40)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(narrow.contains("Ctrl+/ Menu"), "{narrow:?}");

    state.command_bindings = vec![(
        KeyEvent::new(KeyCode::Char('m'), KeyModifiers::ALT),
        "menu.main".into(),
    )];
    let remapped = menu_bar_line(&state, 40)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(remapped.contains("Alt+M Menu"));
}

#[test]
fn each_top_level_menu_has_a_stable_directly_bindable_command() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    for (index, id) in MENU_CATEGORY_COMMAND_IDS.iter().enumerate() {
        let command = command_by_id(id).expect("each menu root has a registered command");
        assert_eq!(command.action, CommandAction::OpenMenuCategory(index));
        assert_eq!(command.category, "Menu");
        assert_eq!(
            effective_command_shortcuts(&state, command),
            [MENU_CATEGORY_DEFAULT_SHORTCUTS[index][0]],
            "menu mnemonic must resolve through the effective command registry"
        );
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('e'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.menu_state.current().map(|menu| menu.top), Some(1));
    state.menu_state.close();
    state.command_bindings = vec![(
        KeyEvent::new(KeyCode::Char('f'), KeyModifiers::ALT),
        "menu.file".into(),
    )];
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('f'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.menu_state.current().map(|menu| menu.top), Some(0));
    let bar = menu_bar_line(&state, 300)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(bar.contains("File"), "{bar:?}");
    assert!(!bar.contains("Alt+F"), "menu labels stay compact: {bar:?}");
    assert!(menu_bar_line(&state, 300).spans.iter().any(|span| {
        span.content.as_ref() == "F"
            && span.style.fg == Some(Color::Blue)
            && span.style.add_modifier.contains(Modifier::UNDERLINED)
    }));
    state.command_bindings = load_command_bindings(state.app.project_root()).unwrap();
    let format_line = menu_bar_line(&state, 300);
    let format_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Format")
        .unwrap();
    let format_o_cell = menu_category_x(&state, format_index, 300) as usize + 1;
    let mut cell = 0usize;
    let format_o = format_line.spans.iter().find(|span| {
        let found = cell == format_o_cell;
        cell += UnicodeWidthStr::width(span.content.as_ref());
        found
    });
    assert!(format_o.is_some(), "Format's Alt+O mnemonic is highlighted");
    assert_eq!(format_o.unwrap().content.as_ref(), "o");
    assert_eq!(format_o.unwrap().style.fg, Some(Color::Blue));

    state.menu_state.set(MenuState {
        top: 0,
        selected: 0,
    });
    state.command_bindings.push((
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::ALT),
        "menu.insert".into(),
    ));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.menu_state.current().map(|menu| menu.top), Some(2));
}

#[test]
fn blank_dashboard_start_writing_creates_the_right_first_document_for_each_book_type() {
    let directory = tempfile::tempdir().unwrap();
    let mut fiction =
        WriterApp::create_project(directory.path().join("Fiction"), "Fiction").unwrap();
    let mut state = AppState::new(fiction, default_bindings());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.focused_scene_id().is_some());
    assert!(state.focused_content_unit_id().is_none());
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.editor, [""]);

    fiction = WriterApp::create_project_with_type(
        directory.path().join("Nonfiction"),
        "Nonfiction",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let mut nonfiction = AppState::new(fiction, default_bindings());
    handle(
        &mut nonfiction,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(nonfiction.focused_scene_id().is_none());
    assert!(nonfiction.focused_content_unit_id().is_some());
    assert!(nonfiction.app.list_scenes(false).unwrap().is_empty());
    assert_eq!(nonfiction.workspace, Workspace::Editor);

    let mut import_state = AppState::new(
        WriterApp::create_project(directory.path().join("Import"), "Import").unwrap(),
        default_bindings(),
    );
    import_state.selected = 1;
    handle(
        &mut import_state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        MENU_CATEGORIES[import_state.menu_state.current().unwrap().top],
        "File"
    );
    let file_actions = import_state.menu_commands();
    assert_eq!(
        file_actions[import_state.menu_state.current().unwrap().selected].id,
        "file.open-project"
    );
    assert!(
        file_actions
            .iter()
            .any(|command| command.id == "series.import-scrivener")
    );
}

#[test]
fn revision_hunks_map_insertions_and_deletions_to_empty_ranges() {
    let diff = vec![
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Equal,
            text: "a\n".into(),
        },
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Removed,
            text: "old\n".into(),
        },
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Added,
            text: "new\n".into(),
        },
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Equal,
            text: "b\n".into(),
        },
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Removed,
            text: "deleted\n".into(),
        },
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Equal,
            text: "c\n".into(),
        },
        story_storage::SnapshotDiffLine {
            kind: story_storage::SnapshotLineKind::Added,
            text: "inserted\n".into(),
        },
    ];
    let hunks = revision_hunks(&diff);
    assert_eq!(hunks.len(), 3);
    assert_eq!(hunks[1].selection.current_start, 3);
    assert_eq!(hunks[1].selection.current_end, 3);
    assert_eq!(hunks[1].selection.snapshot_start, 3);
    assert_eq!(hunks[1].selection.snapshot_end, 4);
    assert_eq!(hunks[2].selection.current_start, 4);
    assert_eq!(hunks[2].selection.current_end, 5);
    assert_eq!(hunks[2].selection.snapshot_start, 5);
    assert_eq!(hunks[2].selection.snapshot_end, 5);
}

#[test]
fn proposal_review_rows_show_provisional_status_and_source_evidence() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Discovery", 0).unwrap();
    let source = "Mara found the silver key.";
    let proposal = story_ollama::attach_provenance(
        "scene",
        &scene.to_string(),
        source,
        "fixture-model",
        story_ollama::ExtractionResult {
            claims: vec![story_ollama::CandidateClaim {
                kind: "object".into(),
                name: "Silver key".into(),
                claim: "Mara found the key.".into(),
                evidence_quote: source.into(),
                approximate_story_time: None,
            }],
        },
    );
    app.save_extraction_proposal("review.json", &serde_json::to_vec(&proposal).unwrap())
        .unwrap();
    let rows = load_proposal_review_rows(&app).unwrap();
    assert!(rows[0].contains("review.json"));
    assert!(rows.iter().any(|row| row.contains("provisional")));
    assert!(rows.iter().any(|row| row.contains(source)));
}

#[test]
fn scene_removal_and_restoration_are_named_confirmed_and_preserve_scene_state() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Last Scene", 0).unwrap();
    let mut metadata = app.get_scene(scene).unwrap().scene;
    metadata.status = SceneStatus::Complete;
    metadata.synopsis = "The mystery is solved.".into();
    app.update_scene_metadata(&metadata).unwrap();
    let character = app.create_character("Mara").unwrap();
    app.link_character(scene, character, story_core::ParticipationRole::Major)
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The truth came to light.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Cards;
    state.refresh().unwrap();
    state.selected = 0;
    let scene_menu = OUTLINE_MENU_INDEX;
    let remove = command_by_id("document.delete-selected").unwrap();
    state.open_menu_category(scene_menu);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == remove.id)
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.destructive_actions.scene().is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 1);

    state.open_menu_category(scene_menu);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == remove.id)
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.app.list_scenes(false).unwrap().is_empty());
    let compiled = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(!String::from_utf8_lossy(&compiled.bytes).contains("The truth came to light."));
    assert!(
        state
            .message
            .contains("prose, identity and links preserved")
    );

    state.open_menu_category(scene_menu);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "scene.removed-list")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.removed_scenes_list);
    assert_eq!(scene_card_ids(&state), vec![scene]);
    let restore = command_by_id("scene.restore").unwrap();
    state.open_menu_category(scene_menu);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == restore.id)
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let restored = state.app.get_scene(scene).unwrap();
    assert!(!restored.scene.archived);
    assert_eq!(restored.scene.status, SceneStatus::Complete);
    assert_eq!(restored.scene.synopsis, "The mystery is solved.");
    assert_eq!(restored.chapter_id, Some(chapter));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "The truth came to light."
    );
    let compiled = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(String::from_utf8_lossy(&compiled.bytes).contains("The truth came to light."));
    assert_eq!(state.app.scene_character_analytics(scene).unwrap().len(), 1);
    assert!(!state.removed_scenes_list);
}

#[test]
fn reading_render_styles_notes_and_ignores_stale_annotations() {
    let text = "highlight this; annotate that";
    let make = |kind: &str, state: &str, start: u64, end: u64, quote: &str| {
        story_storage::ReadingAnnotationRecord {
            id: story_core::AnnotationId::new(),
            document_id: story_core::ReadingId::new(),
            kind: kind.into(),
            start_byte: start,
            end_byte: end,
            quote: quote.into(),
            body: String::new(),
            state: state.into(),
        }
    };
    let annotations = [
        make("highlight", "current", 0, 14, "highlight this"),
        make("note", "current", 16, 29, "annotate that"),
        make("highlight", "needs_review", 0, 14, "highlight this"),
    ];
    let rendered = reading_text_display(text, &annotations);
    assert!(
        rendered
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .any(|span| {
                span.content == "highlight this" && span.style.bg == Some(Color::Yellow)
            })
    );
    assert!(
        rendered
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .any(|span| {
                span.content == "annotate that"
                    && span.style.fg == Some(Color::Cyan)
                    && span.style.add_modifier.contains(Modifier::UNDERLINED)
            })
    );
    let rendered_text = rendered
        .lines
        .iter()
        .flat_map(|line| &line.spans)
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert_eq!(rendered_text, text);
}

#[test]
fn english_readability_is_deterministic_and_marks_short_samples() {
    let text = "The cat sat. A dog ran.";
    let measures = english_readability_measures(text).unwrap();
    assert_eq!(measures.words, 6);
    assert_eq!(measures.sentences, 2);
    assert_eq!(measures.syllables, 6);
    let rows = analytics_readability_rows("en-GB", text);
    assert!(rows.iter().any(|row| row.contains("Flesch Reading Ease")));
    assert!(
        rows.iter()
            .any(|row| row.contains("Flesch–Kincaid Grade Level"))
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("short · scores are unstable"))
    );
    assert!(rows.iter().any(|row| row.contains("SMOG · unavailable")));
    assert!(rows.iter().any(|row| row.contains("estimated syllables")));
}

#[test]
fn lexical_diversity_is_unicode_case_insensitive_and_labels_short_samples() {
    let rows = analytics_lexical_diversity_rows("Café café CAFÉ; naïve.");
    assert_eq!(
        rows[0],
        "Lexical diversity · 4 Unicode word tokens · 2 distinct case-insensitive word forms"
    );
    assert_eq!(
        rows[1],
        "Lexical diversity · Type-token ratio (TTR) · 0.500"
    );
    assert_eq!(rows[2], "Lexical diversity · Guiraud's R · 1.000");
    assert_eq!(rows[3], "Lexical diversity · Herdan's C · 0.500");
    assert!(rows[4].contains("MTLD; threshold 0.72) · 4.000"));
    assert!(rows[4].contains("short sample (<100 tokens); unstable"));
    assert!(rows[5].contains("MATTR; 100-word window) · unavailable"));
    assert!(rows[6].contains("HD-D; 42-word draw) · unavailable"));
    assert!(rows[7].contains("TTR varies with sample length"));

    assert_eq!(
        analytics_lexical_diversity_rows("word"),
        [
            "Lexical diversity · 1 Unicode word tokens · 1 distinct case-insensitive word forms",
            "Lexical diversity · Type-token ratio (TTR) · 1.000",
            "Lexical diversity · Guiraud's R · 1.000",
            "Lexical diversity · Herdan's C · unavailable · requires at least 2 tokens",
            "Lexical diversity · Measure of Textual Lexical Diversity (MTLD; threshold 0.72) · 1.000 · short sample (<100 tokens); unstable",
            "Lexical diversity · Moving-average TTR (MATTR; 100-word window) · unavailable · requires at least 100 word tokens",
            "Lexical diversity · Hypergeometric distribution diversity (HD-D; 42-word draw) · unavailable · requires at least 42 word tokens",
            "Lexical diversity method · Unicode word boundaries, Unicode lowercase, punctuation excluded; TTR varies with sample length and all measures are descriptive only",
        ]
    );
    assert_eq!(
        analytics_lexical_diversity_rows(" !!! "),
        ["Lexical diversity · unavailable · sample contains no word tokens"]
    );
}

#[test]
fn swedish_readability_uses_lix_without_english_syllable_estimates() {
    let rows = analytics_readability_rows("sv-SE", "Vintern kommer snart. Våren känns avlägsen.");
    assert!(rows.iter().any(|row| row.contains("Swedish (sv-SE)")));
    assert!(rows.iter().any(|row| row.contains("Swedish LIX")));
    assert!(
        rows.iter()
            .any(|row| row == "Readability sample · 6 words · 2 sentences · 36 letters")
    );
    assert!(rows.iter().any(|row| row == "Readability · LIX · 36.3"));
    assert!(rows.iter().any(|row| row.contains("sample is short")));
    assert!(!rows.iter().any(|row| row.contains("estimated syllables")));
    assert!(!rows.iter().any(|row| row.contains("Flesch")));
}

#[test]
fn spanish_readability_uses_vowel_nuclei_and_fernandez_huerta() {
    assert_eq!(estimated_spanish_syllables("corazón"), 3);
    assert_eq!(estimated_spanish_syllables("aire"), 2);
    assert_eq!(estimated_spanish_syllables("país"), 2);
    assert_eq!(estimated_spanish_syllables("pingüino"), 3);
    assert_eq!(estimated_spanish_syllables("hoy"), 1);
    assert_eq!(estimated_spanish_syllables("hielo"), 2);

    let rows = analytics_readability_rows("es-ES", "El gato come. La niña lee.");
    assert!(rows.iter().any(|row| row.contains("Spanish (es-ES)")));
    assert!(rows.iter().any(|row| row.contains("Fernández-Huerta")));
    assert!(rows.iter().any(|row| {
            row == "Readability sample · 6 words · 2 sentences · 19 letters · 10 estimated Spanish syllables"
        }));
    assert!(
        rows.iter()
            .any(|row| { row == "Readability · Fernández-Huerta Reading Ease · 72.8" })
    );
    assert!(rows.iter().any(|row| row.contains("sample is short")));
    assert!(!rows.iter().any(|row| row.contains("Flesch Reading Ease")));
}

#[test]
fn opening_linguistic_analysis_captures_only_selected_manuscript_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The river bends beneath the hill.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 0));
    state.cursor = (0, 5);
    state.switch(Workspace::Analytics);
    let snapshot = state
        .focused_registered_pane()
        .and_then(|pane| pane.analytics_selection_snapshot.as_ref())
        .unwrap();
    assert_eq!(snapshot.source_label, "Scene · Opening");
    assert_eq!(snapshot.language, "en-GB");
    assert_eq!(snapshot.text, "The r");
    let source_span = snapshot.source_span.as_ref().unwrap();
    assert_eq!(source_span.source_key, format!("scene:{scene}"));
    assert_eq!((source_span.start_byte, source_span.end_byte), (0, 5));
    assert_eq!(
        source_span.buffer_revision,
        state
            .editor
            .get_buffer(&source_span.source_key)
            .unwrap()
            .revision
    );
    assert!(state.return_to_analytics_selection_source().unwrap());
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.selected_text().as_deref(), Some("The r"));
    state.switch(Workspace::Outline);
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .analytics_selection_snapshot
            .is_none()
    );
}

#[test]
fn selected_passage_return_refuses_a_changed_source_revision() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The river bends beneath the hill.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor_selection = Some((0, 0));
    state.cursor = (0, 5);
    state.switch(Workspace::Analytics);

    let key = format!("scene:{scene}");
    state
        .editor
        .get_buffer_mut(&key)
        .unwrap()
        .replace_lines(vec!["A revised source.".into()]);
    assert!(!state.return_to_analytics_selection_source().unwrap());
    assert!(
        state
            .message
            .contains("manuscript changed after this analysis")
    );
    assert_eq!(state.workspace, Workspace::Analytics);
}

#[test]
fn analysis_writing_progress_opens_the_author_facing_dashboard() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    let analysis_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Analysis")
        .unwrap();

    state.command_bindings = vec![(
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::ALT),
        "menu.analysis".into(),
    )];
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::ALT),
    )
    .unwrap();
    assert_eq!(state.menu_state.current().unwrap().top, analysis_menu);
    let compact = menu_bar_line(&state, 80)
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(compact.contains("Analysis"), "{compact}");
    assert!(UnicodeWidthStr::width(compact.as_str()) <= 80);
    let commands = state.menu_commands();
    let index = commands
        .iter()
        .position(|command| command.id == "writing.stats")
        .expect("Writing Progress is directly available in Analysis");
    assert_eq!(commands[index].label, "Writing Progress");
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Char('g'), KeyModifiers::NONE))
        .unwrap();

    assert_eq!(state.workspace, Workspace::Analytics);
    assert!(state.mode.is_none());
    assert!(!state.prompt.contains("writing-stats"));
    let rows = workspace_items(&state);
    assert!(
        rows.iter().any(|row| row.contains("word")),
        "the statistics dashboard should show manuscript counts: {rows:?}"
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::ALT),
    )
    .unwrap();
    let analysis_commands = state.menu_commands();
    let reports = analysis_commands
        .iter()
        .find(|command| command.id == "view.analytics")
        .unwrap_or_else(|| {
            panic!(
                "menu {} exposes report workspace; actual rows: {:?}",
                state.menu_state.current().unwrap().top,
                analysis_commands
                    .iter()
                    .map(|command| command.id)
                    .collect::<Vec<_>>()
            )
        });
    assert_eq!(reports.mnemonic, Some('a'));
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);
    assert!(state.menu_state.is_closed());
}

#[test]
fn list_navigation_can_reach_rows_beyond_scene_count() {
    assert_eq!(next_list_selection(10, 25), 11);
    assert_eq!(next_list_selection(24, 25), 24);
    assert_eq!(next_list_selection(3, 0), 0);
}

#[test]
fn tutorial_welcome_offers_two_tracks_skip_and_resume() {
    let panel = welcome_panel(true);
    assert_eq!(panel.title, "Welcome to Writer's IDE");
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.starts_with("Guided Tour"))
    );
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.starts_with("Quick Start"))
    );
    assert!(panel.lines.iter().any(|line| line.starts_with("Skip")));
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.starts_with("Resume Last Project"))
    );
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.starts_with("Don't show this again"))
    );
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.starts_with("Resume Tutorial"))
    );
    assert!(
        tutorial_panel_at(
            onboarding::TutorialTrack::QuickStart,
            2,
            &user_tutorial_preferences_path()
        )
        .title
        .contains("Compile")
    );
}

#[test]
fn completed_tutorial_lesson_has_spaced_and_unambiguous_continue_instructions() {
    let directory = tempfile::tempdir().unwrap();
    let preferences_path = directory.path().join("tutorial.json");
    let preferences = onboarding::Preferences {
        version: onboarding::PREFERENCES_VERSION,
        active_tutorial: Some(onboarding::TutorialProgress {
            track: onboarding::TutorialTrack::GuidedTour,
            step: 0,
            demo_project: directory.path().join("demo").to_string_lossy().into_owned(),
            return_project: directory
                .path()
                .join("original")
                .to_string_lossy()
                .into_owned(),
            demo_scene: None,
            verified_actions: [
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
            .collect(),
        }),
        ..onboarding::Preferences::default()
    };
    onboarding::store(&preferences_path, &preferences).unwrap();

    let panel = tutorial_panel_at(onboarding::TutorialTrack::GuidedTour, 0, &preferences_path);
    assert!(
        panel
            .lines
            .iter()
            .any(|line| { line == "Navigation lesson complete · Enter continues" })
    );
    assert!(!panel.lines.iter().any(|line| line.contains("Continueto")));
}

#[test]
fn tutorial_shows_one_actionable_task_and_only_offers_next_when_complete() {
    let directory = tempfile::tempdir().unwrap();
    let original =
        WriterApp::create_project(directory.path().join("Original"), "Original").unwrap();
    let preferences_path = directory.path().join("prefs/tutorial.json");
    let mut state = AppState::new(original, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            directory.path().join("Tutorial"),
            preferences_path.clone(),
        )
        .unwrap();

    let panel = state.help_panel.as_ref().unwrap();
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.contains("Press Ctrl+/ to open the menu"))
    );
    assert!(
        !panel
            .lines
            .iter()
            .any(|line| line.contains("Practice this route:"))
    );
    assert!(
        !panel
            .lines
            .iter()
            .any(|line| line.starts_with("[ ]") || line.starts_with("[x]"))
    );
    assert!(
        panel
            .lines
            .iter()
            .any(|line| line.contains("0/9 verified · Press Ctrl+/ to open the menu"))
    );
    assert!(panel.lines.iter().any(|line| {
        line.contains("Alt+P Previous")
            && line.contains("Alt+R Retry")
            && line.contains("Alt+S Skip")
            && line.contains("Alt+Q Exit")
    }));

    let initial_workspace = state.workspace;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.help_panel.is_some(), "wrong key must retain tutorial");
    assert_eq!(state.workspace, initial_workspace);
    assert!(
        state.message.contains("to open the menu"),
        "{}",
        state.message
    );
    assert!(state.help_panel.as_ref().unwrap().lines.len() <= 4);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("0/9 verified · Press Ctrl+/ to open the menu"));
    assert!(screen.contains("Dashboard"), "workspace remains visible");

    let mut preferences = onboarding::load(&preferences_path).unwrap();
    preferences
        .active_tutorial
        .as_mut()
        .unwrap()
        .verified_actions
        .insert("menu".into());
    onboarding::store(&preferences_path, &preferences).unwrap();
    state.help_panel = Some(tutorial_panel_at(
        onboarding::TutorialTrack::GuidedTour,
        0,
        &preferences_path,
    ));
    assert!(
        state.help_panel.as_ref().unwrap().lines.iter().any(|line| {
            line.contains("1/9 verified · Press → until Navigate is highlighted")
        })
    );

    preferences = onboarding::load(&preferences_path).unwrap();
    preferences
        .active_tutorial
        .as_mut()
        .unwrap()
        .verified_actions = [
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
    let lines = &state.help_panel.as_ref().unwrap().lines;
    assert!(
        lines
            .iter()
            .any(|line| line == "Navigation lesson complete · Enter continues")
    );
}

#[test]
fn active_tutorial_allows_arrow_navigation_to_help_resume_command() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Original"), "Original").unwrap();
    let preferences_path = directory.path().join("prefs/tutorial.json");
    let mut state = AppState::new(app, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            directory.path().join("Tutorial"),
            preferences_path.clone(),
        )
        .unwrap();

    let mut preferences = onboarding::load(&preferences_path).unwrap();
    preferences
        .active_tutorial
        .as_mut()
        .unwrap()
        .verified_actions = [
        "menu",
        "navigate-menu",
        "outline-select",
        "outline",
        "scene",
        "write",
        "save",
        "show-outline",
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
    state.open_menu_category(
        MENU_CATEGORIES
            .iter()
            .position(|category| *category == "Help")
            .unwrap(),
    );
    assert_eq!(tutorial_next_action(&state), Some("resume"));

    let resume_index = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "help.resume-tutorial")
        .unwrap();
    for _ in 0..resume_index {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    assert_eq!(
        state
            .menu_visible_entries()
            .get(state.menu_state.current().unwrap().selected)
            .unwrap()
            .id,
        "help.resume-tutorial"
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("resume")
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| { line == "Navigation lesson complete · Enter continues" })
    );
}

#[test]
fn guided_tutorial_requires_real_actions_and_resumes_at_the_current_lesson_context() {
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

    let mut preferences = onboarding::load(&preferences_path).unwrap();
    preferences
        .active_tutorial
        .as_mut()
        .unwrap()
        .verified_actions = TUTORIAL_NAVIGATION_ACTIONS
        .iter()
        .map(|(action, _)| (*action).to_owned())
        .collect();
    onboarding::store(&preferences_path, &preferences).unwrap();
    state.advance_tutorial(1).unwrap();
    assert_eq!(tutorial_next_action(&state), Some("cards"));
    state.advance_tutorial(1).unwrap();
    assert_eq!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .step,
        1,
        "the Cards lesson cannot advance from Enter alone"
    );
    assert!(state.message.contains("Scene Cards"));

    state.switch(Workspace::Cards);
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("cards")
    );
    state.advance_tutorial(1).unwrap();
    assert_eq!(tutorial_next_action(&state), Some("write"));
    state.advance_tutorial(1).unwrap();
    assert!(state.message.contains("Type a few words"));

    let scene = state.app.list_scenes(false).unwrap()[0].scene.id;
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.editor.dirty);
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("write")
    );
    state.save().unwrap();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("save")
    );
    state.advance_tutorial(1).unwrap();
    assert_eq!(tutorial_next_action(&state), Some("reference-open"));

    state
        .dispatch_registered_command_id("view.reference-outline")
        .unwrap();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("reference-open")
    );
    state.exit_tutorial().unwrap();
    assert_eq!(state.app.project_root(), original_path);
    state.resume_tutorial_at(&preferences_path).unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(tutorial_next_action(&state), Some("reference-focus"));
    state.toggle_reference_focus();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("reference-focus")
    );
    state.advance_tutorial(1).unwrap();
    assert_eq!(tutorial_next_action(&state), Some("search"));
    // The preceding lesson deliberately focused the reference pane. Search
    // is scoped to the focused pane, so return to the manuscript before
    // invoking the current-document search task.
    state.toggle_reference_focus();

    let edit_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Edit")
        .unwrap();
    state.open_menu_category(edit_index);
    let find_index = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "search.find-panel")
        .unwrap();
    state.menu_state.set_selected(find_index);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.find_replace_state.is_open());
    for character in "disposable".chars() {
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
    let tutorial_step = onboarding::load(&preferences_path)
        .unwrap()
        .active_tutorial
        .unwrap()
        .step;
    assert_eq!(
        tutorial_step,
        5,
        "a successful search and Enter advance to the final tutorial task; message={:?}, active_scene={:?}, results={}, find_scope={:?}",
        state.message,
        state.active_scene(),
        state.search_locations.len(),
        state
            .find_replace_state
            .panel()
            .map(|panel| panel.scope.as_str())
    );
    assert_eq!(tutorial_next_action(&state), Some("compile"));
    // The tutorial search leaves its panel open so authors can review
    // matches. Dismiss the tutorial overlay, then close Find/Replace
    // before starting the independent Compile workflow.
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();

    let publish_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Publish")
        .unwrap();
    state.open_menu_category(publish_index);
    let compile_index = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "compile.format")
        .unwrap();
    state.menu_state.set_selected(compile_index);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let epub = state
        .app
        .project_root()
        .join("Writer's IDE Tutorial Sample.epub");
    handle(&mut state, KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)).unwrap();
    assert!(
        epub.is_file(),
        "expected {}, browser={:?}, message={}",
        epub.display(),
        state.file_browser,
        state.message
    );
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .unwrap()
            .verified_actions
            .contains("compile")
    );
    state.advance_tutorial(1).unwrap();
    assert!(
        onboarding::load(&preferences_path)
            .unwrap()
            .active_tutorial
            .is_none()
    );
    assert_eq!(state.app.project_root(), original_path);
}

#[test]
fn unknown_legacy_command_never_dumps_command_reference_into_scene_details_or_footer() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);

    state
        .execute_legacy_palette_command("not-a-real-command")
        .unwrap();
    assert_eq!(
        state.message,
        "Command not recognised. Open Help or Command Search to find an action."
    );
    assert!(!state.message.contains("Commands:"));
    assert!(!state.message.contains("macro-record"));

    for (width, height) in [(80, 24), (115, 60), (177, 60)] {
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, &mut state)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        if width >= 115 {
            assert!(
                rendered.contains("Command not recognised"),
                "{width}x{height}"
            );
        }
        assert!(
            !rendered.contains("Commands: section TITLE"),
            "{width}x{height}"
        );
        assert!(
            !rendered.contains("scene-field SCENE FIELD"),
            "{width}x{height}"
        );
        assert!(!rendered.contains("macro-record NAME"), "{width}x{height}");
    }
    assert!(state.app.get_scene(scene).is_ok());
}

#[test]
fn startup_cleanup_removes_only_uncommitted_wide_staging_directories() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("staging");
    fs::create_dir(&root).unwrap();
    let incomplete = root.join(format!("{}-partial", uuid::Uuid::new_v4()));
    fs::create_dir(&incomplete).unwrap();
    fs::write(incomplete.join("partial.db"), b"unfinished").unwrap();
    let unrelated = root.join("author-folder");
    fs::create_dir(&unrelated).unwrap();
    let recovered = root.join(format!("{}-saved", uuid::Uuid::new_v4()));
    fs::create_dir(&recovered).unwrap();
    WriterApp::create_project(&recovered, "Saved Work").unwrap();
    write_staged_project_marker(&recovered).unwrap();

    let failures = cleanup_incomplete_staged_projects_from(&root);

    assert!(failures.is_empty());
    assert!(!incomplete.exists());
    assert!(unrelated.exists());
    assert!(recovered.join("project.toml").is_file());
    assert!(is_staged_project(&recovered));
}

#[test]
fn welcome_and_command_search_help_actions_dispatch_through_registry() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .tutorial_session
        .set_preferences_path(directory.path().join("preferences/tutorial-state.json"));

    state
        .dispatch_registered_command_id("help.show-welcome")
        .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Welcome to Writer's IDE"
    );
    assert!(
        onboarding::load(state.tutorial_session.preferences_path())
            .unwrap()
            .startup_chooser_enabled()
    );

    state.help_panel = None;
    state.dispatch_registered_command_id("help.search").unwrap();
    assert!(state.command_palette_state.is_open());
}

#[test]
fn help_menu_resumes_active_tutorial_without_losing_edits() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let preferences_path = directory.path().join("preferences/tutorial-state.json");
    let demo_path = directory.path().join("tutorial-sample");
    let mut state = AppState::new(app, default_bindings());
    state
        .tutorial_session
        .set_preferences_path(preferences_path.clone());

    let help_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Help")
        .unwrap();
    state.menu_state.set(MenuState {
        top: help_menu,
        selected: 0,
    });
    let command = state.menu_commands()[0];
    assert_eq!(command.id, "help.resume-tutorial");
    assert_eq!(displayed_command_label(&state, command), "Start Tutorial");
    let row = menu_command_row(&state, command, 56);
    assert!(row.contains("Start Tutorial"), "{row}");
    assert!(!row.contains("Ctrl+Shift+R"), "{row}");

    let completed = onboarding::Preferences {
        version: onboarding::PREFERENCES_VERSION,
        tutorial_completed: true,
        ..onboarding::Preferences::default()
    };
    onboarding::store(&preferences_path, &completed).unwrap();
    assert_eq!(displayed_command_label(&state, command), "Restart Tutorial");

    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path,
            preferences_path.clone(),
        )
        .unwrap();
    state.help_panel = None;
    let scene = state.app.list_scenes(false).unwrap()[0].scene.id;
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved sentence stays here.".into()]);
    state.editor.dirty = true;
    state.menu_state.set(MenuState {
        top: help_menu,
        selected: 0,
    });
    let resume = state.menu_commands()[0];
    assert_eq!(displayed_command_label(&state, resume), "Resume Tutorial");
    assert!(!menu_command_row(&state, resume, 56).contains("Ctrl+Shift+R"));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let menu_screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(menu_screen.contains("Resume Tutorial"));
    assert!(!menu_screen.contains("Start the tutorial or return to the saved lesson"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.menu_state.is_closed());
    assert_eq!(state.editor, ["Unsaved sentence stays here."]);
    assert!(state.editor.dirty);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let tutorial_screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(tutorial_screen.contains("Help > Resume Tutorial"));
    assert!(!tutorial_screen.contains("Help/Resume"));
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Tutorial · Find your way around · 1/6"
    );
    let footer = tutorial_footer_status(&state).unwrap();
    assert!(footer.contains("Tutorial 1/6"), "{footer}");
    assert!(
        footer.contains("Resume: Help > Resume Tutorial"),
        "{footer}"
    );
    assert!(footer.contains("Help > Resume Tutorial"), "{footer}");
    assert_eq!(state.editor, ["Unsaved sentence stays here."]);
    assert!(state.editor.dirty);
}

#[test]
fn insertion_actions_are_unavailable_without_a_manuscript_identity() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    state
        .editor
        .replace_active(vec!["Temporary container text".into()]);
    for id in [
        "edit.insert-date",
        "edit.insert-time",
        "edit.insert-date-time",
    ] {
        let command = command_by_id(id).unwrap();
        assert!(state.command_disabled_reason(command).is_some(), "{id}");
        state.dispatch_registered_command_id(id).unwrap();
        assert!(
            !state.editor.dirty,
            "{id} must not dirty an unattached buffer"
        );
        assert_eq!(state.editor, ["Temporary container text"]);
        assert!(state.message.contains("document first"));
    }
}

#[test]
fn direct_prose_breadcrumb_and_idle_escape_preserve_the_active_document_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter Four", 0).unwrap();
    let first = app.create_scene(chapter, "First Scene", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter Four prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    assert!(
        !outline_rows(&state).contains(&OutlineRow::ContentUnit(prose)),
        "Chapter prose is reached through its single owning outline row"
    );
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.open_selected_from_outline().unwrap();
    assert!(state.selected_scene().contains("Chapter Four prose"));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == chapter
    ));
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(
        matches!(outline_rows(&state)[state.selected], OutlineRow::Chapter { id, .. } if id == chapter),
        "repeated idle Escape must retain the originating Outline selection"
    );
    state.switch(Workspace::Outline);
    state.open_scene(first).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(first));
    state.switch(Workspace::Outline);
    assert_eq!(
        outline_rows(&state)[state.selected],
        OutlineRow::Scene(first)
    );
}

#[test]
fn story_link_form_selects_existing_entities_from_a_searchable_list() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let one = app.create_scene(chapter, "Opening", 0).unwrap();
    let two = app.create_scene(chapter, "Discovery", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.start_series_form("link.create").unwrap();
    for ch in "Opening".chars() {
        state
            .handle_series_form_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE))
            .unwrap();
    }
    state
        .handle_series_form_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state
            .project_action_dialogs
            .series_form()
            .unwrap()
            .selected_entities[0],
        story_core::EntityRef::Scene(one)
    );
    for ch in "Discovery".chars() {
        state
            .handle_series_form_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE))
            .unwrap();
    }
    state
        .handle_series_form_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    for ch in "related".chars() {
        state
            .handle_series_form_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE))
            .unwrap();
    }
    state
        .handle_series_form_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_series_form_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(
        state.message.contains("Scene · Opening") && state.message.contains("Scene · Discovery")
    );
    assert_eq!(
        state
            .app
            .outgoing_links(story_core::EntityRef::Scene(one))
            .unwrap()[0]
            .target,
        story_core::EntityRef::Scene(two)
    );
}

#[test]
fn tutorial_can_be_hidden_and_resumed_from_the_visible_help_menu() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let preferences_path = directory.path().join("preferences/tutorial-state.json");
    let demo_path = directory.path().join("tutorial-sample");
    let mut state = AppState::new(app, default_bindings());
    state
        .begin_tutorial_at(
            onboarding::TutorialTrack::GuidedTour,
            demo_path,
            preferences_path.clone(),
        )
        .unwrap();

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());
    assert!(state.message.contains("Help > Resume Tutorial"));
    assert!(state.message.contains("paused"));
    let progress = onboarding::load(&preferences_path)
        .unwrap()
        .active_tutorial
        .unwrap();
    assert_eq!(progress.step, 0);

    let help_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Help")
        .unwrap();
    state.menu_state.set(MenuState {
        top: help_menu,
        selected: 0,
    });
    let command = state.menu_commands()[0];
    assert_eq!(command.id, "help.resume-tutorial");
    assert_eq!(displayed_command_label(&state, command), "Resume Tutorial");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(
        state.help_panel.as_ref().map(|panel| panel.title.as_str()),
        Some("Tutorial · Find your way around · 1/6")
    );
    let resumed = onboarding::load(&preferences_path)
        .unwrap()
        .active_tutorial
        .unwrap();
    assert_eq!(resumed.step, progress.step);
    assert!(
        !resumed.verified_actions.contains("resume"),
        "resuming early restores the lesson but cannot count its final practice step"
    );
    let footer = tutorial_footer_status(&state).unwrap();
    assert!(footer.contains("Tutorial 1/6"), "{footer}");
    assert!(
        footer.contains("Resume: Help > Resume Tutorial"),
        "{footer}"
    );
    assert!(footer.contains("Help > Resume Tutorial"), "{footer}");
}

#[test]
fn view_menu_exposes_only_applicable_reference_window_actions() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let view_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    let open_view_menu = |state: &mut AppState| {
        state.open_menu_category(view_index);
    };
    let has_action =
        |state: &AppState, id: &str| state.menu_commands().iter().any(|command| command.id == id);
    let activate = |state: &mut AppState, id: &str| {
        open_view_menu(state);
        state.menu_state.set_selected(
            state
                .menu_commands()
                .iter()
                .position(|command| command.id == id)
                .unwrap_or_else(|| panic!("{id} is absent from the View menu")),
        );
        state
            .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
            .unwrap();
    };

    open_view_menu(&mut state);
    assert!(has_action(&state, "view.formatting-marks"));
    assert!(has_action(&state, "view.rendered-markdown"));
    assert!(state.editor_display().rendered_markdown);
    activate(&mut state, "view.rendered-markdown");
    assert!(!state.editor_display().rendered_markdown);
    activate(&mut state, "view.rendered-markdown");
    assert!(state.editor_display().rendered_markdown);
    open_view_menu(&mut state);
    assert!(has_action(&state, "view.reference-outline"));
    assert!(has_action(&state, "window.maximize"));
    for id in [
        "window.split-side-by-side",
        "window.split-top-bottom",
        "window.close",
        "window.only",
        "window.next",
        "window.previous",
        "window.grow",
        "window.shrink",
    ] {
        assert!(has_action(&state, id), "single-pane View menu hides {id}");
    }
    for id in ["window.close-buffer", "window.close-buffer-and-pane"] {
        assert!(!has_action(&state, id), "{id} belongs to the Buffer menu");
    }
    for id in ["window.close", "window.only", "window.next", "window.grow"] {
        let command = command_by_id(id).unwrap();
        assert!(
            state.command_disabled_reason(command).is_some(),
            "{id} remains visible but explains why it is unavailable"
        );
    }
    for id in ["window.close-buffer", "window.close-buffer-and-pane"] {
        assert!(
            state
                .command_disabled_reason(command_by_id(id).unwrap())
                .is_none(),
            "{id} should be available for the focused manuscript buffer"
        );
    }
    let buffer_index = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Buffer")
        .unwrap();
    state.open_menu_category(buffer_index);
    for id in ["window.close-buffer", "window.close-buffer-and-pane"] {
        assert!(has_action(&state, id), "Buffer menu hides {id}");
    }

    activate(&mut state, "view.reference-outline");
    assert_eq!(state.pane_states.additional().len(), 1);
    assert!(state.pane_states.focused_id() != 1);
    // The View menu's pin action belongs to the focused reference pane,
    // not to the app-wide workspace value left by another pane.
    state.workspace = Workspace::Characters;
    open_view_menu(&mut state);
    assert!(has_action(&state, "view.pin-reference"));
    assert!(has_action(&state, "view.reference-scene-metadata"));
    activate(&mut state, "view.pin-reference");
    let reference_id = state.pane_states.focused_id();
    let pinned = state.pane_states.get(reference_id).unwrap();
    assert!(!pinned.follow_context);
    assert_eq!(pinned.ownership, PaneOwnership::Author);
    state.workspace = Workspace::Editor;
    open_view_menu(&mut state);
    assert!(!has_action(&state, "view.toggle-references"));
    assert!(has_action(&state, "window.maximize"));
    assert!(has_action(&state, "window.return-to-writing"));
    assert!(has_action(&state, "window.close"));
    assert!(has_action(&state, "window.next"));

    activate(&mut state, "window.return-to-writing");
    assert_eq!(state.pane_states.focused_id(), 1);
    activate(&mut state, "view.reference-timeline");
    assert_eq!(state.pane_states.additional().len(), 2);
    open_view_menu(&mut state);
    assert!(has_action(&state, "window.next"));
    assert!(has_action(&state, "window.previous"));
    assert!(has_action(&state, "window.move-reference-earlier"));
    assert!(has_action(&state, "window.move-reference-later"));

    activate(&mut state, "window.close");
    assert_eq!(state.pane_states.additional().len(), 1);
    state.switch(Workspace::Cards);
    open_view_menu(&mut state);
    for id in [
        "window.move-reference-earlier",
        "window.move-reference-later",
    ] {
        assert!(
            has_action(&state, id),
            "pane ordering is not editor-specific"
        );
    }
}

#[test]
fn rendered_markdown_view_hides_supported_syntax_without_changing_source() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original_source = "# Heading\nA **bold** and *italic* line.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original_source)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.dirty = false;

    let view_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    assert!(MENU_COMMON_COMMANDS[view_menu].contains(&"view.rendered-markdown"));
    let command = command_by_id("view.rendered-markdown").unwrap();
    assert!(state.editor_preferences.rendered_markdown);
    assert_eq!(displayed_command_label(&state, command), "Show Source");

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Heading"));
    assert!(screen.contains("bold"));
    assert!(screen.contains("italic"));
    assert!(!screen.contains("**"));
    assert!(!screen.contains("# Heading"));
    assert!(screen.contains("rendered"));
    assert_eq!(state.editor.join("\n"), original_source);
    assert!(!state.editor.dirty);
    assert_eq!(displayed_command_label(&state, command), "Show Source");
    assert!(
        load_editor_preferences(state.app.project_root())
            .unwrap()
            .rendered_markdown
    );

    let database_source = state.app.load_scene_text(scene).unwrap().0;
    assert_eq!(database_source, original_source);

    state
        .dispatch_registered(CommandAction::ToggleRenderedMarkdown)
        .unwrap();
    assert_eq!(displayed_command_label(&state, command), "Hide Source");
    let mut source_terminal =
        ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    source_terminal
        .draw(|frame| draw(frame, &mut state))
        .unwrap();
    let source_screen = source_terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(source_screen.contains("**bold**"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, original_source);
}

#[test]
fn rendered_empty_lines_edit_and_refresh_both_shared_views() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "**alpha**\n\n\n\nomega\n\n";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (1, 0);
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let peer = state.pane_layout.as_ref().unwrap().panes()[1];
    assert!(state.focus_manual_pane(peer));
    state.open_scene(scene).unwrap();
    state.cursor = (6, 0);
    let key = |state: &mut AppState, code| {
        handle(state, KeyEvent::new(code, KeyModifiers::NONE)).unwrap()
    };
    let id = state
        .focused_registered_buffer_identity()
        .unwrap()
        .to_owned();
    let before = state.editor.render_data(&id, true).unwrap().1.unwrap();
    key(&mut state, KeyCode::Enter);
    key(&mut state, KeyCode::Char('X'));
    assert_eq!(state.cursor, (7, 1));
    assert_eq!(
        state.editor.get_buffer(&id).unwrap().join("\n"),
        format!("{original}\nX")
    );
    let after = state.editor.render_data(&id, true).unwrap().1.unwrap();
    assert!(!Arc::ptr_eq(&before, &after));
    assert_eq!(after.text, "alpha\n\n\n\nomega\n\n\nX");
    key(&mut state, KeyCode::Backspace);
    key(&mut state, KeyCode::Backspace);
    assert_eq!(state.editor.get_buffer(&id).unwrap().join("\n"), original);
    key(&mut state, KeyCode::Up);
    key(&mut state, KeyCode::Delete);
    assert_eq!(
        state.editor.get_buffer(&id).unwrap().join("\n"),
        "**alpha**\n\n\n\nomega\n"
    );
    state.undo_edit();
    state.redo_edit();
    assert_eq!(
        state.editor.get_buffer(&id).unwrap().join("\n"),
        "**alpha**\n\n\n\nomega\n"
    );
    assert!(state.focus_manual_pane(1));
    assert_eq!(state.cursor, (1, 0));
    let lines = inactive_editor_render_lines(
        &mut state.editor,
        &state.editor_preferences,
        state.pane_states.get(peer).unwrap(),
    )
    .unwrap();
    assert_eq!(lines.len(), 6);
    state.save_all_dirty_buffers().unwrap();
    drop(state);
    assert_eq!(
        WriterApp::open_project(directory.path().join("Novel"))
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        "**alpha**\n\n\n\nomega\n"
    );
}

#[test]
fn underline_strikethrough_and_block_quote_are_menu_accessible_rendered_and_persistent() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "under strike\n\nquote line\nsecond quote\n\n| A | B |\n|---|---|\n| 1 | 2 |";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.editor.dirty = false;
    state.editor_preferences.rendered_markdown = true;

    let format_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Format")
        .unwrap();
    for id in [
        "edit.underline-selection",
        "edit.strikethrough-selection",
        "edit.block-quote-selection",
    ] {
        let command = command_by_id(id).expect("formatting command is registered");
        assert!(MENU_COMMON_COMMANDS[format_menu].contains(&command.id));
        assert_eq!(command.category, "Format");
        assert!(command.default_shortcuts.is_empty());
    }

    let select = |state: &mut AppState, text: &str| {
        let source = state.editor.join("\n");
        let start = source.find(text).expect("selected test text exists");
        let end = start + text.len();
        state.editor_selection = Some(editor_position_from_byte(&source, start).unwrap());
        state.cursor = editor_position_from_byte(&source, end).unwrap();
    };
    select(&mut state, "under");
    state
        .dispatch_registered(CommandAction::ToggleUnderlineSelection)
        .unwrap();
    assert!(state.editor.join("\n").contains("[under]{.underline}"));

    select(&mut state, "strike");
    state
        .dispatch_registered(CommandAction::ToggleStrikethroughSelection)
        .unwrap();
    assert!(state.editor.join("\n").contains("~~strike~~"));

    select(&mut state, "quote line\nsecond quote");
    state
        .dispatch_registered(CommandAction::ToggleBlockQuoteSelection)
        .unwrap();
    let expected = "[under]{.underline} ~~strike~~\n\n> quote line\n> second quote\n\n| A | B |\n|---|---|\n| 1 | 2 |";
    assert_eq!(state.editor.join("\n"), expected);
    let projection = story_document::SemanticDocument::parse(expected).rendered_projection();
    assert!(projection.text.contains("| A | B |"));
    let quote_offset = projection.text.find("quote line").unwrap();
    assert!(
        projection
            .graphemes
            .iter()
            .find(|item| item.display.start == quote_offset)
            .unwrap()
            .style
            .block_quote
    );
    state.editor_selection = None;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let cells = terminal.backend().buffer().content();
    let styled = |text: &str| {
        cells
            .windows(text.chars().count())
            .find(|window| window.iter().map(|cell| cell.symbol()).collect::<String>() == text)
            .map(|window| window[0].modifier)
            .unwrap_or_else(|| panic!("{text:?} is visible in the rendered editor"))
    };
    assert!(styled("under").contains(Modifier::UNDERLINED));
    assert!(styled("strike").contains(Modifier::CROSSED_OUT));
    assert!(styled("quote line").contains(Modifier::ITALIC));
    let quote_marker = cells
        .iter()
        .enumerate()
        .find(|(_, cell)| cell.symbol() == "│")
        .expect("block quote has a visible, displaced left rule");
    assert!(
        quote_marker.0 % 100 >= 2,
        "quote text is horizontally indented"
    );

    state.save().unwrap();
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, expected);

    select(&mut state, "under");
    state
        .dispatch_registered(CommandAction::ToggleUnderlineSelection)
        .unwrap();
    select(&mut state, "strike");
    state
        .dispatch_registered(CommandAction::ToggleStrikethroughSelection)
        .unwrap();
    select(&mut state, "> quote line\n> second quote");
    state
        .dispatch_registered(CommandAction::ToggleBlockQuoteSelection)
        .unwrap();
    assert_eq!(state.editor.join("\n"), source);
}
