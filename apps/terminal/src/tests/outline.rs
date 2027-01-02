use super::*;

#[test]
fn named_outliner_views_roundtrip_custom_column_and_sort_field_ids() {
    let directory = tempfile::tempdir().unwrap();
    let field = story_core::FieldId::new();
    let view = NamedOutlinerView {
        name: "Planning".into(),
        columns: vec![
            OutlinerColumn::Inclusion,
            OutlinerColumn::CustomMetadataField(field),
        ],
        widths: vec![(OutlinerColumn::CustomMetadataField(field), 32)],
        sort: ScenePresentationSort::CustomMetadata(field),
        filter: None,
    };
    let path = directory.path().join("outliner-views.json");
    fs::write(
        &path,
        serde_json::to_vec(&NamedOutlinerViewsFile {
            version: 1,
            views: vec![view],
        })
        .unwrap(),
    )
    .unwrap();

    let restored = read_named_outliner_views(&path).unwrap();
    assert_eq!(restored.views.len(), 1);
    assert_eq!(
        restored.views[0].columns,
        vec![
            OutlinerColumn::Inclusion,
            OutlinerColumn::CustomMetadataField(field),
        ]
    );
    assert_eq!(
        restored.views[0].widths,
        vec![(OutlinerColumn::CustomMetadataField(field), 32)]
    );
    assert_eq!(
        restored.views[0].sort,
        ScenePresentationSort::CustomMetadata(field)
    );
}

#[test]
fn fiction_nonfiction_and_custom_books_share_the_same_default_outline() {
    for book_type in [
        story_core::BookType::Fiction,
        story_core::BookType::Nonfiction,
        story_core::BookType::Custom,
    ] {
        assert_eq!(default_authoring_workspace(book_type), Workspace::Outline);
    }
}

#[test]
fn outline_shortcuts_and_structural_menu_follow_the_approved_context_bindings() {
    let root = tempfile::tempdir().unwrap();
    let mut state = AppState::new(
        WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap(),
        default_bindings(),
    );
    state.workspace = Workspace::Outline;
    for (id, expected) in [
        ("scene.create", "Insert"),
        ("structure.chapter", "Alt+Insert"),
        ("structure.section", "Alt+Shift+Insert"),
        ("outline.move-up", "Shift+Up"),
        ("outline.move-down", "Shift+Down"),
        ("outline.promote", "Shift+Left"),
        ("outline.demote", "Shift+Right"),
        ("document.delete-selected", "Delete"),
        ("document.rename-heading", "Ctrl+R"),
    ] {
        let command = command_by_id(id).unwrap();
        assert!(effective_command_shortcuts(&state, command).contains(&expected.to_owned()));
    }
    for superseded in ["Shift+Insert", "Ctrl+Shift+Insert"] {
        let event = parse_shortcut(superseded).unwrap();
        assert_ne!(
            command_for_effective_shortcut(&state, event).map(|command| command.id),
            Some("structure.chapter")
        );
        assert_ne!(
            command_for_effective_shortcut(&state, event).map(|command| command.id),
            Some("structure.section")
        );
    }
    assert_eq!(
        menu_category(&command_by_id("structure.chapter").unwrap()),
        "Outline"
    );
    assert_eq!(
        menu_category(&command_by_id("scene.create").unwrap()),
        "Outline"
    );
    state.open_menu_category(OUTLINE_MENU_INDEX);
    let entries = state.menu_commands();
    let ids = entries.iter().map(|entry| entry.id).collect::<Vec<_>>();
    assert!(ids.contains(&"structure.chapter"));
    assert!(ids.contains(&"outline.move-up"));
    assert!(!ids.contains(&"scene.subchapter"));
    assert!(!ids.contains(&"scene.move-earlier"));

    // Scene Cards is the other presentation of the same Outline. Its
    // shortcut hints and central dispatcher must expose the same chapter
    // and section insertion bindings there as well.
    state.menu_state.close();
    state.workspace = Workspace::Cards;
    for (id, expected) in [
        ("structure.chapter", "Alt+Insert"),
        ("structure.section", "Alt+Shift+Insert"),
    ] {
        let command = command_by_id(id).unwrap();
        assert!(effective_command_shortcuts(&state, command).contains(&expected.to_owned()));
        assert_eq!(
            command_for_effective_shortcut(&state, parse_shortcut(expected).unwrap())
                .map(|command| command.id),
            Some(id),
        );
    }
}

#[test]
fn structural_synopsis_detail_preserves_paragraph_boundaries() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    app.update_structural_node_synopsis(
        chapter,
        "A lantern appears at the headland.\n\nThe keeper recognizes its signal.",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();

    let mut pane = state.pane_states.panes()[0].clone();
    pane.workspace = Workspace::Outline;
    pane.selected = state.selected;
    pane.outline_detail_field = 3; // Custom metadata follows all synopsis paragraphs.

    let detail = selected_outline_detail(&state);
    assert_eq!(outline_detail_rendered_field(&state, &pane, &detail), 6);
    assert!(
        detail.contains(
            "Synopsis:\nA lantern appears at the headland.\n\nThe keeper recognizes its signal."
        ),
        "{detail}"
    );
    assert!(!detail.contains("headland. The keeper"), "{detail}");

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
    assert!(
        rendered.contains("A lantern appears at the headland."),
        "{rendered}"
    );
    assert!(
        rendered.contains("The keeper recognizes its signal."),
        "{rendered}"
    );
    assert!(!rendered.contains("headland. ↵"), "{rendered}");
}

#[test]
fn outline_space_toggles_prose_document_inclusion_without_removing_its_text() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter One prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "The author keeps this draft.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    let chapter_row = outline_rows(&state)
        .iter()
        .find(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .cloned()
        .unwrap();
    state.select_outline_item(chapter_row);

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();

    assert!(!state.app.content_unit_is_included(prose).unwrap());
    assert!(
        state
            .app
            .load_content_unit_text(prose)
            .unwrap()
            .0
            .contains("keeps this draft")
    );
    assert!(state.message.contains("prose and metadata are retained"));
    assert!(
        workspace_items(&state)
            .iter()
            .any(|row| row.contains("[own prose excluded]")),
        "the owning Chapter reports its excluded prose without a duplicate prose row"
    );
}

#[test]
fn outline_edit_menu_renames_section_and_chapter_headings_without_changing_structure() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Old Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();

    let outline = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Outline")
        .unwrap();
    state.open_menu_category(outline);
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
    assert_eq!(state.mode, Some('J'));
    assert_eq!(state.prompt, "Old Chapter");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
    )
    .unwrap();
    for character in "The Turning Point".chars() {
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
    let nodes = state.app.list_structural_nodes().unwrap();
    assert_eq!(
        nodes.iter().find(|node| node.id == chapter).unwrap().title,
        "The Turning Point"
    );
    assert_eq!(
        nodes.iter().find(|node| node.id == section).unwrap().title,
        "Part One"
    );
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );
    assert!(
        matches!(outline_rows(&state).get(state.selected), Some(OutlineRow::Chapter { id, .. }) if *id == chapter)
    );

    state
        .dispatch_registered_command_id("document.rename-heading")
        .unwrap();
    assert_eq!(state.prompt, "The Turning Point");
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .title,
        "The Turning Point"
    );
}

#[test]
fn generic_rename_action_also_renames_a_selected_cards_chapter_heading() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Old Chapter", 0).unwrap();
    app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Cards;
    state.selected_card_chapter = Some((chapter, true));

    let rename = command_by_id("document.rename-heading").unwrap();
    assert_eq!(state.command_disabled_reason(rename), None);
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
    assert_eq!(state.mode, Some('J'));
    assert_eq!(state.prompt, "Old Chapter");
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL),
    )
    .unwrap();
    for character in "New Chapter Name".chars() {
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
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .title,
        "New Chapter Name"
    );
    assert_eq!(state.selected_card_chapter, Some((chapter, true)));
    assert_eq!(state.workspace, Workspace::Cards);
}

#[test]
fn generic_delete_action_routes_a_selected_cards_chapter_to_recoverable_removal() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter To Remove", 0).unwrap();
    let scene = app.create_scene(chapter, "Retained Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Cards;
    state.selected_card_chapter = Some((chapter, true));

    let delete = command_by_id("document.delete-selected").unwrap();
    assert_eq!(state.command_disabled_reason(delete), None);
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

    assert_eq!(state.workspace, Workspace::Outline);
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == chapter
    ));
    assert_eq!(
        state
            .pending_structural_node_removal
            .as_ref()
            .map(|dialog| dialog.id),
        Some(chapter)
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapter)
    );
    assert!(state.app.get_scene(scene).is_ok());
}

#[test]
fn scene_cards_shift_left_and_right_promote_and_demote_the_selected_chapter() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(None, "Opening", 1).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Cards;
    state.selected_card_chapter = Some((chapter, true));

    assert_eq!(
        state.command_disabled_reason(command_by_id("outline.demote").unwrap()),
        None
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .parent_id,
        Some(section)
    );
    assert_eq!(state.selected_card_chapter, Some((chapter, true)));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Left, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .parent_id,
        None
    );
    assert_eq!(state.selected_card_chapter, Some((chapter, true)));
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );
}

#[test]
fn direct_chapter_prose_uses_the_shared_editor_and_journaled_save() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        root.path().join("Book"),
        "Book",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Chapter 1", 0).unwrap();
    let unit = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .collapsed_outline_nodes
        .clear();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.open_selected().unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    for ch in "Argument with evidence.".chars() {
        state.insert(ch);
    }
    assert!(state.editor.dirty);
    state.save().unwrap();
    assert!(!state.editor.dirty);
    assert_eq!(
        state.app.load_content_unit_text(unit).unwrap().0,
        "Argument with evidence."
    );
    state.save_session().unwrap();
    drop(state);
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    let mut reopened_state = AppState::new(reopened, default_bindings());
    reopened_state.restore_session().unwrap();
    assert_eq!(reopened_state.focused_content_unit_id(), Some(unit));
    assert_eq!(
        reopened_state.app.load_content_unit_text(unit).unwrap().0,
        "Argument with evidence."
    );
    assert!(reopened_state.app.list_scenes(false).unwrap().is_empty());
}

#[test]
fn outline_move_to_reparents_a_chapter_branch_and_preserves_its_scene_content() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let nested_section = app.create_section("Part One A", 2).unwrap();
    app.move_structural_node(nested_section, Some(first_section), 0)
        .unwrap();
    let chapter = app
        .create_chapter(Some(nested_section), "Chapter One", 0)
        .unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The train arrived in the rain.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    let first_section_destinations = state
        .author_structural_move_destinations(first_section)
        .unwrap();
    assert_eq!(
        first_section_destinations
            .iter()
            .map(|(_, label)| label.as_str())
            .collect::<Vec<_>>(),
        ["Book root", "Section: Part Two"],
        "a section cannot be moved into itself or its descendant branch"
    );
    let destination_section = state.app.create_section("Chapter Destination", 2).unwrap();
    state
        .app
        .move_structural_node(destination_section, Some(second_section), 0)
        .unwrap();
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();

    let chapter_destinations = state.author_structural_move_destinations(chapter).unwrap();
    assert!(
        chapter_destinations.iter().any(|(parent, label)| {
            *parent == OutlineDestination::Structural(destination_section)
                && label == "Section: Chapter Destination"
        }),
        "Move To must offer valid Section destinations, including those beneath collapsed branches"
    );
    state
        .pane_states
        .get_mut(state.focused_pane_id())
        .unwrap()
        .collapsed_outline_nodes
        .insert(second_section);

    state.dispatch_registered_command_id("scene.move").unwrap();
    assert_eq!(state.mode, Some('M'));
    assert_eq!(state.outline_movement.structural_target(), Some(chapter));
    // The valid destination list includes Sections in preorder, including
    // Chapter Destination beneath Part Two.
    for _ in 0..4 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        !state
            .pane_states
            .get(state.focused_pane_id())
            .unwrap()
            .collapsed_outline_nodes
            .contains(&second_section)
    );

    let moved_chapter = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(moved_chapter.parent_id, Some(destination_section));
    assert_eq!(state.outline_movement.structural_target(), None);
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(
        matches!(outline_rows(&state).get(state.selected), Some(OutlineRow::Chapter { id, .. }) if *id == chapter)
    );
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "The train arrived in the rain."
    );

    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    assert_eq!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .parent_id,
        Some(destination_section)
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The train arrived in the rain."
    );
    let root_move_project = root.path().join("Root move");
    let mut root_move_app = WriterApp::create_project(&root_move_project, "Root move").unwrap();
    let root_move_section = root_move_app.create_section("Part", 0).unwrap();
    let root_chapter = root_move_app
        .create_chapter(Some(root_move_section), "Chapter", 0)
        .unwrap();
    let root_scene = root_move_app
        .create_scene(root_chapter, "Scene", 0)
        .unwrap();
    let (_, root_scene_hash) = root_move_app.load_scene_text(root_scene).unwrap();
    root_move_app
        .save_scene_text(root_scene, Some(&root_scene_hash), "Root move prose")
        .unwrap();
    let mut root_move_state = AppState::new(root_move_app, default_bindings());
    root_move_state.workspace = Workspace::Outline;
    root_move_state.refresh().unwrap();
    root_move_state.selected = outline_rows(&root_move_state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == root_chapter))
        .unwrap();
    root_move_state
        .dispatch_registered_command_id("scene.move")
        .unwrap();
    assert!(root_move_state.message.contains("Book root"));
    handle(
        &mut root_move_state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        root_move_state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == root_chapter)
            .unwrap()
            .parent_id,
        None
    );
    assert!(matches!(
        outline_rows(&root_move_state).get(root_move_state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == root_chapter
    ));
    assert_eq!(
        root_move_state.app.load_scene_text(root_scene).unwrap().0,
        "Root move prose"
    );

    let mut cards_state = AppState::new(reopened, default_bindings());
    cards_state.switch(Workspace::Cards);
    cards_state.selected_card_chapter = Some((chapter, true));
    cards_state
        .dispatch_registered_command_id("scene.move")
        .unwrap();
    assert_eq!(
        cards_state.outline_movement.structural_target(),
        Some(chapter)
    );
    handle(
        &mut cards_state,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(cards_state.outline_movement.structural_target(), None);
    assert_eq!(
        cards_state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == chapter)
            .unwrap()
            .parent_id,
        Some(destination_section),
        "cancelling Move To must leave the chapter hierarchy unchanged"
    );
}

#[test]
fn outline_enter_opens_heading_prose_or_first_descendant_instead_of_collapsing() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        root.path().join("Book"),
        "Book",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let section = app.create_section("Part I", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter 10", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter 10 prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let section_body = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part I prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    state.open_selected().unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_content_unit_id(), Some(section_body));

    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.open_selected().unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_content_unit_id(), Some(body));
    state.switch(Workspace::Outline);
    assert!(
        matches!(outline_rows(&state).get(state.selected), Some(OutlineRow::Chapter { id, .. }) if *id == chapter)
    );
}

#[test]
fn outline_conversion_dialog_converts_compatible_node_and_preserves_identity() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let section_body = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part One prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let (_, body_hash) = app.load_content_unit_text(section_body).unwrap();
    app.save_content_unit_text(
        section_body,
        Some(&body_hash),
        "The same prose document follows the heading conversion.\n",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .collapsed_outline_nodes
        .clear();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();

    state.open_menu_category(OUTLINE_MENU_INDEX);
    let convert = state
        .menu_visible_entries()
        .iter()
        .position(|spec| spec.id == "document.convert-heading")
        .expect("conversion is available from the Edit menu");
    state.menu_state.set_selected(convert);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.structural_conversion.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let node = state.app.list_structural_nodes().unwrap().remove(0);
    assert_eq!(node.id, section);
    assert_eq!(node.kind, "chapter");
    assert_eq!(node.title, "Part One");
    assert_eq!(
        state.app.get_content_unit(section_body).unwrap().kind,
        story_core::ContentUnitKind::ChapterBody
    );
    assert_eq!(
        state.app.load_content_unit_text(section_body).unwrap().0,
        "The same prose document follows the heading conversion.\n"
    );
    assert!(state.structural_conversion.is_none());
    assert!(state.message.contains("identity and position preserved"));
}

#[test]
fn scene_cards_can_change_a_selected_chapter_type_and_keep_the_same_outline_item() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter Alpha", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Cards;
    state.selected_card_chapter = Some((chapter, true));

    let command = command_by_id("document.convert-heading").unwrap();
    assert_eq!(state.command_disabled_reason(command), None);
    state
        .dispatch_registered_command_id("document.convert-heading")
        .unwrap();
    assert!(state.structural_conversion.is_some());
    assert!(
        state
            .structural_conversion
            .as_ref()
            .unwrap()
            .title
            .contains("Chapter Alpha")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let node = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(node.kind, "section");
    assert_eq!(node.title, "Chapter Alpha");
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Section { id, .. }) if *id == chapter
    ));
    assert!(state.message.contains("identity and position preserved"));
}

#[test]
fn outline_change_type_converts_scene_and_chapter_in_place_with_prose_intact() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let scene = app.create_scene(section, "Opening", 0).unwrap();
    let source = "A scene converted through the author-facing command.\n";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    app.set_scene_included(scene, false).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .collapsed_outline_nodes
        .clear();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Scene(id) if *id == scene))
        .unwrap();

    state
        .dispatch_registered_command_id("document.convert-heading")
        .unwrap();
    let dialog = state.structural_conversion.as_ref().unwrap();
    assert_eq!(dialog.current, ConvertibleOutlineKind::Scene);
    assert_eq!(
        dialog.choices,
        vec![
            ConvertibleOutlineKind::Section,
            ConvertibleOutlineKind::Chapter
        ]
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let node = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id.to_string() == scene.to_string())
        .unwrap();
    assert_eq!(node.kind, "chapter");
    let body = state
        .app
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.parent_id == Some(node.id))
        .unwrap();
    assert_eq!(state.app.load_content_unit_text(body.id).unwrap().0, source);
    assert!(!state.app.content_unit_is_included(body.id).unwrap());

    state
        .dispatch_registered_command_id("document.convert-heading")
        .unwrap();
    assert_eq!(
        state.structural_conversion.as_ref().unwrap().choices,
        vec![
            ConvertibleOutlineKind::Section,
            ConvertibleOutlineKind::Scene
        ]
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .all(|node| node.id != story_core::NodeId(scene.0))
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, source);
    assert!(!state.app.scene_is_included(scene).unwrap());
    assert!(
        state
            .app
            .list_scenes(false)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == scene)
    );
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Scene(id)) if *id == scene
    ));
    drop(state);
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, source);
    assert!(!reopened.scene_is_included(scene).unwrap());
    assert!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == scene)
    );
}

