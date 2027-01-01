use super::*;

#[test]
fn imported_unicode_feedback_accepts_json_and_scrivener_warning_summaries() {
    assert_eq!(
            imported_unicode_feedback(
                r#"["Source warning","Unicode review: 2 unusual character occurrence(s) were preserved; use Tools > Inspect Unicode after import"]"#
            )
            .as_deref(),
            Some("Unicode review: 2 · Tools > Inspect Unicode")
        );
    assert_eq!(
            imported_unicode_feedback(
                "5 binder items; warnings: Unicode import policy applied 1 safe spacing change(s); 0 occurrence(s) remain for review"
            )
            .as_deref(),
            Some("Unicode normalised: 1 · review: 0")
        );
    assert_eq!(imported_unicode_feedback("[]"), None);
}

#[test]
fn insert_cross_reference_uses_the_current_scene_and_a_guided_target_picker() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let source = app.create_scene(chapter, "Opening", 0).unwrap();
    let target = app.create_scene(chapter, "Discovery", 1).unwrap();
    let (_, target_hash) = app.load_scene_text(target).unwrap();
    app.save_scene_text(
        target,
        Some(&target_hash),
        "They found the sealed letter in the desk.",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    assert_eq!(
        state.command_disabled_reason(command_by_id("xref.create").unwrap()),
        Some("Open or select a manuscript Scene first")
    );
    state.set_focused_scene_identity(source);
    assert_eq!(
        state.command_disabled_reason(command_by_id("xref.create").unwrap()),
        None
    );
    let insert = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Insert")
        .unwrap();
    state.menu = Some(MenuState {
        top: insert,
        selected: 0,
    });
    let selected = state
        .menu_commands()
        .iter()
        .position(|command| command.id == "xref.create")
        .expect("Cross-Reference is directly available from Insert");
    state.menu = Some(MenuState {
        top: insert,
        selected,
    });
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let form = state.series_form.as_ref().unwrap();
    assert_eq!(form.kind, SeriesFormKind::CreateCrossReference);
    assert_eq!(
        form.selected_entities,
        [story_core::EntityRef::Scene(source)]
    );
    assert_eq!(
        form.entity_choices,
        [
            (
                "Chapter · Chapter".to_owned(),
                story_core::EntityRef::Structural(chapter)
            ),
            (
                "Scene · Discovery".to_owned(),
                story_core::EntityRef::Scene(target)
            )
        ]
    );
    state.series_form.as_mut().unwrap().selected_choice = 1;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    for character in "See the discovery".chars() {
        if character == 'S' {
            // Enter the exact destination phrase before its display label.
            for passage_character in "sealed letter".chars() {
                handle(
                    &mut state,
                    KeyEvent::new(KeyCode::Char(passage_character), KeyModifiers::NONE),
                )
                .unwrap();
            }
            handle(
                &mut state,
                KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            )
            .unwrap();
        }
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
    let links = state
        .app
        .outgoing_links(story_core::EntityRef::Scene(source))
        .unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].target, story_core::EntityRef::Scene(target));
    assert_eq!(links[0].kind, story_core::LinkKind::Navigates);
    assert_eq!(links[0].label, "See the discovery");
    let target_anchor = links[0].target_anchor.expect("destination passage anchor");
    assert!(
        state
            .app
            .list_passage_anchors(target)
            .unwrap()
            .iter()
            .any(|anchor| anchor.id == target_anchor && anchor.quote == "sealed letter")
    );
    assert!(
        state
            .message
            .contains("Created publication cross-reference")
    );

    state.start_series_form("xref.create").unwrap();
    assert_eq!(
        state.series_form.as_ref().unwrap().entity_choices[0].1,
        story_core::EntityRef::Structural(chapter)
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    enter_series_form_values(&mut state, &["", "See the chapter"]).unwrap();
    let links = state
        .app
        .outgoing_links(story_core::EntityRef::Scene(source))
        .unwrap();
    assert!(links.iter().any(|link| {
        link.kind == story_core::LinkKind::Navigates
            && link.target == story_core::EntityRef::Structural(chapter)
            && link.label == "See the chapter"
    }));
}

#[test]
fn ambiguous_cross_reference_target_phrase_creates_no_link_or_anchor() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let source = app.create_scene(chapter, "Opening", 0).unwrap();
    let target = app.create_scene(chapter, "Discovery", 1).unwrap();
    let (_, hash) = app.load_scene_text(target).unwrap();
    app.save_scene_text(
        target,
        Some(&hash),
        "The letter was sealed. The letter was hidden.",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.set_focused_scene_identity(source);
    state.start_series_form("xref.create").unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    for character in "letter".chars() {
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
    for character in "Read onward".chars() {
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
    assert!(state.message.contains("occurs more than once"));
    assert!(
        state
            .app
            .outgoing_links(story_core::EntityRef::Scene(source))
            .unwrap()
            .is_empty()
    );
    assert!(
        state.app.list_passage_anchors(target).unwrap().is_empty(),
        "ambiguous target selection must not leave an orphan anchor"
    );
}

#[test]
fn sanitized_scrivener_series_wizard_previews_maps_and_imports_without_touching_source() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/tests/fixtures/scrivener-windows-311/Windows Regression.scriv");
    let root = tempfile::tempdir().unwrap();
    let series_root = root.path().join("Series");
    let initial = WriterApp::create_project(root.path().join("Initial"), "Initial").unwrap();
    let mut state = AppState::new(initial, default_bindings());
    disable_close_backup_for_unit_test(&mut state);
    select_series_menu_action(&mut state, "series.create").unwrap();
    enter_series_form_values(&mut state, &[series_root.to_str().unwrap(), "Series"]).unwrap();
    assert_eq!(
        state.selected_series_root.as_deref(),
        Some(series_root.as_path())
    );
    let source_before = story_import::inspect_scrivener_project(&fixture)
        .unwrap()
        .source_fingerprint;
    state
        .start_scrivener_import(fixture.clone(), "Book-01".into(), "Book One".into())
        .unwrap();
    assert_eq!(state.workspace, Workspace::Series);
    assert!(!workspace_items(&state).is_empty());
    assert!(state.scrivener_import.is_some());

    use story_import::ScrivenerDestinationKind as Kind;
    let mapping_items = state
        .scrivener_import
        .as_ref()
        .unwrap()
        .inventory
        .items
        .iter()
        .map(|item| {
            (
                item.source_document_id.clone(),
                item.type_code.clone(),
                item.area.clone(),
            )
        })
        .collect::<Vec<_>>();
    for (source_document_id, type_code, area) in mapping_items {
        let decision = state
            .scrivener_import
            .as_mut()
            .unwrap()
            .plan
            .decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == source_document_id)
            .unwrap();
        match type_code.as_deref() {
            Some("DraftFolder") => decision.destination_kind = Kind::Unmapped,
            Some("Text") if area == "manuscript" => {
                decision.destination_kind = Kind::Scene;
            }
            Some("ResearchFolder") => decision.destination_kind = Kind::Research,
            _ => {
                decision.destination_kind = Kind::Skip;
                decision.include_in_import = false;
            }
        }
    }
    let draft_index = state
        .scrivener_import
        .as_ref()
        .unwrap()
        .inventory
        .items
        .iter()
        .position(|item| item.type_code.as_deref() == Some("DraftFolder"))
        .unwrap();
    state.selected = draft_index;
    while state.scrivener_import.as_ref().unwrap().plan.decisions[draft_index].destination_kind
        != Kind::Chapter
    {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
        )
        .unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL),
    )
    .unwrap();
    assert!(state.scrivener_import.is_none());
    assert_eq!(state.app.get_project().unwrap().title, "Book One");
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 1);
    let scene = state.app.list_scenes(false).unwrap().remove(0).scene.id;
    let text = state.app.load_scene_text(scene).unwrap().0;
    assert!(text.contains("**bold**"));
    assert!(text.contains("*italic*"));
    assert_eq!(
        story_import::inspect_scrivener_project(&fixture)
            .unwrap()
            .source_fingerprint,
        source_before
    );
    let report = state
        .app
        .project_root()
        .join("exports/scrivener-import-report.json");
    assert!(report.is_file());
    let series = story_series::SeriesStore::open(&series_root).unwrap();
    assert_eq!(series.list_books().unwrap().len(), 1);

    // Book 3 is created through the same menu form and immediately accepts
    // chapter-level prose without requiring a scene or plot metadata. The
    // import switched AppState and reloaded default close-backup settings;
    // this unit test does not run the production backup worker.
    disable_close_backup_for_unit_test(&mut state);
    select_series_menu_action(&mut state, "series.new-book").unwrap();
    enter_series_form_values(&mut state, &["Book-03", "Book Three"]).unwrap();
    assert_eq!(state.app.get_project().unwrap().title, "Book Three");
    let chapter = state.app.create_chapter(None, "Chapter 1", 0).unwrap();
    let prose = state
        .app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = state.app.load_content_unit_text(prose).unwrap();
    state
        .app
        .save_content_unit_text(prose, Some(&hash), "Book Three begins here.")
        .unwrap();
    drop(state);
    let reopened = WriterApp::open_project(series_root.join("Book-03")).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 0);
    assert_eq!(reopened.list_content_units(false).unwrap().len(), 1);
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Book Three begins here."
    );
    assert_eq!(
        story_series::SeriesStore::open(&series_root)
            .unwrap()
            .list_books()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn standalone_scrivener_import_works_without_series_and_preserves_source() {
    fn copy_tree(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).unwrap();
        for entry in fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let output = destination.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &output);
            } else {
                fs::copy(entry.path(), output).unwrap();
            }
        }
    }
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/tests/fixtures/scrivener-windows-311/Windows Regression.scriv");
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("Windows Regression.scriv");
    copy_tree(&fixture, &source);
    let before = story_import::inspect_scrivener_project(&source)
        .unwrap()
        .source_fingerprint;
    let initial = WriterApp::create_project(root.path().join("Initial"), "Initial").unwrap();
    let mut state = AppState::new(initial, default_bindings());
    state
        .start_scrivener_import_standalone(source.clone())
        .unwrap();
    assert!(state.selected_series_root.is_none());
    assert!(state.scrivener_import.is_none());
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(state.temporary_project);
    assert!(state.message.contains("temporary workspace"));

    assert_eq!(state.app.get_project().unwrap().title, "Windows Regression");
    let prose_units = state.app.list_content_units(false).unwrap();
    assert_eq!(prose_units.len(), 1);
    let imported_text = state
        .app
        .load_content_unit_text(prose_units[0].id)
        .unwrap()
        .0;
    assert!(
        imported_text.contains("quiet, generic scene"),
        "{imported_text:?}"
    );
    assert_eq!(
        story_import::inspect_scrivener_project(&source)
            .unwrap()
            .source_fingerprint,
        before
    );
    assert!(
        state
            .app
            .project_root()
            .join("exports/scrivener-import-report.json")
            .is_file()
    );
    assert!(is_staged_project(state.app.project_root()));
    assert!(story_series::SeriesStore::open_for_book(state.app.project_root()).is_err());
}

