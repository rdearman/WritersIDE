use super::*;

#[test]
fn character_workspace_uses_visible_conflict_free_menu_mnemonic() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Characters);
    let menu_command = command_by_id("menu.scene").unwrap();
    assert_eq!(effective_command_shortcuts(&state, menu_command), ["Alt+C"]);
    assert_eq!(
        registered_global_command_for_key(
            &state,
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT),
        )
        .map(|command| command.id),
        Some("menu.scene")
    );
    let menu = menu_bar_line(&state, 200);
    assert!(menu.spans.iter().any(|span| {
        span.content.as_ref() == "C"
            && span.style.fg == Some(Color::Blue)
            && span.style.add_modifier.contains(Modifier::UNDERLINED)
    }));

    state.command_bindings.push((
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT),
        "help.context".into(),
    ));
    assert_eq!(
        effective_command_shortcuts(&state, menu_command),
        ["Alt+U"],
        "a user-assigned shortcut keeps Alt+C available for that command"
    );
}

#[test]
fn relationship_inspector_explains_directional_field_meanings() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let source = app.create_character("Mara").unwrap();
    let target = app.create_character("Ivo").unwrap();
    app.set_character_relationship(&story_core::CharacterRelationship {
        source_character_id: source,
        target_character_id: target,
        public_relationship: "Colleagues".into(),
        private_attitude: "Wary".into(),
        hidden_agenda: "Find the ledger".into(),
        leverage: "Holds Ivo's letter".into(),
        trust: Some(0),
        notes: String::new(),
    })
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Characters);
    let characters = state.app.list_characters().unwrap();
    let source_index = characters
        .iter()
        .position(|character| character.id == source)
        .unwrap();
    let target_index = characters
        .iter()
        .position(|character| character.id == target)
        .unwrap();
    let selected = source_index * characters.len() + target_index;
    assert_eq!(
        character_relationship_pair_at(&state.app, selected).unwrap(),
        Some((source, target))
    );
    let detail = character_relationship_detail(&state, selected);
    assert!(detail.contains("Mara → Ivo"), "{detail}");
    assert!(
        detail.contains("Public relationship is how they appear to others"),
        "{detail}"
    );
    assert!(
        detail.contains("leverage is influence the source holds over the target"),
        "{detail}"
    );
    assert!(
        detail.contains("Trust is the source's perceived trust in the target"),
        "{detail}"
    );
    assert!(
        detail.contains("blank = unrated, 0 = no trust, 5 = complete trust"),
        "{detail}"
    );
    assert!(
        detail.contains("Reciprocal perspective (Ivo → Mara)"),
        "{detail}"
    );
    assert!(
        detail.contains("Delete removes only this direction"),
        "{detail}"
    );
}

#[test]
fn relationship_matrix_maps_large_sparse_cells_without_materializing_pair_rows() {
    assert_eq!(relationship_matrix_pair_indices(1_000, 0), Some((0, 0)));
    assert_eq!(
        relationship_matrix_pair_indices(1_000, 999_999),
        Some((999, 999))
    );
    assert_eq!(
        relationship_matrix_pair_indices(10_000, 73_042_019),
        Some((7_304, 2_019))
    );
    assert_eq!(relationship_matrix_pair_indices(1_000, 1_000_000), None);
    assert_eq!(relationship_matrix_pair_indices(0, 0), None);
    assert_eq!(relationship_matrix_pair_indices(usize::MAX, 0), None);
}

#[test]
fn relationship_matrix_renders_a_large_cast_from_the_visible_sparse_viewport() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut cast = Vec::with_capacity(1_000);
    for index in 0..1_000 {
        cast.push(app.create_character(&format!("C{index:04}")).unwrap());
    }
    app.set_character_relationship(&empty_character_relationship(cast[999], cast[998]))
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Characters);
    let selected = 1_000 * 1_000 - 2;
    let focused_id = state.pane_states.focused_id();
    let pane = state.pane_states.get_mut(focused_id).unwrap();
    pane.source_key = "workspace:character-matrix".into();
    pane.selected = selected;
    state.selected = selected;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("C0999"), "{rendered}");
    assert!(rendered.contains("C0998"), "{rendered}");
    assert!(rendered.contains("●"), "{rendered}");
    assert!(rendered.contains("Relationship Matrix"), "{rendered}");
}