#[test]
fn outline_change_type_converts_leaf_section_to_scene_without_losing_its_prose() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Preface", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Preface prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let hash = app.load_content_unit_text(body).unwrap().1;
    app.save_content_unit_text(body, Some(&hash), "A short preface.\n")
        .unwrap();
    app.set_content_unit_included(body, false).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .collapsed_outline_nodes
        .clear();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();

    state
        .dispatch_registered_command_id("document.convert-heading")
        .unwrap();
    assert_eq!(
        state.structural_conversion.as_ref().unwrap().choices,
        vec![
            ConvertibleOutlineKind::Chapter,
            ConvertibleOutlineKind::Scene
        ]
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let scene = story_core::SceneId(section.0);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "A short preface.\n"
    );
    assert!(!state.app.scene_is_included(scene).unwrap());
    assert!(
        state
            .app
            .list_scenes(false)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == scene)
    );
    drop(state);
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "A short preface.\n"
    );
    assert!(!reopened.scene_is_included(scene).unwrap());
}

#[test]
fn outline_change_type_rejects_scene_conversion_that_would_discard_children() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Parent Scene", 0).unwrap();
    let child = app
        .create_scene_under_scene(scene, "Child Scene", 0)
        .unwrap();

    let error = app.convert_structural_node_to_scene(chapter).unwrap_err();
    assert!(error.to_string().contains("child outline items"));
    let node = app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(node.kind, "chapter");
    assert_eq!(app.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert_eq!(app.get_scene(child).unwrap().parent_scene_id, Some(scene));
}

#[test]
fn unplaced_scene_conversion_places_the_same_identity_at_the_book_root() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let scene = app.create_unplaced_scene("Unplaced Draft").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Draft content.\n")
        .unwrap();
    app.convert_scene_to_structural_node(scene, story_core::NodeKind::Section)
        .unwrap();
    let node = app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == story_core::NodeId(scene.0))
        .unwrap();
    assert_eq!(node.kind, "section");
    assert_eq!(node.parent_id, None);
    let body = app
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.parent_id == Some(node.id))
        .unwrap();
    assert_eq!(
        app.load_content_unit_text(body.id).unwrap().0,
        "Draft content.\n"
    );
}

#[test]
fn outline_conversion_preserves_nested_sections_when_parent_becomes_chapter() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let child = app.create_section("Nested", 1).unwrap();
    app.move_structural_node(child, Some(section), 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();

    state
        .dispatch_registered_command_id("document.convert-heading")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let nodes = state.app.list_structural_nodes().unwrap();
    assert_eq!(
        nodes.iter().find(|node| node.id == section).unwrap().kind,
        "chapter"
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(section)
    );
    assert!(state.structural_conversion.is_none());
    assert!(state.message.contains("converted") || state.message.contains("Chapter"));
}

#[test]
fn outline_bulk_insert_creates_sequential_chapters_and_rejects_invalid_count() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    state
        .dispatch_registered_command_id("document.insert-multiple")
        .unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let visible = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(visible.contains("Insert Multiple Outline Items"));
    assert!(visible.contains("Quantity: 5"));
    assert!(visible.contains("Name pattern: Chapter {n}"));
    assert!(visible.contains("Enter inserts"));
    let dialog = state.bulk_node_insert.as_mut().unwrap();
    dialog.count = "3".into();
    dialog.first_number = "4".into();
    dialog.pattern = "Chapter {n}".into();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let chapters = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_id == Some(section))
        .collect::<Vec<_>>();
    assert_eq!(chapters.len(), 3);
    assert_eq!(
        chapters
            .iter()
            .map(|node| node.title.as_str())
            .collect::<Vec<_>>(),
        ["Chapter 4", "Chapter 5", "Chapter 6"]
    );
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == chapters[0].id
    ));

    state.open_bulk_node_insert().unwrap();
    state.bulk_node_insert.as_mut().unwrap().count = "101".into();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.bulk_node_insert.is_some());
    assert_eq!(
        state.app.list_structural_nodes().unwrap().len(),
        4,
        "invalid quantities must not partially insert items"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapters[0].id))
        .unwrap();
    state.open_bulk_node_insert().unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    let dialog = state.bulk_node_insert.as_mut().unwrap();
    assert_eq!(dialog.kind, BulkItemKind::Section);
    dialog.count = "2".into();
    dialog.first_number = "7".into();
    dialog.pattern = "Interlude {n}".into();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let nested_sections = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_id == Some(section) && node.kind == "section")
        .collect::<Vec<_>>();
    assert_eq!(
        nested_sections
            .iter()
            .map(|node| node.title.as_str())
            .collect::<Vec<_>>(),
        ["Interlude 7", "Interlude 8"]
    );
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapters[0].id))
        .unwrap();
    state.open_bulk_node_insert().unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    let dialog = state.bulk_node_insert.as_mut().unwrap();
    assert_eq!(dialog.kind, BulkItemKind::Scene);
    dialog.count = "2".into();
    dialog.first_number = "10".into();
    dialog.pattern = "Scene {n}".into();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let scenes = state
        .app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .filter(|scene| scene.chapter_id == Some(chapters[0].id))
        .collect::<Vec<_>>();
    assert_eq!(
        scenes
            .iter()
            .map(|scene| scene.scene.title.as_str())
            .collect::<Vec<_>>(),
        ["Scene 10", "Scene 11"]
    );
}

#[test]
fn outline_enter_on_empty_heading_shows_its_empty_manuscript_context() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let empty = app.create_chapter(None, "Empty Chapter", 0).unwrap();
    let previous_chapter = app.create_chapter(None, "Previous", 1).unwrap();
    let previous_scene = app
        .create_scene(previous_chapter, "Previously open", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(previous_scene).unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == empty))
        .unwrap();

    state.open_selected().unwrap();

    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.focused_scene_id(), None);
    let prose = state
        .focused_content_unit_id()
        .expect("empty chapter has an editable prose document");
    assert_eq!(state.editor, [""]);
    let body = state.app.get_content_unit(prose).unwrap();
    assert_eq!(body.parent_id, Some(empty));
    assert_eq!(body.kind, story_core::ContentUnitKind::ChapterBody);
    state
        .editor
        .replace_active(vec!["Direct prose begins here.".into()]);
    state.editor.dirty = true;
    state.save().unwrap();
    assert_eq!(state.app.load_scene_text(previous_scene).unwrap().0, "");
    assert_eq!(
        state.app.load_content_unit_text(prose).unwrap().0,
        "Direct prose begins here."
    );
}

#[test]
fn outline_enter_on_section_without_prose_opens_first_nested_scene_and_restores_selection() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part I", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter 1", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.collapsed_outline_nodes.insert(section);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();

    state.open_selected().unwrap();

    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(
        state.focused_scene_id(),
        Some(scene),
        "workspace={:?}, focused={}, source={:?}, layout={:?}, message={}",
        state.workspace,
        state.focused_pane_id(),
        state.pane_buffer_identity(state.focused_pane_id()),
        state.pane_layout,
        state.message
    );
    assert!(!state.collapsed_outline_nodes.contains(&section));
    state.switch(Workspace::Outline);
    assert_eq!(
        outline_rows(&state).get(state.selected),
        Some(&OutlineRow::Scene(scene))
    );
}

#[test]
fn outline_space_reversibly_toggles_scene_compile_inclusion() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.select_outline_item(OutlineRow::Scene(scene));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!state.app.scene_is_included(scene).unwrap());
    assert!(state.message.contains("to Excluded"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.app.scene_is_included(scene).unwrap());
    assert!(state.message.contains("to Included"));
}

#[test]
fn outline_indents_parentage_and_ctrl_space_selects_sections_and_chapters_per_pane() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    app.create_scene(chapter, "Chapter Scene", 0).unwrap();
    app.create_scenes_batch_at_outline_parent(
        Some((story_storage::OutlineParent::Structural(section), 1)),
        &["Part Scene".into()],
    )
    .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    let peer_pane_id = state.pane_states.allocate_id().unwrap();
    state.pane_states.push(PaneState::new(peer_pane_id));
    let rows = outline_rows(&state);
    let section_row = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    let chapter_row = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.selected = section_row;
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .selected = section_row;

    let rows = outline_workspace_items(&state);
    assert!(
        rows.iter().any(|row| row.starts_with("  [ ] ▾ Part One")),
        "{rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.starts_with("    [ ] ▾ Chapter One")),
        "{rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.starts_with("        [ ] Chapter Scene")),
        "{rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.starts_with("      [ ] Part Scene")),
        "{rows:?}"
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .selected_structural_nodes
            .contains(&section)
    );
    assert!(
        state
            .pane_states
            .get(peer_pane_id)
            .unwrap()
            .selected_structural_nodes
            .is_empty()
    );
    let rows = outline_workspace_items(&state);
    assert!(
        rows.iter().any(|row| row.starts_with("  [x] ▾ Part One")),
        "{rows:?}"
    );

    state.selected = chapter_row;
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .selected = chapter_row;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL),
    )
    .unwrap();
    let selected = &state
        .focused_registered_pane()
        .unwrap()
        .selected_structural_nodes;
    assert!(selected.contains(&section));
    assert!(selected.contains(&chapter));
}

#[test]
fn nonfiction_outline_shows_sections_and_writes_selected_chapters_without_scene_ids() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        root.path().join("Book"),
        "Book",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Research", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;

    let rows = outline_rows(&state);
    assert!(matches!(rows.first(), Some(OutlineRow::Book(_))));
    assert!(
        rows.iter()
            .any(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
    );
    let chapter_row = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    assert!(
        workspace_items(&state)
            .iter()
            .any(|row| row.contains("Part One") && row.ends_with("[0 / —]"))
    );

    state.selected = chapter_row;
    state
        .dispatch_registered_command_id("document.write-selected-chapter")
        .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    let unit = state.focused_content_unit_id().unwrap();
    for ch in "Evidence belongs in the chapter.".chars() {
        state.insert(ch);
    }
    state.save().unwrap();
    assert_eq!(
        state.app.load_content_unit_text(unit).unwrap().0,
        "Evidence belongs in the chapter."
    );
    assert!(
        outline_workspace_items(&state)
            .iter()
            .any(|row| row.contains("Part One") && row.ends_with("[5 / —]"))
    );
    assert!(state.app.list_scenes(false).unwrap().is_empty());

    let compile = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false);
    assert!(compile.is_ok(), "chapter-based compile failed: {compile:?}");
    assert!(
        String::from_utf8(compile.unwrap().bytes)
            .unwrap()
            .contains("Evidence belongs in the chapter.")
    );
}

#[test]
fn selected_section_creates_nested_chapter_without_uuid_prompt() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        root.path().join("Book"),
        "Book",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();

    state
        .dispatch_registered_command_id("scene.subchapter")
        .unwrap();
    assert_eq!(state.mode, Some('h'));
    assert!(state.prompt.is_empty());
    assert!(state.message.contains("selected location"));
    state.prompt = "Background".into();
    state.command().unwrap();

    let chapter = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Background")
        .unwrap();
    assert_eq!(chapter.parent_id, Some(section));
    assert!(outline_rows(&state).iter().any(|row| matches!(
        row,
        OutlineRow::Chapter { id, .. } if *id == chapter.id
    )));
    assert!(state.app.list_scenes(false).unwrap().is_empty());
}

#[test]
fn legacy_chapter_command_creates_directly_under_book_root() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.select_outline_item(
        outline_rows(&state)
            .into_iter()
            .find(|row| matches!(row, OutlineRow::Book(_)))
            .expect("new project exposes its Book root in Outline"),
    );

    state
        .dispatch_registered_command_id("scene.subchapter")
        .unwrap();
    assert!(state.message.contains("New Chapter at selected location"));
    state.prompt = "Opening Chapter".into();
    state.command().unwrap();

    let chapter = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Opening Chapter")
        .expect("Chapter was created");
    assert_eq!(chapter.kind, "chapter");
    assert_eq!(chapter.parent_id, None);
    assert_eq!(chapter.position, 0);
}

#[test]
fn selected_chapter_creates_sibling_chapter_without_uuid_prompt() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        root.path().join("Book"),
        "Book",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let parent = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let stale_cards_selection = app
        .create_chapter(Some(section), "Cards Selection", 1)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.selected_card_chapter = Some((stale_cards_selection, true));
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == parent))
        .unwrap();

    state
        .dispatch_registered_command_id("scene.subchapter")
        .unwrap();
    assert_eq!(state.mode, Some('h'));
    state.prompt = "Nested Chapter".into();
    state.command().unwrap();

    let child = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Nested Chapter")
        .unwrap();
    assert_eq!(child.parent_id, Some(section));
    assert_eq!(child.position, 1);
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .find(|node| node.id == stale_cards_selection)
            .unwrap()
            .position,
        2,
        "insertion must retain valid contiguous positions"
    );
    assert!(
        outline_rows(&state)
            .iter()
            .any(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == child.id))
    );
}

#[test]
fn selected_scene_creates_chapter_beneath_scene() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.select_outline_item(OutlineRow::Scene(scene));

    state
        .dispatch_registered_command_id("scene.subchapter")
        .unwrap();
    state.prompt = "Chapter Two".into();
    state.command().unwrap();

    let created = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Chapter Two")
        .unwrap();
    assert_eq!(created.parent_id, None);
    assert_eq!(created.parent_scene_id, Some(scene));
    assert_eq!(created.position, 0);
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );
    let mixed = state
        .mixed_outline_siblings_at(OutlineDestination::Scene(scene))
        .unwrap();
    assert_eq!(mixed[0].1, MixedOutlineSibling::Structural(created.id));
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter),
        "a child Chapter does not reparent its Scene"
    );
}

#[test]
fn section_creation_from_chapter_or_scene_uses_the_selected_scene_parent() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let part = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(part), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();

    state.create_section_at_selection("After Chapter").unwrap();
    let after_chapter = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "After Chapter")
        .unwrap();
    assert_eq!(after_chapter.parent_id, Some(part));
    assert_eq!(after_chapter.position, 1);

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();
    state.create_section_at_selection("After Scene").unwrap();
    let after_scene = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "After Scene")
        .unwrap();
    assert_eq!(after_scene.parent_id, None);
    assert_eq!(after_scene.parent_scene_id, Some(scene));
    assert_eq!(after_scene.position, 0);
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter),
        "creating a Section from a Scene must leave that Scene beneath its Chapter"
    );
    let mixed = state
        .mixed_outline_siblings_at(OutlineDestination::Scene(scene))
        .unwrap();
    assert_eq!(mixed.len(), 1);
    assert_eq!(mixed[0].1, MixedOutlineSibling::Structural(after_scene.id));
}

#[test]
fn chapter_creation_appends_after_mixed_section_children() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let first_chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let titles = vec!["Section Interlude".to_owned()];
    let inserted_scene = app
        .create_scenes_batch_at_outline_parent(
            Some((story_storage::OutlineParent::Structural(section), 1)),
            &titles,
        )
        .unwrap()[0];
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    let section_row = outline_rows(&state)
        .iter()
        .find(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .cloned()
        .unwrap();
    state.select_outline_item(section_row);

    state
        .create_empty_chapter_at_selection("Chapter Two")
        .unwrap();

    let nodes = state.app.list_structural_nodes().unwrap();
    let second_chapter = nodes
        .iter()
        .find(|node| node.kind == "chapter" && node.title == "Chapter Two")
        .unwrap();
    assert_eq!(second_chapter.parent_id, Some(section));
    assert_eq!(second_chapter.position, 2);
    let scene = state.app.get_scene(inserted_scene).unwrap();
    assert_eq!(scene.chapter_id, Some(section));
    assert_eq!(scene.position, Some(1));
    let mixed = state
        .mixed_outline_siblings_at(OutlineDestination::Structural(section))
        .unwrap();
    assert_eq!(mixed[0].1, MixedOutlineSibling::Structural(first_chapter));
    assert_eq!(mixed[1].1, MixedOutlineSibling::Scene(inserted_scene));
    assert_eq!(
        mixed[2].1,
        MixedOutlineSibling::Structural(second_chapter.id)
    );
}

#[test]
fn nonfiction_outline_reorders_chapters_through_visible_outline_menu_actions() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        root.path().join("Book"),
        "Book",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let first = app.create_chapter(Some(section), "First", 0).unwrap();
    let second = app.create_chapter(Some(section), "Second", 1).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "First prose",
            Some(first),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "Prose follows the chapter.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    let rows = outline_rows(&state);
    state.selected = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == first))
        .unwrap();

    let outline_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Outline")
        .unwrap();
    state.menu_state.set(MenuState {
        top: outline_menu,
        selected: 0,
    });
    let visible = state
        .menu_visible_entries()
        .into_iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(visible.contains(&"outline.move-up"));
    assert!(visible.contains(&"outline.move-down"));
    state.menu_state.set_selected(
        visible
            .iter()
            .position(|command| *command == "outline.move-down")
            .unwrap(),
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let mut siblings = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_id == Some(section) && node.kind == "chapter")
        .collect::<Vec<_>>();
    siblings.sort_by_key(|node| node.position);
    assert_eq!(
        siblings.iter().map(|node| node.id).collect::<Vec<_>>(),
        [second, first]
    );
    assert_eq!(
        state.app.load_content_unit_text(prose).unwrap().0,
        "Prose follows the chapter."
    );
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 0);
    assert!(
        state
            .command_disabled_reason(command_by_id("outline.move-down").unwrap())
            .is_some()
    );

    state.save_session().unwrap();
    drop(state);
    let reopened = WriterApp::open_project(root.path().join("Book")).unwrap();
    let mut siblings = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_id == Some(section) && node.kind == "chapter")
        .collect::<Vec<_>>();
    siblings.sort_by_key(|node| node.position);
    assert_eq!(
        siblings.iter().map(|node| node.id).collect::<Vec<_>>(),
        [second, first]
    );
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Prose follows the chapter."
    );
}

#[test]
fn scrivener_destination_validation_rejects_source_subtree_and_collisions() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("Protected.scriv");
    fs::create_dir_all(source.join("Files/Data")).unwrap();
    fs::write(
            source.join("Protected.scrivx"),
            r#"<ScrivenerProject Version="3.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Manuscript</Title><Children/></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    assert!(validate_scrivener_destination(&inventory, &source.join("Files"), "Imported").is_err());
    assert!(validate_scrivener_destination(&inventory, root.path(), "").is_err());
    fs::create_dir(root.path().join("Collision")).unwrap();
    assert!(validate_scrivener_destination(&inventory, root.path(), "Collision").is_err());
    story_import::ScrivenerImportPlan::proposed(&inventory)
        .validate_for_import(&inventory)
        .unwrap();
}