#[test]
fn standalone_scrivener_import_command_opens_shared_file_browser() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-scrivener")
        .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::ImportScrivenerSource
    );
    assert!(
        state
            .message
            .contains("Enter opens a folder or imports a Scrivener project")
    );
}

#[test]
fn normal_scrivener_browser_f5_imports_selected_project_without_review_confirmation() {
    fn copy_tree(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).unwrap();
        for entry in fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let output = destination.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &output);
            } else {
                fs::copy(entry.path(), output).unwrap();
            }
        }
    }

    let root = tempfile::tempdir().unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/tests/fixtures/scrivener-windows-311/Windows Regression.scriv");
    let source = root.path().join("Windows Regression.scriv");
    copy_tree(&fixture, &source);
    let staged_root = staged_projects_root();
    let _ = fs::remove_dir_all(&staged_root);
    let app = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    state.function_bindings.push((5, Workspace::Characters));
    state
        .dispatch_registered_command_id("file.import-scrivener")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = root.path().to_owned();
    browser.entries = vec![("Windows Regression.scriv".into(), true)];
    browser.selected = 0;
    browser.focus = 0;

    handle(&mut state, KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)).unwrap();

    assert!(state.file_browser.is_none(), "{}", state.message);
    assert!(state.scrivener_import.is_none());
    assert_eq!(state.workspace, Workspace::Outline);
    assert_eq!(state.app.get_project().unwrap().title, "Windows Regression");
    assert!(state.temporary_project);
    assert!(state.message.contains("temporary workspace"));
    drop(state);
    let _ = fs::remove_dir_all(staged_root);
}

#[test]
fn pressing_enter_on_scrivener_manifest_opens_import_preview() {
    fn copy_tree(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).unwrap();
        for entry in fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let output = destination.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &output);
            } else {
                fs::copy(entry.path(), output).unwrap();
            }
        }
    }

    let root = tempfile::tempdir().unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/tests/fixtures/scrivener-windows-311/Windows Regression.scriv");
    let source = root.path().join("Regression.scriv");
    copy_tree(&fixture, &source);
    let current = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(current, default_bindings());
    state
        .dispatch_registered_command_id("file.import-scrivener-current")
        .unwrap();
    let manifest_name = "Windows Regression.scrivx";
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = source.clone();
    browser.entries = file_browser_entries(&source).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|entry| entry.0 == manifest_name)
        .unwrap();
    // Reproduce the name-field focus shown in the Alpha UAT screenshot.
    browser.focus = 2;
    state.message = "Enter previews the selected Scrivener manifest".into();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let screen = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(screen.contains(manifest_name));
    assert!(screen.contains("Enter previews the selected Scrivener manifest"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert!(state.file_browser.is_none());
    let preview = state.scrivener_import.as_ref().unwrap();
    assert_eq!(preview.target, ScrivenerImportTarget::CurrentProject);
    assert!(!preview.inventory.items.is_empty());
    assert!(state.message.contains("Add to current project preview"));
    assert!(source.join(manifest_name).is_file());
}

#[test]
fn scrivener_import_into_current_project_uses_shared_browser() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-scrivener-current")
        .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::ImportScrivenerCurrent
    );
}

#[test]
fn scrivener_import_into_current_project_preserves_existing_scene_and_prose() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/tests/fixtures/scrivener-windows-311/Windows Regression.scriv");
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Existing Chapter", 0).unwrap();
    let existing_scene = app.create_scene(chapter, "Existing Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(existing_scene).unwrap();
    app.save_scene_text(
        existing_scene,
        Some(&hash),
        "Existing manuscript stays intact.",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    let source_hash = story_import::inspect_scrivener_project(&fixture)
        .unwrap()
        .source_fingerprint;
    state
        .start_scrivener_import_current(fixture.clone())
        .unwrap();

    use story_import::ScrivenerDestinationKind as Kind;
    let mappings = state
        .scrivener_import
        .as_ref()
        .unwrap()
        .inventory
        .items
        .iter()
        .map(|item| {
            (
                item.source_document_id.clone(),
                item.type_code.clone(),
                item.area.clone(),
            )
        })
        .collect::<Vec<_>>();
    for (source_id, type_code, area) in mappings {
        let decision = state
            .scrivener_import
            .as_mut()
            .unwrap()
            .plan
            .decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == source_id)
            .unwrap();
        match type_code.as_deref() {
            Some("DraftFolder") => decision.destination_kind = Kind::Unmapped,
            Some("Text") if area == "manuscript" => decision.destination_kind = Kind::Scene,
            Some("ResearchFolder") => decision.destination_kind = Kind::Research,
            _ => {
                decision.destination_kind = Kind::Skip;
                decision.include_in_import = false;
            }
        }
    }
    let draft_index = state
        .scrivener_import
        .as_ref()
        .unwrap()
        .inventory
        .items
        .iter()
        .position(|item| item.type_code.as_deref() == Some("DraftFolder"))
        .unwrap();
    state.scrivener_import.as_mut().unwrap().plan.decisions[draft_index].destination_kind =
        Kind::Chapter;

    state.commit_scrivener_import().unwrap();
    assert!(state.scrivener_import.is_none());
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 2);
    assert_eq!(
        state.app.load_scene_text(existing_scene).unwrap().0,
        "Existing manuscript stays intact."
    );
    assert!(state.message.contains("existing prose retained"));
    assert_eq!(
        story_import::inspect_scrivener_project(&fixture)
            .unwrap()
            .source_fingerprint,
        source_hash
    );
    let reports = fs::read_dir(state.app.project_root().join("exports"))
        .unwrap()
        .filter_map(Result::ok)
        .any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("scrivener-import-report-")
        });
    assert!(reports);
}

#[test]
fn series_scrivener_import_uses_shared_browser_when_a_series_exists() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let series = story_series::SeriesStore::create(root.path().join("Series"), "Series").unwrap();
    state.selected_series_root = Some(series.root().to_owned());
    select_series_menu_action(&mut state, "series.import-scrivener").unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::ImportScrivenerSeries
    );
}

#[test]
fn displayed_menu_routes_dispatch_show_source_and_compile_export() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A short scene.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let view_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "View")
        .unwrap();
    state.menu = Some(MenuState {
        top: view_menu,
        selected: 0,
    });
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE))
        .unwrap();
    assert!(
        !state
            .focused_registered_pane()
            .unwrap()
            .display
            .rendered_markdown
    );

    let publish_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Publish")
        .unwrap();
    state.menu = Some(MenuState {
        top: publish_menu,
        selected: 0,
    });
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE))
        .unwrap();
    assert!(matches!(
        state.file_browser.as_ref().map(|browser| &browser.purpose),
        Some(FileBrowserPurpose::Compile(_))
    ));
}