#[test]
fn unfocused_relationship_matrix_renders_its_pane_owned_selection_and_content() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let source = app.create_character("Mara").unwrap();
    let target = app.create_character("Ivo").unwrap();
    app.set_character_relationship(&story_core::CharacterRelationship {
        source_character_id: source,
        target_character_id: target,
        public_relationship: "Colleagues".into(),
        private_attitude: String::new(),
        hidden_agenda: String::new(),
        leverage: String::new(),
        trust: None,
        notes: String::new(),
    })
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let pane_ids = state
        .pane_layout
        .as_ref()
        .unwrap()
        .panes()
        .into_iter()
        .collect::<Vec<_>>();
    let matrix_id = pane_ids[0];
    let focused_id = pane_ids[1];
    let characters = state.app.list_characters().unwrap();
    let source_index = characters
        .iter()
        .position(|character| character.id == source)
        .unwrap();
    let target_index = characters
        .iter()
        .position(|character| character.id == target)
        .unwrap();
    let matrix_selection = source_index * characters.len() + target_index;
    let matrix = state.pane_states.get_mut(matrix_id).unwrap();
    matrix.workspace = Workspace::Characters;
    matrix.source_key = "workspace:character-matrix".into();
    matrix.selected = matrix_selection;
    let focused = state.pane_states.get_mut(focused_id).unwrap();
    focused.workspace = Workspace::Outline;
    focused.source_key = format!("author-manuscript-outline:{focused_id}");
    assert!(state.focus_manual_pane(focused_id));
    assert_ne!(state.selected, matrix_selection);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    let layout = state.pane_layout.clone().unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            draw_manual_pane_layout(
                frame,
                &mut state,
                area,
                layout.clone(),
                Paragraph::new("Focused outline pane"),
            );
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let rendered = buffer
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Relationship Matrix"), "{rendered}");
    assert!(rendered.contains("Mara"), "{rendered}");
    assert!(rendered.contains("Ivo"), "{rendered}");
    assert!(rendered.contains("●"), "{rendered}");
    assert!(
        buffer.content().iter().any(|cell| {
            cell.symbol() == "●" && cell.fg == Color::Black && cell.bg == Color::Yellow
        }),
        "the inactive matrix must use its own selected source/target cell"
    );
    terminal
        .draw(|frame| {
            draw(frame, &mut state);
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Relationship Matrix"), "{rendered}");
    assert!(rendered.contains("Mara"), "{rendered}");
    assert!(rendered.contains("Ivo"), "{rendered}");

    let scene_list = state.pane_states.get_mut(matrix_id).unwrap();
    scene_list.source_key = format!("workspace:character-scenes:{source}");
    scene_list.title = "Mara".into();
    terminal
        .draw(|frame| {
            draw(frame, &mut state);
        })
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Associated Scenes"), "{rendered}");
    assert!(rendered.contains("No associated scenes"), "{rendered}");

    let matrix = state.pane_states.get_mut(matrix_id).unwrap();
    matrix.source_key = "workspace:character-matrix".into();
    matrix.selected = matrix_selection;
    assert!(state.focus_manual_pane(matrix_id));
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert!(
        terminal.backend().buffer().content().iter().any(|cell| {
            cell.symbol() == "●" && cell.fg == Color::Black && cell.bg == Color::Yellow
        }),
        "the focused relationship matrix must also render its pane-owned cell selection; state selected={}, pane selected={}, screen={} ",
        state.selected,
        state.pane_states.get(matrix_id).unwrap().selected,
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
    );
}

#[test]
fn plugin_character_proposal_is_project_checked_and_undoable() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let (cache_instance, cache_revision) = state.app.cache_revision();
    let proposal = PluginCharacterProposalPreview {
        plugin_name: "Example Cast Tool".into(),
        command_label: "Create Character".into(),
        project_id: state.app.get_project().unwrap().id.to_string(),
        project_revision: format!("{cache_instance}:{cache_revision}"),
        characters: vec![
            plugin_character_from_proposal(
                "Nadia Vale",
                &std::collections::BTreeMap::from([
                    (
                        "preferred_name".into(),
                        serde_json::Value::String("Nadia".into()),
                    ),
                    (
                        "description".into(),
                        serde_json::Value::String("Keeper of the archive".into()),
                    ),
                    ("aliases".into(), serde_json::json!(["The Keeper"])),
                ]),
            )
            .unwrap(),
            plugin_character_from_proposal(
                "Jalen Orr",
                &std::collections::BTreeMap::from([(
                    "role".into(),
                    serde_json::Value::String("major".into()),
                )]),
            )
            .unwrap(),
        ],
    };
    state.plugin_character_proposal_preview = Some(proposal);
    state.help_panel = Some(plugin_character_proposal_panel(
        state.plugin_character_proposal_preview.as_ref().unwrap(),
    ));
    state
        .handle_plugin_character_proposal_preview_key(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
        ))
        .unwrap();
    let characters = state.app.list_characters().unwrap();
    assert_eq!(characters.len(), 2);
    let id = characters
        .iter()
        .find(|character| character.name == "Nadia")
        .unwrap()
        .id;
    let jalen = characters
        .iter()
        .find(|character| character.name == "Jalen Orr")
        .unwrap()
        .id;
    assert_eq!(state.app.get_character(id).unwrap().full_name, "Nadia Vale");
    assert_eq!(
        state.app.get_character(jalen).unwrap().full_name,
        "Jalen Orr"
    );

    state.dispatch_registered_command_id("edit.undo").unwrap();
    assert!(state.app.get_character(id).is_err());
    assert!(state.app.get_character(jalen).is_err());
    state.dispatch_registered_command_id("edit.redo").unwrap();
    assert_eq!(state.app.get_character(id).unwrap().full_name, "Nadia Vale");
    assert_eq!(
        state.app.get_character(jalen).unwrap().full_name,
        "Jalen Orr"
    );
}