#[test]
fn outline_insert_key_dispatches_in_nonprimary_pane() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 0,
        width: 140,
        height: 35,
    });
    state
        .switch_view_in_focused_window(Workspace::Editor)
        .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    state.focus_window_number(2).unwrap();
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    for (modifiers, expected) in [
        (KeyModifiers::NONE, 'N'),
        (KeyModifiers::ALT, 'H'),
        (KeyModifiers::ALT | KeyModifiers::SHIFT, 'P'),
    ] {
        handle(&mut state, KeyEvent::new(KeyCode::Insert, modifiers)).unwrap();
        assert_eq!(
            state.mode,
            Some(expected),
            "modifiers {modifiers:?}, message: {}",
            state.message
        );
        handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    }
    assert!(parse_shortcut("Insert").is_err());
    state.command_bindings.push((
        KeyEvent::new(KeyCode::Insert, KeyModifiers::SHIFT),
        "menu.main".into(),
    ));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Insert, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert!(state.menu_state.is_open());
    assert_eq!(state.mode, None);
}

#[test]
fn scene_cards_insert_key_creates_sixty_titleable_scenes_without_menu_navigation() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Cards);

    for index in 1..=60 {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Insert, KeyModifiers::NONE),
        )
        .unwrap();
        assert_eq!(state.mode, Some('N'));
        for character in format!("Scene {index:02}").chars() {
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
        assert_eq!(state.workspace, Workspace::Cards);
    }

    let scenes = state.app.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 60);
    assert_eq!(
        scenes
            .iter()
            .map(|scene| scene.scene.id)
            .collect::<BTreeSet<_>>()
            .len(),
        60
    );
    assert!(scenes.iter().any(|scene| scene.scene.title == "Scene 60"));
}

#[test]
fn scene_cards_arrow_moves_cross_chapter_and_chapter_assignment_is_a_chooser() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "First", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Second", 1).unwrap();
    let moving = app.create_scene(first_chapter, "Moving scene", 0).unwrap();
    let neighbor = app
        .create_scene(second_chapter, "Neighbor scene", 0)
        .unwrap();
    let (_, hash) = app.load_scene_text(moving).unwrap();
    app.save_scene_text(moving, Some(&hash), "This prose stays with the scene.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Cards);
    state.refresh().unwrap();
    state.selected = scene_card_ids(&state)
        .iter()
        .position(|id| *id == moving)
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(moving).unwrap().chapter_id,
        Some(second_chapter)
    );
    assert_eq!(selected_scene_for_workspace(&state), Some(moving));
    assert_eq!(
        state.app.load_scene_text(moving).unwrap().0,
        "This prose stays with the scene."
    );
    assert_eq!(
        state.app.get_scene(neighbor).unwrap().chapter_id,
        Some(second_chapter)
    );

    state.dispatch_registered_command_id("scene.move").unwrap();
    assert_eq!(state.mode, Some('M'));
    assert!(state.prompt.contains("choose"));
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(moving).unwrap().chapter_id,
        Some(first_chapter)
    );
    assert_eq!(selected_scene_for_workspace(&state), Some(moving));
    assert_eq!(
        state.app.load_scene_text(moving).unwrap().0,
        "This prose stays with the scene."
    );
    assert!(workspace_action_hint(&state).contains("←→ move"));
    assert!(workspace_action_hint(&state).contains("Tab columns"));
}

#[test]
fn outline_scene_move_expands_destination_and_keeps_moved_scene_selected() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let first_chapter = app
        .create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let second_chapter = app
        .create_chapter(Some(second_section), "Chapter Two", 0)
        .unwrap();
    let moving = app.create_scene(first_chapter, "Moving scene", 0).unwrap();
    let destination_scene = app
        .create_scene(second_chapter, "Existing destination scene", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    let pane_id = state.pane_states.focused_id();
    let pane = state.pane_states.get_mut(pane_id).unwrap();
    pane.collapsed_outline_nodes.insert(second_section);
    pane.collapsed_outline_nodes.insert(second_chapter);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(moving))
        .unwrap();
    state.move_scene_card(1).unwrap();

    let pane = state.pane_states.get(pane_id).unwrap();
    assert!(!pane.collapsed_outline_nodes.contains(&second_section));
    assert!(pane.collapsed_outline_nodes.contains(&second_chapter));
    assert_eq!(
        state.app.get_scene(moving).unwrap().chapter_id,
        Some(second_section)
    );
    assert_eq!(
        state.app.get_scene(destination_scene).unwrap().chapter_id,
        Some(second_chapter)
    );
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Scene(id)) if *id == moving
    ));
}

#[test]
fn outline_chapter_earlier_later_crosses_section_boundaries_and_reverses() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    app.create_chapter(Some(first_section), "Chapter Twelve", 0)
        .unwrap();
    let moving = app
        .create_chapter(Some(first_section), "Chapter Thirteen", 1)
        .unwrap();
    let destination = app
        .create_chapter(Some(second_section), "Chapter Fourteen", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == moving))
        .unwrap();

    state.move_selected_outline_item(true).unwrap();
    let moved = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == moving)
        .unwrap();
    assert_eq!(moved.parent_id, Some(second_section));
    let moved_row = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == moving))
        .unwrap();
    let destination_row = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == destination))
        .unwrap();
    assert!(moved_row < destination_row);

    state.move_selected_outline_item(false).unwrap();
    let moved_back = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == moving)
        .unwrap();
    assert_eq!(moved_back.parent_id, Some(first_section));
    let rows = outline_rows(&state);
    let chapter_twelve = rows
        .iter()
        .position(
            |row| matches!(row, OutlineRow::Chapter { title, .. } if title == "Chapter Twelve"),
        )
        .unwrap();
    let chapter_thirteen = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == moving))
        .unwrap();
    assert!(chapter_twelve < chapter_thirteen);
}

#[test]
fn outline_reordering_allows_sections_under_chapters_per_the_approved_matrix() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let moving = app
        .create_structural_node(
            Some(first_section),
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let chapter_parent = app.create_chapter(None, "Chapter", 1).unwrap();
    let section_parent = app.create_section("Part Two", 2).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == moving))
        .unwrap();

    let destinations = state.author_structural_move_destinations(moving).unwrap();
    assert!(destinations.iter().any(|(destination, _)| {
        *destination == OutlineDestination::Structural(chapter_parent)
    }));
    assert!(destinations.iter().any(|(destination, _)| {
        *destination == OutlineDestination::Structural(section_parent)
    }));

    let destination = state.outline_move_destination(true).unwrap();
    assert_eq!(destination.0, moving);
    assert_eq!(destination.1, Some(chapter_parent));

    state.move_selected_outline_item(true).unwrap();
    let moved = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == moving)
        .unwrap();
    assert_eq!(moved.parent_id, Some(chapter_parent));
}

#[test]
fn outline_and_card_presentation_share_selection_order_and_scene_actions() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let first = app.create_chapter(None, "First chapter", 0).unwrap();
    let second = app.create_chapter(None, "Second chapter", 1).unwrap();
    let opening = app.create_scene(first, "The arrival", 0).unwrap();
    let turning = app.create_scene(second, "A difficult choice", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == second))
        .unwrap();
    let focused_pane_id = state.pane_states.focused_id();
    state.pane_states.get_mut(focused_pane_id).unwrap().selected = state.selected;
    assert!(
        matches!(outline_rows(&state).get(state.selected), Some(OutlineRow::Chapter { id, .. }) if *id == second)
    );

    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    assert_eq!(state.selected_card_chapter, Some((second, true)));
    assert_eq!(selected_scene_for_workspace(&state), None);
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == second
    ));
    assert_eq!(
        state.pane_states.get(focused_pane_id).unwrap().selected,
        state.selected
    );

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(turning))
        .unwrap();
    state.pane_states.get_mut(focused_pane_id).unwrap().selected = state.selected;
    state.dispatch_registered_command_id("view.cards").unwrap();
    assert_eq!(state.workspace, Workspace::Cards);
    assert_eq!(
        selected_scene_for_workspace(&state),
        Some(turning),
        "workspace={:?}, selected={}, row={:?}, pane={:?}",
        state.workspace,
        state.selected,
        outline_rows(&state).get(state.selected),
        state.focused_registered_pane()
    );
    state.dispatch_registered_command_id("view.cards").unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(
        selected_scene_for_workspace(&state),
        Some(turning),
        "workspace={:?}, selected={}, row={:?}, pane={:?}",
        state.workspace,
        state.selected,
        outline_rows(&state).get(state.selected),
        state.focused_registered_pane()
    );

    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    // `workspace` resolves through AppState's focused-pane view state;
    // there is no independent legacy workspace mirror to make stale.
    state.dispatch_registered_command_id("view.cards").unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(
        state.focused_registered_pane().unwrap().workspace,
        Workspace::Outline
    );
    assert_eq!(
        selected_scene_for_workspace(&state),
        Some(turning),
        "returning from Scene Cards must retain the selected manuscript item"
    );

    state.open_menu_category(OUTLINE_MENU_INDEX);
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(state.menu_visible_entries().iter().any(|command| {
        command.id == "scene.toggle-inclusion" && state.command_disabled_reason(*command).is_none()
    }));
    state
        .dispatch_registered_command_id("scene.toggle-inclusion")
        .unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(selected_scene_for_workspace(&state), Some(turning));
    assert!(!state.app.scene_is_included(turning).unwrap());
    assert_eq!(
        state.app.get_scene(opening).unwrap().chapter_id,
        Some(first)
    );
}

#[test]
fn scene_cards_order_unplaced_scenes_switch_collections_and_move_chapter_blocks() {
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "First", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Second", 1).unwrap();
    let unplaced_a = app.create_unplaced_scene("Unplaced A").unwrap();
    let unplaced_b = app.create_unplaced_scene("Unplaced B").unwrap();
    let placed = app.create_scene(first_chapter, "Placed", 0).unwrap();
    let held = app.create_scene(second_chapter, "Held aside", 0).unwrap();
    app.set_scene_included(held, false).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Cards);
    state.refresh().unwrap();
    state.selected = scene_card_ids(&state)
        .iter()
        .position(|id| *id == unplaced_a)
        .unwrap();

    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(selected_scene_for_workspace(&state), Some(unplaced_b));
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(selected_scene_for_workspace(&state), Some(held));
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert!(selected_scene_for_workspace(&state).is_some_and(|scene| scene != held));

    state.selected = scene_card_ids(&state)
        .iter()
        .position(|id| *id == unplaced_a)
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.list_scenes(false).unwrap()[0].scene.id,
        unplaced_b
    );
    assert_eq!(selected_scene_for_workspace(&state), Some(unplaced_a));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(unplaced_a).unwrap().chapter_id,
        Some(first_chapter)
    );
    assert_eq!(selected_scene_for_workspace(&state), Some(unplaced_a));
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.app.get_scene(unplaced_a).unwrap().chapter_id, None);

    state.selected_card_chapter = Some((first_chapter, true));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT),
    )
    .unwrap();
    let chapter_order = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.kind == "chapter")
        .map(|node| node.id)
        .collect::<Vec<_>>();
    assert_eq!(chapter_order, [second_chapter, first_chapter]);
    assert_eq!(state.selected_card_chapter, Some((first_chapter, true)));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Insert, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.mode, Some('H'));
    for character in "New boundary".chars() {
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
    let new_chapter = state.selected_card_chapter.unwrap().0;
    assert_eq!(
        state.app.get_scene(placed).unwrap().chapter_id,
        Some(first_chapter)
    );
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == new_chapter)
            .unwrap()
            .title,
        "New boundary"
    );
    assert_eq!(selected_scene_for_workspace(&state), None);
    drop(state);
    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(reopened.get_scene(unplaced_a).unwrap().chapter_id, None);
    assert_eq!(
        reopened.get_scene(placed).unwrap().chapter_id,
        Some(first_chapter)
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == new_chapter && node.title == "New boundary")
    );
    assert_eq!(reopened.list_scenes(false).unwrap()[0].scene.id, unplaced_b);
}

#[test]
fn restored_chapter_prose_preserves_trailing_blank_lines_when_edited() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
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
    app.save_content_unit_text(unit, Some(&hash), "text\n\n")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_content_unit(unit).unwrap();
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
    assert_eq!(
        reopened.load_content_unit_text(unit).unwrap().0,
        "new text\n\n"
    );
}

#[test]
fn unicode_inspection_scopes_respect_the_selected_outline_branch() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Unicode"), "Unicode").unwrap();
    let first_chapter = app.create_chapter(None, "First Chapter", 0).unwrap();
    let first_scene = app.create_scene(first_chapter, "First Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(first_scene).unwrap();
    app.save_scene_text(first_scene, Some(&hash), "Keep\u{200B}this finding.")
        .unwrap();
    let second_chapter = app.create_chapter(None, "Second Chapter", 1).unwrap();
    let second_scene = app.create_scene(second_chapter, "Second Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(second_scene).unwrap();
    app.save_scene_text(second_scene, Some(&hash), "Another\u{200B}finding.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == first_chapter))
        .unwrap();
    let branch = state
        .unicode_inspection_documents(UnicodeInspectionScope::SelectedBranch)
        .unwrap();
    assert_eq!(branch.len(), 1);
    assert_eq!(branch[0].title, "First Scene");
    assert_eq!(unicode_findings(&branch).len(), 1);

    let manuscript = state
        .unicode_inspection_documents(UnicodeInspectionScope::EntireManuscript)
        .unwrap();
    assert_eq!(manuscript.len(), 2);
    assert_eq!(unicode_findings(&manuscript).len(), 2);

    state.open_scene(first_scene).unwrap();
    let scene_buffer_id = format!("scene:{first_scene}");
    let scene_buffer = state.editor.get_buffer_mut(&scene_buffer_id).unwrap();
    scene_buffer.replace_lines(vec!["Unsaved\u{200B}focused prose.".into()]);
    scene_buffer.dirty = true;
    state
        .editor
        .seed_loaded_buffer("scratch-buffer:unicode-review", vec!["Unrelated".into()]);
    state.editor.activate("scratch-buffer:unicode-review");

    let current = state
        .unicode_inspection_documents(UnicodeInspectionScope::CurrentDocument)
        .unwrap();
    assert_eq!(current[0].source_text, "Unsaved\u{200B}focused prose.");
    let manuscript = state
        .unicode_inspection_documents(UnicodeInspectionScope::EntireManuscript)
        .unwrap();
    assert_eq!(
        manuscript
            .iter()
            .find(|document| document.scene_id == Some(first_scene))
            .unwrap()
            .source_text,
        "Unsaved\u{200B}focused prose."
    );
    assert_eq!(
        state
            .editor
            .get_buffer("scratch-buffer:unicode-review")
            .unwrap()
            .lines(),
        ["Unrelated"]
    );
}

#[test]
fn final_temporary_pane_becomes_default_outline_and_dirty_temporary_buffer_stays_open() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Default"), "Default").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_states.get_mut(1).unwrap().ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "review".into(),
        origin_pane_id: None,
    };

    state.retire_temporary_panes_except(None).unwrap();
    assert_eq!(state.pane_states.panes().len(), 1);
    assert_eq!(
        state.pane_states.get(1).unwrap().workspace,
        Workspace::Outline
    );
    assert_eq!(
        state.pane_states.get(1).unwrap().ownership,
        PaneOwnership::Author
    );

    state.pane_states.get_mut(1).unwrap().ownership = PaneOwnership::ApplicationTemporary {
        activity_id: "scratch-review".into(),
        origin_pane_id: None,
    };
    state.pane_states.get_mut(1).unwrap().source_key = "scratch-buffer:1".into();
    state.editor.activate("scratch-buffer:1");
    state.editor.replace_active(vec!["Unsaved notes".into()]);
    state.editor.dirty = true;
    state.retire_temporary_panes_except(None).unwrap();
    assert_eq!(
        state.pane_states.get(1).unwrap().source_key,
        "scratch-buffer:1"
    );
    assert_eq!(state.editor.join("\n"), "Unsaved notes");
    assert!(state.editor.dirty);
}

#[test]
fn global_save_shortcut_works_from_the_outline_and_focuses_the_save_action() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.project_session.set_temporary(true);
    assert_eq!(
        registered_global_command_for_key(
            &state,
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)
        )
        .map(|command| command.id),
        Some("file.save")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();
    let browser = state
        .file_browser
        .as_ref()
        .expect("Save opens its destination browser");
    assert_eq!(browser.purpose, FileBrowserPurpose::SaveProjectAs);
    assert_eq!(
        browser.focus, 2,
        "Enter should act on the advertised save control"
    );
}