#[test]
fn command_registry_has_stable_unique_ids_and_compile_taxonomy() {
    let registry = command_registry();
    for id in [
        "character.create",
        "character.edit-selected",
        "character.delete-selected",
        "character.open-scenes",
        "character.relationship-matrix",
        "character.relationship-edit",
        "character.relationship-delete",
    ] {
        assert!(command_by_id(id).is_some(), "{id} must be registered");
        assert!(
            CHARACTER_MENU_COMMANDS.contains(&id),
            "{id} must be available in the contextual Characters menu"
        );
    }
    assert_eq!(
        menu_category(&command_by_id("view.character-reference").unwrap()),
        "View"
    );
    let directory = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.open_menu_category(NAVIGATE_MENU_INDEX);
    assert!(
        state
            .menu_commands()
            .iter()
            .any(|command| command.id == "view.characters"),
        "Characters workspace must be reachable from the Navigate menu"
    );
    let bulk = command_by_id("document.insert-multiple").unwrap();
    assert_eq!(bulk.category, "Outline");
    assert!(bulk.palette_aliases.contains(&"generate chapters"));
    let goal_command = command_by_id("writing.goal-create").unwrap();
    assert_eq!(goal_command.category, "Analysis");
    assert!(!goal_command.takes_arguments);
    assert_eq!(goal_command.palette_prefix, Some("writing-goal-create"));
    let analysis_menu = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Analysis")
        .unwrap();
    state.open_menu_category(analysis_menu);
    assert!(
        state
            .menu_commands()
            .iter()
            .any(|command| command.id == "writing.goal-create")
    );
    state
        .dispatch_registered_command_id("writing.goal-create")
        .unwrap();
    let form = state.series_form.as_ref().unwrap();
    assert_eq!(form.kind, SeriesFormKind::CreateWritingGoal);
    assert_eq!(form.kind.fields().len(), 8);
    assert_eq!(
        command_by_id("project.book-metadata").unwrap().category,
        "Outline"
    );
    assert_eq!(
        command_by_id("edit.document-start")
            .unwrap()
            .default_shortcuts,
        &["Ctrl+Home"]
    );
    assert_eq!(
        command_by_id("edit.document-end")
            .unwrap()
            .default_shortcuts,
        &["Ctrl+End"]
    );
    assert_eq!(
        command_by_id("menu.main").unwrap().default_shortcuts,
        &["Ctrl+/", "Alt+M", "F10"]
    );
    assert_eq!(
        format_key_event(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL)),
        "Ctrl+/"
    );
    assert_eq!(
        command_by_id("extract.dismiss").unwrap().palette_prefix,
        Some("dismiss")
    );
    assert_eq!(
        command_by_id("extract.review").unwrap().palette_prefix,
        Some("proposals")
    );
    assert_eq!(
        command_by_id("search.occur").unwrap().palette_prefix,
        Some("occur")
    );
    assert_eq!(
        command_by_id("search.grep").unwrap().palette_prefix,
        Some("grep")
    );
    assert_eq!(
        command_by_id("window.move-reference-earlier")
            .unwrap()
            .palette_prefix,
        Some("reference-move-earlier")
    );
    assert_eq!(
        command_by_id("window.move-reference-later")
            .unwrap()
            .palette_prefix,
        Some("reference-move-later")
    );
    let ids = registry
        .iter()
        .map(|command| command.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(ids.len(), registry.len());
    let mut aliases = BTreeSet::new();
    let duplicate_aliases = registry
        .iter()
        .flat_map(|command| {
            command
                .palette_aliases
                .iter()
                .copied()
                .chain(command.palette_prefix)
        })
        .filter(|alias| !aliases.insert(*alias))
        .collect::<Vec<_>>();
    assert!(
        duplicate_aliases.is_empty(),
        "duplicate palette aliases: {duplicate_aliases:?}"
    );
    let compile = command_by_id("compile.run").unwrap();
    assert_eq!(compile.label, "Compile");
    assert_eq!(compile.category, "Compile");
    let spellcheck = command_by_id("analysis.spellcheck").unwrap();
    assert_eq!(spellcheck.category, "Review");
    assert_eq!(
        task_group_for_command(spellcheck),
        "Proofreading & Diagnostics"
    );
    assert_eq!(command_palette_invocation("process").unwrap().0, compile);
    assert_eq!(
        command_palette_invocation("compile-format").unwrap().0.id,
        "compile.format"
    );
    assert_eq!(
        command_by_id("compile.preview-output")
            .unwrap()
            .palette_prefix,
        Some("compile-preview")
    );
    assert_eq!(
        command_by_id("compile.open-output-directory")
            .unwrap()
            .palette_prefix,
        Some("compile-open-directory")
    );
    assert_eq!(
        command_by_id("project.template-save")
            .unwrap()
            .palette_prefix,
        Some("project-template-save")
    );
    assert_eq!(
        command_palette_invocation("compile-config").unwrap().0.id,
        "compile.configuration"
    );
    assert_eq!(
        command_palette_invocation("compile-results").unwrap().0.id,
        "compile.results"
    );
    assert_eq!(
        command_palette_invocation("review-merge").unwrap().0.id,
        "review.merge"
    );
    assert_eq!(
        command_by_id("compile.selected").unwrap().category,
        "Compile"
    );
    assert_eq!(
        command_palette_invocation("git-history").unwrap().0.id,
        "git.history"
    );
    assert_eq!(
        command_palette_invocation("git-remotes").unwrap().0.id,
        "git.remotes"
    );
    assert_eq!(
        command_palette_invocation("git-back-up backup main")
            .unwrap()
            .0
            .id,
        "git.back-up"
    );
    assert_eq!(
        command_palette_invocation("git-retrieve backup main")
            .unwrap()
            .0
            .id,
        "git.retrieve"
    );
    assert_eq!(
        command_palette_invocation("git-auto-snapshot-exit on")
            .unwrap()
            .0
            .id,
        "git.snapshot-on-exit"
    );
    assert_eq!(
        command_palette_invocation("git-snapshot Before edits")
            .unwrap()
            .0
            .id,
        "git.snapshot"
    );
    for (invocation, expected) in [
        ("snippet greet ${cursor}", "edit.snippet-save"),
        ("snippet-insert greet", "edit.snippet-insert"),
        ("register-save a", "edit.register-save"),
        ("multi-insert 0,4 x", "edit.multi-insert"),
        ("macro upper", "edit.macro"),
    ] {
        assert_eq!(
            command_palette_invocation(invocation).unwrap().0.id,
            expected
        );
    }
    assert_eq!(
        command_palette_invocation("process-only").unwrap().0.action,
        CommandAction::ProcessSelected {
            expand_transclusions: false
        }
    );
    let (selected, arguments) =
        command_palette_invocation("process-only export,continuity").unwrap();
    assert_eq!(
        selected.action,
        command_by_id("compile.selected").unwrap().action
    );
    assert_eq!(arguments, Some("export,continuity"));
    assert!(command_palette_invocation("compile extra-arguments").is_none());
    let (move_scene, move_args) = command_palette_invocation(
        "move 00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002 0",
    )
    .unwrap();
    assert_eq!(move_scene.id, "scene.move");
    assert_eq!(move_scene.action, CommandAction::LegacyPalette);
    assert_eq!(
        move_args,
        Some("00000000-0000-0000-0000-000000000001 00000000-0000-0000-0000-000000000002 0")
    );
    assert_eq!(
        command_palette_invocation("proposals").unwrap().0.id,
        "extract.review"
    );
    let (dismiss, dismiss_args) = command_palette_invocation("dismiss review.json 2").unwrap();
    assert_eq!(dismiss.id, "extract.dismiss");
    assert_eq!(dismiss_args, Some("review.json 2"));
}