#[test]
fn plugin_character_proposal_rejects_a_stale_project_revision() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let (cache_instance, cache_revision) = state.app.cache_revision();
    state.plugin_character_proposal_preview = Some(PluginCharacterProposalPreview {
        plugin_name: "Example Cast Tool".into(),
        command_label: "Create Character".into(),
        project_id: state.app.get_project().unwrap().id.to_string(),
        project_revision: format!("{cache_instance}:{cache_revision}"),
        characters: vec![
            plugin_character_from_proposal("Nadia Vale", &std::collections::BTreeMap::new())
                .unwrap(),
        ],
    });
    state
        .app
        .create_character("A concurrently added character")
        .unwrap();
    state
        .handle_plugin_character_proposal_preview_key(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
        ))
        .unwrap();
    assert!(state.message.contains("project changed"));
    assert_eq!(state.app.list_characters().unwrap().len(), 1);
}

#[test]
fn terminal_manages_and_checks_persistent_location_rules() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    let first = state.app.create_location("Bridge").unwrap();
    let second = state.app.create_location("Vault").unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "location-rule-add {first} {second} impossible together"
        ))
        .unwrap();
    assert!(state.message.contains("Added location conflict rule"));
    let rule = state
        .app
        .list_location_incompatibility_rules()
        .unwrap()
        .remove(0);
    state
        .execute_legacy_palette_command("location-rule-list")
        .unwrap();
    assert!(state.message.contains("impossible together"));
    state
        .execute_legacy_palette_command(&format!(
            "location-rule-update {} disabled inactive rule",
            rule.id
        ))
        .unwrap();
    assert!(state.message.contains("Updated location rule"));
    assert!(!state.app.list_location_incompatibility_rules().unwrap()[0].enabled);
    state
        .execute_legacy_palette_command(&format!(
            "location-rule-update {} enabled impossible together",
            rule.id
        ))
        .unwrap();
    state
        .execute_legacy_palette_command("location-rule-check")
        .unwrap();
    assert!(state.message.contains("No location-rule findings"));
    state
        .execute_legacy_palette_command(&format!("location-rule-remove {}", rule.id))
        .unwrap();
    assert!(
        state
            .app
            .list_location_incompatibility_rules()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn terminal_sets_lists_and_clears_event_participants_and_locations() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    let event = state
        .app
        .add_event("The station bell rings", "day 2")
        .unwrap();
    let character = state.app.create_character("Mara").unwrap();
    let location = state.app.create_location("North Station").unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "event-characters-set {event} {character}=witness"
        ))
        .unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "event-locations-set {event} {location}=occurred_at"
        ))
        .unwrap();
    assert_eq!(
        state.app.event_characters(event).unwrap(),
        vec![story_core::EventCharacterParticipation {
            character_id: character,
            role: story_core::EventParticipationRole::Witness,
        }]
    );
    assert_eq!(
        state.app.event_locations(event).unwrap(),
        vec![story_core::EventLocationAssociation {
            location_id: location,
            role: story_core::EventLocationRole::OccurredAt,
        }]
    );
    state
        .execute_legacy_palette_command(&format!("event-relationships {event}"))
        .unwrap();
    assert!(state.message.contains("Witness"));
    state
        .execute_legacy_palette_command(&format!("event-characters-set {event} none"))
        .unwrap();
    state
        .execute_legacy_palette_command(&format!("event-locations-set {event} none"))
        .unwrap();
    assert!(state.app.event_characters(event).unwrap().is_empty());
    assert!(state.app.event_locations(event).unwrap().is_empty());
    assert!(parse_event_character_specification("bad=role").is_err());
    assert!(parse_event_location_specification("bad=role").is_err());
}

#[test]
fn workspace_and_manuscript_location_history_follows_each_pane() {
    let root = tempfile::tempdir().unwrap();
    let app =
        WriterApp::create_project(root.path().join("History panes"), "History panes").unwrap();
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
    let first_bookmark = EditorBookmark {
        scene_id: SceneId(uuid::Uuid::new_v4()),
        offset: 14,
        quote: "first pane passage".into(),
    };
    let second_bookmark = EditorBookmark {
        scene_id: SceneId(uuid::Uuid::new_v4()),
        offset: 29,
        quote: "second pane passage".into(),
    };

    let first_view = state.pane_states.get_mut(first).unwrap();
    first_view.history = vec![Workspace::Outline, Workspace::Editor];
    first_view.history_index = 1;
    first_view.location_history = vec![first_bookmark.clone()];
    first_view.forward_location_history = vec![first_bookmark.clone()];
    let second_view = state.pane_states.get_mut(second).unwrap();
    second_view.history = vec![Workspace::Research, Workspace::Editor];
    second_view.history_index = 1;
    second_view.location_history = vec![second_bookmark.clone()];

    assert!(state.focus_manual_pane(first));
    assert_eq!(state.history, [Workspace::Outline, Workspace::Editor]);
    assert_eq!(state.history_index, 1);
    assert_eq!(state.location_history[0].quote, "first pane passage");
    assert_eq!(
        state.forward_location_history[0].quote,
        "first pane passage"
    );
    assert!(state.focus_manual_pane(second));
    assert_eq!(state.history, [Workspace::Research, Workspace::Editor]);
    assert_eq!(state.history_index, 1);
    assert_eq!(state.location_history[0].quote, "second pane passage");
    assert!(state.forward_location_history.is_empty());
}