#[test]
fn narrowed_outline_and_split_layout_restore_after_restart() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Session"), "Session").unwrap();
    let first = app.create_chapter(None, "First", 0).unwrap();
    let second = app.create_chapter(None, "Second", 1).unwrap();
    let first_scene = app.create_scene(first, "First scene", 0).unwrap();
    let second_scene = app.create_scene(second, "Second scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state
        .execute_legacy_palette_command(&format!("narrow {second}"))
        .unwrap();
    state.selected = 0;
    state.pane_layout_state.set_ratios(60, 40);
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(
        outline_rows(&reopened)
            .into_iter()
            .filter_map(|row| match row {
                OutlineRow::Scene(id) => Some(id),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [second_scene]
    );
    assert_eq!(
        reopened
            .scenes
            .iter()
            .map(|scene| scene.0)
            .collect::<Vec<_>>(),
        [first_scene, second_scene]
    );
    assert_eq!(reopened.pane_layout_state.ratios(), (60, 40));
}

#[test]
fn search_subset_does_not_hide_outline_items_or_persist_as_narrowing() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Search"), "Search").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let expected = (0..12)
        .map(|index| {
            app.create_scene(chapter, &format!("Scene {:02}", index + 1), index)
                .unwrap()
        })
        .collect::<Vec<_>>();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();

    state.mode = Some('/');
    state.prompt = "Scene 05".into();
    state.command().unwrap();
    assert_eq!(workspace_items(&state).len(), 1);
    assert_eq!(state.active_scene(), Some(expected[4]));
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    reopened.switch(Workspace::Outline);

    let outline_scenes = outline_rows(&reopened)
        .into_iter()
        .filter_map(|row| match row {
            OutlineRow::Scene(id) => Some(id),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(outline_scenes, expected);
    assert_eq!(reopened.active_scene(), Some(expected[4]));
    reopened.mode = Some('/');
    reopened.prompt = "nonexistentneedle".into();
    reopened.command().unwrap();
    assert!(workspace_items(&reopened).is_empty());
    reopened.open_selected().unwrap();
    assert_eq!(reopened.workspace, Workspace::Search);
    assert!(reopened.message.contains("no matching scenes"));
    reopened.mode = Some('/');
    reopened.prompt = "Scene".into();
    reopened.command().unwrap();
    let removed = reopened.active_scene().unwrap();
    reopened.selected = 1;
    let selected = reopened.active_scene().unwrap();
    reopened.app.archive_scene(removed).unwrap();
    reopened.refresh().unwrap();
    assert_eq!(reopened.active_scene(), Some(selected));
    assert_eq!(workspace_items(&reopened).len(), 11);
}

#[test]
fn outline_hoist_includes_descendant_chapters_and_restores_after_restart() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Hoist"), "Hoist").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let first_chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let second_chapter = app.create_chapter(Some(section), "Chapter Two", 1).unwrap();
    let other_chapter = app.create_chapter(None, "Outside", 1).unwrap();
    let first = app.create_scene(first_chapter, "First", 0).unwrap();
    let second = app.create_scene(second_chapter, "Second", 0).unwrap();
    let outside = app.create_scene(other_chapter, "Outside scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state
        .execute_legacy_palette_command(&format!("hoist {section}"))
        .unwrap();
    assert_eq!(
        outline_rows(&state)
            .into_iter()
            .filter_map(|row| match row {
                OutlineRow::Scene(id) => Some(id),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [first, second]
    );
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(
        outline_rows(&reopened)
            .into_iter()
            .filter_map(|row| match row {
                OutlineRow::Scene(id) => Some(id),
                _ => None,
            })
            .collect::<Vec<_>>(),
        [first, second]
    );
    assert_eq!(
        reopened
            .scenes
            .iter()
            .map(|scene| scene.0)
            .collect::<Vec<_>>(),
        [first, second, outside]
    );
    assert!(
        workspace_items(&reopened)
            .iter()
            .all(|row| !row.contains("Outside"))
    );
    let empty = reopened
        .app
        .create_chapter(None, "Empty chapter", 2)
        .unwrap();
    reopened.refresh().unwrap();
    reopened
        .execute_legacy_palette_command(&format!("hoist {empty}"))
        .unwrap();
    assert_eq!(workspace_items(&reopened).len(), 1);
    assert!(workspace_items(&reopened)[0].contains("Empty chapter"));
    reopened.save_session().unwrap();
    let mut legacy: serde_json::Value =
        serde_json::from_slice(&fs::read(reopened.session_path()).unwrap()).unwrap();
    legacy["narrowed_node"] = serde_json::json!(empty.to_string());
    for pane in legacy["pane_view_states"].as_array_mut().unwrap() {
        pane.as_object_mut().unwrap().remove("outline_root");
    }
    fs::write(
        reopened.session_path(),
        serde_json::to_vec_pretty(&legacy).unwrap(),
    )
    .unwrap();
    let mut migrated = AppState::new(
        WriterApp::open_project(reopened.app.project_root()).unwrap(),
        default_bindings(),
    );
    migrated.restore_session().unwrap();
    assert_eq!(workspace_items(&migrated).len(), 1);
    assert!(workspace_items(&migrated)[0].contains("Empty chapter"));
}

#[test]
fn outline_chapters_collapse_expand_and_restore_without_changing_scene_order() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Outline"), "Outline").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let first_chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let second_chapter = app.create_chapter(Some(section), "Chapter Two", 1).unwrap();
    let first = app.create_scene(first_chapter, "Opening", 0).unwrap();
    let second = app.create_scene(second_chapter, "Arrival", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    let initial = workspace_items(&state);
    assert_eq!(
        initial.len(),
        6,
        "the selectable Book root is part of the outline"
    );
    let selected_chapter = initial
        .iter()
        .position(|row| row.contains("Chapter One"))
        .unwrap();
    state.selected = selected_chapter;
    state
        .pane_states
        .get_mut(state.pane_states.focused_id())
        .unwrap()
        .selected = selected_chapter;
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    let collapsed = workspace_items(&state);
    assert_eq!(state.message, "Outline group collapsed");
    assert_eq!(collapsed.len(), 5);
    assert!(collapsed.iter().all(|row| !row.contains("Opening")));
    assert!(
        collapsed
            .iter()
            .any(|row| row.contains("Chapter One") && row.contains("▸"))
    );
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(workspace_items(&reopened), collapsed);
    assert_eq!(
        reopened
            .app
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|scene| scene.scene.id)
            .collect::<Vec<_>>(),
        [first, second]
    );
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(workspace_items(&reopened).len(), 6);
}

#[test]
fn book_root_collapse_is_pane_local_and_restored_with_its_outline() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline");
    let mut app = WriterApp::create_project(&project, "Outline").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    let expanded = workspace_items(&state);
    assert!(expanded.len() > 1);
    state.selected = 0;
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    assert_eq!(workspace_items(&state).len(), 1);
    assert!(workspace_items(&state)[0].contains("▸"));
    assert!(
        state
            .focused_registered_pane()
            .is_some_and(|pane| pane.outline_book_collapsed)
    );
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    reopened.switch(Workspace::Outline);
    assert_eq!(workspace_items(&reopened).len(), 1);
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(workspace_items(&reopened), expanded);
    assert!(outline_rows(&reopened).contains(&OutlineRow::Scene(scene)));
    let section_index = outline_rows(&reopened)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    reopened.selected = section_index;
    let focused = reopened.pane_states.focused_id();
    reopened.pane_states.get_mut(focused).unwrap().selected = section_index;
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::Left, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(
        !workspace_items(&reopened)
            .iter()
            .any(|row| row.contains("Chapter One") || row.contains("Opening")),
        "Sections and Parts must collapse their own descendants; message: {}; rows: {:?}",
        reopened.message,
        workspace_items(&reopened)
    );
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(workspace_items(&reopened), expanded);
}

#[test]
fn nested_scene_outline_is_visible_navigable_collapsible_and_persistent() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Nested Outline");
    let mut app = WriterApp::create_project(&project, "Nested Outline").unwrap();
    let root_scene = app.create_book_scene("Opening", 0).unwrap();
    let nested_scene = app
        .create_scene_under_scene(root_scene, "Subscene", 0)
        .unwrap();
    let section = app
        .create_structural_node_under_scene(
            root_scene,
            story_core::NodeKind::Section,
            "Nested Section",
            1,
        )
        .unwrap();
    let chapter = app
        .create_chapter(Some(section), "Nested Chapter", 0)
        .unwrap();
    let chapter_scene = app.create_scene(chapter, "Final Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();

    let initial = outline_rows(&state);
    let root_index = initial
        .iter()
        .position(|row| *row == OutlineRow::Scene(root_scene))
        .unwrap();
    assert!(initial.contains(&OutlineRow::Scene(nested_scene)));
    assert!(initial.contains(&OutlineRow::Section {
        id: section,
        title: "Nested Section".into(),
        collapsed: false,
    }));
    assert!(initial.contains(&OutlineRow::Chapter {
        id: chapter,
        title: "Nested Chapter".into(),
        scene_count: 1,
        collapsed: false,
    }));
    assert!(initial.contains(&OutlineRow::Scene(chapter_scene)));
    let rendered = workspace_items(&state);
    let root_line = &rendered[root_index];
    assert!(
        root_line.contains("▾"),
        "container Scene is visibly expandable: {root_line}"
    );

    state.selected = root_index;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        outline_rows(&state)[state.selected],
        OutlineRow::Scene(nested_scene)
    );
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        outline_rows(&state)[state.selected],
        OutlineRow::Scene(root_scene)
    );
    handle(&mut state, KeyEvent::new(KeyCode::Left, KeyModifiers::NONE)).unwrap();
    let collapsed_rows = outline_rows(&state);
    assert!(!collapsed_rows.contains(&OutlineRow::Scene(nested_scene)));
    assert!(!collapsed_rows.contains(&OutlineRow::Section {
        id: section,
        title: "Nested Section".into(),
        collapsed: false,
    }));
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    reopened.switch(Workspace::Outline);
    assert!(
        reopened
            .focused_registered_pane()
            .is_some_and(|pane| pane.collapsed_outline_scenes.contains(&root_scene))
    );
    assert!(!outline_rows(&reopened).contains(&OutlineRow::Scene(nested_scene)));
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(outline_rows(&reopened).contains(&OutlineRow::Scene(chapter_scene)));
}

#[test]
fn manuscript_counts_follow_live_revisions_and_project_save_without_structural_changes() {
    fn assert_counts(state: &AppState, scene: SceneId, expected: u32) {
        let rows = outline_workspace_items(state);
        assert!(
            rows.iter().any(
                |row| row.contains("Draft scene") && row.contains(&format!("[{expected} / —]"))
            ),
            "{rows:?}"
        );
        assert!(
            rows.iter()
                .any(|row| row.contains("Draft chapter")
                    && row.contains(&format!("[{expected} / —]"))),
            "{rows:?}"
        );
        assert!(
            rows.iter()
                .any(|row| row.contains("Draft section")
                    && row.contains(&format!("[{expected} / —]"))),
            "{rows:?}"
        );
        let cards = scene_card_rows(state, true);
        assert!(
            cards
                .iter()
                .any(|(id, _, text)| *id == Some(scene)
                    && text.contains(&format!("{expected} words"))),
            "{cards:?}"
        );
        let mut pane = state.focused_registered_pane().unwrap().clone();
        pane.selected = outline_rows_for_pane(state, &pane)
            .iter()
            .position(|row| *row == OutlineRow::Scene(scene))
            .unwrap();
        assert!(
            selected_outline_detail_for_pane(state, &pane)
                .contains(&format!("Words: {expected} /")),
            "{}",
            selected_outline_detail_for_pane(state, &pane)
        );
    }

    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let section = app.create_section("Draft section", 0).unwrap();
    let chapter = app
        .create_chapter(Some(section), "Draft chapter", 0)
        .unwrap();
    let scene = app.create_scene(chapter, "Draft scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(scene).unwrap();
    assert_counts(&state, scene, 0);
    state.clipboard = "Alpha beta.\n\nGamma delta.\n".into();
    state.paste_clipboard();
    assert_counts(&state, scene, 4);
    state.undo_edit();
    assert_counts(&state, scene, 0);
    state.redo_edit();
    assert_counts(&state, scene, 4);
    state.save_all_dirty_buffers().unwrap();
    assert_counts(&state, scene, 4);
    state.save_project().unwrap();
    assert_counts(&state, scene, 4);
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    assert_counts(&state, scene, 4);
    state.editor.activate("scratch-buffer:unrelated");
    assert!(
        state
            .editor
            .remove_buffer(&format!("scene:{scene}"))
            .is_some()
    );
    assert_counts(&state, scene, 4);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Alpha beta.\n\nGamma delta.\n"
    );
    drop(state);
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.refresh().unwrap();
    assert_counts(&reopened, scene, 4);
}

#[test]
fn outline_scopes_and_scene_search_keep_peer_views_across_restore() {
    fn assert_views(state: &mut AppState) {
        let normal = outline_workspace_items_for_pane(state, state.pane_states.get(1).unwrap());
        let scoped = outline_workspace_items_for_pane(state, state.pane_states.get(2).unwrap());
        assert!(
            normal.iter().any(|item| item.contains("Outside scene")),
            "{normal:?}"
        );
        assert!(
            scoped.iter().any(|item| item.contains("Needle scene")),
            "{scoped:?}"
        );
        assert!(
            scoped.iter().all(|item| !item.contains("Outside")),
            "{scoped:?}"
        );
        let search = state.pane_states.get(3).unwrap();
        assert_eq!(search.workspace, Workspace::Search);
        assert_eq!(
            search_scene_rows_for_pane(state, search)
                .unwrap()
                .iter()
                .map(|row| row.1.as_str())
                .collect::<Vec<_>>(),
            ["Needle scene"]
        );
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(180, 60)).unwrap();
        terminal.draw(|frame| draw(frame, state)).unwrap();
        for (id, expected, forbidden) in [
            (1, "Outside scene", None),
            (2, "Needle scene", Some("Outside scene")),
            (3, "Needle scene", Some("Outside scene")),
        ] {
            let area = state
                .pane_layout
                .as_ref()
                .unwrap()
                .rectangles(
                    state.pane_states.focused_id(),
                    state.pane_layout_state.bounds(),
                    18,
                    6,
                )
                .into_iter()
                .find(|(pane, _)| *pane == id)
                .unwrap()
                .1;
            let text = (area.y..area.y + area.height)
                .map(|y| {
                    (area.x..area.x + area.width)
                        .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(text.contains(expected), "pane {id}: {text}");
            assert!(
                forbidden.is_none_or(|word| !text.contains(word)),
                "pane {id}: {text}"
            );
            assert!(!text.contains("<missing"), "pane {id}: {text}");
        }
    }

    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app
        .create_chapter(Some(section), "First chapter", 0)
        .unwrap();
    let opening = app.create_scene(chapter, "Opening", 0).unwrap();
    let needle = app.create_scene(chapter, "Needle scene", 1).unwrap();
    let outside = app.create_chapter(None, "Outside", 1).unwrap();
    app.create_scene(outside, "Outside scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section {id,..} if *id == section))
        .unwrap();
    state
        .dispatch_registered_command_id("outline.hoist")
        .unwrap();
    assert!(!state.message.contains(&section.to_string()));
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    assert!(state.focus_manual_pane(3));
    state.mode = Some('/');
    state.prompt = "Needle".into();
    state.command().unwrap();
    assert_eq!(state.active_scene(), Some(needle));
    assert_views(&mut state);
    for id in [2, 1, 3, 1] {
        assert!(state.focus_manual_pane(id));
        assert_views(&mut state);
    }
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_views(&mut reopened);
    let later = reopened
        .app
        .create_scene(chapter, "Added after hoisting", 2)
        .unwrap();
    reopened.refresh().unwrap();
    let scoped = outline_rows_for_pane(&reopened, reopened.pane_states.get(2).unwrap());
    assert!(scoped.contains(&OutlineRow::Scene(later)));
    assert!(reopened.focus_manual_pane(2));
    reopened.switch(Workspace::Cards);
    assert_eq!(scene_card_ids(&reopened), [opening, needle, later]);
    let cards = scene_card_rows(&reopened, true);
    assert!(
        cards.iter().all(|(_, _, title)| !title.contains("Outside")),
        "{cards:?}"
    );
    reopened
        .dispatch_registered_command_id("outline.widen")
        .unwrap();
    assert_eq!(scene_card_ids(&reopened).len(), 4);
    assert!(reopened.focus_manual_pane(3));
    reopened.open_selected().unwrap();
    assert_eq!(reopened.focused_scene_id(), Some(needle));
}

#[test]
fn removed_outline_filters_keep_peer_views_and_titles_across_restore() {
    fn assert_views(state: &AppState) {
        for (pane, expected, forbidden) in [
            (1, "Arrival", "Discarded preface"),
            (2, "Discarded preface", "Arrival"),
            (3, "Discarded chapter", "Arrival"),
        ] {
            let items =
                outline_workspace_items_for_pane(state, state.pane_states.get(pane).unwrap());
            assert!(
                items.iter().any(|item| item.contains(expected))
                    && items.iter().all(|item| !item.contains(forbidden)),
                "pane {pane} has the wrong Outline projection: {items:?}"
            );
            assert!(items.iter().all(|item| !item.contains("<missing")));
        }
    }

    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    app.create_scene(chapter, "Arrival", 0).unwrap();
    let removed_chapter = app.create_chapter(None, "Discarded chapter", 1).unwrap();
    app.archive_structural_subtree(removed_chapter).unwrap();
    let preface = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Discarded preface",
            None,
            0,
            None,
        )
        .unwrap();
    app.archive_content_unit(preface).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.toggle_removed_content_units().unwrap();
    let normal = outline_workspace_items_for_pane(&state, state.pane_states.get(1).unwrap());
    assert!(
        normal.iter().any(|item| item.contains("Arrival")),
        "Removed Prose Documents replaced the ordinary Outline: {normal:?}"
    );
    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    assert!(state.focus_manual_pane(3));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.toggle_removed_structural_nodes().unwrap();
    assert_views(&state);
    for pane in [2, 1, 3, 1] {
        assert!(state.focus_manual_pane(pane));
        assert_views(&state);
    }
    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_views(&reopened);
    assert!(reopened.focus_manual_pane(2));
    reopened.begin_content_unit_removal(true).unwrap();
    assert_eq!(
        reopened.pending_content_unit_removal.as_ref().unwrap().id,
        preface
    );
    handle(
        &mut reopened,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(reopened.focus_manual_pane(3));
    reopened.begin_structural_node_removal(true).unwrap();
    assert_eq!(
        reopened
            .pending_structural_node_removal
            .as_ref()
            .unwrap()
            .id,
        removed_chapter
    );
}

#[test]
fn outline_bulk_selections_are_pane_local_and_restore_with_scoped_commands() {
    fn assert_marks(state: &AppState, pane_id: u64, selected: &str, unselected: &str) {
        let items =
            outline_workspace_items_for_pane(state, state.pane_states.get(pane_id).unwrap());
        assert!(
            items
                .iter()
                .any(|row| row.contains(selected) && row.contains("[x]")),
            "{items:?}"
        );
        assert!(
            items
                .iter()
                .any(|row| row.contains(unselected) && row.contains("[ ]")),
            "{items:?}"
        );
    }

    fn selected_ids(state: &AppState) -> Vec<SceneId> {
        state
            .scenes_for_scope("selected")
            .unwrap()
            .into_iter()
            .map(|record| record.scene.id)
            .collect()
    }

    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let chapter = app
        .create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let opening = app.create_scene(chapter, "Opening", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let second_chapter = app
        .create_chapter(Some(second_section), "Chapter Two", 0)
        .unwrap();
    let third = app.create_scene(second_chapter, "Third", 0).unwrap();
    let first_body = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part One prose",
            Some(first_section),
            0,
            None,
        )
        .unwrap();
    let second_body = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part Two prose",
            Some(second_section),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(opening))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL),
    )
    .unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    assert!(state.selected_scenes.is_empty());
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(later))
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(selected_ids(&state), [later]);
    assert_marks(&state, 1, "Opening", "Later");
    assert_marks(&state, 2, "Later", "Opening");
    assert!(state.focus_manual_pane(1));
    assert_eq!(selected_ids(&state), [opening]);
    assert_marks(&state, 1, "Opening", "Later");
    assert_marks(&state, 2, "Later", "Opening");
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(selected_ids(&reopened), [opening]);
    assert_marks(&reopened, 1, "Opening", "Later");
    assert_marks(&reopened, 2, "Later", "Opening");
    assert!(reopened.focus_manual_pane(2));
    assert_eq!(selected_ids(&reopened), [later]);
    reopened.save_session().unwrap();
    let mut snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(reopened.session_path()).unwrap()).unwrap();
    for pane in snapshot["pane_view_states"].as_array_mut().unwrap() {
        if pane["pane_id"] == 1 {
            pane["selected_scenes"].as_array_mut().unwrap().extend([
                serde_json::json!("invalid"),
                serde_json::json!(uuid::Uuid::new_v4().to_string()),
            ]);
        } else {
            pane.as_object_mut().unwrap().remove("selected_scenes");
        }
    }
    fs::write(
        reopened.session_path(),
        serde_json::to_vec(&snapshot).unwrap(),
    )
    .unwrap();
    let mut recovered = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    recovered.restore_session().unwrap();
    assert!(
        recovered.message.contains("skipped"),
        "{}",
        recovered.message
    );
    assert!(recovered.selected_scenes.is_empty());
    assert!(recovered.scenes_for_scope("selected").is_err());
    assert!(recovered.focus_manual_pane(1));
    assert_eq!(selected_ids(&recovered), [opening]);
    for section in [first_section, second_section] {
        recovered.selected = outline_rows(&recovered)
            .iter()
            .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
            .unwrap();
        handle(
            &mut recovered,
            KeyEvent::new(KeyCode::Char(' '), KeyModifiers::CONTROL),
        )
        .unwrap();
    }
    handle(
        &mut recovered,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!recovered.app.scene_is_included(opening).unwrap());
    assert!(!recovered.app.scene_is_included(later).unwrap());
    assert!(!recovered.app.scene_is_included(third).unwrap());
    assert!(!recovered.app.content_unit_is_included(first_body).unwrap());
    assert!(!recovered.app.content_unit_is_included(second_body).unwrap());
    assert!(
        recovered
            .message
            .contains("3 Scene(s), 2 prose document(s)")
    );
    handle(
        &mut recovered,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(recovered.app.scene_is_included(opening).unwrap());
    assert!(recovered.app.scene_is_included(later).unwrap());
    assert!(recovered.app.scene_is_included(third).unwrap());
    assert!(recovered.app.content_unit_is_included(first_body).unwrap());
    assert!(recovered.app.content_unit_is_included(second_body).unwrap());
    drop(recovered);
    let reopened = WriterApp::open_project(state.app.project_root()).unwrap();
    assert!(reopened.scene_is_included(opening).unwrap());
    assert!(reopened.scene_is_included(later).unwrap());
    assert!(reopened.scene_is_included(third).unwrap());
    assert!(reopened.content_unit_is_included(first_body).unwrap());
    assert!(reopened.content_unit_is_included(second_body).unwrap());
}