#[test]
fn new_scene_command_from_selectable_book_creates_and_compiles_a_direct_book_scene() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Outline;

    let outline = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Outline")
        .unwrap();
    state.open_menu_category(outline);
    let command = state
        .menu_visible_entries()
        .iter()
        .position(|spec| spec.id == "scene.create")
        .unwrap();
    state.menu.as_mut().unwrap().selected = command;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('N'));
    assert!(state.prompt.is_empty());
    assert!(state.message.contains("directly in the Book"));

    for character in "A Room with a View".chars() {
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
    let created = state
        .app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|scene| scene.scene.title == "A Room with a View")
        .expect("scene title should create an independent scene document");
    assert_eq!(created.chapter_id, None);
    assert_eq!(state.workspace, Workspace::Outline);
    assert!(state.message.contains("directly in the Book"));
    let input = state.app.processing_input().unwrap();
    assert!(
        story_pipeline::compile_ir(&input)
            .units
            .iter()
            .any(|unit| unit.id == created.scene.id.to_string()),
        "Book-level scene prose is included in compilation"
    );
    let rows = outline_rows(&state);
    assert!(matches!(rows.first(), Some(OutlineRow::Book(_))));
    state.selected = 0;
    let root_detail = selected_outline_detail(&state);
    assert!(
        root_detail.contains("New Section/Chapter/Scene"),
        "{root_detail}"
    );
    assert!(root_detail.contains("Move To…"), "{root_detail}");
    assert!(root_detail.contains("Left collapses Book"), "{root_detail}");
    state.move_outline_horizontal(true).unwrap();
    assert_eq!(
        outline_rows(&state).get(state.selected),
        Some(&OutlineRow::Scene(created.scene.id))
    );
    state.move_outline_horizontal(false).unwrap();
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Book(_))
    ));
    state
        .switch_view_in_focused_window(Workspace::Cards)
        .unwrap();
    let cards = scene_card_rows_for_pane(&state, &state, true);
    let book_heading = cards
        .iter()
        .position(|row| row.2.contains("Book: Novel"))
        .expect("Scene Cards should render the Book root");
    let book_scene = cards
        .iter()
        .position(|row| row.0 == Some(created.scene.id))
        .expect("direct Book scene should appear in Scene Cards");
    assert!(book_heading < book_scene);
    state
        .switch_view_in_focused_window(Workspace::Outline)
        .unwrap();

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Book(_)))
        .unwrap();
    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu.as_mut().unwrap().selected = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "structure.chapter")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('H'));
    for character in "Book-level Chapter".chars() {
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
    let direct_chapter = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Book-level Chapter")
        .expect("Outline menu should create a Chapter beneath the selected Book root");
    assert_eq!(direct_chapter.parent_id, None);
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == direct_chapter.id
    ));

    state.selected = outline_rows(&state)
        .iter()
        .position(|row| matches!(row, OutlineRow::Book(_)))
        .unwrap();
    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu.as_mut().unwrap().selected = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "structure.section")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('P'));
    for character in "Book-level Section".chars() {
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
    let direct_section = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Book-level Section")
        .expect("Outline menu should create a Section beneath the selected Book root");
    assert_eq!(direct_section.parent_id, None);

    let chapter = state.app.create_chapter(None, "Chapter One", 0).unwrap();
    state.refresh().unwrap();
    state.select_scene_in_current_outliner(created.scene.id);
    state.move_scene_card(-1).unwrap();
    assert_eq!(
        state.app.get_scene(created.scene.id).unwrap().position,
        Some(0)
    );
    state.move_scene_card(1).unwrap();
    assert_eq!(
        state.app.get_scene(created.scene.id).unwrap().position,
        Some(1)
    );
    let outline = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Outline")
        .unwrap();
    state.open_menu_category(outline);
    let command = state
        .menu_visible_entries()
        .iter()
        .position(|spec| spec.id == "scene.move")
        .unwrap();
    state.menu.as_mut().unwrap().selected = command;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('M'));
    assert!(state.prompt.contains("choose"));
    assert!(state.message.contains("Chapter One"));
    let chapter_destination = 1 + state
        .app
        .list_structural_nodes()
        .unwrap()
        .iter()
        .position(|node| node.id == chapter)
        .unwrap();
    while state.selected < chapter_destination {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    while state.selected > chapter_destination {
        handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.get_scene(created.scene.id).unwrap().chapter_id,
        Some(chapter)
    );
    state.select_scene_in_current_outliner(created.scene.id);
    state.open_menu_category(OUTLINE_MENU_INDEX);
    state.menu.as_mut().unwrap().selected = state
        .menu_visible_entries()
        .iter()
        .position(|spec| spec.id == "scene.move")
        .unwrap();
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(state.mode, Some('M'));
    assert!(state.message.contains("Book root"));
    while state.selected > 0 {
        handle(&mut state, KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let root_scene = state.app.get_scene(created.scene.id).unwrap();
    assert_eq!(root_scene.chapter_id, None);
    assert!(root_scene.position.is_some());
    assert_eq!(state.app.load_scene_text(created.scene.id).unwrap().0, "");
    assert_eq!(selected_scene_for_workspace(&state), Some(created.scene.id));
    assert!(
        story_pipeline::compile_ir(&state.app.processing_input().unwrap())
            .units
            .iter()
            .any(|unit| unit.id == created.scene.id.to_string())
    );
}

#[test]
fn compile_configuration_menu_dispatch_creates_lists_and_runs_profile() {
    let root = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(root.path().join("Compile"), "Compile").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Terminal compile configuration.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("compile-config create markdown plain")
        .unwrap();
    assert!(
        state
            .message
            .contains("Created Compile Configuration plain")
    );
    state
        .execute_legacy_palette_command("compile-config list")
        .unwrap();
    assert_eq!(state.message, "plain");
    state
        .execute_legacy_palette_command("compile-config run plain")
        .unwrap();
    assert_eq!(
        latest_compile_output(&state.app).unwrap(),
        root.path()
            .join("Compile/exports/compile/plain/manuscript.md")
    );
    assert!(state.message.contains("Compile plain success"));
    state
        .execute_legacy_palette_command("compile-config results")
        .unwrap();
    assert!(state.message.contains("plain success"));
    assert!(
        root.path()
            .join("Compile/exports/compile/plain/manuscript.md")
            .is_file()
    );
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "Mara said said.")
        .unwrap();
    state
        .execute_legacy_palette_command("compile-config run plain -Werror=repeated-word")
        .unwrap();
    assert!(state.message.contains("Compile plain failed"));
    let results = compile_results_reference_text(&state.app, "errors").unwrap();
    assert!(results.contains("promoted to Error"));
    state
        .execute_legacy_palette_command("compile-config run plain -w")
        .unwrap();
    assert!(state.message.contains("Compile plain success"));
    state
            .execute_legacy_palette_command(
                "compile-config run plain --overwrite --short-chapter-under=100 --plotline-gap-at-least=1 -Wextra -Werror",
            )
            .unwrap();
    assert!(state.message.contains("Compile plain failed"));
    assert!(
        compile_results_reference_text(&state.app, "errors")
            .unwrap()
            .contains("short-chapter")
    );
}

#[test]
fn publication_profile_replacement_dialog_adds_toggles_compiles_and_removes_rule() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Publication Rules");
    let mut app = WriterApp::create_project(&project, "Publication Rules").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Élodie found the old key.")
        .unwrap();
    app.create_builtin_compile_configuration("review", "markdown")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_publication_profile_chooser(None).unwrap();
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            "Publication Profiles",
        )
        .unwrap();
    let profile_title = "Edit Publication Profile · review";
    for _ in 0..6 {
        state
            .handle_publication_presentation_dialog_key(
                KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
                profile_title,
            )
            .unwrap();
    }
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            profile_title,
        )
        .unwrap();
    let manager_title = "Publication Replacement Rules · review";
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    assert_eq!(state.mode, Some('E'));
    state.prompt = "old".into();
    state.command().unwrap();
    state.prompt = "new".into();
    state.command().unwrap();
    let mut recipe = state.app.get_compile_configuration("review").unwrap();
    assert_eq!(recipe.presentation.replacement_rules.len(), 1);
    let original_source = state.app.load_scene_text(scene).unwrap().0;
    for _ in 0..2 {
        state
            .handle_publication_presentation_dialog_key(
                KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
                manager_title,
            )
            .unwrap();
    }
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Down, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    for _ in 0..2 {
        state
            .handle_publication_presentation_dialog_key(
                KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
                manager_title,
            )
            .unwrap();
    }
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(recipe.presentation.replacement_rules[0].regular_expression);
    assert!(!recipe.presentation.replacement_rules[0].case_sensitive);
    assert!(recipe.presentation.replacement_rules[0].whole_word);
    assert_eq!(
        recipe.presentation.replacement_rules[0].target_format,
        Some(story_document::CompileFormat::Markdown)
    );
    let build = state.app.compile_configuration("review", false).unwrap();
    assert_eq!(build.status, "success", "{build:?}");
    let output = std::fs::read_to_string(project.join(&recipe.output)).unwrap();
    assert!(output.contains("Élodie found the new key."), "{output}");
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, original_source);

    state.help_panel.as_mut().unwrap().scroll = 6;
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            manager_title,
        )
        .unwrap();
    let confirm_title = "Confirm Publication Replacement Removal · review · 0";
    state.help_panel.as_mut().unwrap().scroll = 1;
    state
        .handle_publication_presentation_dialog_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            confirm_title,
        )
        .unwrap();
    assert!(
        state
            .app
            .get_compile_configuration("review")
            .unwrap()
            .presentation
            .replacement_rules
            .is_empty()
    );
}

#[test]
fn publication_heading_toc_and_endnote_controls_are_menu_accessible_and_persisted() {
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Presentation");
    let mut app = WriterApp::create_project(&project, "Presentation").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Arrival", 0).unwrap();
    let scene = app.create_scene(chapter, "Station", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The train arrived.")
        .unwrap();
    app.create_builtin_compile_configuration("review", "ebook")
        .unwrap();
    let mut docx_recipe = app.get_compile_configuration("review").unwrap();
    docx_recipe.format = story_document::CompileFormat::Docx;
    app.update_compile_configuration("review", &docx_recipe)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Outline);
    state.refresh().unwrap();
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();

    state
        .dispatch_registered_command_id("compile.selected-item-presentation")
        .unwrap();
    assert!(
        state
            .help_panel
            .as_ref()
            .unwrap()
            .title
            .starts_with("Publication Profiles · Item unit:")
    );
    handle(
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
            .starts_with("Edit Item Publication · review · unit:")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let mut recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(
        !recipe.presentation.include_section_titles
            && recipe.presentation.include_chapter_titles
            && !recipe.presentation.include_scene_titles,
        "new publication profiles hide Section and Scene headings while showing Chapters"
    );
    let identity = format!("unit:{scene}");
    assert_eq!(
        recipe.presentation.heading_overrides.get(&identity),
        Some(&story_document::HeadingVisibility::Show)
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert_eq!(
        recipe.presentation.toc_overrides.get(&identity),
        Some(&false)
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());

    state
        .dispatch_registered_command_id("compile.publication-presentation")
        .unwrap();
    handle(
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
            .starts_with("Edit Publication Profile · review")
    );
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(
        !recipe.presentation.include_section_titles
            && recipe.presentation.include_chapter_titles
            && !recipe.presentation.include_scene_titles
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(recipe.presentation.include_section_titles);
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(!recipe.presentation.include_section_titles);
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(recipe.presentation.include_table_of_contents);
    assert!(!recipe.presentation.include_section_titles);
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(!recipe.presentation.include_cross_references);
    for _ in 0..4 {
        handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    }
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    recipe = state.app.get_compile_configuration("review").unwrap();
    assert!(recipe.presentation.endnotes);
    drop(state);

    let reopened = WriterApp::open_project(&project).unwrap();
    let reopened_recipe = reopened.get_compile_configuration("review").unwrap();
    assert_eq!(reopened_recipe, recipe);
}

#[test]
fn compile_configuration_menu_creates_and_runs_builtin_preset() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    for ch in "New prose.".chars() {
        handle(
            &mut state,
            KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE),
        )
        .unwrap();
    }
    let publish = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Publish")
        .unwrap();
    state.open_menu_category(publish);
    state.menu.as_mut().unwrap().selected = state
        .menu_visible_entries()
        .iter()
        .position(|entry| entry.id == "compile.configuration")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Compile Configurations"
    );
    assert!(state.mode.is_none());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose Compile Preset"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.list_compile_configurations().unwrap(),
        vec!["markdown"]
    );
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Compile Configurations"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let output = project_path.join("exports/compile/markdown/manuscript.md");
    assert!(fs::read_to_string(output).unwrap().contains("New prose."));
    assert!(state.message.contains("success"), "{}", state.message);
    assert!(state.app.project_has_unsaved_changes().unwrap());
}