#[test]
fn plotline_event_and_object_reference_buffers_restore_by_stable_identity() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("References"), "References").unwrap();
    let plotline = app.create_plotline("The hidden thread").unwrap();
    let event = app.add_event("The eclipse", "day 4").unwrap();
    let object = app
        .create_story_object("The brass key", "Opens the western archive.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    state
        .execute_legacy_palette_command(&format!("reference-plotline {plotline}"))
        .unwrap();
    state
        .execute_legacy_palette_command(&format!("reference-event {event}"))
        .unwrap();
    state
        .execute_legacy_palette_command(&format!("reference-object {object}"))
        .unwrap();
    assert_eq!(state.pane_states.additional().len(), 3);
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("The hidden thread")
    );
    assert!(state.pane_states.additional()[1].content.contains("day 4"));
    assert!(
        state.pane_states.additional()[2]
            .content
            .contains("western archive")
    );
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.additional().len(), 3);
    assert_eq!(
        reopened.pane_states.additional()[0].source_key,
        format!("plotline:{plotline}")
    );
    assert_eq!(
        reopened.pane_states.additional()[1].source_key,
        format!("event:{event}")
    );
    assert_eq!(
        reopened.pane_states.additional()[2].source_key,
        format!("object:{object}")
    );
}

#[test]
fn pane_identity_allocation_never_reuses_closed_pane_ids() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_states.panes[0].pane_id = 3;
    state.pane_states.focus(3).unwrap();
    state.pane_layout = None;
    state.pane_bounds = pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    };
    let mut retired = BTreeSet::new();
    for _ in 0..2 {
        state
            .split_focused_window(pane_layout::Orientation::Vertical)
            .unwrap();
        assert_eq!(
            state.pane_states.panes.len(),
            state
                .pane_states
                .panes
                .iter()
                .map(|pane| pane.pane_id)
                .collect::<BTreeSet<_>>()
                .len(),
            "a geometry identity collided with a restored pane identity"
        );
        let layout = state.pane_layout.as_ref().unwrap();
        for pane in state
            .pane_states
            .panes
            .iter()
            .filter(|pane| pane.pane_id != 3)
        {
            assert!(layout.panes().contains(&pane.pane_id));
        }
        state.focus_window_number(2).unwrap();
        let id = state.focused_pane_id();
        assert_ne!(id, 3);
        assert!(retired.insert(id), "a closed pane identity was reused");
        let buffer = state.focused_registered_pane().unwrap().source_key.clone();
        state.close_focused_window().unwrap();
        assert!(state.editor.get_buffer(&buffer).is_some());
        assert_eq!(state.focused_pane_id(), 3);
        assert_eq!(state.focused_scene_id(), Some(scene));
    }
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    reopened.pane_bounds = state.pane_bounds;
    reopened
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    reopened.focus_window_number(2).unwrap();
    assert!(!retired.contains(&reopened.focused_pane_id()));
    assert_ne!(reopened.focused_pane_id(), 3);
}