#[test]
fn outline_clipboard_uses_cursor_item_when_no_bulk_selection_exists() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    assert_eq!(
        state.outline_items_for_clipboard_copy().unwrap(),
        vec![OutlineClipboardItem::Structural(section)]
    );
}

#[test]
fn outline_ctrl_c_v_copies_a_subtree_through_the_terminal_key_route() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Subtree prose and identity.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.message.contains("Outline subtree copied"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('v'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state.message,
        "Pasted ‘Part One’ with a fresh identity · copied subtree selected"
    );

    let duplicate = match outline_rows(&state).get(state.selected) {
        Some(OutlineRow::Section { id, .. }) => *id,
        row => panic!("pasted Section was not selected: {row:?}"),
    };
    assert_ne!(duplicate, section);
    let nodes = state.app.list_structural_nodes().unwrap();
    let duplicate_chapter = nodes
        .iter()
        .find(|node| node.parent_id == Some(duplicate) && node.title == "Chapter One")
        .unwrap();
    let duplicate_scene = state
        .app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|scene| scene.chapter_id == Some(duplicate_chapter.id))
        .unwrap();
    assert_eq!(
        state
            .app
            .load_scene_text(duplicate_scene.scene.id)
            .unwrap()
            .0,
        "Subtree prose and identity."
    );
}

#[test]
fn scene_cards_panes_keep_chapter_selection_and_rendering_after_restore() {
    fn assert_selected_card(
        terminal: &ratatui::Terminal<ratatui::backend::TestBackend>,
        state: &AppState,
        pane_id: u64,
        title: &str,
    ) {
        let pane = state.pane_states.get(pane_id).unwrap();
        let (_, rect) = state
            .pane_layout
            .as_ref()
            .unwrap()
            .rectangles(
                state.pane_states.focused_id(),
                state.pane_layout_state.bounds(),
                18,
                6,
            )
            .into_iter()
            .find(|(id, _)| *id == pane.pane_id)
            .unwrap();
        let rows = (rect.y..rect.y + rect.height)
            .map(|y| {
                (rect.x..rect.x + rect.width)
                    .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>();
        let text = rows.join("\n");
        assert!(text.contains("Included"), "{text}");
        assert!(
            !text.contains("Excluded"),
            "Scene Cards use per-item inclusion status instead of the superseded Included/Excluded collections: {text}"
        );
        assert!(text.contains("Opening") && text.contains("Later"), "{text}");
        assert!(text.contains("Second synopsis"), "{text}");
        assert!(
            rows.iter()
                .any(|row| row.contains(title) && row.contains("▸")),
            "{text}"
        );
    }

    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let first = app.create_chapter(None, "First chapter", 0).unwrap();
    let second = app.create_chapter(None, "Second chapter", 1).unwrap();
    app.create_scene(first, "Opening", 0).unwrap();
    let later = app.create_scene(second, "Later", 0).unwrap();
    let mut later_record = app.get_scene(later).unwrap();
    later_record.scene.synopsis = "Second synopsis".into();
    app.update_scene_metadata(&later_record.scene).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Cards);
    state.selected_card_chapter = Some((first, true));
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    state.selected_card_chapter = Some((second, true));
    assert!(state.focus_manual_pane(1));
    assert_eq!(state.selected_card_chapter, Some((first, true)));
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(180, 50)).unwrap();
    let manuscript = state
        .app
        .project_root()
        .join("manuscript")
        .join(format!("{later}.md"));
    let held = manuscript.with_extension("held");
    fs::rename(&manuscript, &held).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    assert_selected_card(&terminal, &state, 1, "First chapter");
    assert_selected_card(&terminal, &state, 2, "Second chapter");
    fs::rename(&held, &manuscript).unwrap();
    state.save_session().unwrap();

    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.focused_id(), 1);
    terminal.draw(|frame| draw(frame, &mut reopened)).unwrap();
    assert_selected_card(&terminal, &reopened, 1, "First chapter");
    assert_selected_card(&terminal, &reopened, 2, "Second chapter");
    assert!(reopened.focus_manual_pane(2));
    assert_eq!(reopened.selected_card_chapter, Some((second, true)));
    reopened.open_scene(later).unwrap();
    terminal.draw(|frame| draw(frame, &mut reopened)).unwrap();
    assert_selected_card(&terminal, &reopened, 1, "First chapter");
    reopened.app.archive_structural_subtree(first).unwrap();
    reopened.refresh().unwrap();
    assert_eq!(
        reopened.pane_states.get(1).unwrap().selected_card_chapter,
        None
    );
    assert_eq!(
        reopened.pane_states.get(2).unwrap().selected_card_chapter,
        Some((second, true))
    );
}

#[test]
fn outline_panes_keep_expansion_details_and_session_state_independent() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    app.create_scene(chapter, "Opening", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(later))
        .unwrap();
    assert!(state.focus_manual_pane(1));
    state.toggle_outline_node(section).unwrap();
    assert_eq!(workspace_items(&state).len(), 2);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 40)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let (_, peer_area) = state
        .pane_layout
        .as_ref()
        .unwrap()
        .rectangles(
            state.pane_states.focused_id(),
            state.pane_layout_state.bounds(),
            18,
            6,
        )
        .into_iter()
        .find(|(id, _)| *id == 2)
        .unwrap();
    let screen = (peer_area.y..peer_area.y + peer_area.height)
        .map(|y| {
            (peer_area.x..peer_area.x + peer_area.width)
                .map(|x| terminal.backend().buffer()[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(screen.contains("Scene: Later"), "{screen}");
    assert!(screen.contains("[ ] Later"), "{screen}");
    assert!(state.focus_manual_pane(2));
    assert!(!state.collapsed_outline_nodes.contains(&section));
    assert_eq!(workspace_items(&state).len(), 5);
    assert!(selected_outline_detail(&state).contains("Scene: Later"));
    state.toggle_outline_node(chapter).unwrap();
    assert_eq!(workspace_items(&state).len(), 3);

    for id in [1, 2] {
        assert!(state.focus_manual_pane(id));
        workspace_items(&state);
    }
    let (_, initial_hits, initial_misses) = outline_cache::statistics();
    for _ in 0..5 {
        for (id, count, collapsed, expanded) in [(1, 2, section, chapter), (2, 3, chapter, section)]
        {
            assert!(state.focus_manual_pane(id));
            assert_eq!(workspace_items(&state).len(), count);
            assert!(state.collapsed_outline_nodes.contains(&collapsed));
            assert!(!state.collapsed_outline_nodes.contains(&expanded));
        }
    }
    let (_, hits, misses) = outline_cache::statistics();
    assert!(hits > initial_hits);
    assert_eq!(
        misses, initial_misses,
        "focus cycling must reuse both Outline projections"
    );
    state.save_session().unwrap();
    let snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert!(snapshot.get("collapsed_outline_nodes").is_none());
    assert!(
        snapshot["pane_view_states"]
            .as_array()
            .unwrap()
            .iter()
            .all(|pane| pane.get("layout_id").is_none())
    );
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.focused_id(), 2);
    for (id, count, collapsed, expanded) in [(1, 2, section, chapter), (2, 3, chapter, section)] {
        assert!(reopened.focus_manual_pane(id));
        assert_eq!(workspace_items(&reopened).len(), count);
        assert!(reopened.collapsed_outline_nodes.contains(&collapsed));
        assert!(!reopened.collapsed_outline_nodes.contains(&expanded));
    }
}

#[test]
fn legacy_outline_expansion_migrates_to_each_pane_including_sections() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    assert!(state.focus_manual_pane(2));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.save_session().unwrap();
    let path = state.session_path();
    let mut snapshot: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    snapshot["collapsed_outline_nodes"] =
        serde_json::json!([section.to_string(), chapter.to_string()]);
    for pane in snapshot["pane_view_states"].as_array_mut().unwrap() {
        pane.as_object_mut()
            .unwrap()
            .remove("collapsed_outline_nodes");
    }
    fs::write(&path, serde_json::to_vec_pretty(&snapshot).unwrap()).unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    for id in [1, 2] {
        assert!(reopened.focus_manual_pane(id));
        assert_eq!(
            reopened.collapsed_outline_nodes,
            BTreeSet::from([section, chapter])
        );
        assert_eq!(workspace_items(&reopened).len(), 2);
    }
    reopened.save_session().unwrap();
    let mut migrated: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(migrated.get("collapsed_outline_nodes").is_none());
    migrated["collapsed_outline_nodes"] =
        serde_json::json!([section.to_string(), chapter.to_string()]);
    let panes = migrated["pane_view_states"].as_array_mut().unwrap();
    panes[0]["collapsed_outline_nodes"] = serde_json::json!([]);
    panes[1]
        .as_object_mut()
        .unwrap()
        .remove("collapsed_outline_nodes");
    fs::write(&path, serde_json::to_vec_pretty(&migrated).unwrap()).unwrap();
    let mut mixed = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    mixed.restore_session().unwrap();
    assert!(mixed.focus_manual_pane(1));
    assert!(mixed.collapsed_outline_nodes.is_empty());
    assert_eq!(workspace_items(&mixed).len(), 4);
    assert!(mixed.focus_manual_pane(2));
    assert_eq!(
        mixed.collapsed_outline_nodes,
        BTreeSet::from([section, chapter])
    );

    migrated["pane_view_states"] = serde_json::json!([]);
    migrated["pane_layout"] = serde_json::Value::Null;
    migrated["restore_pane_layout"] = serde_json::Value::Null;
    migrated["primary_pane_workspace"] = serde_json::to_value(Workspace::Outline).unwrap();
    migrated["workspace"] = serde_json::json!("Outline");
    fs::write(&path, serde_json::to_vec_pretty(&migrated).unwrap()).unwrap();
    let mut legacy_root = AppState::new(
        WriterApp::open_project(state.app.project_root()).unwrap(),
        default_bindings(),
    );
    legacy_root.restore_session().unwrap();
    assert!(legacy_root.focus_manual_pane(1));
    assert_eq!(
        legacy_root.collapsed_outline_nodes,
        BTreeSet::from([section, chapter])
    );
    assert_eq!(workspace_items(&legacy_root).len(), 2);
}

#[test]
fn scene_card_reference_follows_context_until_pinned_and_restores_mode() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let pov = app.create_character("Mara Vale").unwrap();
    let mut opening = app.get_scene(first).unwrap().scene;
    opening.pov_character = Some(pov);
    app.update_scene_metadata(&opening).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state.open_scene(first).unwrap();
    state
        .execute_legacy_palette_command("reference-follow-card")
        .unwrap();
    assert_eq!(state.pane_states.additional().len(), 1);
    assert!(state.pane_states.additional()[0].follow_context);
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Scene: Opening")
    );
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("POV: Mara Vale")
    );
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Status: Not Started")
    );
    assert!(
        !state.pane_states.additional()[0]
            .content
            .contains(&pov.to_string())
    );

    state.focus_editor_pane();
    state.open_scene(second).unwrap();
    assert_eq!(state.pane_states.additional().len(), 1);
    assert_eq!(state.pane_states.additional()[0].scene_id, Some(second));
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Scene: Arrival")
    );
    state.focus_other_pane();
    state
        .execute_legacy_palette_command("reference-pin")
        .unwrap();
    state.focus_editor_pane();
    state.open_scene(first).unwrap();
    assert!(!state.pane_states.additional()[0].follow_context);
    assert_eq!(state.pane_states.additional()[0].scene_id, Some(second));

    state.save_session().unwrap();
    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(reopened.pane_states.additional().len(), 1);
    assert!(!reopened.pane_states.additional()[0].follow_context);
    assert_eq!(reopened.pane_states.additional()[0].scene_id, Some(second));
    assert!(
        reopened.pane_states.additional()[0]
            .content
            .contains("Scene: Arrival")
    );
}

#[test]
fn following_scene_card_refreshes_when_its_registered_pane_becomes_root() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state.open_scene(first).unwrap();
    let row = state.app.get_scene(first).unwrap();
    let title = row.scene.title.clone();
    let content = format_scene_card(&state.app, &row);
    state.open_temporary_activity_buffer(
        "scene-card",
        format!("scene-card:{first}"),
        Some(first),
        title,
        content,
    );
    let card_pane_id = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.source_key == format!("scene-card:{first}"))
        .unwrap()
        .pane_id;
    state
        .pane_states
        .get_mut(card_pane_id)
        .unwrap()
        .follow_context = true;
    let card_index = state
        .pane_states
        .panes()
        .iter()
        .position(|pane| pane.pane_id == card_pane_id)
        .unwrap();
    state.pane_states.swap_order(0, card_index);

    state.focus_editor_pane();
    state.open_scene(second).unwrap();

    let card = state.pane_states.get(card_pane_id).unwrap();
    assert_eq!(card.scene_id, Some(second));
    assert_eq!(card.source_key, format!("scene-card:{second}"));
    assert!(card.content.contains("Scene: Arrival"));
}

#[test]
fn last_reference_pane_can_return_to_the_interactive_outline() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter Six", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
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
    assert!(state.focus_manual_pane(2));
    let pane_id = state.focused_registered_pane().unwrap().pane_id;
    let pane = state.focused_registered_pane_mut().unwrap();
    pane.source_key = format!("scene-card:{scene}");
    pane.scene_id = Some(scene);
    pane.title = "Scene One · Card".into();
    pane.content = "Scene One card details".into();
    pane.shared_scene = false;
    let layout = state.pane_layout.as_mut().unwrap();
    layout.only_focused(pane_id).unwrap();
    state.pane_states.focus(pane_id).unwrap();
    state.sync_focused_window(pane_id);
    state.workspace = Workspace::Cards;

    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();

    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.pane_layout.as_ref().unwrap().panes(), vec![pane_id]);
    assert_eq!(state.pane_states.focused_id(), pane_id);
    assert_eq!(state.pane_states.focused_id(), pane_id);
    assert_eq!(
        state.pane_states.get(pane_id).unwrap().workspace,
        Workspace::Outline
    );
    assert_eq!(
        state.focused_registered_pane().unwrap().scene_id,
        Some(scene)
    );
    assert_eq!(selected_scene_for_workspace(&state), Some(scene));
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Scene(id)) if *id == scene
    ));
    assert!(
        workspace_items(&state)
            .iter()
            .any(|row| row.contains("Chapter Six"))
    );
}

#[test]
fn editor_outline_bootstrap_preserves_nonprimary_root_identity() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state.pane_states.reassign_identity(1, 17).unwrap();
    let root = state.pane_states.get_mut(17).unwrap();
    root.workspace = Workspace::Editor;
    state.pane_states.focus(17).unwrap();

    state
        .ensure_editor_outline_pane(state.pane_layout_state.bounds())
        .unwrap();

    let layout = state.pane_layout.as_ref().unwrap();
    assert_eq!(layout.panes().len(), 2);
    assert!(layout.panes().contains(&17));
    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.pane_states.focused_id(), 17);
    assert_eq!(state.pane_states.get(17).unwrap().pane_id, 17);
    let outline_id = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.workspace == Workspace::Outline)
        .unwrap()
        .pane_id;
    assert!(outline_id > 17);
    assert!(layout.panes().contains(&outline_id));
    let outline = state.pane_states.get(outline_id).unwrap();
    assert_eq!(outline.pane_id, outline_id);
    assert_eq!(outline.workspace, Workspace::Outline);
    assert_eq!(outline.pane_id, outline_id);
    assert!(state.pane_states.get(1).is_none());
}