#[test]
fn compile_configuration_picker_cancels_and_does_not_replace_existing_preset() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.create_builtin_compile_configuration("plain", "plain")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("command.palette-open")
        .unwrap();
    state.command_palette.as_mut().unwrap().query = "compile-config".into();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.command_palette.is_none());
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Compile Configurations"
    );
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
    assert!(state.message.contains("not created"), "{}", state.message);
    assert_eq!(
        state.app.list_compile_configurations().unwrap(),
        vec!["plain"]
    );
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Choose Compile Preset"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert_eq!(
        state.help_panel.as_ref().unwrap().title,
        "Compile Configurations"
    );
    handle(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)).unwrap();
    assert!(state.help_panel.is_none());
}

#[test]
fn terminal_palette_compiles_markdown_and_source_map_without_external_tools() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Plain / manuscript prose.")
        .unwrap();
    let output = project.join("exports/test.md");
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.mode = Some(':');
    state.prompt = format!("compile-format markdown {}", output.display());
    state.command().unwrap();
    assert!(
        fs::read_to_string(&output)
            .unwrap()
            .contains("Plain / manuscript prose.")
    );
    let map = fs::read_to_string(format!("{}.source-map.json", output.display())).unwrap();
    assert!(map.contains(&scene.to_string()));
    assert!(state.message.contains("Compiled to"));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Plain / manuscript prose."
    );
}

#[test]
fn terminal_accepts_docx_tracked_changes_through_review_merge() {
    use std::io::Write;
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let base = "The old door.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), base).unwrap();
    let docx = directory.path().join("review.docx");
    let file = fs::File::create(&docx).unwrap();
    let mut archive = zip::ZipWriter::new(file);
    archive
        .start_file("word/document.xml", zip::write::FileOptions::default())
        .unwrap();
    archive
            .write_all(b"<w:document><w:body><w:p><w:r><w:t>The </w:t></w:r><w:del><w:r><w:delText>old</w:delText></w:r></w:del><w:ins><w:r><w:t>new</w:t></w:r></w:ins><w:r><w:t> door.</w:t></w:r></w:p></w:body></w:document>")
            .unwrap();
    archive.finish().unwrap();
    let source = fs::read(&docx).unwrap();
    let base_path = directory.path().join("base.md");
    fs::write(&base_path, base).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    let unrelated_buffer_id = "scratch-buffer:901";
    state.editor.seed_loaded_buffer(
        unrelated_buffer_id,
        vec!["unrelated scratch text".to_owned()],
    );
    state.editor.activate(unrelated_buffer_id);
    state.prompt = format!(
        "review-docx {scene} {} {} accept",
        base_path.display(),
        docx.display()
    );
    state.command().unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "The new door.");
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .join("\n"),
        "The new door."
    );
    assert_eq!(
        state
            .editor
            .get_buffer(unrelated_buffer_id)
            .unwrap()
            .lines(),
        ["unrelated scratch text"]
    );
    assert!(state.message.contains("accepted"));
    assert_eq!(fs::read(docx).unwrap(), source);
}

#[test]
fn session_publication_preserves_changes_made_during_staging() {
    for initially_present in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("session.json");
        let original = initially_present.then_some(b"old session".as_slice());
        if let Some(bytes) = original {
            fs::write(&path, bytes).unwrap();
        }
        let mut temporary = tempfile::NamedTempFile::new_in(directory.path()).unwrap();
        std::io::Write::write_all(&mut temporary, b"new session").unwrap();
        let temporary_path = temporary.path().to_owned();
        fs::write(&path, "external session").unwrap();

        let error = publish_session_checkpoint(temporary, &path, original)
            .unwrap_err()
            .to_string();
        assert!(error.contains("changed outside WIDE"), "{error}");
        assert_eq!(fs::read(&path).unwrap(), b"external session");
        assert!(!temporary_path.exists());
    }
}

#[test]
fn compile_diagnostic_reference_opens_source_scene_by_stable_id() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft placeholder", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "TODO: finish this scene.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());

    state
        .execute_legacy_palette_command("reference-diagnostics")
        .unwrap();
    let content =
        &state.pane_states.additional()[state.pane_states.focused_additional_index()].content;
    assert!(content.starts_with("1. PUB004 [publication] · Warning"));
    assert!(content.contains(&scene.to_string()));

    state
        .execute_legacy_palette_command("compile-jump 1")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(scene));
    assert_eq!(state.workspace, Workspace::Editor);
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.selected_text().as_deref(), Some("TODO"));

    state
        .editor
        .seed_loaded_buffer("scratch-buffer:compile-unrelated", vec!["Unrelated".into()]);
    state
        .editor
        .get_buffer_mut("scratch-buffer:compile-unrelated")
        .unwrap()
        .dirty = true;
    state.editor.activate("scratch-buffer:compile-unrelated");
    state
        .execute_legacy_palette_command("compile-jump 1")
        .unwrap();
    assert_eq!(state.selected_text().as_deref(), Some("TODO"));
    assert!(
        state
            .editor
            .get_buffer("scratch-buffer:compile-unrelated")
            .unwrap()
            .dirty
    );

    let scene_buffer = state
        .editor
        .get_buffer_mut(&format!("scene:{scene}"))
        .unwrap();
    scene_buffer.replace_lines(vec!["Edited after Compile".into()]);
    scene_buffer.dirty = true;
    state.editor_selection = None;
    assert!(
        state
            .execute_legacy_palette_command("compile-jump 99")
            .is_err()
    );
    state
        .execute_legacy_palette_command("compile-jump 1")
        .unwrap();
    assert!(state.message.contains("unsaved edits may invalidate"));
    assert!(state.editor_selection.is_none());
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        ["Edited after Compile"]
    );
    assert!(state.editor.dirty);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "TODO: finish this scene."
    );
}

#[test]
fn compile_next_previous_commands_navigate_current_findings_from_reference_or_editor() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "TODO: first fix.")
        .unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "[INSERT second clue]")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .execute_legacy_palette_command("reference-diagnostics")
        .unwrap();
    state
        .execute_legacy_palette_command("compile-next")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.selected_text().as_deref(), Some("TODO"));
    state
        .execute_legacy_palette_command("compile-next")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(second));
    assert_eq!(state.selected_text().as_deref(), Some("[INSERT"));
    state
        .execute_legacy_palette_command("compile-previous")
        .unwrap();
    assert_eq!(state.focused_scene_id(), Some(first));
    assert_eq!(state.selected_text().as_deref(), Some("TODO"));
    assert!(command_by_id("compile.next-diagnostic").is_some());
    assert!(command_by_id("compile.previous-diagnostic").is_some());
}

#[test]
fn compile_results_reference_shows_run_target_diagnostics_and_source() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Compile Results Novel");
    let mut app = WriterApp::create_project(&project, "Compile Results Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Draft scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "TODO: finish this scene.")
        .unwrap();
    app.create_builtin_compile_configuration("plain", "plain")
        .unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Editor;
    state
        .execute_legacy_palette_command("compile-config run plain")
        .unwrap();
    assert!(state.pane_states.focused_id() != 1);
    let content = &state.pane_states.additional()[0].content;
    assert!(content.contains("plain · TXT · SUCCESS"));
    assert!(content.contains("PUB004"));
    assert!(content.contains(&scene.to_string()));
    assert!(content.contains("likely draft placeholder"));
    assert!(content.contains("range 0..4"));
    let diagnostic_row = state.pane_states.additional()[0]
        .content
        .lines()
        .position(|line| line.contains("PUB004"))
        .unwrap();
    state.pane_states.get_mut(2).unwrap().scroll = diagnostic_row;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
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
    assert_eq!(state.pane_states.focused_id(), 1);
    assert_eq!(state.selected_text().as_deref(), Some("TODO"));
    state
        .execute_legacy_palette_command("compile-results errors")
        .unwrap();
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("No Compile results match")
    );
    assert!(state.pane_states.focused_id() != 1);
    let (_, current_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&current_hash), "Updated since compile.")
        .unwrap();
    state
        .execute_legacy_palette_command("compile-results stale")
        .unwrap();
    let stale_row = state.pane_states.additional()[0]
        .content
        .lines()
        .position(|line| line.contains("STALE Warning PUB004"))
        .unwrap();
    state.pane_states.get_mut(2).unwrap().scroll = stale_row;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.focused_scene_id(), None);
    assert!(
        state
            .pane_buffer_identity(state.focused_pane_id())
            .is_some_and(|identity| identity.starts_with("compile-results:"))
    );
    assert!(state.message.contains("stale; rerun Compile"));
}