#[test]
fn character_profile_opens_shared_custom_metadata_editor() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Character Metadata UI");
    let mut app = WriterApp::create_project(project.clone(), "Character Metadata UI").unwrap();
    let character = app.create_character("Mara").unwrap();
    let definition = story_core::CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "company".into(),
        field_type: story_core::FieldType::Enum,
        required: false,
        default_value: None,
        enum_values: vec!["House Vale".into(), "House Orin".into()],
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&definition, &[story_core::CustomFieldOwnerKind::Character])
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .switch_view_in_focused_window(Workspace::Characters)
        .unwrap();
    state.refresh().unwrap();
    let selected =
        character_workspace_row_for_id(&state, state.focused_registered_pane().unwrap(), character)
            .unwrap();
    let pane = state.focused_registered_pane_mut().unwrap();
    pane.selected = selected;
    pane.outline_detail_focused = true;
    pane.outline_detail_field = 4;
    state.selected = selected;
    assert_eq!(
        state.selected_custom_metadata_owner(),
        Some(story_core::CustomFieldOwner::Character(character))
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.help_panel.as_ref().unwrap().title, "Custom Metadata");
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| line == "company: (not set)")
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| line == "Age / age range: (not set)")
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .iter()
            .any(|line| line == "Pronouns: (not set)")
    );
    let company_index = state
        .help_panel
        .as_ref()
        .unwrap()
        .lines
        .iter()
        .position(|line| line == "company: (not set)")
        .unwrap();
    for _ in 0..company_index {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose Custom Metadata Value"
    );
    assert_eq!(
        state.help_panel.as_ref().unwrap().lines,
        vec!["House Vale", "House Orin", "Clear value"]
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let detail = character_workspace_detail(&state, state.selected);
    assert!(
        detail.contains("company=House Orin"),
        "custom dossier values should be visible in the editable field row: {detail}"
    );
    assert!(detail.contains("Gender: —"), "{detail}");
    assert!(detail.contains("company=House Orin"), "{detail}");
    let focused_detail = character_workspace_detail_for_pane(
        &state,
        state.focused_registered_pane().unwrap(),
        state.selected,
        true,
        2,
        true,
    );
    let gender_line = focused_detail
        .lines()
        .position(|line| line.starts_with("› Gender: —"))
        .expect("Gender should be a selected profile row");
    assert!(
        gender_line < 8,
        "Gender should be visible near the top of the profile"
    );
    assert_eq!(
        character_profile_scroll_offset(&focused_detail, 2, 8, 45),
        0,
        "a visible Gender row should not need scrolling"
    );
    assert!(focused_detail.lines().any(|line| line == "› Gender: —"));
    state
        .focused_registered_pane_mut()
        .unwrap()
        .outline_detail_field = 2;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.character_choice_picker.as_ref().unwrap().field,
        CharacterChoiceField::Gender
    );
    assert_eq!(
        state
            .character_choice_picker
            .as_ref()
            .unwrap()
            .choices
            .iter()
            .map(|(label, _)| label.as_str())
            .collect::<Vec<_>>(),
        vec!["Male", "Female", "Other", "Clear value"]
    );
    // The optional field starts blank. Assign and clear it through the
    // same keyboard choice dialogue used by an author.
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let assigned_gender = character_workspace_detail(&state, state.selected);
    assert!(
        assigned_gender.contains("Gender: Female"),
        "keyboard assignment did not render Female: {assigned_gender}"
    );
    let values = state
        .app
        .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character))
        .unwrap();
    let company = values
        .into_iter()
        .find(|(definition, _)| definition.name == "company")
        .map(|(_, value)| value);
    assert_eq!(
        company,
        Some(Some(story_core::FieldValue::Enum("House Orin".into())))
    );
    state
        .focused_registered_pane_mut()
        .unwrap()
        .outline_detail_field = 2;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.character_choice_picker.as_ref().unwrap().selected,
        1,
        "the current Female value should be selected when editing again"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(character_workspace_detail(&state, state.selected).contains("Gender: —"));
    let gender_value = state
        .app
        .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character))
        .unwrap()
        .into_iter()
        .find(|(definition, _)| definition.name == "Gender")
        .and_then(|(_, value)| value);
    assert_eq!(
        gender_value, None,
        "Clear value persists an actually blank field"
    );
}

#[test]
fn character_profile_scroll_keeps_wrapped_selected_metadata_visible() {
    let detail = concat!(
        "Full name: Neris Vale\n",
        "Preferred name: Neris Vale\n",
        "Gender: Female\n",
        "Role: Supporting\n",
        "Custom metadata: Gender=Female · company=House Orin\n",
    );
    let visible_lines = 6;
    let width = 20;
    let lines = detail.lines().collect::<Vec<_>>();
    let preceding_rows = lines[..4]
        .iter()
        .map(|line| UnicodeWidthStr::width(*line).max(1).div_ceil(width))
        .sum::<usize>();
    let selected_rows = UnicodeWidthStr::width(lines[4]).max(1).div_ceil(width);

    let offset = usize::from(character_profile_scroll_offset(
        detail,
        CHARACTER_PROFILE_CUSTOM_METADATA_FIELD,
        visible_lines,
        width as u16,
    ));

    assert!(offset <= preceding_rows);
    assert!(preceding_rows + selected_rows <= offset + visible_lines);
}