#[test]
fn inactive_outline_pane_keeps_its_full_list_and_selected_item_panel() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    assert_eq!(state.focused_scene_id(), Some(scene));
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let editor_pane = *state.pane_layout.as_ref().unwrap().panes().last().unwrap();
    assert!(state.focus_manual_pane(1));
    assert_eq!(state.focused_scene_id(), Some(scene));
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    let chapter_row = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.selected = chapter_row;
    state.pane_states.get_mut(1).unwrap().selected = chapter_row;
    assert!(state.focus_manual_pane(editor_pane));
    state.open_scene(scene).unwrap();
    state.refresh().unwrap();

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

    assert!(rendered.contains("Chapter One"), "{rendered}");
    assert!(rendered.contains("Opening Scene"), "{rendered}");
    assert!(rendered.contains("Selected Outline Item"), "{rendered}");
    assert!(
        rendered.contains("Chapter: Chapter One") && rendered.contains("Enter to edit"),
        "{rendered}"
    );
}

#[test]
fn empty_outline_renders_creation_shortcuts_and_menu_guidance() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Empty"), "Empty").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Empty · Book"), "{rendered}");
    let detail = selected_outline_detail(&state);
    assert!(detail.contains("No outline items yet"), "{detail}");
    assert!(
        !detail.contains("Shift+Insert"),
        "unverified shortcut: {detail}"
    );
    assert!(
        !detail.contains("Ctrl+Shift+Insert"),
        "unverified shortcut: {detail}"
    );
    assert!(detail.contains("Outline menu"), "{detail}");
}

#[test]
fn writing_selected_chapter_keeps_the_previous_dirty_document_cached() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project_with_type(
        directory.path().join("Nonfiction"),
        "Nonfiction",
        story_core::BookType::Nonfiction,
    )
    .unwrap();
    let first_chapter = app.create_chapter(None, "First", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Second", 1).unwrap();
    let first_body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "First prose",
            Some(first_chapter),
            0,
            None,
        )
        .unwrap();
    let second_body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Second prose",
            Some(second_chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_content_unit(first_body).unwrap();
    let first_buffer_id = format!("content-unit:{first_body}");
    let first_buffer = state.editor.get_buffer_mut(&first_buffer_id).unwrap();
    first_buffer.replace_lines(vec!["Unsaved chapter prose".into()]);
    first_buffer.dirty = true;
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == second_chapter))
        .unwrap();

    state.write_selected_chapter().unwrap();

    assert_eq!(state.focused_content_unit_id(), Some(second_body));
    assert_eq!(state.app.load_content_unit_text(first_body).unwrap().0, "");
    assert_eq!(
        state.editor.get_buffer(&first_buffer_id).unwrap().lines(),
        ["Unsaved chapter prose"]
    );
    assert!(state.editor.get_buffer(&first_buffer_id).unwrap().dirty);
    state.open_content_unit(first_body).unwrap();
    assert_eq!(state.editor.join("\n"), "Unsaved chapter prose");
    assert!(state.editor.dirty);
}

#[test]
fn closing_the_last_pane_restores_outline_without_closing_the_project() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    state.close_focused_window().unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.pane_states.panes().len(), 1);
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "");

    state.ensure_manual_pane_layout().unwrap();
    state.switch(Workspace::Editor);
    state.close_focused_window().unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.pane_layout.as_ref().unwrap().pane_count(), 1);
    assert!(state.restore_pane_layout.is_none());
    assert!(state.app.get_project().is_ok());
}

#[test]
fn active_scene_uses_focused_editor_buffer_when_outline_index_is_stale() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let panes = state.pane_layout.as_ref().unwrap().panes();
    let first_pane = panes[0];
    let second_pane = panes[1];
    assert!(state.focus_manual_pane(second_pane));
    state.open_scene(second).unwrap();

    let second_index = state.scenes.iter().position(|row| row.0 == second).unwrap();
    state.pane_states.get_mut(first_pane).unwrap().selected = second_index;
    assert!(state.focus_manual_pane(first_pane));

    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.active_scene(), Some(first));
}

#[test]
fn focusing_a_registered_outline_restores_its_workspace_for_global_dispatch() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(first).unwrap();
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let outline_id = state.pane_layout.as_ref().unwrap().panes()[1];
    let pane_id = state.pane_states.get(outline_id).unwrap().pane_id;
    {
        let outline = state.pane_states.get_mut(pane_id).unwrap();
        outline.workspace = Workspace::Outline;
        outline.source_key = format!("author-manuscript-outline:{pane_id}");
        outline.title = "Manuscript Outline".into();
    }
    assert_eq!(state.workspace, Workspace::Editor);

    assert!(state.focus_manual_pane(outline_id));

    assert_eq!(state.pane_states.focused_id(), pane_id);
    assert_eq!(state.workspace, Workspace::Outline);
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Outline"), "rendered view: {rendered:?}");
    let selected_before = state.selected;
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_ne!(
        state.selected, selected_before,
        "outline navigation must dispatch to the focused Outline workspace"
    );
}

#[test]
fn find_navigates_all_matches_and_supports_chapter_scope() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "One", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Two", 1).unwrap();
    let first = app.create_scene(first_chapter, "First", 0).unwrap();
    let second = app.create_scene(first_chapter, "Second", 1).unwrap();
    let third = app.create_scene(second_chapter, "Third", 0).unwrap();
    for (scene, text) in [
        (first, "Mara met Mara."),
        (second, "Mara again."),
        (third, "Mara elsewhere."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_scene(first).unwrap();
    state.mode = Some(':');
    state.prompt = format!("find normal chapter:{first_chapter} Mara");
    state.command().unwrap();
    assert_eq!(state.search_locations.len(), 3);
    assert_eq!(state.search_locations[0].0, first);
    assert_eq!(state.search_locations[1].0, first);
    assert_eq!(state.search_result_rows[0], "First:1: Mara met Mara.");
    handle(&mut state, KeyEvent::new(KeyCode::F(3), KeyModifiers::NONE)).unwrap();
    assert_eq!(state.selected_text().as_deref(), Some("Mara"));
    assert_eq!(
        state.cursor,
        editor_position_from_byte("Mara met Mara.", 13).unwrap()
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::F(3), KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.search_location_index, 0);
}

#[test]
fn scene_cards_reorder_toggle_preserve_text_and_return_to_cards() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for scene in [first, second] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), &format!("Text for {scene}"))
            .unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Cards);
    state.selected = 1;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Up, KeyModifiers::CONTROL),
    )
    .unwrap();
    let order = state.app.list_scenes(false).unwrap();
    assert_eq!(order[0].scene.id, second);
    assert_eq!(order[1].scene.id, first);
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        format!("Text for {second}")
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(!state.app.scene_is_included(second).unwrap());
    assert_eq!(
        state.app.load_scene_text(second).unwrap().0,
        format!("Text for {second}")
    );
    assert!(state.message.contains("text and metadata are retained"));
    let compiled = story_pipeline::compile_ir(&state.app.processing_input().unwrap());
    assert_eq!(
        compiled
            .units
            .iter()
            .map(|unit| unit.id.clone())
            .collect::<Vec<_>>(),
        vec![first.to_string()]
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    state.dispatch_registered_command_id("view.cards").unwrap();
    assert_eq!(state.workspace, Workspace::Cards);

    let reopened = WriterApp::open_project(state.app.project_root()).unwrap();
    assert!(!reopened.scene_is_included(second).unwrap());
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        format!("Text for {second}")
    );
    assert_eq!(reopened.get_scene(second).unwrap().scene.title, "Second");

    state.selected = scene_card_ids(&state)
        .iter()
        .position(|id| *id == second)
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.app.scene_is_included(second).unwrap());
    let recompiled = story_pipeline::compile_ir(&state.app.processing_input().unwrap());
    assert_eq!(
        recompiled
            .units
            .iter()
            .map(|unit| unit.id.clone())
            .collect::<Vec<_>>(),
        vec![second.to_string(), first.to_string()]
    );
}

#[test]
fn scene_cards_render_one_hierarchy_with_independent_inclusion_state() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Later Chapter", 1).unwrap();
    let included = app.create_scene(chapter, "Included Card", 0).unwrap();
    let excluded = app.create_scene(chapter, "Excluded Card", 1).unwrap();
    let later = app.create_scene(second_chapter, "Later Card", 0).unwrap();
    let unplaced = app.create_unplaced_scene("Unplaced Card").unwrap();
    app.set_scene_included(excluded, false).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Cards);

    for (width, height) in [(80, 24), (120, 30)] {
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
        assert!(screen.contains("Scene Cards"));
        assert!(screen.contains("Book: Novel"));
        assert!(!screen.contains("Included ─"));
        assert!(!screen.contains("Excluded ─"));
    }
    assert!(state.app.scene_is_included(included).unwrap());
    assert!(!state.app.scene_is_included(excluded).unwrap());
    let rows = all_scene_card_rows_for_pane(&state, &state);
    for expected in [
        "── Book: Novel ──",
        "Unplaced Card",
        "── Chapter ──",
        "Included Card",
        "Excluded Card",
        "── Later Chapter ──",
        "Later Card",
    ] {
        assert!(
            rows.iter().any(|(_, _, row)| row.contains(expected)),
            "missing {expected}: {rows:?}"
        );
    }
    assert!(rows.iter().any(|(id, _, _)| *id == Some(unplaced)));
    assert!(rows.iter().any(|(id, _, _)| *id == Some(later)));
    assert!(
        rows.iter()
            .any(|(id, _, row)| { *id == Some(included) && row.contains("Included ·") })
    );
    assert!(
        rows.iter()
            .any(|(id, _, row)| { *id == Some(excluded) && row.contains("Excluded ·") })
    );
    let visible_order = rows.iter().filter_map(|(id, _, _)| *id).collect::<Vec<_>>();
    assert_eq!(visible_order, [included, excluded, later, unplaced]);
}

#[test]
fn empty_chapters_are_visible_selectable_reorderable_and_persist_in_scene_cards() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Cards);

    // Exercise the full menu and title-prompt route reported broken in UAT.
    let outline_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Outline")
        .unwrap();
    state.menu_state.set(MenuState {
        top: outline_menu,
        selected: 0,
    });
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "structure.chapter")
            .unwrap(),
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    for character in "Alpha".chars() {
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
    let alpha = state.selected_card_chapter.unwrap().0;
    assert!(
        scene_card_rows(&state, true)
            .iter()
            .any(|(_, chapter, text)| *chapter == Some(alpha) && text.contains("Alpha"))
    );

    // The chapter-insertion title dialogue must create a second empty chapter and
    // leave it selected, without silently assigning the prior selection.
    state.start_chapter_at_selected_card();
    state.prompt = "Beta".into();
    state.command().unwrap();
    let beta = state.selected_card_chapter.unwrap().0;
    assert_ne!(alpha, beta);
    assert!(state.scenes.is_empty());
    assert!(
        scene_card_rows(&state, true)
            .iter()
            .any(|(_, chapter, text)| *chapter == Some(beta) && text.contains("Beta"))
    );

    // Shift+Up/Down reorder outline items. At the last sibling, moving
    // down is a no-op; moving up reorders Beta before Alpha and retains
    // selection on Beta.
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.selected_card_chapter, Some((beta, true)));
    handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::SHIFT)).unwrap();
    assert_eq!(state.selected_card_chapter, Some((beta, true)));
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .filter(|node| node.kind == "chapter")
            .map(|node| node.title)
            .collect::<Vec<_>>(),
        ["Beta", "Alpha"]
    );

    // An empty chapter header is a real selection target. A new scene is
    // created in that chapter and remains attached through reordering.
    state.start_scene_creation().unwrap();
    state.prompt = "First scene".into();
    state.mode = Some('N');
    state.command().unwrap();
    let scene = state.scenes[0].0;
    assert_eq!(state.app.get_scene(scene).unwrap().chapter_id, Some(beta));
    let chapters = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.kind == "chapter")
        .map(|node| node.title)
        .collect::<Vec<_>>();
    assert_eq!(chapters, ["Beta", "Alpha"]);
    assert_eq!(state.app.get_scene(scene).unwrap().chapter_id, Some(beta));

    for (width, height) in [(80, 24), (120, 30)] {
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
        assert!(screen.contains("Alpha"), "{width}x{height}");
        assert!(screen.contains("Beta"), "{width}x{height}");
    }

    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .filter(|node| node.kind == "chapter")
            .map(|node| node.title)
            .collect::<Vec<_>>(),
        ["Beta", "Alpha"]
    );
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(beta));
}

#[test]
fn outline_renders_legacy_group_containers_and_their_descendants() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let group = app
        .create_structural_node(None, story_core::NodeKind::Group, "Front Matter", 0)
        .unwrap();
    let chapter = app
        .create_structural_node(Some(group), story_core::NodeKind::Chapter, "Preface", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    let rows = outline_rows(&state);
    assert!(
        matches!(
            rows.as_slice(),
            [
                OutlineRow::Book(_),
                OutlineRow::Section { id, title, .. },
                OutlineRow::Chapter {
                    id: child,
                    title: chapter_title,
                    ..
                },
            ] if *id == group
                && title == "Front Matter"
                && *child == chapter
                && chapter_title == "Preface"
        ),
        "unexpected Outline rows: {rows:?}"
    );
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 28)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("Front Matter"), "{rendered}");
    assert!(rendered.contains("Preface"), "{rendered}");
}

#[test]
fn insert_new_chapter_from_outline_renders_and_selects_empty_sibling() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let existing = app
        .create_chapter(Some(section), "Existing Chapter", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == existing))
        .unwrap();

    let command = command_by_id("structure.chapter").unwrap();
    state.prompt_for_registered_command(command).unwrap();
    for character in "New Chapter".chars() {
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

    assert_eq!(state.workspace, Workspace::Outline);
    let rows = outline_rows(&state);
    let created = match rows.get(state.selected) {
        Some(OutlineRow::Chapter {
            id,
            title,
            scene_count,
            ..
        }) => {
            assert_eq!(title, "New Chapter");
            assert_eq!(*scene_count, 0);
            *id
        }
        other => panic!("new empty chapter was not selected in Outline: {other:?}"),
    };
    let created_node = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == created)
        .unwrap();
    assert_eq!(created_node.parent_id, Some(section));
    let siblings = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_id == Some(section))
        .map(|node| node.title)
        .collect::<Vec<_>>();
    assert_eq!(siblings, ["Existing Chapter", "New Chapter"]);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    let reopened_outline = AppState::new(reopened, default_bindings());
    assert!(outline_rows(&reopened_outline).iter().any(
            |row| matches!(row, OutlineRow::Chapter { id, title, scene_count: 0, .. } if *id == created && title == "New Chapter")
        ));

    let scene = state.app.create_scene(existing, "A leaf Scene", 0).unwrap();
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();
    state.prompt_for_registered_command(command).unwrap();
    state.prompt = "Chapter beside Scene".into();
    state.command().unwrap();
    let new_chapter = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Chapter beside Scene")
        .unwrap();
    assert_eq!(new_chapter.parent_id, Some(section));
    assert_eq!(new_chapter.parent_scene_id, None);
}

#[test]
fn book_root_scene_insertion_ignores_stale_scene_cards_parent() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let unrelated_chapter = app
        .create_chapter(Some(section), "Unrelated Chapter", 0)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected_card_chapter = Some((unrelated_chapter, true));
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Book(_)))
        .unwrap();
    state.mode = Some('N');
    state.prompt = "Book Scene".into();
    state.command().unwrap();

    let scene = state
        .app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.scene.title == "Book Scene")
        .unwrap();
    assert_eq!(scene.chapter_id, None);
    assert_eq!(scene.position, Some(1));
}

#[test]
fn scene_cards_render_sections_and_nested_empty_chapters_in_outline_order() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let chapter = app
        .create_chapter(Some(first_section), "Opening", 0)
        .unwrap();
    app.create_chapter(Some(second_section), "Aftermath", 0)
        .unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Cards);

    let rows = scene_card_rows(&state, true);
    let labels = rows.iter().map(|row| row.2.as_str()).collect::<Vec<_>>();
    assert!(labels.contains(&"── Section: Part One ──"));
    assert!(labels.contains(&"   ── Opening ──"));
    assert!(labels.contains(&"── Section: Part Two ──"));
    assert!(labels.contains(&"   ── Aftermath ──"));
    let part_one = labels
        .iter()
        .position(|label| *label == "── Section: Part One ──")
        .unwrap();
    let opening = labels
        .iter()
        .position(|label| *label == "   ── Opening ──")
        .unwrap();
    let arrival = rows.iter().position(|row| row.0 == Some(scene)).unwrap();
    let part_two = labels
        .iter()
        .position(|label| *label == "── Section: Part Two ──")
        .unwrap();
    assert!(part_one < opening && opening < arrival && arrival < part_two);
}

#[test]
fn outline_renders_section_children_of_chapters_recursively() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let section = app
        .create_structural_node(
            Some(chapter),
            story_core::NodeKind::Section,
            "Chapter Section",
            0,
        )
        .unwrap();
    let nested_chapter = app
        .create_chapter(Some(section), "Nested Chapter", 0)
        .unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter Prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let scene = app.create_scene(nested_chapter, "Nested Scene", 0).unwrap();
    let section_scene = app.create_scene(section, "Section Scene", 0).unwrap();
    let trailing_scene = app
        .create_scene(section, "Trailing Section Scene", 2)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();

    let rows = outline_rows(&state);
    let chapter_row = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    assert!(
        !rows.contains(&OutlineRow::ContentUnit(body)),
        "container-owned prose is represented by its Chapter, not a duplicate row"
    );
    let section_row = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    let nested_chapter_row = rows
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == nested_chapter))
        .unwrap();
    let scene_row = rows
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();
    let section_scene_row = rows
        .iter()
        .position(|row| *row == OutlineRow::Scene(section_scene))
        .unwrap();
    let trailing_scene_row = rows
        .iter()
        .position(|row| *row == OutlineRow::Scene(trailing_scene))
        .unwrap();
    assert!(chapter_row < section_row);
    assert!(section_row < section_scene_row);
    assert!(section_scene_row < nested_chapter_row);
    assert!(nested_chapter_row < trailing_scene_row);
    assert!(scene_row < trailing_scene_row);
}