#[test]
fn quick_compile_uses_book_default_and_confirms_the_created_output_path() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Ready for the reader.")
        .unwrap();
    app.set_project_setting("quick_compile_format", "txt")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());

    state.quick_compile().unwrap();

    let output = project_path.join("Novel.txt");
    assert!(output.is_file());
    assert!(state.message.contains("Quick Compile succeeded"));
    assert!(state.message.contains(output.to_str().unwrap()));
}

#[test]
fn file_menu_print_opens_the_shared_print_pdf_workflow() {
    let root = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(root.path().join("Print"), "Print").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.open_menu_category(0);
    let print = state
        .menu_visible_entries()
        .into_iter()
        .find(|command| command.id == "file.print")
        .expect("File menu exposes Print");
    assert_eq!(print.label, "Print…");
    state.dispatch_registered_command_id("file.print").unwrap();
    let browser = state
        .file_browser
        .as_ref()
        .expect("print destination chooser");
    assert_eq!(
        browser.purpose,
        FileBrowserPurpose::Compile(story_document::CompileFormat::Pdf)
    );
    assert_eq!(browser.name, "Print.pdf");
    assert!(browser.name.ends_with(".pdf"));
    assert_eq!(browser.print_scope, Some(PrintScope::EntireManuscript));
    assert_eq!(
        browser.print_context.as_ref().unwrap().available_scopes(),
        [PrintScope::EntireManuscript]
    );
}

#[test]
fn system_print_surfaces_spooler_failure_without_consuming_the_document() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let spooler = root.path().join("lp-failing");
    std::fs::write(
        &spooler,
        "#!/bin/sh\necho 'printer queue unavailable' >&2\nexit 2\n",
    )
    .unwrap();
    let mut permissions = std::fs::metadata(&spooler).unwrap().permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&spooler, permissions).unwrap();

    let error =
        submit_pdf_to_printer_command(spooler.as_os_str(), b"%PDF-synthetic", "Test manuscript")
            .unwrap_err();

    assert!(error.contains("printer queue unavailable"), "{error}");
}

#[test]
fn footnote_command_inserts_edits_saves_and_reopens_semantic_note() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "A Scene", 0).unwrap();
    let (empty, hash) = app.load_scene_text(scene).unwrap();
    assert!(empty.is_empty());
    app.save_scene_text(scene, Some(&hash), "A fact.").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, "A fact.".chars().count());
    state.editor_selection = Some((0, 2));

    state
        .dispatch_registered_command_id("edit.insert-footnote")
        .unwrap();
    let inserted = state
        .editor
        .get_buffer(&format!("scene:{scene}"))
        .unwrap()
        .lines()
        .join("\n");
    assert_eq!(
        inserted, "A fact.[^wide-note-1]\n\n[^wide-note-1]: ",
        "inserting a note on selected prose must preserve the selected passage"
    );
    state
        .insert_text_at_cursor("The first source note.")
        .unwrap();

    state.cursor = (0, "A fact.".len() + 3);
    state
        .dispatch_registered_command_id("edit.insert-footnote")
        .unwrap();
    assert_eq!(state.cursor.0, 2);
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()[2],
        "[^wide-note-1]: The first source note."
    );
    state.undo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()[2],
        "[^wide-note-1]: "
    );
    state.redo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()[2],
        "[^wide-note-1]: The first source note."
    );
    state.save_buffer(false).unwrap();
    let reopened = WriterApp::open_project(&project_path).unwrap();
    let persisted = reopened.load_scene_text(scene).unwrap().0;
    assert_eq!(
        persisted,
        "A fact.[^wide-note-1]\n\n[^wide-note-1]: The first source note."
    );
    let semantic = story_document::SemanticDocument::parse(persisted);
    assert!(semantic.nodes.iter().any(|node| matches!(
        &node.kind,
        story_document::SemanticKind::FootnoteReference { label }
            if label == "wide-note-1"
    )));
    assert!(semantic.nodes.iter().any(|node| matches!(
        &node.kind,
        story_document::SemanticKind::FootnoteDefinition { label }
            if label == "wide-note-1"
    )));
}

#[test]
fn picture_alternative_text_edit_preserves_target_and_undoes_as_one_edit() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let original = r#"Before ![Old \[view\]](attachments/map.png "Map title") after"#;
    app.save_scene_text(scene, Some(&hash), original).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = editor_position_from_byte(original, original.find(" after").unwrap()).unwrap();
    state
        .dispatch_registered_command_id("edit.picture-alt-text")
        .unwrap();
    assert_eq!(state.mode, Some('i'));
    state.prompt = "A [revised] map".into();
    state.command().unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()
            .join("\n"),
        r#"Before ![A \[revised\] map](attachments/map.png "Map title") after"#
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
fn replacing_picture_preserves_its_alt_text_title_and_undoes_as_one_edit() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let original = r#"Before ![Old map](attachments/old.png "Regional survey") after"#;
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = editor_position_from_byte(original, original.find("Old map").unwrap()).unwrap();
    let target = state.picture_replacement_target().unwrap();
    assert_eq!(target.alt_text, "Old map");
    assert_eq!(target.title.as_deref(), Some("Regional survey"));

    let image = directory.path().join("replacement.png");
    fs::write(&image, b"\x89PNG\r\n\x1a\nreplacement image fixture").unwrap();
    assert!(state.import_and_replace_picture(&image, &target.alt_text, &target));
    let replaced = state
        .editor
        .get_buffer(&format!("scene:{scene}"))
        .unwrap()
        .lines()
        .join("\n");
    assert!(replaced.starts_with("Before ![Old map](attachments/illustration-"));
    assert!(replaced.contains("\"Regional survey\") after"));
    assert!(!replaced.contains("attachments/old.png"));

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
    state.redo_edit();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines()
            .join("\n"),
        replaced
    );
}

#[test]
fn series_import_offers_inline_series_creation_while_other_actions_explain_prerequisite() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    for id in ["series.add-current", "series.new-book", "series.references"] {
        assert_eq!(
            state.command_disabled_reason(command_by_id(id).unwrap()),
            Some("Select or create a series first"),
            "{id} should explain its missing series context"
        );
    }
    assert_eq!(
        state.command_disabled_reason(command_by_id("series.create").unwrap()),
        None
    );

    select_series_menu_action(&mut state, "series.import-scrivener").unwrap();
    assert!(state.menu.is_none());
    assert_eq!(
        state.series_form.as_ref().unwrap().kind,
        SeriesFormKind::CreateSeriesThenImport
    );
    assert!(state.message.contains("Create a series"));
    let series_path = directory.path().join("New Series");
    enter_series_form_values(&mut state, &[series_path.to_str().unwrap(), "New Series"]).unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::ImportScrivenerSeries
    );
}

#[test]
fn blank_project_open_or_import_action_starts_with_open_project() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.workspace = Workspace::Dashboard;
    state.scenes.clear();
    state.selected = 1;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let menu = state.menu.as_ref().expect("File menu should open");
    assert_eq!(MENU_CATEGORIES[menu.top], "File");
    assert_eq!(state.menu_commands()[menu.selected].id, "file.open-project");
    assert!(state.message.contains("Open a project folder"));
}

#[test]
fn lexical_diversity_mattr_and_mtld_match_published_reference_examples() {
    let repeating_cycle = (0..90)
        .map(|index| ["red", "blue", "green"][index % 3].to_owned())
        .collect::<Vec<_>>();
    assert_eq!(mean_textual_lexical_diversity(&repeating_cycle, 0.72), 5.0);

    let unique = (0..100)
        .map(|index| format!("word{index}"))
        .collect::<Vec<_>>();
    assert_eq!(moving_average_type_token_ratio(&unique, 100), Some(1.0));
    assert_eq!(mean_textual_lexical_diversity(&unique, 0.72), 100.0);

    let alternating = (0..101)
        .map(|index| if index % 2 == 0 { "a" } else { "b" }.to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        moving_average_type_token_ratio(&alternating, 100),
        Some(0.02)
    );
    assert_eq!(
        moving_average_type_token_ratio(&alternating[..99], 100),
        None
    );

    let two_types = (0..42)
        .map(|index| if index % 2 == 0 { "red" } else { "blue" }.to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        hypergeometric_distribution_diversity(&two_types, 42),
        Some(2.0 / 42.0)
    );
    assert_eq!(
        hypergeometric_distribution_diversity(&unique[..41], 42),
        None
    );
    assert_eq!(
        hypergeometric_distribution_diversity(&unique[..42], 42),
        Some(1.0)
    );
}