#[test]
fn character_cast_supports_role_custom_category_and_alias_search_groups() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Character Cast Groups");
    let mut app = WriterApp::create_project(project.clone(), "Character Cast Groups").unwrap();
    let mara = app.create_character("Mara Vale").unwrap();
    let eli = app.create_character("Eli Orin").unwrap();
    let noa = app.create_character("Noa").unwrap();
    app.set_character_field(mara, "role", "major").unwrap();
    app.set_character_field(eli, "role", "supporting").unwrap();
    app.add_character_alias(mara, "The Cartographer").unwrap();
    let field = story_core::CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "House".into(),
        field_type: story_core::FieldType::Enum,
        required: false,
        default_value: None,
        enum_values: vec!["Vale".into(), "Orin".into()],
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&field, &[story_core::CustomFieldOwnerKind::Character])
        .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(mara),
        field.id,
        &story_core::FieldValue::Enum("Vale".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(eli),
        field.id,
        &story_core::FieldValue::Enum("Orin".into()),
    )
    .unwrap();
    let company = story_core::CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "Company".into(),
        field_type: story_core::FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&company, &[story_core::CustomFieldOwnerKind::Character])
        .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(mara),
        company.id,
        &story_core::FieldValue::Text("Vale Shipping".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(eli),
        company.id,
        &story_core::FieldValue::Text("Harbor Office".into()),
    )
    .unwrap();
    assert_eq!(app.search_character_ids("shipping").unwrap(), vec![mara]);
    assert_eq!(
        app.search_character_ids("cartographer").unwrap(),
        vec![mara]
    );

    let mut state = AppState::new(app, default_bindings());
    state
        .switch_view_in_focused_window(Workspace::Characters)
        .unwrap();
    let character_pane = state.focused_registered_pane().unwrap();
    assert_eq!(character_pane.source_key, "workspace:characters");
    assert!(is_character_workspace_pane(character_pane));
    let mut legacy_case = character_pane.clone();
    legacy_case.source_key = "workspace:Characters".into();
    assert!(is_character_workspace_pane(&legacy_case));
    state
        .execute_legacy_palette_command("character-group-flat")
        .unwrap();
    let mara_flat_index =
        character_workspace_row_for_id(&state, state.focused_registered_pane().unwrap(), mara)
            .unwrap();
    state.selected = mara_flat_index;
    state.focused_registered_pane_mut().unwrap().selected = mara_flat_index;
    state
        .execute_legacy_palette_command("character-group-role")
        .unwrap();
    let pane = state.focused_registered_pane().unwrap();
    assert_eq!(
        character_workspace_selected_id(&state, pane, pane.selected),
        Some(mara),
        "changing grouping keeps the selected Character identity"
    );
    let role_rows =
        character_workspace_rows_for_pane(&state, state.focused_registered_pane().unwrap());
    assert!(
        role_rows[0].text.starts_with("▾ Major (1)"),
        "{role_rows:?}"
    );
    assert!(
        role_rows
            .iter()
            .any(|row| row.text.starts_with("▾ Supporting (2)")),
        "{role_rows:?}"
    );

    state.selected = 0;
    state.focused_registered_pane_mut().unwrap().selected = 0;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(character_workspace_rows(&state)[0].starts_with("▸ Major (1)"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(character_workspace_rows(&state)[0].starts_with("▾ Major (1)"));

    assert!(CHARACTER_MENU_COMMANDS.contains(&"character.group-custom"));
    state
        .execute_legacy_palette_command("character-group-custom")
        .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Group Characters By"
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .contains(&"Company".into())
    );
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .lines
            .contains(&"House".into())
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.focused_registered_pane().unwrap().character_group_by,
        format!("field:{}", company.id)
    );
    let rows = character_workspace_rows_for_pane(&state, state.focused_registered_pane().unwrap());
    assert!(
        rows.iter()
            .any(|row| row.text.starts_with("▾ Vale Shipping (1)"))
    );
    assert!(
        rows.iter()
            .any(|row| row.text.starts_with("▾ Harbor Office (1)"))
    );
    assert!(
        rows.iter()
            .any(|row| row.text.starts_with("▾ Unassigned (1)"))
    );

    state
        .execute_legacy_palette_command("character-group-custom")
        .unwrap();
    for _ in 0..3 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.focused_registered_pane().unwrap().character_group_by,
        format!("field:{}", field.id)
    );
    let rows = character_workspace_rows_for_pane(&state, state.focused_registered_pane().unwrap());
    assert!(rows.iter().any(|row| row.text.starts_with("▾ Vale (1)")));
    assert!(rows.iter().any(|row| row.text.starts_with("▾ Orin (1)")));
    assert!(
        rows.iter()
            .any(|row| row.text.starts_with("▾ Unassigned (1)"))
    );

    let selected =
        character_workspace_row_for_id(&state, state.focused_registered_pane().unwrap(), mara)
            .unwrap();
    state.selected = selected;
    state.focused_registered_pane_mut().unwrap().selected = selected;
    assert_eq!(
        character_workspace_selected_id(&state, state.focused_registered_pane().unwrap(), selected),
        Some(mara),
        "pre-refresh selected={selected} rows={:?}",
        character_workspace_rows_for_pane(&state, state.focused_registered_pane().unwrap())
    );
    assert_eq!(
        state.focused_registered_pane().unwrap().workspace,
        Workspace::Characters
    );
    state
        .app
        .set_custom_field_for_owner(
            story_core::CustomFieldOwner::Character(mara),
            field.id,
            &story_core::FieldValue::Enum("Orin".into()),
        )
        .unwrap();
    state.refresh().unwrap();
    state.restore_character_selection(mara);
    let pane = state.focused_registered_pane().unwrap();
    assert_eq!(
        character_workspace_selected_id(&state, pane, pane.selected),
        Some(mara),
        "selected={} rows={:?}",
        pane.selected,
        character_workspace_rows_for_pane(&state, pane)
    );

    state
        .execute_legacy_palette_command("character-search")
        .unwrap();
    state.prompt = "cartographer".into();
    state.command().unwrap();
    let rows = character_workspace_rows_for_pane(&state, state.focused_registered_pane().unwrap());
    assert_eq!(
        rows.iter()
            .filter_map(|row| row.character)
            .collect::<Vec<_>>(),
        vec![mara]
    );
    assert_eq!(state.app.list_characters().unwrap().len(), 3);
    assert_eq!(state.app.get_character(noa).unwrap().role, "supporting");
    state
        .execute_legacy_palette_command("character-clear-search")
        .unwrap();
    let pane = state.focused_registered_pane().unwrap();
    assert_eq!(
        character_workspace_selected_id(&state, pane, pane.selected),
        Some(mara),
        "clearing a cast search restores its pre-search selection"
    );

    {
        let pane = state.focused_registered_pane_mut().unwrap();
        pane.character_collapsed_groups.insert("Orin".into());
        pane.character_search_query = "cartographer".into();
    }
    state.save_session().unwrap();
    {
        let pane = state.focused_registered_pane_mut().unwrap();
        pane.character_group_by = "role".into();
        pane.character_collapsed_groups.clear();
        pane.character_search_query.clear();
    }
    state.restore_session().unwrap();
    let pane = state.focused_registered_pane().unwrap();
    assert_eq!(pane.character_group_by, format!("field:{}", field.id));
    assert!(pane.character_collapsed_groups.contains("Orin"));
    assert_eq!(pane.character_search_query, "cartographer");
}