#[test]
fn scene_cards_move_between_chapters_without_losing_content_or_metadata() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let scene = app
        .create_scene(first_chapter, "Travelling Scene", 0)
        .unwrap();
    let mut metadata = app.get_scene(scene).unwrap().scene;
    metadata.synopsis = "Cross-chapter synopsis".into();
    metadata.purpose = "Preserve metadata".into();
    app.update_scene_metadata(&metadata).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The scene stays intact.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Cards);
    state.selected = scene_card_ids(&state)
        .iter()
        .position(|id| *id == scene)
        .unwrap();

    state.dispatch_registered_command_id("scene.move").unwrap();
    assert!(state.message.contains("Chapter Two"));
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let moved = state.app.get_scene(scene).unwrap();
    assert_eq!(moved.chapter_id, Some(second_chapter));
    assert_eq!(moved.scene.synopsis, "Cross-chapter synopsis");
    assert_eq!(moved.scene.purpose, "Preserve metadata");
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "The scene stays intact."
    );
    let reloaded = WriterApp::open_project(state.app.project_root()).unwrap();
    assert_eq!(
        reloaded.get_scene(scene).unwrap().chapter_id,
        Some(second_chapter)
    );
    assert_eq!(
        reloaded.get_scene(scene).unwrap().scene.synopsis,
        "Cross-chapter synopsis"
    );
    assert_eq!(
        reloaded.get_scene(scene).unwrap().scene.purpose,
        "Preserve metadata"
    );
    assert_eq!(
        reloaded.load_scene_text(scene).unwrap().0,
        "The scene stays intact."
    );
}

#[test]
fn outline_scene_move_restores_selection_to_the_same_scene_and_cancel_does_too() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let second_chapter = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let scene = app.create_scene(first_chapter, "Arrival", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();

    state.start_scene_move().unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(second_chapter)
    );
    assert_eq!(
        outline_rows(&state)[state.selected],
        OutlineRow::Scene(scene)
    );

    state.start_scene_move().unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(second_chapter)
    );
    assert_eq!(
        outline_rows(&state)[state.selected],
        OutlineRow::Scene(scene)
    );
}

#[test]
fn opening_outline_container_preserves_dirty_scene_buffer() {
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
    app.save_content_unit_text(body, Some(&body_hash), "Chapter prose")
        .unwrap();
    let scene = app.create_scene(chapter, "First", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript text.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Unsaved scene edit".into()]);
    state.editor.dirty = true;

    state.open_outline_container(chapter).unwrap();

    let scene_buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert_eq!(scene_buffer.join("\n"), "Unsaved scene edit");
    assert!(scene_buffer.dirty);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Saved manuscript text."
    );
    assert!(state.focused_content_unit_id().is_some());
    let pane_id = state.focused_pane_id();
    let continuous = state
        .pane_states
        .get(pane_id)
        .unwrap()
        .continuous_edit
        .as_ref()
        .unwrap();
    assert_eq!(continuous.root, Some(chapter));
    assert_eq!(continuous.sources.len(), 2);
    let rendered = continuous_editor_view(
        &mut state.editor,
        state.pane_states.get(pane_id).unwrap(),
        &state.editor_preferences,
        true,
        0,
        100,
    )
    .unwrap();
    let rendered_text = rendered
        .lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
        .replace('\u{a0}', " ");
    assert!(rendered_text.contains("Unsaved scene edit"));

    let body_source = continuous.sources[0].key.clone();
    let body_lines = state.editor.get_buffer(&body_source).unwrap().lines().len();
    state.cursor = (body_lines - 1, 0);
    state.move_editor_cursors(CursorMotion::Down, true);
    let scene_source = format!("scene:{scene}");
    assert_eq!(
        state
            .pane_states
            .get(pane_id)
            .unwrap()
            .continuous_edit
            .as_ref()
            .unwrap()
            .selection_anchor,
        Some(pane_registry::ContinuousSelectionAnchor {
            source_key: body_source.clone(),
            byte_offset: 0,
        })
    );
    assert_eq!(
        state.pane_buffer_identity(pane_id),
        Some(scene_source.as_str())
    );
    state.move_editor_cursors(CursorMotion::Right, true);
    state.move_editor_cursors(CursorMotion::Right, true);
    assert_eq!(
        continuous_selected_text(
            &state.editor,
            state.pane_states.get(pane_id).unwrap(),
            state.cursor,
        )
        .as_deref(),
        Some("Chapter prose\n\nUn")
    );
    assert_eq!(
        state.selected_text().as_deref(),
        Some("Chapter prose\n\nUn")
    );
    state.copy_selected_text().unwrap();
    assert_eq!(state.clipboard, "Chapter prose\n\nUn");
    state.pane_states.get_mut(pane_id).unwrap().cursor = state.cursor;
    let rendered = continuous_editor_view(
        &mut state.editor,
        state.pane_states.get(pane_id).unwrap(),
        &state.editor_preferences,
        true,
        0,
        100,
    )
    .unwrap();
    let selected_fragments = rendered
        .lines
        .iter()
        .flat_map(|line| line.spans.iter())
        .filter(|span| span.style.bg == Some(Color::Blue))
        .map(|span| span.content.as_ref())
        .collect::<String>();
    assert!(selected_fragments.contains("Chapter prose"));
    assert!(selected_fragments.contains("Un"));
    state.move_editor_cursors(CursorMotion::Left, false);
    state.cursor = (0, 0);
    state.editor_selection = None;
    assert!(
        state
            .pane_states
            .get(pane_id)
            .unwrap()
            .continuous_edit
            .is_some()
    );
    state.insert_text_at_cursor("Next scene: ").unwrap();
    assert_eq!(
        state.editor.get_buffer(&scene_source).unwrap().join("\n"),
        "Next scene: Unsaved scene edit"
    );
    state.save_all_dirty_buffers().unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Next scene: Unsaved scene edit",
        "continuous editing saves through the original scene identity"
    );
}

#[test]
fn selected_structural_subtrees_open_once_in_manuscript_order() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let first_chapter = app.create_chapter(None, "First chapter", 0).unwrap();
    let first_body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "First chapter prose",
            Some(first_chapter),
            0,
            None,
        )
        .unwrap();
    let first_scene = app.create_scene(first_chapter, "First scene", 0).unwrap();
    let middle_chapter = app.create_chapter(None, "Middle chapter", 1).unwrap();
    let middle_scene = app.create_scene(middle_chapter, "Middle scene", 0).unwrap();
    let last_scene = app.create_scene(middle_chapter, "Last scene", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.selected_scenes.insert(last_scene);
    state
        .focused_registered_pane_mut()
        .unwrap()
        .selected_structural_nodes
        .extend([middle_chapter, first_chapter]);

    let command = command_by_id("document.open-selected-continuous").unwrap();
    assert_eq!(state.command_disabled_reason(command), None);
    state
        .dispatch_registered_command_id_with_args(command.id, None)
        .unwrap();

    let pane = state.pane_states.get(state.focused_pane_id()).unwrap();
    let continuous = pane.continuous_edit.as_ref().unwrap();
    assert_eq!(pane.title, "Selected Items (4)");
    assert_eq!(
        continuous
            .sources
            .iter()
            .map(|source| source.key.clone())
            .collect::<Vec<_>>(),
        vec![
            format!("content-unit:{first_body}"),
            format!("scene:{first_scene}"),
            format!("scene:{middle_scene}"),
            format!("scene:{last_scene}"),
        ]
    );
    assert_eq!(
        continuous
            .sources
            .iter()
            .filter(|source| source.key == format!("scene:{last_scene}"))
            .count(),
        1,
        "the explicit Scene and selected Chapter subtree must deduplicate by stable identity"
    );
}

#[test]
fn tab_preserves_view_context_and_scene_cards_remain_an_outline_presentation() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(
        state
            .focused_registered_pane()
            .unwrap()
            .outline_detail_focused
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(
        !state
            .focused_registered_pane()
            .unwrap()
            .outline_detail_focused
    );

    state.workspace = Workspace::Analytics;
    handle(&mut state, KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);

    let navigate = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "Navigate")
        .unwrap();
    state.menu_state.set(MenuState {
        top: navigate,
        selected: 0,
    });
    let common = state
        .menu_commands()
        .into_iter()
        .map(|command| command.label)
        .collect::<Vec<_>>();
    assert!(common.starts_with(&["Manuscript", "Outline", "Reference"]));

    let every_view = state
        .menu_commands()
        .into_iter()
        .map(|command| command.id)
        .collect::<Vec<_>>();
    assert!(!every_view.contains(&"view.cards"));
    assert!(!every_view.contains(&"view.analytics"));
    let view_menu = MENU_CATEGORIES
        .iter()
        .position(|name| *name == "View")
        .unwrap();
    state.menu_state.set(MenuState {
        top: view_menu,
        selected: 0,
    });
    let card_view = state
        .menu_commands()
        .into_iter()
        .find(|command| command.id == "view.cards")
        .expect("View menu offers the card presentation");
    assert_eq!(card_view.label, "Show Scene Cards");
    state.workspace = Workspace::Cards;
    assert_eq!(Workspace::Cards.title(), "Outline · Scene Cards");
    let tree_view = state
        .menu_commands()
        .into_iter()
        .find(|command| command.id == "view.cards")
        .expect("card view can return to the outline tree");
    assert_eq!(tree_view.label, "Show Outline Tree");
    assert!(
        command_palette_candidates("Analytics")
            .iter()
            .any(|command| command.id == "view.analytics")
    );
}

#[test]
fn empty_chapter_removal_and_restoration_are_visible_and_recoverable() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Empty Chapter", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| {
            matches!(
                row, OutlineRow::Chapter { id, .. } if *id == chapter
            )
        })
        .unwrap();

    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.delete-selected")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.pending_structural_node_removal.is_some());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.app.list_structural_nodes().unwrap().is_empty());
    assert_eq!(
        state.app.list_archived_structural_nodes().unwrap()[0].id,
        chapter
    );

    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.removed-nodes")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.removed_structural_nodes_list);
    assert!(
        matches!(outline_rows(&state).first(), Some(OutlineRow::Chapter { id, title, .. }) if *id == chapter && title == "Empty Chapter")
    );
    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.restore-node")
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
    assert!(!state.removed_structural_nodes_list);
    assert_eq!(state.app.list_structural_nodes().unwrap()[0].id, chapter);
    drop(state);
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .list_structural_nodes()
            .unwrap()[0]
            .title,
        "Empty Chapter"
    );
}

#[test]
fn populated_chapter_removal_rehomes_scenes_by_default_and_recovers_subtree() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let other = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Retained manuscript text.")
        .unwrap();
    let chapter_prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(chapter_prose).unwrap();
    app.save_content_unit_text(
        chapter_prose,
        Some(&prose_hash),
        "Direct chapter prose remains recoverable.",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();

    state.begin_structural_node_removal(false).unwrap();
    let dialog = state.pending_structural_node_removal.as_ref().unwrap();
    assert!(dialog.can_rehome_scenes);
    assert_eq!(dialog.choice, 0);
    assert!(dialog.keep_chapter_prose);
    assert_eq!(dialog.scene_count, 1);
    assert_eq!(dialog.content_unit_count, 1);
    state
        .finish_structural_node_removal(dialog.clone())
        .unwrap();
    assert!(state.message.contains("1 scene(s) moved to Unplaced"));
    assert!(
        state
            .message
            .contains("1 prose document(s) kept in ‘Chapter Two’")
    );
    assert!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == other)
    );
    assert!(
        !state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapter)
    );
    assert_eq!(state.app.get_scene(scene).unwrap().chapter_id, None);
    let active_prose = state.app.get_content_unit(chapter_prose).unwrap();
    assert!(!active_prose.archived);
    assert_eq!(active_prose.parent_id, Some(other));
    assert_eq!(
        state.app.load_content_unit_text(chapter_prose).unwrap().0,
        "Direct chapter prose remains recoverable."
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Retained manuscript text."
    );
    let compiled = String::from_utf8_lossy(
        &state
            .app
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .into_owned();
    assert!(!compiled.contains("Retained manuscript text."));
    assert!(compiled.contains("Direct chapter prose remains recoverable."));

    state
        .app
        .restore_latest_structural_removal(chapter)
        .unwrap();
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );
    let restored_prose = state.app.get_content_unit(chapter_prose).unwrap();
    assert!(!restored_prose.archived);
    assert_eq!(restored_prose.parent_id, Some(chapter));
    assert_eq!(
        state.app.load_content_unit_text(chapter_prose).unwrap().0,
        "Direct chapter prose remains recoverable."
    );
    let mut state = AppState::new(state.app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let dialog = state.pending_structural_node_removal.as_mut().unwrap();
    dialog.choice = 1;
    assert_eq!(dialog.target_chapters, vec![other]);
    let dialog = dialog.clone();
    state.finish_structural_node_removal(dialog).unwrap();
    assert_eq!(state.app.get_scene(scene).unwrap().chapter_id, Some(other));
    state
        .app
        .restore_latest_structural_removal(chapter)
        .unwrap();
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );

    let mut state = AppState::new(state.app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    state
        .pending_structural_node_removal
        .as_mut()
        .unwrap()
        .choice = 2;
    let dialog = state.pending_structural_node_removal.clone().unwrap();
    state.finish_structural_node_removal(dialog).unwrap();
    assert!(state.app.list_scenes(false).unwrap().is_empty());
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Retained manuscript text."
    );
    state
        .app
        .restore_latest_structural_removal(chapter)
        .unwrap();
    assert_eq!(
        state.app.get_scene(scene).unwrap().chapter_id,
        Some(chapter)
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Retained manuscript text."
    );
}

#[test]
fn delete_from_cards_routes_selected_chapter_through_outline_removal_safeguards() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    app.create_scene(chapter, "Opening", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    state.selected_card_chapter = Some((chapter, true));

    state.delete_selected_outline_item().unwrap();

    assert_eq!(
        state.focused_registered_pane().unwrap().workspace,
        Workspace::Outline
    );
    let dialog = state.pending_structural_node_removal.as_ref().unwrap();
    assert_eq!(dialog.id, chapter);
    assert_eq!(dialog.scene_count, 1);
    assert!(dialog.can_rehome_scenes);
}

#[test]
fn chapter_removal_can_explicitly_archive_owned_prose_instead_of_rehoming_it() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let destination = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Prose: keep in"));
    assert!(screen.contains("P moves it to Removed Documents"));
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    let dialog = state.pending_structural_node_removal.clone().unwrap();
    assert_eq!(dialog.choice, 1);
    state.finish_structural_node_removal(dialog).unwrap();
    let removed = state.app.get_content_unit(prose).unwrap();
    assert!(removed.archived);
    assert_eq!(removed.parent_id, Some(chapter));
    assert!(state.message.contains("retained in Removed Documents"));
    state
        .app
        .restore_latest_structural_removal(chapter)
        .unwrap();
    let restored = state.app.get_content_unit(prose).unwrap();
    assert!(!restored.archived);
    assert_eq!(restored.parent_id, Some(chapter));
    assert_ne!(chapter, destination);
}

#[test]
fn prose_only_chapter_removal_offers_prose_specific_choices() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let destination = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains("Choose how to handle the chapter prose"));
    assert!(screen.contains("Keep prose in another chapter"));
    assert!(screen.contains("Move prose to Removed Documents"));
    assert!(!screen.contains("Move scenes to Unplaced"));
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let moved = state.app.get_content_unit(prose).unwrap();
    assert!(!moved.archived);
    assert_eq!(moved.parent_id, Some(destination));
    assert!(state.message.contains("prose document(s) kept"));
}

#[test]
fn chapter_removal_dialog_previews_compile_impact_and_actions_at_80x24() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let included = app.create_scene(chapter, "Included scene", 0).unwrap();
    let excluded = app.create_scene(chapter, "Excluded scene", 1).unwrap();
    app.set_scene_included(excluded, false).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let dialog = state.pending_structural_node_removal.as_ref().unwrap();
    assert_eq!(dialog.scene_count, 2);
    assert_eq!(dialog.included_scene_count, 1);
    assert_eq!(dialog.excluded_scene_count, 1);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal
        .draw(|frame| draw_structural_node_removal_overlay(frame, &state))
        .unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(rendered.contains("2 scene(s)"), "{rendered:?}");
    assert!(
        rendered.contains("Compile impact: 1 included, 1 excluded scene(s)."),
        "{rendered:?}"
    );
    assert!(rendered.contains("Move scenes to Unplaced"), "{rendered:?}");
    assert!(
        rendered.contains("omitted until placed in a"),
        "{rendered:?}"
    );
    assert!(rendered.contains("Enter confirm"), "{rendered:?}");
    assert!(state.app.get_scene(included).is_ok());
}

#[test]
fn nonfiction_section_removal_promotes_children_and_keeps_owned_prose_recoverable() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app =
        WriterApp::create_project_with_type(&project, "Book", story_core::BookType::Nonfiction)
            .unwrap();
    let parent = app
        .create_structural_node(None, story_core::NodeKind::Section, "Part One", 0)
        .unwrap();
    let section = app
        .create_structural_node(
            Some(parent),
            story_core::NodeKind::Section,
            "Old Heading",
            0,
        )
        .unwrap();
    let child = app
        .create_structural_node(
            Some(section),
            story_core::NodeKind::Section,
            "Subsection",
            0,
        )
        .unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Old Heading prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "Keep this prose safely.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let dialog = state.pending_structural_node_removal.as_mut().unwrap();
    assert!(dialog.can_promote_children);
    assert_eq!(dialog.choice, 0);
    assert!(dialog.keep_section_prose);
    dialog.keep_section_prose = false;
    let dialog = dialog.clone();
    state.finish_structural_node_removal(dialog).unwrap();
    assert!(state.message.contains("child sections promoted to parent"));
    assert!(
        state
            .message
            .contains("1 heading prose document(s) retained in Removed Documents")
    );
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(parent)
    );
    assert!(state.app.get_content_unit(prose).unwrap().archived);
    assert_eq!(
        state.app.load_content_unit_text(prose).unwrap().0,
        "Keep this prose safely."
    );
    state
        .app
        .restore_latest_structural_removal(section)
        .unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(section)
    );
    assert!(!state.app.get_content_unit(prose).unwrap().archived);
    drop(state);
    WriterApp::open_project(&project)
        .unwrap()
        .validate_project()
        .unwrap();
}