#[test]
fn compile_format_command_uses_book_default_and_can_create_docx() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript reaches the reader.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());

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
    state.menu.as_mut().unwrap().selected = compile_index;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(matches!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::Compile(story_document::CompileFormat::Epub)
    ));
    assert_eq!(state.file_browser.as_ref().unwrap().name, "Novel.epub");
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
        .unwrap();
    assert!(matches!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::Compile(story_document::CompileFormat::Docx)
    ));
    assert_eq!(state.file_browser.as_ref().unwrap().name, "Novel.docx");
    for _ in 0..9 {
        state
            .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
            .unwrap();
    }
    assert!(matches!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::Compile(story_document::CompileFormat::Docx)
    ));
    assert_eq!(state.file_browser.as_ref().unwrap().name, "Novel.docx");
    let mut narrow = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    narrow.draw(|frame| draw(frame, &mut state)).unwrap();
    let narrow_text = narrow
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(narrow_text.contains("Compile · DOCX"));
    let mut wide = ratatui::Terminal::new(ratatui::backend::TestBackend::new(177, 60)).unwrap();
    wide.draw(|frame| draw(frame, &mut state)).unwrap();
    let wide_text = wide
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(wide_text.contains("Selected path:"));
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.name = "novel.docx".into();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    fs::write(directory.path().join("novel.docx"), "existing output").unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(state.file_browser.as_ref().unwrap().overwrite_confirmed);
    assert_eq!(
        fs::read(directory.path().join("novel.docx")).unwrap(),
        b"existing output"
    );
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();

    let output = directory.path().join("novel.docx");
    assert!(output.is_file());
    assert!(fs::metadata(output).unwrap().len() > 0);
    let mut archive =
        zip::ZipArchive::new(fs::File::open(directory.path().join("novel.docx")).unwrap()).unwrap();
    let mut document = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("word/document.xml").unwrap(),
        &mut document,
    )
    .unwrap();
    assert!(document.contains("The manuscript reaches the reader."));
    assert!(state.message.starts_with("Compiled"), "{}", state.message);
    assert!(state.file_browser.is_none());
}

#[test]
fn compile_workflow_includes_dirty_open_documents() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    for (scene, text) in [(first, "First unsaved."), (second, "Second unsaved.")] {
        state.open_scene(scene).unwrap();
        for character in text.chars() {
            handle(
                &mut state,
                KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE),
            )
            .unwrap();
        }
    }
    state
        .dispatch_registered_command_id("compile.format")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.purpose = FileBrowserPurpose::Compile(story_document::CompileFormat::Markdown);
    browser.current_dir = directory.path().to_owned();
    browser.name = "novel.md".into();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    let output = fs::read_to_string(directory.path().join("novel.md")).unwrap();
    assert!(output.contains("First unsaved."), "{output}");
    assert!(output.contains("Second unsaved."), "{output}");
    assert!(state.app.project_has_unsaved_changes().unwrap());
    assert!(state.file_browser.is_none());
}

#[test]
fn compile_workflow_keeps_dialogue_and_edits_when_scene_save_conflicts() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('A'), KeyModifiers::NONE),
    )
    .unwrap();
    let (_, hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&hash), "External edit")
        .unwrap();
    state
        .dispatch_registered_command_id("compile.format")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.purpose = FileBrowserPurpose::Compile(story_document::CompileFormat::Markdown);
    browser.current_dir = directory.path().to_owned();
    browser.name = "novel.md".into();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(
        state.message.contains("Compile not started"),
        "{}",
        state.message
    );
    assert!(state.file_browser.is_some());
    assert!(!directory.path().join("novel.md").exists());
    let buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert_eq!(buffer.join("\n"), "A");
    assert!(buffer.dirty);
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "External edit");
}

#[test]
fn compile_workflow_keeps_dialogue_when_destination_is_protected() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let original = fs::read(project_path.join("project.toml")).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("compile.format")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.purpose = FileBrowserPurpose::Compile(story_document::CompileFormat::Markdown);
    browser.current_dir = project_path.clone();
    browser.name = "project.toml".into();
    browser.entries = file_browser_entries(&project_path).unwrap();
    for _ in 0..2 {
        state
            .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
            .unwrap();
    }
    assert!(
        state.message.contains("Compile failed"),
        "{}",
        state.message
    );
    assert!(state.file_browser.is_some());
    assert_eq!(
        fs::read(project_path.join("project.toml")).unwrap(),
        original
    );
}

#[test]
fn imported_scrivener_layout_is_selectable_and_compiles_through_publish_save_as() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Imported Book");
    let mut app = WriterApp::create_project(&project_path, "Imported Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "The Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "This prose uses the imported edition.")
        .unwrap();
    let assembly = app.create_assembly("Default").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let profiles = project_path.join(".writers-ide/scrivener-profiles");
    fs::create_dir_all(&profiles).unwrap();
    let profile = story_app::ScrivenerEditionProfile {
        version: 1,
        source_format_id: "DEFAULT".into(),
        display_name: "Default".into(),
        assembly_id: assembly.to_string(),
        presentation: story_document::CompilePresentation::default(),
        warnings: Vec::new(),
    };
    fs::write(
        profiles.join("profile.json"),
        serde_json::to_vec_pretty(&profile).unwrap(),
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());

    state
        .dispatch_registered_command_id("compile.scrivener-layout")
        .unwrap();
    let chooser = state.help_panel.as_ref().unwrap();
    assert_eq!(chooser.title, "Choose Scrivener Layout");
    assert!(chooser.lines[0].contains("Default"));
    let mut screen = ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
    screen.draw(|frame| draw(frame, &mut state)).unwrap();
    let visible = screen
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(visible.contains("Enter continue"));
    assert!(visible.contains("Default"));

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    let browser = state.file_browser.as_ref().unwrap();
    assert_eq!(
        browser.compile_profile.as_ref().unwrap().display_name,
        "Default"
    );
    assert!(browser.name.contains("Imported Book - Default.docx"));
    for _ in 0..12 {
        if matches!(
            state.file_browser.as_ref().unwrap().purpose,
            FileBrowserPurpose::Compile(story_document::CompileFormat::Markdown)
        ) {
            break;
        }
        state
            .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
            .unwrap();
    }
    assert!(matches!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::Compile(story_document::CompileFormat::Markdown)
    ));
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = project_path.clone();
    browser.entries = file_browser_entries(&project_path).unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    let output = project_path.join("Imported Book - Default.md");
    let rendered = fs::read_to_string(&output).unwrap();
    assert!(rendered.contains("This prose uses the imported edition."));
    assert!(state.message.contains("Compiled with Default"));
    assert!(state.file_browser.is_none());
}

#[test]
fn save_as_preserves_populated_project_assets_templates_exports_and_database_state() {
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("Source Project");
    let mut app = WriterApp::create_project(&source, "Source Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original manuscript text.")
        .unwrap();
    let project_id = app.get_project().unwrap().id;
    for (relative, bytes) in [
        ("attachments/reference.bin", b"asset bytes".as_slice()),
        (
            "templates/story-bible/custom.toml",
            b"template bytes".as_slice(),
        ),
        ("exports/previous.epub", b"publication bytes".as_slice()),
        ("research/notes/source.md", b"research bytes".as_slice()),
    ] {
        let path = source.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .dispatch_registered_command_id("file.save-as")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.name = "Saved Copy".into();
    browser.focus = 2;
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    let destination = directory.path().join("Saved Copy");
    assert_eq!(state.app.project_root(), destination);
    assert_eq!(state.app.get_project().unwrap().id, project_id);
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Original manuscript text."
    );
    for (relative, bytes) in [
        ("attachments/reference.bin", b"asset bytes".as_slice()),
        (
            "templates/story-bible/custom.toml",
            b"template bytes".as_slice(),
        ),
        ("exports/previous.epub", b"publication bytes".as_slice()),
        ("research/notes/source.md", b"research bytes".as_slice()),
    ] {
        assert_eq!(fs::read(destination.join(relative)).unwrap(), bytes);
        assert_eq!(fs::read(source.join(relative)).unwrap(), bytes);
    }
    let reopened = WriterApp::open_project(&destination).unwrap();
    reopened.validate_project().unwrap();
    assert_eq!(reopened.get_project().unwrap().id, project_id);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Original manuscript text."
    );
}

#[test]
fn file_browser_filters_open_text_and_import_to_supported_dialogue_formats() {
    let root = tempfile::tempdir().unwrap();
    for name in [
        "notes.txt",
        "draft.MD",
        "outline.org",
        "paper.docx",
        "legacy.doc",
        "page.html",
        "page.HTM",
        "memo.rtf",
        "open.odt",
        "book.epub",
        "archive.zip",
    ] {
        fs::write(root.path().join(name), "fixture").unwrap();
    }
    fs::create_dir(root.path().join("nested-folder")).unwrap();

    let open_text =
        file_browser_entries_for_purpose(root.path(), false, FileBrowserPurpose::OpenTextFile)
            .unwrap();
    let open_names = open_text
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        open_names,
        BTreeSet::from(["draft.MD", "nested-folder", "notes.txt", "outline.org"])
    );

    let import =
        file_browser_entries_for_purpose(root.path(), false, FileBrowserPurpose::ImportDocument)
            .unwrap();
    let import_names = import
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        import_names,
        BTreeSet::from([
            "book.epub",
            "draft.MD",
            "memo.rtf",
            "nested-folder",
            "notes.txt",
            "open.odt",
            "outline.org",
            "page.HTM",
            "page.html",
            "paper.docx",
        ])
    );

    let review =
        file_browser_entries_for_purpose(root.path(), false, FileBrowserPurpose::InspectDocxReview)
            .unwrap();
    assert_eq!(
        review
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["nested-folder", "paper.docx"])
    );

    // DOCX and HTML have an inspection path; legacy DOC has no parser.
    for name in ["legacy.doc", "archive.zip"] {
        assert!(!import_names.contains(name));
    }
}