#[test]
fn tags_find_character_alias_and_return_to_previous_editor_position() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "At the Gate", 0).unwrap();
    let character = app.create_character("Mara Vale").unwrap();
    app.add_character_alias(character, "The Cartographer")
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Mara waits at the old gate.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    state.cursor = (0, 7);
    state.mode = Some(':');
    state.prompt = "tags Cartographer".into();
    state.command().unwrap();
    assert_eq!(state.search_hits.len(), 1);
    assert_eq!(state.search_hits[0].entity_kind, "character");
    assert_eq!(state.search_hits[0].entity_id, character.to_string());

    state.open_selected().unwrap();
    assert_eq!(state.workspace, Workspace::StoryBible);
    assert_eq!(state.location_history.len(), 1);
    state.mode = Some(':');
    state.prompt = "return-position".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.cursor, (0, 7));
    assert!(state.location_history.is_empty());
}

#[test]
fn plugin_plotline_read_is_grant_scoped_and_contains_no_manuscript_buffer() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let plotline = app.create_plotline("The Crown").unwrap();
    let plugin_root = project.join(".writers-ide/plugins/example-plotlines");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.plotlines"
name = "Example Plotlines"
version = "1.0.0"
api_version = 1
runtime = "executable"
entrypoint = "unused"

[[commands]]
id = "list-plotlines"
label = "List Plotlines"
contexts = ["project"]
requires = ["plotline.read"]

[[permissions]]
capability = "plotline.read"
scope = "current_project"
reason = "Resolve the selected Character's primary plotline"
"#,
    )
    .unwrap();
    fs::write(plugin_root.join("unused"), b"synthetic test executable").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.plugin_host = Some(
        PluginHost::open(
            vec![plugin_root.parent().unwrap().to_path_buf()],
            root.path().join("plugin-state.toml"),
            root.path().join("plugin-data"),
        )
        .unwrap(),
    );
    let grant = PermissionRequest {
        capability: "plotline.read".into(),
        scope: "current_project".into(),
        reason: "Resolve the selected Character's primary plotline".into(),
    };
    state
        .plugin_host
        .as_mut()
        .unwrap()
        .review_permissions("example.plotlines", &[grant].into_iter().collect(), false)
        .unwrap();
    let request = PendingPluginInvocation {
        plugin_id: "example.plotlines".into(),
        command_id: "list-plotlines".into(),
        context_name: "project".into(),
        command_label: "List Plotlines".into(),
        parameters: serde_json::Value::Object(serde_json::Map::new()),
        requires: vec!["plotline.read".into()],
        terminal_access: false,
    };

    let prepared = prepare_external_plugin_invocation(&mut state, request).unwrap();
    let context = &prepared.invocation.context;
    let expected_project_id = state.app.get_project().unwrap().id.to_string();
    assert_eq!(
        context.project_id.as_deref(),
        Some(expected_project_id.as_str())
    );
    assert!(context.project_revision.is_some());
    assert!(context.buffer_id.is_none());
    assert!(context.document_revision.is_none());
    assert!(!context.values.contains_key("selected_text"));
    assert_eq!(
        context.values["plotlines"]["plotlines"][0]["id"],
        plotline.to_string()
    );
    assert_eq!(
        context.values["plotlines"]["plotlines"][0]["name"],
        "The Crown"
    );
    assert_eq!(
        context.values["plotlines"]["plotlines"][0]["scene_count"],
        0
    );
}

#[test]
fn editor_accepts_shifted_characters_and_moves_between_lines() {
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
        editor: DocumentBuffers::from(vec![String::new(), "next".into()]),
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
    state.cursor = (0, 0);
    state.scroll = 0;
    state.editor_selection = None;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.editor[0], "A");
    state.cursor = (0, 1);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.cursor, (1, 0));
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.cursor, (0, 1));
}