#[test]
fn nonfiction_section_removal_can_move_subsections_to_selected_destination() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app =
        WriterApp::create_project_with_type(&project, "Book", story_core::BookType::Nonfiction)
            .unwrap();
    let source_parent = app
        .create_structural_node(None, story_core::NodeKind::Section, "Source Part", 0)
        .unwrap();
    let removed = app
        .create_structural_node(
            Some(source_parent),
            story_core::NodeKind::Section,
            "Removed Heading",
            0,
        )
        .unwrap();
    let child = app
        .create_structural_node(
            Some(removed),
            story_core::NodeKind::Section,
            "Subsection",
            0,
        )
        .unwrap();
    let destination = app
        .create_structural_node(None, story_core::NodeKind::Section, "Destination Part", 1)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == removed))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let dialog = state.pending_structural_node_removal.as_mut().unwrap();
    assert_eq!(dialog.target_sections, vec![destination]);
    dialog.choice = 1;
    let dialog = dialog.clone();
    state.finish_structural_node_removal(dialog).unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(destination)
    );
    state
        .app
        .restore_latest_structural_removal(removed)
        .unwrap();
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(removed)
    );
}

#[test]
fn nonfiction_section_removal_keeps_owned_prose_active_by_default_and_restores_it() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app =
        WriterApp::create_project_with_type(&project, "Book", story_core::BookType::Nonfiction)
            .unwrap();
    let parent = app
        .create_structural_node(None, story_core::NodeKind::Section, "Part One", 0)
        .unwrap();
    let removed = app
        .create_structural_node(
            Some(parent),
            story_core::NodeKind::Section,
            "Old Heading",
            0,
        )
        .unwrap();
    let child = app
        .create_structural_node(
            Some(removed),
            story_core::NodeKind::Section,
            "Subsection",
            0,
        )
        .unwrap();
    let existing = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part introduction",
            Some(parent),
            0,
            None,
        )
        .unwrap();
    let (_, existing_hash) = app.load_content_unit_text(existing).unwrap();
    app.save_content_unit_text(existing, Some(&existing_hash), "Part prose first.")
        .unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Old Heading prose",
            Some(removed),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(
        prose,
        Some(&prose_hash),
        "This heading prose remains in the active manuscript.",
    )
    .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == removed))
        .unwrap();
    state.begin_structural_node_removal(false).unwrap();
    let dialog = state.pending_structural_node_removal.as_ref().unwrap();
    assert!(dialog.can_promote_children);
    assert!(dialog.can_rehome_section_prose);
    assert!(dialog.keep_section_prose);
    assert_eq!(dialog.target_prose_sections, vec![parent]);
    assert_eq!(dialog.target_prose_section_index, 0);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        screen.contains("Prose: keep in ‘Part One’ and in Compile"),
        "{screen}"
    );

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.message.contains("heading prose document(s) kept"));
    assert!(
        !state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == removed)
    );
    assert_eq!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .into_iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(parent)
    );
    let active_prose = state
        .app
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .filter(|unit| unit.parent_id == Some(parent))
        .collect::<Vec<_>>();
    assert_eq!(
        active_prose.iter().map(|unit| unit.id).collect::<Vec<_>>(),
        vec![existing, prose]
    );
    let compiled = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8(compiled.bytes).unwrap();
    assert!(compiled.contains("Part prose first."));
    assert!(compiled.contains("This heading prose remains in the active manuscript."));

    state
        .app
        .restore_latest_structural_removal(removed)
        .unwrap();
    let restored = state.app.get_content_unit(prose).unwrap();
    assert_eq!(restored.parent_id, Some(removed));
    assert_eq!(restored.position, 0);
    assert_eq!(
        state.app.load_content_unit_text(prose).unwrap().0,
        "This heading prose remains in the active manuscript."
    );
    state.app.validate_project().unwrap();
}

#[test]
fn visible_section_prose_removal_and_restoration_preserve_content_and_compile_state() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Book");
    let mut app = WriterApp::create_project(&project, "Book").unwrap();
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
    app.save_content_unit_text(unit, Some(&hash), "The chapter's prose remains intact.")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Section { id, .. } if *id == section))
        .unwrap();
    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.remove-content-unit")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.pending_content_unit_removal.is_some());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.app.list_content_units(false).unwrap().len(), 1);

    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.remove-content-unit")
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
    assert!(state.app.list_content_units(false).unwrap().is_empty());
    let compiled = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        !String::from_utf8_lossy(&compiled.bytes).contains("The chapter's prose remains intact.")
    );

    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.removed-content-units")
            .unwrap(),
    );
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.removed_content_units_list);
    assert_eq!(outline_rows(&state), vec![OutlineRow::ContentUnit(unit)]);
    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu_state.set_selected(
        state
            .menu_commands()
            .iter()
            .position(|command| command.id == "document.restore-content-unit")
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

    assert!(!state.removed_content_units_list);
    let restored = state.app.get_content_unit(unit).unwrap();
    assert!(!restored.archived);
    assert_eq!(restored.parent_id, Some(section));
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Section { id, .. }) if *id == section
    ));
    assert_eq!(
        state.app.load_content_unit_text(unit).unwrap().0,
        "The chapter's prose remains intact."
    );
    let compiled = state
        .app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        String::from_utf8_lossy(&compiled.bytes).contains("The chapter's prose remains intact.")
    );
    drop(state);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_content_units(false).unwrap().len(), 1);
    assert_eq!(
        reopened.load_content_unit_text(unit).unwrap().0,
        "The chapter's prose remains intact."
    );
}

#[test]
fn project_and_chapter_progress_rows_show_targeted_word_graphs() {
    let scene = story_analysis::SceneAnalysisInput {
        scene_id: "s1".into(),
        title: "First".into(),
        chapter_id: Some("chapter-1".into()),
        structural_path: vec!["chapter-1".into()],
        actual_words: 50,
        target_words: Some(100),
        start_time: story_core::StoryTime::unknown(),
        end_time: story_core::StoryTime::unknown(),
        start_boundary: story_core::IntervalBoundary::Inclusive,
        end_boundary: story_core::IntervalBoundary::Inclusive,
        characters: vec![],
        plotlines: vec![],
        locations: vec![],
        events: vec![],
    };
    let rows = analytics_report_rows(std::slice::from_ref(&scene), Some(200), 50, 0, false);
    assert!(
        rows.iter()
            .any(|row| row.contains("Manuscript progress · 50/200 words · 25%"))
    );
    let names = BTreeMap::from([("chapter-1".to_owned(), "Opening".to_owned())]);
    let rows = analytics_chapter_progress_rows(
        std::slice::from_ref(&scene),
        &[("chapter-1".into(), 25, Some(50))],
        &names,
    );
    assert!(rows[0].contains("Chapter progress · Opening · 2 documents · 75/150 words · 50%"));
    let rows = analytics_chapter_progress_rows(&[scene], &[("chapter-1".into(), 25, None)], &names);
    assert!(rows[0].contains("75 words · target incomplete (1/2 documents set)"));
    let rows = analytics_chapter_progress_rows(&[], &[("chapter-1".into(), 25, Some(0))], &names);
    assert!(rows[0].contains("25 words · target is zero; percentage unavailable"));
    let rows =
        analytics_chapter_progress_rows(&[], &[("chapter-1".into(), 150, Some(100))], &names);
    assert!(rows[0].contains("150/100 words · 150%"));
    let rows = analytics_report_rows(&[], Some(0), 50, 0, false);
    assert!(
        rows.iter()
            .any(|row| row.contains("target is zero; percentage unavailable"))
    );
    let rows = analytics_report_rows(&[], None, 50, 0, false);
    assert!(rows.iter().any(|row| row.contains("target not set")));
}

#[test]
fn outline_commands_create_move_rename_and_preserve_scene_content() {
    let dir = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState {
        app,
        project_session: ProjectSessionState::default(),
        pending_system_print: None,
        scenes: Vec::new(),
        removed_scene_rows: Vec::new(),
        outline_movement: OutlineMovementState::default(),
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
        custom_metadata_state: CustomMetadataState::default(),
        tutorial_preferences_path: user_tutorial_preferences_path(),
        tutorial_progress_label: None,
        command_palette_state: CommandPaletteSession::default(),
        width: 80,
        editor_focus_mode: false,
        writing_activity: WritingActivityState::default(),
        pending_reading_removal: None,
        pending_scene_removal: None,
        pending_content_unit_removal: None,
        pending_structural_node_removal: None,
        pending_series_book_removal: None,
        scrivener_import: None,
        series_form: None,
        book_type_dialog: None,
        recent_project_picker: None,
        recent_projects: RecentProjectsState::default(),
        file_browser_location: FileBrowserLocationState::default(),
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
        project_transition: ProjectTransitionState::default(),
        pending_command_sequence: None,
        keybinding_manager: None,
        clipboard: String::new(),
        format_clipboard: None,
        outline_clipboard_state: OutlineClipboardState::default(),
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
        kill_ring_state: KillRingState::default(),
        macro_preview: None,
        find_replace_state: FindReplaceState::default(),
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
        writing_challenge: WritingChallengeState::default(),
        menu_state: MenuInteractionState::default(),
        pane_navigation: PaneNavigationState::default(),
        pane_states: PaneStates::for_workspace(Workspace::Outline),
        pane_layout: None,
        restore_pane_layout: None,
        pane_layout_state: PaneLayoutState::default(),
    };
    state.editor.saved_hash = String::new();
    state.editor.dirty = false;
    state.editor.undo_stack = Vec::new();
    state.editor.redo_stack = Vec::new();
    state.cursor = (0, 0);
    state.scroll = 0;
    state.editor_selection = None;
    let execute = |state: &mut AppState, command: String| {
        state.mode = Some(':');
        state.prompt = command;
        state.command().unwrap();
    };
    let character = state.app.create_character("Mara Venn").unwrap();
    execute(
        &mut state,
        format!("character-set {character} preferred_name | Mara"),
    );
    execute(
        &mut state,
        format!("character-set {character} goals | Find the missing atlas"),
    );
    execute(
        &mut state,
        format!("character-alias {character} | The Cartographer"),
    );
    execute(&mut state, format!("character-profile {character}"));
    assert!(state.message.contains("Find the missing atlas"));
    assert!(state.message.contains("The Cartographer"));
    assert!(state.app.get_character(character).unwrap().preferred_name == "Mara");

    execute(&mut state, "section Act I".into());
    let section = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.kind == "section")
        .unwrap()
        .id;
    execute(&mut state, format!("subchapter {section} Chapter One"));
    let chapter_one = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Chapter One")
        .unwrap()
        .id;
    execute(&mut state, format!("scene {chapter_one} Opening"));
    let scene = state.app.list_scenes(false).unwrap()[0].scene.id;
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "The story begins.")
        .unwrap();
    let character = state.app.create_character("Mara").unwrap();
    state
        .app
        .link_character(scene, character, story_core::ParticipationRole::Pov)
        .unwrap();
    execute(&mut state, format!("subchapter {section} Chapter Two"));
    let chapter_two = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Chapter Two")
        .unwrap()
        .id;
    execute(&mut state, format!("move {scene} {chapter_two} 0"));
    execute(&mut state, format!("rename {scene} Arrival"));
    let result = state.app.get_scene(scene).unwrap();
    assert_eq!(result.scene.title, "Arrival");
    assert_eq!(result.chapter_id, Some(chapter_two));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "The story begins."
    );
    assert_eq!(
        state.app.analytics_dataset().unwrap()[0].characters[0].id,
        character.to_string()
    );
    execute(&mut state, "process-only export".into());
    assert!(state.message.contains("Compile:Complete"));
    assert!(state.message.contains("Export:Complete"));
    assert!(state.message.contains("WordCount:NotSelected"));
    assert!(
        !dir.path()
            .join("Novel/.writers-ide/processing/word-count.txt")
            .exists()
    );
}

#[test]
fn new_nonfiction_project_opens_chapter_outline_without_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    {
        let browser = state.file_browser.as_mut().unwrap();
        browser.current_dir = directory.path().to_owned();
        browser.entries = file_browser_entries(directory.path()).unwrap();
    }
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
        .unwrap();
    assert!(state.message.contains("Non-fiction"));
    assert_eq!(state.file_browser.as_ref().unwrap().name, "My Book");
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();

    assert_eq!(
        state.app.get_project().unwrap().book_type,
        story_core::BookType::Nonfiction
    );
    assert!(state.app.project_root().starts_with(staged_projects_root()));
    assert!(is_staged_project(state.app.project_root()));
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(state.app.list_scenes(false).unwrap().is_empty());
    assert!(state.app.list_content_units(false).unwrap().is_empty());
}

#[test]
fn structural_undo_and_redo_are_available_without_opening_a_manuscript() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let removal = app.archive_structural_subtree(section).unwrap();

    let mut state = AppState::new(app, default_bindings());
    assert_ne!(state.workspace, Workspace::Editor);
    let undo = command_by_id("edit.undo").unwrap();
    assert_eq!(state.command_disabled_reason(undo), None);
    state.open_menu_category(1);
    let undo_index = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "edit.undo")
        .unwrap();
    state.menu_state.set_selected(undo_index);
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .app
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == section)
    );
    assert!(
        state
            .app
            .list_scenes(false)
            .unwrap()
            .iter()
            .any(|item| item.scene.id == scene)
    );
    assert!(state.message.contains("Removed structure restored"));

    let redo = command_by_id("edit.redo").unwrap();
    assert_eq!(state.command_disabled_reason(redo), None);
    state.open_menu_category(1);
    let redo_index = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "edit.redo")
        .unwrap();
    state.menu_state.set_selected(redo_index);
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.app.list_structural_nodes().unwrap().is_empty());
    assert!(state.app.list_scenes(false).unwrap().is_empty());
    assert_eq!(
        state.app.latest_structural_removal(false).unwrap(),
        Some((removal, section))
    );
    assert!(state.message.contains("Removed structure redone"));
}

#[test]
fn unified_outline_states_inclusion_and_unplaced_position_separately_from_selection() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let included = app.create_scene(chapter, "Included Scene", 0).unwrap();
    let excluded = app.create_scene(chapter, "Excluded Scene", 1).unwrap();
    let unplaced = app.create_unplaced_scene("Unplaced Scene").unwrap();
    app.set_scene_included(excluded, false).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    let rows = workspace_items(&state);
    assert!(rows.iter().any(|row| row.contains("Included Scene")));
    assert!(
        rows.iter()
            .any(|row| row.contains("[excluded]") && row.contains("Excluded Scene"))
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Unplaced Scene") && row.contains("Unplaced"))
    );
    assert!(
        !rows
            .iter()
            .any(|row| row.contains(&included.to_string()) || row.contains(&unplaced.to_string()))
    );
}

#[test]
fn escape_from_outline_open_returns_to_origin_and_idle_escape_stays_there() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scenes = (0..12)
        .map(|index| {
            app.create_scene(chapter, &format!("Scene {index}"), index)
                .unwrap()
        })
        .collect::<Vec<_>>();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    let selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Scene(id) if *id == scenes[6]))
        .unwrap();
    state.selected = selected;
    state.scroll = selected.saturating_sub(3);
    let original_scroll = state.scroll;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::Editor);
    let focused_pane = state.pane_states.focused_id();
    let opened_scene = state.focused_scene_id();
    let editor_content = state.selected_scene();

    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.pane_states.focused_id(), focused_pane);
    let outline_pane = state.focused_registered_pane().unwrap();
    assert_eq!(outline_pane.selected, selected);
    assert_eq!(outline_pane.scroll, original_scroll);
    assert!(
        state
            .editor
            .get_buffer(&format!("scene:{}", opened_scene.unwrap()))
            .is_some()
    );
    assert!(!editor_content.is_empty());
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.focused_registered_pane().unwrap().selected, selected);
}

#[test]
fn empty_outline_reference_explains_first_structural_actions() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Empty"), "Empty").unwrap();
    let rendered = outline_reference_text(&app).unwrap();
    assert!(rendered.contains("No structural outline entries yet."));
    assert!(rendered.contains("Insert: new scene"));
    assert!(rendered.contains("Alt+Insert: new chapter"));
    assert!(rendered.contains("Alt+Shift+Insert: new section"));
    assert!(rendered.contains("Outline menu"));
}

#[test]
fn independent_outline_pane_restores_selection_by_identity_after_rows_shift() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;
    state.refresh().unwrap();
    state.selected = 0;
    state.pane_states.get_mut(1).unwrap().workspace = Workspace::Outline;

    let mut layout = pane_layout::PaneLayout::default();
    let second_pane = layout
        .split(
            1,
            pane_layout::Orientation::Vertical,
            5_000,
            state.pane_layout_state.bounds(),
            18,
            6,
        )
        .unwrap();
    state.pane_states.push(PaneState {
        pane_id: second_pane,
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
        workspace: Workspace::Outline,
        selected: 2,
        analytics_expanded_categories: BTreeSet::new(),
        analytics_results_focused: false,
        analytics_selected_result: None,
        custom_analytics_report: None,
        analytics_selection_snapshot: None,
        selection_key: Some(format!("scene:{later}")),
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
        title: "Outline".into(),
        content: String::new(),
        editor_viewport_width: 78,
        editor_viewport_height: 18,
        editor_screen_area: Rect::default(),
        scroll: 2,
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
    state.pane_layout = Some(layout);

    state
        .app
        .create_scene(chapter, "Inserted Ahead", 1)
        .unwrap();
    state.refresh().unwrap();
    let unfocused_outline = state.pane_states.get(second_pane).unwrap();
    assert_eq!(
        selected_scene_for_pane(&state, unfocused_outline),
        Some(later),
        "refresh must preserve the unfocused Outline selection by identity"
    );
    assert_eq!(
        unfocused_outline.scroll, 4,
        "refresh must keep the Outline viewport anchored to the same row"
    );
    assert!(state.focus_manual_pane(second_pane));

    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.active_scene(), Some(later));
    assert_eq!(state.selected, 4);
    assert_ne!(state.active_scene(), Some(first));

    state.save_session().unwrap();
    let session_path = state.session_path();
    let mut saved_session: serde_json::Value =
        serde_json::from_slice(&fs::read(&session_path).unwrap()).unwrap();
    // A newer session may retain legacy top-level fields for backwards
    // compatibility. They must not override the focused pane's stable
    // view record when that record is available.
    saved_session["workspace"] = serde_json::json!("Dashboard");
    saved_session["selected"] = serde_json::json!(0);
    saved_session["selected_scene"] = serde_json::json!(first.to_string());
    fs::write(
        &session_path,
        serde_json::to_vec_pretty(&saved_session).unwrap(),
    )
    .unwrap();

    let reopened_app = WriterApp::open_project(&project).unwrap();
    let mut reopened = AppState::new(reopened_app, default_bindings());
    reopened.restore_session().unwrap();
    assert!(reopened.pane_states.focused_id() != 1);
    assert_eq!(reopened.workspace, Workspace::Outline);
    assert_eq!(reopened.active_scene(), Some(later));
}