#[test]
fn file_browser_displays_accurate_text_and_import_format_guidance() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-document")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries_for_purpose(
        directory.path(),
        false,
        FileBrowserPurpose::ImportDocument,
    )
    .unwrap();
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(140, 30)).unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    for format in ["DOCX", "RTF", "ODT", "HTML/HTM", "EPUB"] {
        assert!(rendered.contains(format), "missing {format}: {rendered}");
    }
    assert!(rendered.contains("legacy DOC unsupported"), "{rendered}");
    assert!(rendered.contains("HTML imports plain prose"), "{rendered}");

    state.file_browser = None;
    state
        .dispatch_registered_command_id("file.open-text")
        .unwrap();
    terminal.draw(|frame| draw(frame, &mut state)).unwrap();
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>();
    assert!(
        rendered.contains("UTF-8 text, Markdown and Org"),
        "{rendered}"
    );
}

#[test]
fn org_import_previews_single_or_heading_mode_before_creating_any_content() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let source = directory.path().join("outline.org");
    let source_text =
        "* Act One\nIntroduction prose.\n** Opening\nThe door opens.\n** Decision\nMara chooses.";
    fs::write(&source, source_text).unwrap();
    let original = fs::read(&source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-document")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|(name, is_dir)| name == "outline.org" && !is_dir)
        .unwrap();
    let initial_nodes = state.app.list_structural_nodes().unwrap();

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(
        state
            .file_browser
            .as_ref()
            .unwrap()
            .text_import_preview
            .is_some()
    );
    assert_eq!(
        state.app.list_structural_nodes().unwrap().len(),
        initial_nodes.len()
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
    assert!(screen.contains("Import Document · Preview"));
    assert!(screen.contains("Enter Import"));

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE))
        .unwrap();
    let preview = state
        .file_browser
        .as_ref()
        .unwrap()
        .text_import_preview
        .as_ref()
        .unwrap();
    assert_eq!(preview.units.len(), 3);
    assert_eq!(preview.units[0].heading_level, Some(1));
    assert_eq!(preview.units[1].heading_level, Some(2));
    assert!(state.app.list_structural_nodes().unwrap().is_empty());

    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(state.file_browser.is_none());
    let chapters = state
        .app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.kind == "chapter")
        .collect::<Vec<_>>();
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].title, "Act One");
    assert_eq!(state.scenes.len(), 3);
    let imported = state.app.list_scenes(false).unwrap();
    let opening = imported
        .iter()
        .find(|record| record.scene.title == "Act One — opening")
        .unwrap();
    assert!(
        state
            .app
            .load_scene_text(opening.scene.id)
            .unwrap()
            .0
            .contains("Introduction prose.")
    );
    let first_scene = imported
        .iter()
        .find(|record| record.scene.title == "Opening")
        .unwrap();
    assert_eq!(
        state.app.load_scene_text(first_scene.scene.id).unwrap().0,
        "The door opens."
    );
    let second_scene = imported
        .iter()
        .find(|record| record.scene.title == "Decision")
        .unwrap();
    assert_eq!(
        state.app.load_scene_text(second_scene.scene.id).unwrap().0,
        "Mara chooses."
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first_scene.scene.id).unwrap().0,
        "The door opens."
    );
    assert_eq!(fs::read(source).unwrap(), original);
}

#[test]
fn import_dialog_previews_and_imports_html_through_shared_staging_service() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let source = directory.path().join("chapter.HTM");
    fs::write(
        &source,
        "<html><body><h1>Opening</h1><p>Élodie &amp; Sam.</p></body></html>",
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-document")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries_for_purpose(
        directory.path(),
        false,
        FileBrowserPurpose::ImportDocument,
    )
    .unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|(name, is_dir)| name == "chapter.HTM" && !is_dir)
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert!(state.message.contains("Import preview: 1 unit"));
    let preview = state
        .file_browser
        .as_ref()
        .unwrap()
        .text_import_preview
        .as_ref()
        .unwrap();
    assert_eq!(preview.source_type, story_import::SourceType::Html);
    assert!(!preview.unsupported.is_empty());
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert!(state.file_browser.is_none(), "{}", state.message);
    let imported = state.app.list_scenes(false).unwrap();
    assert_eq!(imported.len(), 1);
    assert_eq!(
        state.app.load_scene_text(imported[0].scene.id).unwrap().0,
        "Opening\n\nÉlodie & Sam."
    );
}

#[test]
fn import_dialog_previews_and_imports_docx_through_shared_staging_service() {
    use std::io::Write;
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let source = directory.path().join("chapter.docx");
    let mut archive = zip::ZipWriter::new(fs::File::create(&source).unwrap());
    archive
        .start_file("word/document.xml", zip::write::FileOptions::default())
        .unwrap();
    archive
            .write_all("<w:document><w:body><w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t>Opening</w:t></w:r></w:p><w:p><w:r><w:t>Élodie enters.</w:t></w:r></w:p></w:body></w:document>".as_bytes())
            .unwrap();
    archive.finish().unwrap();

    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-document")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries_for_purpose(
        directory.path(),
        false,
        FileBrowserPurpose::ImportDocument,
    )
    .unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|(name, is_dir)| name == "chapter.docx" && !is_dir)
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state
            .file_browser
            .as_ref()
            .unwrap()
            .text_import_preview
            .as_ref()
            .unwrap()
            .source_type,
        story_import::SourceType::Docx
    );
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    let imported = state.app.list_scenes(false).unwrap();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].scene.title, "Opening");
    assert_eq!(
        state.app.load_scene_text(imported[0].scene.id).unwrap().0,
        "Élodie enters."
    );
}

#[test]
fn picture_command_imports_managed_image_with_alt_text_and_undo_support() {
    const PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00, 0x00, 0xb5,
        0x1c, 0x0c, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc,
        0xff, 0x1f, 0x00, 0x03, 0x03, 0x02, 0x00, 0xef, 0xa3, 0x35, 0x2b, 0x00, 0x00, 0x00, 0x00,
        0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "Opening").unwrap();
    let source = directory.path().join("red-sail.png");
    fs::write(&source, PNG).unwrap();

    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.cursor = (0, "Opening".graphemes(true).count());
    state.open_menu_category(2);
    let command = state
        .menu_visible_entries()
        .iter()
        .position(|command| command.id == "edit.insert-picture")
        .expect("Insert menu exposes Picture");
    state.menu.as_mut().unwrap().selected = command;
    state
        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    assert_eq!(
        state.file_browser.as_ref().unwrap().purpose,
        FileBrowserPurpose::InsertPicture
    );

    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = directory.path().to_owned();
    browser.entries = file_browser_entries(directory.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|(name, is_dir)| name == "red-sail.png" && !is_dir)
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE))
        .unwrap();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    assert_eq!(browser.focus, 2);
    assert_eq!(browser.name, "red-sail");
    browser.name = "A red sail against the dawn".into();
    state
        .handle_file_browser_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
        .unwrap();

    assert!(state.file_browser.is_none());
    let source_text = state.editor.join("\n");
    assert!(
        source_text.starts_with("Opening![A red sail against the dawn](attachments/illustration-")
    );
    let relative = source_text
        .split_once("](")
        .unwrap()
        .1
        .trim_end_matches(')');
    assert_eq!(fs::read(project_path.join(relative)).unwrap(), PNG);
    let projection = story_document::SemanticDocument::parse(&source_text).rendered_projection();
    assert!(
        projection
            .text
            .contains("[Image: A red sail against the dawn]")
    );
    assert!(!projection.text.contains("attachments/illustration-"));

    state.save_all_dirty_buffers().unwrap();
    assert!(
        state
            .app
            .load_scene_text(scene)
            .unwrap()
            .0
            .contains("![A red sail")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.editor.join("\n"), "Opening");
}

#[test]
fn rendered_image_deletes_as_one_semantic_object_in_both_directions() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let source = "![Alt](attachments/figure.png)Tail";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    let image_end = source.find(')').unwrap() + 1;
    state.cursor = editor_position_from_byte(source, image_end).unwrap();
    assert!(state.delete_rendered_grapheme(true));
    assert_eq!(state.editor.join("\n"), "Tail");

    state
        .editor
        .get_buffer_mut(&format!("scene:{scene}"))
        .unwrap()
        .replace_lines(vec![source.into()]);
    state.cursor = editor_position_from_byte(source, 0).unwrap();
    assert!(state.delete_rendered_grapheme(false));
    assert_eq!(state.editor.join("\n"), "Tail");
}