#[test]
fn special_character_picker_searches_codepoints_inserts_undoably_and_remembers_recent() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "Hello world")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    state.open_menu_category(2);
    let selected = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "edit.insert-special-character")
        .expect("Insert menu should expose the character picker");
    state.menu.as_mut().unwrap().selected = selected;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.special_character_picker.is_some());

    for character in "U+2014".chars() {
        state.handle_special_character_picker_key(KeyEvent::new(
            KeyCode::Char(character),
            KeyModifiers::NONE,
        ));
    }
    assert_eq!(
        state.special_character_choices(&state.special_character_picker.as_ref().unwrap().query)[0]
            .character,
        '—',
        "U+2014 should resolve as an explicit Unicode code point"
    );
    state.handle_special_character_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(state.special_character_picker.is_none());
    assert_eq!(state.editor.join("\n"), "—Hello world");
    assert_eq!(
        state
            .editor_preferences
            .recent_special_characters
            .first()
            .map(String::as_str),
        Some("—")
    );
    assert_eq!(
        load_editor_preferences(state.app.project_root())
            .unwrap()
            .recent_special_characters
            .first()
            .map(String::as_str),
        Some("—")
    );
    let invalid_preferences = EditorPreferences {
        recent_special_characters: vec!["two".into()],
        ..EditorPreferences::default()
    };
    assert!(validate_editor_preferences(&invalid_preferences).is_err());

    state.undo_edit();
    assert_eq!(state.editor.join("\n"), "Hello world");
    let original_hash = state.app.load_scene_text(scene).unwrap().1;
    state
        .app
        .save_scene_text(scene, Some(&original_hash), "…Hello world")
        .unwrap();
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "…Hello world");

    let mut reopened_state = AppState::new(reopened, default_bindings());
    reopened_state.open_scene(scene).unwrap();
    reopened_state.open_special_character_picker();
    assert_eq!(
        reopened_state.special_character_choices("")[0].character,
        '—'
    );
    reopened_state
        .special_character_picker
        .as_mut()
        .unwrap()
        .query = "ellipsis".into();
    assert_eq!(
        reopened_state.special_character_choices("ellipsis").len(),
        1
    );
    assert_eq!(
        reopened_state.special_character_choices("ellipsis")[0].character,
        '…'
    );
    reopened_state
        .special_character_picker
        .as_mut()
        .unwrap()
        .query = "U+D800".into();
    assert!(
        reopened_state
            .special_character_choices("U+D800")
            .is_empty()
    );
    reopened_state
        .handle_special_character_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    assert!(reopened_state.special_character_picker.is_some());
    assert!(reopened_state.message.contains("No matching character"));
    reopened_state
        .handle_special_character_picker_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(reopened_state.special_character_picker.is_none());
    assert_eq!(reopened_state.editor.join("\n"), "…Hello world");
}

#[test]
fn reading_entity_link_can_navigate_to_story_character() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let character = app.create_character("Mara").unwrap();
    let source = dir.path().join("reference.txt");
    fs::write(
        &source,
        "Mara is the protagonist.\nA second reference passage.",
    )
    .unwrap();
    let imported = story_reading::import_reference(&source).unwrap();
    let reading = app
        .import_reading_document(&imported, "reference.txt")
        .unwrap();
    let passage_offset = imported.extracted_text.find("second reference").unwrap() as u64;
    app.create_reading_annotation(
        reading,
        &story_core::ReadingAnnotationDraft {
            kind: "highlight".into(),
            start_byte: passage_offset,
            end_byte: passage_offset + "second reference".len() as u64,
            quote: "second reference".into(),
            body: String::new(),
            prefix_context: "A ".into(),
            suffix_context: " passage.".into(),
        },
    )
    .unwrap();
    app.create_reading_bookmark(reading, "Second passage", passage_offset)
        .unwrap();
    app.link_reading_entity(
        reading,
        None,
        story_core::EntityRef::Character(character),
        "mentions",
    )
    .unwrap();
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
        window_prefix_active: false,
        window_layout_picker: None,
        pane_states: PaneStates::for_workspace(Workspace::Reading),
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
    state.reading_document = Some(reading);
    state.set_reading_text(imported.extracted_text.clone());
    state.mode = Some(':');
    state.prompt = "reading-links".into();
    state.command().unwrap();
    assert!(state.message.contains(&character.to_string()));
    state.mode = Some(':');
    state.prompt = "reading-follow 0".into();
    state.command().unwrap();
    assert_eq!(state.workspace, Workspace::StoryBible);
    assert_eq!(state.selected, 0);
    state.mode = Some(':');
    state.prompt = "annotations".into();
    state.command().unwrap();
    assert!(state.message.contains("0: highlight"));
    state.mode = Some(':');
    state.prompt = "annotation-jump 0".into();
    state.command().unwrap();
    assert_eq!(state.reading_offset, passage_offset);
    assert_eq!(state.scroll, 1);
    let rendered = reading_text_display(
        &state.reading_text(),
        &state.app.list_reading_annotations(reading).unwrap(),
    );
    assert!(
        rendered
            .lines
            .iter()
            .flat_map(|line| &line.spans)
            .any(|span| {
                span.content == "second reference" && span.style.bg == Some(Color::Yellow)
            })
    );
    state.mode = Some(':');
    state.prompt = "bookmarks".into();
    state.command().unwrap();
    assert!(state.message.contains("0: Second passage"));
    state.mode = Some(':');
    state.prompt = "bookmark-jump 0".into();
    state.command().unwrap();
    assert_eq!(state.reading_offset, passage_offset);
    assert_eq!(state.workspace, Workspace::Reading);
}
