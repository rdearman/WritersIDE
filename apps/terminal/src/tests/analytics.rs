use super::*;

#[test]
fn scrivener_browser_reports_selection_errors_inside_the_file_dialog() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("notes.txt"), "not a Scrivener project").unwrap();
    let app = WriterApp::create_project(root.path().join("Current"), "Current").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .dispatch_registered_command_id("file.import-scrivener")
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    browser.current_dir = root.path().to_owned();
    browser.entries = file_browser_entries(root.path()).unwrap();
    browser.selected = browser
        .entries
        .iter()
        .position(|entry| entry.0 == "notes.txt")
        .unwrap();
    browser.focus = 1;

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert!(state.file_browser.is_some());
    assert!(
        state
            .message
            .contains("Select a Scrivener project or .scrivx manifest")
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
    assert!(screen.contains("Select a Scrivener project or .scrivx manifest"));
}

#[test]
fn general_writing_session_records_scene_net_words_and_analytics_rows() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut app = project;
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .scene_projection
        .replace_scenes(vec![(scene, "Scene".into(), SceneStatus::Idea, 0)]);
    state.set_focused_scene_identity(scene);
    let scene_buffer = format!("scene:{scene}");
    state
        .editor
        .seed_loaded_buffer(scene_buffer.clone(), vec!["one two".into()]);
    state.editor.activate(scene_buffer);
    state
        .execute_legacy_palette_command("writing-stats on")
        .unwrap();
    state
        .editor
        .replace_active(vec!["one two three four".into()]);
    state
        .execute_legacy_palette_command("writing-stats off")
        .unwrap();
    state
        .execute_legacy_palette_command("writing-stats on")
        .unwrap();
    state
        .editor
        .replace_active(vec!["one two three four five".into()]);
    state
        .execute_legacy_palette_command("writing-stats off")
        .unwrap();
    let sessions = state.app.list_writing_sessions().unwrap();
    assert_eq!(sessions.len(), 2);
    assert!(
        sessions
            .iter()
            .all(|session| session.scene_id == Some(scene))
    );
    assert_eq!(
        sessions
            .iter()
            .map(|session| session.words_delta.unwrap())
            .sum::<i64>(),
        3
    );
    assert!(scene_writing_rows(&sessions, &[])[0].contains("+3 net words"));
    assert!(
        scene_writing_rows(&sessions, &[])
            .iter()
            .any(|row| row.contains("Scene history"))
    );
    assert!(
        daily_session_rows(&sessions)
            .iter()
            .any(|row| row.contains("cumulative"))
    );
}

#[test]
fn scene_writing_analytics_report_focused_time_and_completed_productivity() {
    let scene = story_core::SceneId::new();
    let session = story_storage::WritingSessionRecord {
        id: "timed-scene-session".into(),
        started_at: 1_000,
        ended_at: Some(4_600),
        scene_id: Some(scene),
        start_words: 100,
        end_words: Some(160),
        words_delta: Some(60),
        status: "completed".into(),
    };
    let rows = scene_writing_rows(&[session], &[]);
    assert!(rows.iter().any(|row| {
        row.contains("60 completed words/hour") && row.contains("1h 0m focused time")
    }));
    assert!(rows.iter().any(|row| row.contains("1h 0m focused")));
}

#[test]
fn coverage_reports_accept_all_supported_dimensions_and_list_matching_scenes() {
    let root = tempfile::tempdir().unwrap();
    let scenes = vec![story_analysis::SceneAnalysisInput {
        scene_id: "scene-1".into(),
        title: "Evidence scene".into(),
        chapter_id: None,
        structural_path: Vec::new(),
        actual_words: 10,
        target_words: None,
        start_time: story_core::StoryTime::unknown(),
        end_time: story_core::StoryTime::unknown(),
        start_boundary: story_core::IntervalBoundary::Inclusive,
        end_boundary: story_core::IntervalBoundary::Inclusive,
        characters: vec![story_analysis::CharacterOnScene {
            id: "entity-1".into(),
            name: "Mara".into(),
            role: story_core::ParticipationRole::Pov,
        }],
        plotlines: vec![story_analysis::PlotlineOnScene {
            id: "entity-1".into(),
            name: "Main plot".into(),
        }],
        locations: vec![story_analysis::StoryEntityOnScene {
            id: "entity-1".into(),
            name: "Harbor".into(),
        }],
        events: vec![story_analysis::StoryEntityOnScene {
            id: "entity-1".into(),
            name: "Signal".into(),
        }],
    }];
    let dimensions = ["character", "plotline", "pov", "location", "event"];
    save_coverage_config(
        root.path(),
        &CoverageConfig {
            version: 1,
            requirements: dimensions
                .iter()
                .map(|dimension| CoverageConfigEntry {
                    id: format!("{dimension}-requirement"),
                    label: format!("{dimension} coverage"),
                    entity_id: "entity-1".into(),
                    dimension: (*dimension).into(),
                    minimum_scenes: 1,
                })
                .collect(),
        },
    )
    .unwrap();

    let rows = coverage_report_rows(root.path(), &scenes);
    for dimension in dimensions {
        assert!(
            rows.iter().any(|row| row.starts_with(&format!(
                "Coverage PASS · {dimension} coverage · 1/1 scenes"
            ))),
            "{dimension} coverage was not evaluated: {rows:#?}"
        );
    }
    assert_eq!(
        rows.iter()
            .filter(|row| row.as_str() == "  Scene · Evidence scene")
            .count(),
        dimensions.len()
    );
}

#[test]
fn terminal_chronology_settings_and_scene_time_are_optional_and_persistent() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    let chapter = state.app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = state.app.create_scene(chapter, "Opening", 0).unwrap();
    state
        .execute_legacy_palette_command("chronology show")
        .unwrap();
    assert!(state.message.contains("Chronology off"));
    assert!(
        analytics_report_rows(&state.app.analytics_dataset().unwrap(), None, 0, 0, false)
            .iter()
            .any(|row| row == "Chronology disabled for this book")
    );

    state
        .execute_legacy_palette_command("chronology on")
        .unwrap();
    state
        .execute_legacy_palette_command("chronology prompt-on")
        .unwrap();
    assert!(
        state
            .app
            .should_prompt_for_missing_scene_time(scene)
            .unwrap()
    );
    state.open_scene(scene).unwrap();
    state
        .editor
        .replace_active(vec!["Draft prose remains canonical.".into()]);
    state.editor.dirty = true;
    state.save().unwrap();
    assert!(state.message.contains("Story dates are optional"));
    assert!(!state.message.contains(&scene.to_string()));
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "Draft prose remains canonical."
    );
    state
        .execute_legacy_palette_command(&format!("scene-time-set {scene} | -86400 | 0"))
        .unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "scene-time-boundaries {scene} exclusive inclusive"
        ))
        .unwrap();
    let metadata = state.app.get_scene(scene).unwrap().scene;
    assert_eq!(metadata.start_time, story_core::StoryTime::exact(-86_400));
    assert_eq!(metadata.end_time, story_core::StoryTime::exact(0));
    assert_eq!(
        state
            .app
            .scene_story_interval(scene)
            .unwrap()
            .start_boundary,
        story_core::IntervalBoundary::Exclusive
    );
    assert!(
        !state
            .app
            .should_prompt_for_missing_scene_time(scene)
            .unwrap()
    );

    state
        .execute_legacy_palette_command("chronology never")
        .unwrap();
    assert!(
        state
            .app
            .chronology_preferences()
            .unwrap()
            .missing_scene_time_prompt_dismissed
    );

    let event = state.app.add_event("Arrival", "late evening").unwrap();
    state
        .execute_legacy_palette_command(&format!(
            "event-time-boundaries {event} inclusive exclusive"
        ))
        .unwrap();
    assert_eq!(
        state.app.story_event_interval(event).unwrap().end_boundary,
        story_core::IntervalBoundary::Exclusive
    );
}

#[test]
fn session_read_failures_are_reported() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    fs::create_dir(state.session_path()).unwrap();
    assert!(
        state
            .restore_session()
            .unwrap_err()
            .to_string()
            .contains("Could not read the previous session")
    );
}

#[test]
fn invalid_session_is_reported_without_overwriting_recovery_data() {
    let directory = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(directory.path().join("Project"), "Project").unwrap();
    let mut state = AppState::new(app, default_bindings());
    let bytes = b"{\"buffer_recovery\": \"unfinished scratch";
    fs::write(state.session_path(), bytes).unwrap();
    let error = state.restore_session().unwrap_err().to_string();
    assert!(error.contains("is invalid"), "{error}");
    assert_eq!(fs::read(state.session_path()).unwrap(), bytes);
}

#[test]
fn inactive_analytics_pane_uses_its_own_selection_snapshot_and_expansion() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    app.create_scene(chapter, "Analysis scene", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let layout = state.pane_layout.clone().unwrap();
    let analytics_pane = layout.panes()[0];
    let editor_pane = layout.panes()[1];
    {
        let pane = state.pane_states.get_mut(analytics_pane).unwrap();
        pane.workspace = Workspace::Analytics;
        pane.source_key = workspace_source_key(Workspace::Analytics);
        pane.analytics_expanded_categories
            .insert("Linguistic Analysis".into());
        pane.analytics_selection_snapshot = Some(AnalyticsSelectionSnapshot {
            source_label: "INACTIVE-PANE-SNAPSHOT".into(),
            language: "en-GB".into(),
            text: "A unique passage belongs only to this Analytics pane.".into(),
            source_span: None,
        });
    }
    let analytics_pane_state = state.pane_states.get(analytics_pane).unwrap();
    let rows = analytics_workspace_items(&state, Some(analytics_pane_state));
    let sections = analytics_sections(&rows);
    let navigation = analytics_navigation_entries(
        &sections,
        &analytics_pane_state.analytics_expanded_categories,
    );
    let selected_category = navigation
        .iter()
        .position(|entry| {
            let (title, _) = analytics_selected_rows(&sections, Some(entry));
            title.ends_with("Selected passage")
        })
        .expect("the pane snapshot creates a Selected passage subsection");
    let (_, selected_rows) = analytics_selected_rows(&sections, navigation.get(selected_category));
    let selected_result = selected_rows
        .iter()
        .find(|row| row.contains("INACTIVE-PANE-SNAPSHOT"))
        .expect("the selected subsection contains its pane-local snapshot")
        .clone();
    {
        let pane = state.pane_states.get_mut(analytics_pane).unwrap();
        pane.selected = selected_category;
        pane.analytics_selected_result = Some(selected_result);
    }
    assert!(state.focus_manual_pane(editor_pane));
    assert_eq!(state.workspace, Workspace::Editor);

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
    terminal
        .draw(|frame| {
            draw_registered_inactive_pane(
                frame,
                &mut state,
                analytics_pane,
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
    assert!(rendered.contains("Analytics"), "{rendered}");
    assert!(rendered.contains("Selected passage"), "{rendered}");
    assert!(rendered.contains("INACTIVE-PANE-SNAPSHOT"), "{rendered}");
}

#[test]
fn outline_timeline_search_and_diagnostics_can_open_and_restore_as_buffers() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Moonstone discovery", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Mira finds the Moonstone.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    for (command, expected_text) in [
        ("reference-outline", "Chapter One"),
        ("reference-timeline", "Moonstone discovery"),
        ("reference-search Moonstone", "Moonstone"),
        ("reference-diagnostics", "No current compile diagnostics."),
    ] {
        state.execute_legacy_palette_command(command).unwrap();
        let pane = state
            .focused_registered_pane()
            .expect("requested view opens in a pane");
        assert_eq!(pane.ownership, PaneOwnership::Author);
        assert!(pane.content.contains(expected_text));
        state
            .execute_legacy_palette_command("reference-close")
            .unwrap();
        assert!(state.pane_states.additional().is_empty());
    }
    state
        .execute_legacy_palette_command("compile-results")
        .unwrap();
    assert_eq!(state.pane_states.additional().len(), 1);
    assert_eq!(
        state.pane_states.additional()[0].content,
        "No Compile runs have been recorded."
    );
    state.save_session().unwrap();
    let saved: SessionSnapshot =
        serde_json::from_slice(&fs::read(state.session_path()).unwrap()).unwrap();
    assert_eq!(
        saved
            .pane_view_states
            .iter()
            .filter(|pane| pane.pane_id != 1)
            .count(),
        1,
        "{saved:?}"
    );

    let mut reopened = AppState::new(
        WriterApp::open_project(&project).unwrap(),
        default_bindings(),
    );
    reopened.restore_session().unwrap();
    assert_eq!(
        reopened.pane_states.additional().len(),
        1,
        "restored pane sources: {:?}",
        reopened
            .pane_states
            .additional()
            .iter()
            .map(|pane| (&pane.source_key, &pane.ownership, pane.pane_id))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        reopened.pane_states.additional()[0].content,
        "No Compile runs have been recorded."
    );
}

#[test]
fn refs_search_reports_raw_text_matches_without_claiming_presence() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Mention", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Someone mentioned Mara in a letter.")
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.mode = Some(':');
    state.prompt = "refs Mara".into();
    state.command().unwrap();
    assert_eq!(state.search_locations.len(), 1);
    assert!(state.message.contains("raw textual reference"));
    assert!(state.message.contains("do not imply character presence"));
    assert!(state.search_result_rows[0].contains("Mention:1:"));
}

#[test]
fn outline_word_budget_badges_distinguish_calculated_and_manual_targets() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    app.set_word_budget_target(
        story_core::WordBudgetOwner::Book(app.get_project().unwrap().id),
        Some(1500),
    )
    .unwrap();
    app.recalculate_word_budgets().unwrap();
    assert_eq!(
        outline_word_budget_badge(&app, story_core::WordBudgetOwner::Chapter(chapter), 599),
        "[599 / ~1500]"
    );
    app.set_word_budget_target(story_core::WordBudgetOwner::Chapter(chapter), Some(1500))
        .unwrap();
    assert_eq!(
        outline_word_budget_badge(&app, story_core::WordBudgetOwner::Chapter(chapter), 599),
        "[599 / 1500]"
    );
}

#[test]
fn applying_replace_all_closes_find_panel_and_reports_result() {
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
    state
        .stage_replace_preview(
            "current",
            "word",
            "term",
            story_core::FindOptions::default(),
            false,
        )
        .unwrap();
    handle(&mut state, KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE)).unwrap();
    assert!(state.find_replace_state.is_closed());
    assert!(state.message.contains("Applied 2 replacement"));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, "term term");
}

#[test]
fn unattached_dirty_editor_buffer_cannot_be_reported_as_successfully_saved() {
    let root = tempfile::tempdir().unwrap();
    let project = WriterApp::create_project(root.path().join("Book"), "Book").unwrap();
    let mut state = AppState::new(project, default_bindings());
    state.workspace = Workspace::Editor;
    state
        .editor
        .replace_active(vec!["unattached text that must remain visible".into()]);
    state.editor.dirty = true;

    let error = state.save().unwrap_err();

    assert!(
        error
            .to_string()
            .contains("not attached to a manuscript document")
    );
    assert!(state.editor.dirty);
    assert_eq!(
        state.editor.join("\n"),
        "unattached text that must remain visible"
    );
    assert!(state.focused_scene_id().is_none());
    assert!(state.focused_content_unit_id().is_none());
    assert_eq!(state.app.list_scenes(false).unwrap().len(), 0);
}

#[test]
fn analytics_scene_status_rows_report_counts_and_explicit_denominators() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    app.create_scene(chapter, "Third", 2).unwrap();
    app.update_scene_statuses(&[first], SceneStatus::Drafting)
        .unwrap();
    app.update_scene_statuses(&[second], SceneStatus::Complete)
        .unwrap();
    let rows = analytics_scene_status_rows(&app);
    assert_eq!(rows[0], "Scene status · denominator 3 manuscript scenes");
    assert!(
        rows.iter()
            .any(|row| row == "Status · First Draft · 1/3 scenes (33.3%)")
    );
    assert!(rows.iter().any(|row| row == "  Scene · First"));
    assert!(rows.iter().any(|row| row == "  Scene · Second"));
    assert!(rows.iter().any(|row| row == "  Scene · Third"));
    assert!(
        rows.iter()
            .any(|row| row == "Status · Final Draft · 1/3 scenes (33.3%)")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Status · Not Started · 1/3 scenes (33.3%)")
    );

    let empty = WriterApp::create_project(directory.path().join("Empty"), "Empty").unwrap();
    assert_eq!(
        analytics_scene_status_rows(&empty),
        [
            "Scene status · denominator 0 manuscript scenes",
            "No manuscript scenes to classify"
        ]
    );
}

#[test]
fn analytics_publication_inclusion_reports_scene_and_word_denominators() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let included = app.create_scene(chapter, "Included", 0).unwrap();
    let excluded = app.create_scene(chapter, "Excluded", 1).unwrap();
    app.create_scene(chapter, "Empty", 2).unwrap();
    for (id, source) in [(included, "one two"), (excluded, "three")] {
        let (_, hash) = app.load_scene_text(id).unwrap();
        app.save_scene_text(id, Some(&hash), source).unwrap();
    }
    app.set_scene_included(excluded, false).unwrap();
    let rows = analytics_publication_inclusion_rows(&app, &app.analytics_dataset().unwrap());
    assert_eq!(
        rows[0],
        "Publication inclusion · current Scene flags · denominator 3 active scenes · 3 scene words · not a profile preview"
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Included scenes · 2/3 scenes (66.7%) · 2/3 words (66.7%)" })
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Excluded scenes · 1/3 scenes (33.3%) · 1/3 words (33.3%)" })
    );
    assert_eq!(rows[2], "  Scene · Included");
    assert_eq!(rows[3], "  Scene · Empty");
    assert_eq!(rows[5], "  Scene · Excluded");

    let sections = analytics_sections(&rows);
    let (_, scene_status) = sections
        .iter()
        .find(|(category, _)| category == "Scene status")
        .expect("inclusion rows stay with the scene status report family");
    let subsections = analytics_subsections("Scene status", scene_status);
    assert!(
        subsections
            .iter()
            .any(|subsection| subsection.title == "Publication inclusion")
    );
}

#[test]
fn analytics_prose_inclusion_uses_active_word_counts_and_drilldown_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let included = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Included Preface",
            None,
            0,
            None,
        )
        .unwrap();
    let excluded = app
        .create_content_unit(
            story_core::ContentUnitKind::BackMatter,
            "Excluded Notes",
            None,
            0,
            None,
        )
        .unwrap();
    for (id, source) in [(included, "one two three"), (excluded, "four")] {
        let (_, hash) = app.load_content_unit_text(id).unwrap();
        app.save_content_unit_text(id, Some(&hash), source).unwrap();
    }
    app.set_content_unit_included(excluded, false).unwrap();
    let rows = analytics_prose_inclusion_rows(
        &app,
        &[
            (included, "Included Preface".into(), 3),
            (excluded, "Excluded Notes".into(), 1),
        ],
    );
    assert_eq!(
        rows[0],
        "Prose-document inclusion · current flags · denominator 2 active prose documents · 4 document words · not a profile preview"
    );
    assert_eq!(
        rows[1],
        "Included prose documents · 1/2 documents (50.0%) · 3/4 words (75.0%)"
    );
    assert_eq!(
        rows[2],
        "  Document source · Prose document · Included Preface"
    );
    assert_eq!(
        rows[3],
        "Excluded prose documents · 1/2 documents (50.0%) · 1/4 words (25.0%)"
    );
    assert_eq!(
        rows[4],
        "  Document source · Prose document · Excluded Notes"
    );
    assert_eq!(
        analytics_result_content_unit_id(&app, &rows[4]).unwrap(),
        Some(excluded)
    );
    let sections = analytics_sections(&rows);
    let (_, scene_status) = sections
        .iter()
        .find(|(category, _)| category == "Scene status")
        .unwrap();
    assert!(
        analytics_subsections("Scene status", scene_status)
            .iter()
            .any(|subsection| subsection.title == "Publication inclusion")
    );
}

#[test]
fn analytics_status_svg_uses_explicit_denominators_and_escapes_labels() {
    let rows = vec![
        "Scene status · denominator 4 manuscript scenes".to_owned(),
        "Status · Draft & <review> · 3/4 scenes (75.0%)".to_owned(),
        "Status · Final · 1/4 scenes (25.0%)".to_owned(),
        "  Scene · Example".to_owned(),
    ];
    let chart = analytics_status_chart_svg(&rows).unwrap();
    assert!(chart.contains("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(chart.contains("Denominator: 4 manuscript scenes"));
    assert!(chart.contains("Draft &amp; &lt;review&gt;"));
    assert!(chart.contains("3/4, 75.0%"));
    assert!(!chart.contains("Draft & <review>"));

    let empty = analytics_status_chart_svg(&[
        "Scene status · denominator 0 manuscript scenes".to_owned(),
        "No manuscript scenes to classify".to_owned(),
    ])
    .unwrap();
    assert!(empty.contains("No scenes are available for classification."));
    assert!(analytics_status_chart_svg(&[]).is_err());
}

#[test]
fn custom_report_svg_preserves_labels_denominators_and_overlap() {
    let definition = story_analysis::report_builder::ReportDefinition {
        version: 1,
        name: "Plots & POV".into(),
        group_by: story_analysis::report_builder::ReportDimension::Plotline,
        cross_tab_by: Some(story_analysis::report_builder::ReportDimension::PointOfView),
        scope_node_id: None,
        publication_profile_name: Some("submission".into()),
        measure: story_analysis::report_builder::ReportMeasure::ActualWords,
        filters: Vec::new(),
    };
    let results = [story_analysis::report_builder::ReportResult {
        entity_id: Some("plot-1".into()),
        label: "Harbor & <home>".into(),
        cross_tab_label: Some("Mara".into()),
        value: 4,
        denominator: 9,
        percent: Some(44),
        overlapping: true,
        scene_ids: vec!["scene-1".into()],
    }];
    let svg = analytics_custom_report_svg(&definition, &results).unwrap();
    assert!(svg.contains("Plots &amp; POV"));
    assert!(svg.contains("Harbor &amp; &lt;home&gt; × Mara"));
    assert!(svg.contains("4 / 9 · 44% · overlapping"));
    assert!(!svg.contains("Harbor & <home>"));
}

#[test]
fn analytics_plotline_svg_discloses_overlap_denominator_and_escapes_names() {
    let rows = vec![
            "Plotline coverage · denominator 3 manuscript scenes, 10 scene words · associations overlap".into(),
            "Plotline · Main & <subplot> · 2/3 scenes (66.7%) · 10 associated words (100.0% of scene words)".into(),
            "Plotline · Main · Incident · 2/3 scenes (66.7%) · 8 associated words (80.0% of scene words)".into(),
        ];
    let bars = analytics_plotline_chart_data(&rows).unwrap();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].label, "Main & <subplot>");
    assert_eq!(bars[1].label, "Main · Incident");
    assert_eq!((bars[0].value, bars[0].denominator), (2, 3));
    assert!(bars.iter().map(|bar| bar.value).sum::<usize>() > bars[0].denominator);
    let chart = analytics_plotline_chart_svg(&rows).unwrap();
    assert!(chart.contains("Plotline scene coverage"));
    assert!(chart.contains("Denominator: 3 manuscript scenes · Associations overlap"));
    assert!(chart.contains("percentages may sum above 100 percent"));
    assert!(chart.contains("Main &amp; &lt;subplot&gt;"));
    assert_eq!(chart.matches("2/3, 66.7%").count(), 4);
    assert!(!chart.contains("Main & <subplot>"));

    let empty = analytics_plotline_chart_svg(&[
        "Plotline coverage · denominator 0 manuscript scenes, 0 scene words · associations overlap"
            .into(),
        "No plotlines are defined in this project".into(),
        "Unassigned · 0/0 scenes".into(),
    ])
    .unwrap();
    assert!(empty.contains("No plotlines are defined."));
    assert!(empty.contains("0 manuscript scenes"));
    assert!(analytics_plotline_chart_svg(&[]).is_err());
}

#[test]
fn analytics_character_svg_keeps_zero_coverage_and_discloses_overlap() {
    let rows = vec![
        "Character coverage · 3 scenes · 10 scene words · associations overlap".into(),
        "A & <Name> · 2/3 scenes (66.7%) · 8/10 words (80.0% of scene words) · POV 1".into(),
        "A · B · 2/3 scenes (66.7%) · 5/10 words (50.0% of scene words)".into(),
        "Absent Character · 0/3 scenes (0.0%) · 0/10 words (0.0% of scene words)".into(),
    ];
    let bars = analytics_character_chart_data(&rows).unwrap();
    assert_eq!(bars.len(), 3);
    assert_eq!(bars[0].label, "A & <Name>");
    assert_eq!(bars[1].label, "A · B");
    assert_eq!((bars[2].value, bars[2].denominator), (0, 3));
    assert!(bars.iter().map(|bar| bar.value).sum::<usize>() > bars[0].denominator);
    let chart = analytics_character_chart_svg(&rows).unwrap();
    assert!(chart.contains("Character scene coverage"));
    assert!(chart.contains("Character associations overlap"));
    assert!(chart.contains("Denominator: 3 manuscript scenes · Associations overlap"));
    assert!(chart.contains("A &amp; &lt;Name&gt;"));
    assert!(chart.contains("0/3, 0.0%"));

    let empty = analytics_character_chart_svg(&[
        "Character coverage · 0 scenes · 0 scene words · associations overlap".into(),
        "No characters are defined in this project".into(),
        "No-character scenes · 0/0 (n/a)".into(),
    ])
    .unwrap();
    assert!(empty.contains("No characters are defined."));
    assert!(analytics_character_chart_svg(&[]).is_err());
}

#[test]
fn analytics_location_svg_includes_unassigned_scenes_and_overlap() {
    let rows = vec![
            "Location coverage · denominator 3 scenes".into(),
            "Word denominator · 12 scene words".into(),
            "Location · Harbor · 2/3 scenes (66.7%) · 8 associated words (66.7% of scene words)".into(),
            "Location · Harbor · Archive · 1/3 scenes (33.3%) · 4 associated words (33.3% of scene words)".into(),
            "No-location scenes · 1/3".into(),
        ];
    let bars = analytics_location_chart_data(&rows).unwrap();
    assert_eq!(bars.len(), 3);
    assert_eq!(bars[0].label, "Harbor");
    assert_eq!(bars[1].label, "Harbor · Archive");
    assert_eq!((bars[0].value, bars[0].denominator), (2, 3));
    assert_eq!(bars[2].label, "No location assigned");
    assert_eq!((bars[2].value, bars[2].denominator), (1, 3));

    let overlapping = vec![
        "Location coverage · denominator 3 scenes".into(),
        "Location · Harbor · 2/3 scenes (66.7%) · 8 associated words (66.7% of scene words)".into(),
        "Location · Archive · 2/3 scenes (66.7%) · 4 associated words (33.3% of scene words)"
            .into(),
        "No-location scenes · 1/3".into(),
    ];
    let bars = analytics_location_chart_data(&overlapping).unwrap();
    assert!(bars.iter().map(|bar| bar.value).sum::<usize>() > 3);
    let svg = analytics_location_chart_svg(&overlapping).unwrap();
    assert!(svg.contains("Location scene coverage"));
    assert!(svg.contains("Location assignments can overlap"));
    assert!(svg.contains("No location assigned"));
    assert!(analytics_location_chart_svg(&[]).is_err());
}

#[test]
fn analytics_pov_svg_discloses_overlapping_roles_and_unassigned_scenes() {
    let rows = vec![
        "POV distribution · denominator 3 manuscript scenes".into(),
        "POV · A · B · 2/3 scenes (66.7%)".into(),
        "No recorded POV · 2/3 scenes (66.7%)".into(),
    ];
    let bars = analytics_pov_chart_data(&rows).unwrap();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].label, "A · B");
    assert_eq!(bars[1].label, "No recorded POV");
    assert_eq!(bars.iter().map(|bar| bar.value).sum::<usize>(), 4);
    let svg = analytics_pov_chart_svg(&rows).unwrap();
    assert!(svg.contains("Point-of-view scene distribution"));
    assert!(svg.contains("POV assignments can overlap"));
    assert!(svg.contains("A · B"));
    assert!(svg.contains("No recorded POV"));
    assert!(analytics_pov_chart_svg(&[]).is_err());
}

#[test]
fn analytics_scene_purpose_svg_includes_unspecified_and_single_purpose_denominator() {
    let rows = vec![
            "Scene purpose coverage · 3 active manuscript scenes · 12 scene words · one purpose per scene".into(),
            "Scene purpose · Setup · 2/3 scenes (66.7%) · 8/12 words (66.7%)".into(),
            "  Scene · Arrival".into(),
            "Unspecified scene purpose · 1/3 scenes (33.3%)".into(),
            "  Scene · Interlude".into(),
        ];
    let bars = analytics_scene_purpose_chart_data(&rows).unwrap();
    assert_eq!(
        bars,
        [
            AnalyticsChartBar {
                label: "Setup".into(),
                value: 2,
                denominator: 3,
            },
            AnalyticsChartBar {
                label: "Unspecified".into(),
                value: 1,
                denominator: 3,
            },
        ]
    );
    let svg = analytics_scene_purpose_chart_svg(&rows).unwrap();
    assert!(svg.contains("Scene purpose distribution"));
    assert!(svg.contains("One purpose per scene"));
    assert!(svg.contains("Setup"));
    assert!(svg.contains("2/3, 66.7%"));
    assert!(svg.contains("Unspecified"));
    assert!(svg.contains("1/3, 33.3%"));
    assert!(analytics_scene_purpose_chart_svg(&[]).is_err());
}

#[test]
fn analytics_word_budget_svg_compares_hierarchy_targets_and_overages() {
    let rows = vec![
        "Hierarchical word budget · actual words include descendant prose".into(),
        "Book · 130/100 words (130.0%) · manual".into(),
        "  Part & One · 40/50 words (80.0%) · calculated".into(),
        "    Scene · Ending · 2/10 words (20.0%) · manual".into(),
        "  Unallocated · 8 words · target not set".into(),
        "  Zero · 1 words · target is zero; percentage unavailable · manual".into(),
    ];
    let bars = analytics_word_budget_chart_data(&rows);
    assert_eq!(bars.len(), 3);
    assert_eq!(bars[0].label, "Book");
    assert_eq!(
        (bars[0].actual, bars[0].target, bars[0].mode.as_str()),
        (130, 100, "manual")
    );
    assert_eq!((bars[1].depth, bars[1].actual, bars[1].target), (1, 40, 50));
    assert_eq!((bars[2].depth, bars[2].actual, bars[2].target), (2, 2, 10));
    let svg = analytics_word_budget_chart_svg(&rows).unwrap();
    assert!(svg.contains("Actual versus planned manuscript words"));
    assert!(svg.contains("Part &amp; One"));
    assert!(svg.contains("130 / 100 · 130.0% · manual"));
    assert!(svg.contains("30 words over"));
    assert!(
        analytics_word_budget_chart_svg(&[
            "Hierarchical word budget · actual words include descendant prose".into(),
            "Book · 7 words · target not set".into(),
        ])
        .unwrap()
        .contains("No positive word-budget targets")
    );
}

#[test]
fn analytics_word_budget_export_uses_loaded_unsaved_scene_buffer_words() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Live budget");
    let mut app = WriterApp::create_project(&project_path, "Live budget").unwrap();
    let project = app.get_project().unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "one two").unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Book(project.id), Some(20))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Chapter(chapter), Some(10))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Scene(scene), Some(8))
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.editor.seed_loaded_buffer(
        format!("scene:{scene}"),
        vec!["one two three four five".to_owned()],
    );

    let rows = analytics_word_budget_export_rows(&state).unwrap();
    assert!(
        rows.iter().any(|row| row.starts_with("Book · 5/20 words")),
        "{rows:#?}"
    );
    assert!(
        rows.iter().any(|row| row.contains("Chapter · 5/10 words")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Scene · Scene · 5/8 words")),
        "{rows:#?}"
    );
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "one two",
        "analysis must not persist the temporary displayed buffer"
    );
}

#[test]
fn analytics_browser_groups_report_rows_without_losing_category_content() {
    let rows = vec![
            "3 scenes".into(),
            "Manuscript progress · 10 words · target not set".into(),
            "Scene status · denominator 3 manuscript scenes".into(),
            "Status · Draft · 1/3 scenes (33.3%)".into(),
            "POV distribution · denominator 3 manuscript scenes".into(),
            "POV · Mara · 1/3 scenes (33.3%)".into(),
            "Character coverage · 3 scenes · 10 scene words · associations overlap".into(),
            "Location coverage · denominator 3 scenes".into(),
            "Plotline coverage · denominator 3 manuscript scenes, 10 scene words · associations overlap".into(),
            "Book · 10/100 words".into(),
            "Custom metadata · denominator is applicable owners".into(),
            "Chronology disabled for this book".into(),
            "Daily writing · 10 words".into(),
        ];

    let sections = analytics_sections(&rows);
    let names = sections
        .iter()
        .map(|(name, _)| name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        [
            "Overview",
            "Scene status",
            "Point of view",
            "Characters",
            "Locations",
            "Plots and subplots",
            "Structure & budgets",
            "Custom metadata",
            "Chronology",
            "Writing activity",
        ]
    );
    let grouped = sections
        .iter()
        .flat_map(|(_, rows)| rows.iter().cloned())
        .collect::<BTreeSet<_>>();
    assert_eq!(grouped, rows.into_iter().collect());
}

#[test]
fn analytics_outline_exposes_expandable_subcategories_and_filtered_results() {
    let rows = vec![
        "Character coverage · 2 scenes · 20 scene words · associations overlap".into(),
        "Mara · 2/2 scenes".into(),
        "No-character scenes · 0/2".into(),
        "Character appearance heatmap · P=POV".into(),
        "Heatmap · First │ Mara:P".into(),
        "Character interactions · shared scene count".into(),
        "Interaction · Mara ↔ Orin · 1 scenes".into(),
    ];
    let sections = analytics_sections(&rows);
    let characters = sections
        .iter()
        .position(|(name, _)| name == "Characters")
        .unwrap();
    let subsections = analytics_subsections(&sections[characters].0, &sections[characters].1);
    assert_eq!(
        subsections
            .iter()
            .map(|subsection| subsection.title.as_str())
            .collect::<Vec<_>>(),
        ["Coverage", "Scene participation", "Interactions"]
    );
    let collapsed = analytics_navigation_entries(&sections, &BTreeSet::new());
    assert_eq!(collapsed.len(), sections.len());
    let expanded =
        analytics_navigation_entries(&sections, &BTreeSet::from(["Characters".to_owned()]));
    let labels = expanded
        .iter()
        .map(|entry| entry.label.as_str())
        .collect::<Vec<_>>();
    assert!(labels.contains(&"  · Coverage"));
    assert!(labels.contains(&"  · Scene participation"));
    assert!(labels.contains(&"  · Interactions"));
    let participation = expanded
        .iter()
        .find(|entry| entry.category_index == characters && entry.subsection_index == Some(1))
        .unwrap();
    let (title, results) = analytics_selected_rows(&sections, Some(participation));
    assert_eq!(title, "Characters / Scene participation");
    assert_eq!(
        results,
        [
            "Character appearance heatmap · P=POV",
            "Heatmap · First │ Mara:P"
        ]
    );
    assert!(
        !results
            .iter()
            .any(|result| result.starts_with("Interaction ·"))
    );
}

#[test]
fn analytics_subsections_merge_non_contiguous_rows_without_duplicate_categories() {
    let rows = vec![
        "Budget preview · Book · 100 words".into(),
        "Chapter progress · 2/4 chapters".into(),
        "Scene length statistics · 3 manuscript scenes · actual words".into(),
        "Mean · 42.0 words".into(),
        "Hierarchical word budget · manual and calculated allocations".into(),
        "Book · 100/100 words".into(),
    ];
    let sections = analytics_sections(&rows);
    let (category, category_rows) = sections
        .iter()
        .find(|(name, _)| name == "Structure & budgets")
        .unwrap();
    let subsections = analytics_subsections(category, category_rows);
    let titles = subsections
        .iter()
        .map(|section| section.title.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        titles,
        ["Word budgets", "Structural distribution", "Scene lengths"]
    );
    assert_eq!(
        subsections[0].rows,
        [
            "Budget preview · Book · 100 words",
            "Hierarchical word budget · manual and calculated allocations",
            "Book · 100/100 words",
        ]
    );
}

#[test]
fn analytics_research_coverage_keeps_scene_rows_in_their_report() {
    let rows = vec![
            "Research coverage · explicit Cites links · denominator 3 active scenes · source associations overlap".into(),
            "Evidence citation coverage · 2/3 scenes cite at least one research source (66.7%)".into(),
            "Uncited scenes · 1/3 active scenes (33.3%)".into(),
            "  Scene · Third".into(),
            "Research item · Survey map · 2/3 citing scenes".into(),
            "  Scene · First".into(),
            "Unused research · Unused source".into(),
        ];
    let sections = analytics_sections(&rows);
    let (category, category_rows) = sections
        .iter()
        .find(|(name, _)| name == "Research Coverage")
        .unwrap();
    let subsections = analytics_subsections(category, category_rows);
    let uncited = subsections
        .iter()
        .find(|section| section.title == "Uncited scenes")
        .unwrap();
    assert!(
        uncited.rows.iter().any(|row| row == "  Scene · Third"),
        "uncited report rows: {uncited:#?}; all report sections: {subsections:#?}; grouped category rows: {category_rows:#?}"
    );
    let sources = subsections
        .iter()
        .find(|section| section.title == "Source coverage")
        .unwrap();
    assert!(sources.rows.iter().any(|row| row == "  Scene · First"));
    assert!(
        sources
            .rows
            .iter()
            .any(|row| row == "Unused research · Unused source")
    );
}

#[test]
fn analytics_coverage_and_contributors_belong_to_writing_progress() {
    let rows = vec![
        "Writing streak · current 1 day".into(),
        "Coverage PASS · Mara appearance · 2/2 scenes · rule-1".into(),
        "  Scene · First".into(),
        "  Scene · Second".into(),
    ];
    let sections = analytics_sections(&rows);
    let (category, category_rows) = sections
        .iter()
        .find(|(name, _)| name == "Writing activity")
        .unwrap();
    let subsections = analytics_subsections(category, category_rows);
    let progress = subsections
        .iter()
        .find(|subsection| subsection.title == "Writing progress")
        .unwrap();
    assert!(
        progress
            .rows
            .iter()
            .any(|row| row.starts_with("Coverage PASS"))
    );
    assert!(progress.rows.iter().any(|row| row == "  Scene · First"));
    assert!(progress.rows.iter().any(|row| row == "  Scene · Second"));
    let sessions = subsections
        .iter()
        .find(|subsection| subsection.title == "Writing sessions")
        .unwrap();
    assert_eq!(sessions.rows, ["Writing streak · current 1 day"]);
}

#[test]
fn analytics_outline_expansion_survives_session_restore() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Analytics Workspace");
    let app = WriterApp::create_project(&project, "Analytics Workspace").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.switch(Workspace::Analytics);
    state
        .pane_states
        .get_mut(state.focused_pane_id())
        .unwrap()
        .analytics_expanded_categories
        .insert("Characters".into());
    state.save_session().unwrap();
    drop(state);

    let app = WriterApp::open_project(project).unwrap();
    let mut reopened = AppState::new(app, default_bindings());
    reopened.restore_session().unwrap();
    assert_eq!(reopened.workspace, Workspace::Analytics);
    assert!(
        reopened
            .focused_registered_pane()
            .unwrap()
            .analytics_expanded_categories
            .contains("Characters")
    );
}

#[test]
fn analytics_scene_drilldown_requires_one_matching_stable_scene_identity() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Arrival", 0).unwrap();
    assert_eq!(
        analytics_result_scene_id(&app, "Heatmap · Arrival │ Mara:P").unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(&app, "  First: Arrival").unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(&app, "  Last: Arrival").unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(&app, "  Scene · Arrival").unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(
            &app,
            "Missing required metadata · Scene · Arrival · Source reviewed"
        )
        .unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(&app, "Plotline · Main Plot · 1/1 scenes").unwrap(),
        None
    );

    app.create_scene(chapter, "Arrival", 1).unwrap();
    let error = analytics_result_scene_id(&app, "Heatmap · Arrival │ Mara:P")
        .unwrap_err()
        .to_string();
    assert!(error.contains("multiple scenes"), "{error}");
    let error = analytics_result_scene_id(&app, "Scene · Arrival")
        .unwrap_err()
        .to_string();
    assert!(error.contains("multiple scenes"), "{error}");
    let error = analytics_result_scene_id(&app, "Last: Arrival")
        .unwrap_err()
        .to_string();
    assert!(error.contains("multiple scenes"), "{error}");
}

#[test]
fn analytics_location_coverage_uses_scene_denominator_and_deduplicates_each_scene() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    app.create_scene(chapter, "Unassigned", 2).unwrap();
    let harbor = app.create_location("Harbor").unwrap();
    app.create_location("Archive").unwrap();
    app.update_scene_start_locations(&[first], Some(harbor))
        .unwrap();
    app.update_scene_end_locations(&[first], Some(harbor))
        .unwrap();
    app.update_scene_start_locations(&[second], Some(harbor))
        .unwrap();
    let data = app.analytics_dataset().unwrap();
    let locations = app
        .list_locations()
        .unwrap()
        .into_iter()
        .map(|location| (location.id.to_string(), location.name))
        .collect::<Vec<_>>();
    let rows = analytics_location_coverage_rows(&data, &locations);
    assert_eq!(rows[0], "Location coverage · denominator 3 scenes");
    assert!(
        rows.iter().any(|row| row
            == "Location · Harbor · 2/3 scenes (66.7%) · 0 associated words (n/a of scene words)"),
        "{rows:?}"
    );
    assert!(
        rows.iter().any(|row| row
            == "Location · Archive · 0/3 scenes (0.0%) · 0 associated words (n/a of scene words)"),
        "{rows:?}"
    );
    assert!(
        rows.iter().any(|row| row == "No-location scenes · 1/3"),
        "{rows:?}"
    );
    assert!(rows.iter().any(|row| row == "  Scene · First"), "{rows:?}");
    assert!(rows.iter().any(|row| row == "  Scene · Second"), "{rows:?}");
    assert!(
        rows.iter()
            .any(|row| row == "  Unassigned scene · Unassigned"),
        "{rows:?}"
    );
}

#[test]
fn analytics_location_transitions_separate_scene_changes_and_unknown_boundaries() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let third = app.create_scene(chapter, "Third", 2).unwrap();
    app.create_scene(chapter, "Unassigned", 3).unwrap();
    let harbor = app.create_location("Harbor").unwrap();
    let archive = app.create_location("Archive").unwrap();
    app.update_scene_start_locations(&[first], Some(harbor))
        .unwrap();
    app.update_scene_end_locations(&[first], Some(archive))
        .unwrap();
    app.update_scene_start_locations(&[second], Some(archive))
        .unwrap();
    app.update_scene_end_locations(&[second], Some(harbor))
        .unwrap();
    app.update_scene_start_locations(&[third], Some(archive))
        .unwrap();
    app.update_scene_end_locations(&[third], Some(archive))
        .unwrap();

    let rows = analytics_location_transition_rows(&app);
    assert_eq!(rows[0], "Location transitions · manuscript order");
    assert!(rows.iter().any(|row| row == "Within-scene · 2/4 changes"));
    assert!(rows.iter().any(|row| row == "Between scenes · 1/3 changes"));
    assert!(
        rows.iter()
            .any(|row| row == "Unassigned endpoints · 2 boundaries")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Within · Harbor → Archive · 1")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Within · Archive → Harbor · 1")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Between · Harbor → Archive · 1")
    );
    assert!(rows.iter().any(|row| row == "  Scene · First"));
    assert_eq!(
        rows.iter().filter(|row| *row == "  Scene · Second").count(),
        2
    );
    assert!(rows.iter().any(|row| row == "  Scene · Third"));
    let sections = analytics_sections(&rows);
    let (category, results) = sections
        .iter()
        .find(|(category, _)| category == "Locations")
        .unwrap();
    let transitions = analytics_subsections(category, results)
        .into_iter()
        .find(|subsection| subsection.title == "Transitions")
        .unwrap();
    assert!(transitions.rows.iter().any(|row| row == "  Scene · First"));
    assert!(transitions.rows.iter().any(|row| row == "  Scene · Third"));
}

#[test]
fn analytics_location_scene_evidence_stays_with_its_coverage_subsection() {
    let rows = vec![
        "Location coverage · denominator 3 scenes".into(),
        "Location · Harbor · 2/3 scenes (66.7%) · 8 associated words (66.7% of scene words)".into(),
        "  Scene · First".into(),
        "  Scene · Second".into(),
        "No-location scenes · 1/3".into(),
        "  Unassigned scene · Third".into(),
        "Location transitions · manuscript order".into(),
        "Within-scene · 1/3 changes".into(),
        "Within · Harbor → Archive · 1".into(),
        "  Scene · Second".into(),
    ];
    let subsections = analytics_subsections("Locations", &rows);
    let coverage = subsections
        .iter()
        .find(|subsection| subsection.title == "Location coverage")
        .unwrap();
    assert!(coverage.rows.iter().any(|row| row == "  Scene · First"));
    assert!(coverage.rows.iter().any(|row| row == "  Scene · Second"));
    assert!(
        coverage
            .rows
            .iter()
            .any(|row| row == "  Unassigned scene · Third")
    );

    let transitions = subsections
        .iter()
        .find(|subsection| subsection.title == "Transitions")
        .unwrap();
    assert!(transitions.rows.iter().any(|row| row == "  Scene · Second"));
    assert!(!transitions.rows.iter().any(|row| row == "  Scene · First"));
}

#[test]
fn analytics_csv_escaping_quotes_commas_quotes_and_multiline_values() {
    assert_eq!(csv_escape_field("plain value"), "plain value");
    assert_eq!(csv_escape_field("series, title"), "\"series, title\"");
    assert_eq!(csv_escape_field("the \"first\""), "\"the \"\"first\"\"\"");
    assert_eq!(csv_escape_field("two\nlines"), "\"two\nlines\"");
}

#[test]
fn readability_reports_unsupported_languages_without_applying_english_formulas() {
    let rows = analytics_readability_rows("fr-FR", "Le chat est ici.");
    assert!(rows.iter().any(|row| row.contains("unsupported language")));
    assert!(
        rows.iter()
            .any(|row| row.contains("no approved language-appropriate formula"))
    );
    assert!(!rows.iter().any(|row| row.contains("Flesch Reading Ease")));
}

#[test]
fn analytics_readability_uses_unsaved_buffers_and_document_language_overrides() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let english = app.create_scene(chapter, "English", 0).unwrap();
    let french = app.create_scene(chapter, "French", 1).unwrap();
    app.set_scene_language(french, Some("fr-FR")).unwrap();
    for (scene, source) in [(english, "Saved prose."), (french, "Le chat est ici.")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), source).unwrap();
    }
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(english).unwrap();
    let buffer = state
        .editor
        .get_buffer_mut(&format!("scene:{english}"))
        .unwrap();
    buffer.replace_lines(vec!["Uncommitted words remain.".into()]);
    buffer.dirty = true;
    state.workspace = Workspace::Analytics;

    let rows = workspace_items(&state);
    assert!(
        rows.iter()
            .any(|row| row.contains("Linguistic analysis · English (en-GB)"))
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Readability sample · 3 words"))
    );
    assert!(
        rows.iter()
            .any(|row| { row.contains("Linguistic analysis · unsupported language (fr-FR)") })
    );
    assert!(rows.iter().any(|row| {
        row.contains("no approved language-appropriate formula is implemented for fr-FR")
    }));
}

#[test]
fn analytics_tsv_escaping_quotes_tabs_quotes_and_multiline_values() {
    assert_eq!(tsv_escape_field("plain value"), "plain value");
    assert_eq!(tsv_escape_field("series\ttitle"), "\"series\ttitle\"");
    assert_eq!(tsv_escape_field("the \"first\""), "\"the \"\"first\"\"\"");
    assert_eq!(tsv_escape_field("two\nlines"), "\"two\nlines\"");
}

#[test]
fn analytics_semantic_media_counts_images_and_markdown_tables_without_inference() {
    let source = "![map](map.svg)\n\n| Heading | Value |\n| --- | --- |\n| A | 1 |\n\n$e=mc^2$";
    assert_eq!(analytics_semantic_media_counts(source), (1, 1));
    assert_eq!(analytics_semantic_image_alt_text(source), vec![true]);
    assert_eq!(
        analytics_semantic_image_alt_text("![**Harbor** at dawn](harbor.svg)\n\n![](map.svg)"),
        vec![true, false]
    );
    assert_eq!(analytics_semantic_media_counts("plain prose only"), (0, 0));
}

#[test]
fn analytics_heading_hierarchy_reports_levels_skips_and_documents_without_headings() {
    let documents = vec![
        ("Scene · Opening".into(), "# Welcome\n\n### Safety".into()),
        (
            "Prose document · Preface".into(),
            "## A reader's guide".into(),
        ),
        ("Scene · Plain scene".into(), "Unstructured prose.".into()),
    ];
    let rows = analytics_heading_hierarchy_rows(&documents);
    assert!(rows.iter().any(|row| {
            row == "Manuscript heading hierarchy · 3 headings across 3 prose documents · H1 1 · H2 1 · H3 1"
        }));
    assert!(
        rows.iter()
            .any(|row| { row == "Potential heading level skip · Scene · Opening · H1 to H3" })
    );
    assert!(rows.iter().any(|row| row == "Heading · H1 · Welcome"));
    assert!(
        rows.iter()
            .any(|row| row == "Heading document · Prose document · Preface")
    );
    assert!(
        rows.iter()
            .any(|row| row == "No heading markup · Scene · Plain scene")
    );
    let sections = analytics_sections(&rows);
    assert!(
        sections
            .iter()
            .any(|(category, _)| category == "Structural Analysis")
    );
    assert!(
        analytics_heading_hierarchy_rows(&[("Scene · Plain".into(), "Text".into())]).is_empty()
    );
}

#[test]
fn analytics_heading_document_results_resolve_exact_scene_and_prose_identities() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Preface",
            None,
            0,
            None,
        )
        .unwrap();
    assert_eq!(
        analytics_result_scene_id(&app, "Heading document · Scene · Opening").unwrap(),
        Some(scene)
    );
    assert_eq!(
        analytics_result_scene_id(&app, "Document source · Scene · Opening").unwrap(),
        Some(scene)
    );
    assert_eq!(
        analytics_result_scene_id(&app, "Chapter source · Scene · Opening").unwrap(),
        Some(scene)
    );
    assert_eq!(
        analytics_result_content_unit_id(&app, "Heading document · Prose document · Preface")
            .unwrap(),
        Some(prose)
    );
    assert_eq!(
        analytics_result_content_unit_id(&app, "Document source · Prose document · Preface")
            .unwrap(),
        Some(prose)
    );
    assert_eq!(
        analytics_result_content_unit_id(&app, "Chapter source · Prose document · Preface")
            .unwrap(),
        Some(prose)
    );
    assert!(
        analytics_result_content_unit_id(&app, "Heading · H1 · Opening")
            .unwrap()
            .is_none()
    );
}

#[test]
fn analytics_document_readability_keeps_language_and_source_scope_explicit() {
    let english = analytics_document_readability_rows(
        "Scene · Opening",
        "en-GB",
        "The river bends beneath the distant hill. Mara walks toward the quiet station.",
    );
    assert!(
        english
            .iter()
            .any(|row| row == "Document readability · Scene · Opening · en-GB")
    );
    assert!(english.iter().any(|row| {
        row.contains("Document detail · Scene · Opening · Readability · Flesch Reading Ease")
    }));
    assert_eq!(english.last().unwrap(), "Document source · Scene · Opening");

    let french = analytics_document_readability_rows(
        "Scene · French note",
        "fr-FR",
        "Le narrateur arrive dans la ville.",
    );
    assert!(french.iter().any(|row| {
        row.contains("no approved language-appropriate formula is implemented for fr-FR")
    }));
    let sections = analytics_sections(&english);
    assert!(sections.iter().any(|(category, rows)| {
        category == "Linguistic Analysis"
            && analytics_subsections(category, rows)
                .iter()
                .any(|subsection| subsection.title == "Document comparisons")
    }));
}

#[test]
fn analytics_chapter_readability_aggregates_descendants_by_effective_language() {
    let section = story_core::NodeId::new();
    let chapter = story_core::NodeId::new();
    let nested_section = story_core::NodeId::new();
    let nodes = vec![
        story_storage::StructuralNodeSummary {
            id: section,
            parent_id: None,
            parent_scene_id: None,
            kind: "section".into(),
            title: "Part One".into(),
            synopsis: String::new(),
            position: 0,
            target_words: None,
            archived: false,
        },
        story_storage::StructuralNodeSummary {
            id: chapter,
            parent_id: Some(section),
            parent_scene_id: None,
            kind: "chapter".into(),
            title: "The Arrival".into(),
            synopsis: String::new(),
            position: 0,
            target_words: None,
            archived: false,
        },
        story_storage::StructuralNodeSummary {
            id: nested_section,
            parent_id: Some(chapter),
            parent_scene_id: None,
            kind: "section".into(),
            title: "The Station".into(),
            synopsis: String::new(),
            position: 0,
            target_words: None,
            archived: false,
        },
    ];
    let documents = vec![
        AnalyticsReadabilityDocument {
            title: "Opening scene".into(),
            kind: "Scene",
            parent: Some(nested_section),
            language: "en-GB".into(),
            text: "Mara entered the station. The train arrived.".into(),
        },
        AnalyticsReadabilityDocument {
            title: "Chapter prose".into(),
            kind: "Prose document",
            parent: Some(chapter),
            language: "en-GB".into(),
            text: "The platform stood empty.".into(),
        },
        AnalyticsReadabilityDocument {
            title: "French scene".into(),
            kind: "Scene",
            parent: Some(chapter),
            language: "fr-FR".into(),
            text: "Le train arrive.".into(),
        },
    ];
    let rows = analytics_chapter_readability_rows(&nodes, &documents);
    assert!(
        rows.iter()
            .any(|row| { row == "Chapter readability · The Arrival · en-GB · 2 documents" })
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Chapter readability · The Arrival · fr-FR · 1 documents" })
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Chapter source · Scene · Opening scene" })
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Chapter source · Prose document · Chapter prose" })
    );
}

#[test]
fn analytics_figures_and_objects_has_its_own_navigable_category() {
    let rows = vec![
        "Figures and objects · semantic manuscript inventory".into(),
        "Embedded images · 1 references across 1 manuscript prose documents".into(),
        "Markdown tables · 0 across 1 manuscript prose documents".into(),
        "Scene · Map · 1 embedded image reference(s)".into(),
        "Equation analysis unavailable · the semantic Markdown model does not classify equations"
            .into(),
    ];
    let sections = analytics_sections(&rows);
    let (_, report_rows) = sections
        .iter()
        .find(|(name, _)| name == "Figures and Objects")
        .unwrap();
    let subsections = analytics_subsections("Figures and Objects", report_rows);
    assert_eq!(subsections.len(), 1);
    assert_eq!(subsections[0].title, "Figure and table inventory");
    assert_eq!(subsections[0].rows, rows);
}

#[test]
fn analytics_issue_report_counts_statuses_and_identifies_linked_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Issues"), "Issues").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Evidence missing", 0).unwrap();
    app.create_scene(chapter, "Unlinked passage", 1).unwrap();
    assert!(analytics_issue_rows(&app).is_empty());
    let issue = app.create_issue("Verify source").unwrap();
    app.create_issue("Unlinked concern").unwrap();
    app.link_issue(first, issue).unwrap();
    app.set_issue_status(issue, "in_progress").unwrap();

    let rows = analytics_issue_rows(&app);
    assert!(
        rows.iter()
            .any(|row| row == "Issue tracking · denominator 2 recorded issues")
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Issue status · open · 1/2 issues (50.0%)" })
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Issue status · in_progress · 1/2 issues (50.0%)" })
    );
    assert!(
        rows.iter()
            .any(|row| row == "Issue · Verify source · in_progress · 1 linked scenes")
    );
    assert!(rows.iter().any(|row| row == "  Scene · Evidence missing"));
    assert!(
        rows.iter()
            .any(|row| row == "Unlinked issue · Unlinked concern")
    );
    let sections = analytics_sections(&rows);
    let (_, issue_rows) = sections.iter().find(|(name, _)| name == "Issues").unwrap();
    assert!(
        issue_rows
            .iter()
            .any(|row| row.contains("Evidence missing"))
    );
    let issue_records = analytics_subsections("Issues", issue_rows)
        .into_iter()
        .find(|subsection| subsection.title == "Issue records")
        .expect("linked issue details have a dedicated report");
    assert!(
        issue_records
            .rows
            .iter()
            .any(|row| row == "  Scene · Evidence missing")
    );
}

#[test]
fn analytics_research_coverage_counts_only_explicit_citations_and_lists_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Research"), "Research").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let third = app.create_scene(chapter, "Third", 2).unwrap();
    assert!(analytics_research_coverage_rows(&app).is_empty());
    let map = app
        .create_research_item("Survey map", "map notes", "text", None, None)
        .unwrap();
    let census = app
        .create_research_item("Census", "population notes", "text", None, None)
        .unwrap();
    app.create_research_item("Unused source", "unused", "text", None, None)
        .unwrap();
    for (scene, research, kind) in [
        (first, map, story_core::LinkKind::Cites),
        (second, map, story_core::LinkKind::Cites),
        (first, census, story_core::LinkKind::Cites),
        (third, map, story_core::LinkKind::Related),
    ] {
        app.create_story_link(&story_core::StoryLink {
            id: story_core::LinkId::new(),
            source: story_core::EntityRef::Scene(scene),
            source_anchor: None,
            target: story_core::EntityRef::Research(research),
            target_anchor: None,
            kind,
            label: String::new(),
        })
        .unwrap();
    }
    let rows = analytics_research_coverage_rows(&app);
    for expected in [
        "Research coverage · explicit Cites links · denominator 3 active scenes · source associations overlap",
        "Evidence citation coverage · 2/3 scenes cite at least one research source (66.7%)",
        "Uncited scenes · 1/3 active scenes (33.3%)",
        "  Scene · Third",
        "Research item · Survey map · 2/3 citing scenes",
        "Research item · Census · 1/3 citing scenes",
        "Research item · Unused source · 0/3 citing scenes",
        "Unused research · Unused source",
    ] {
        assert!(
            rows.iter().any(|row| row == expected),
            "{expected}: {rows:#?}"
        );
    }
    assert!(rows.iter().any(|row| row == "  Scene · First"));
    let sections = analytics_sections(&rows);
    assert!(sections.iter().any(|(name, _)| name == "Research Coverage"));
}

#[test]
fn analytics_html_escapes_markup_and_preserves_line_breaks() {
    assert_eq!(
        escape_analytics_html("<chapter title> & \"quoted\"\nnext"),
        "&lt;chapter title&gt; &amp; &quot;quoted&quot;<br>next"
    );
    assert_eq!(escape_analytics_html("it's safe"), "it&#39;s safe");
}

#[test]
fn analytics_custom_metadata_reports_applicable_owner_denominators() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let book = app.get_project().unwrap().id;
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let field = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: field,
            name: "Narrative Function".into(),
            field_type: story_core::FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[
            story_core::CustomFieldOwnerKind::Book,
            story_core::CustomFieldOwnerKind::Section,
            story_core::CustomFieldOwnerKind::Chapter,
            story_core::CustomFieldOwnerKind::Scene,
        ],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Book(book),
        field,
        &story_core::FieldValue::Text("Novel metadata".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Section(section),
        field,
        &story_core::FieldValue::Text("Inciting incident".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(scene),
        field,
        &story_core::FieldValue::Text("Turning point".into()),
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    let rows = analytics_structural_custom_metadata_rows(&state);
    assert!(
        rows.iter()
            .any(|row| row == "Narrative Function · Book · set 1/1 · unset 0/1"),
        "Book denominator should include the applicable Book root: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| { row == "  Narrative Function · Book · Novel metadata · 1/1" })
    );
    assert!(
        rows.iter()
            .any(|row| row == "Narrative Function · Section · set 1/1 · unset 0/1"),
        "Section denominator should include the applicable Section: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| row == "Narrative Function · Chapter · set 0/1 · unset 1/1"),
        "unset Chapter values should remain visible in the applicable denominator: {rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| { row == "  Narrative Function · Scene · Turning point · 1/1" })
    );
    assert!(rows.iter().any(|row| row == "    Scene · Scene One"));
    assert_eq!(
        analytics_result_scene_id(&state.app, "    Scene · Scene One").unwrap(),
        Some(scene)
    );
    assert!(
        rows.iter()
            .any(|row| { row == "  Narrative Function · Section · Inciting incident · 1/1" })
    );
    for (kind, id, title, expected_owner) in [
        (
            "Book",
            book.to_string(),
            "Book",
            story_core::CustomFieldOwner::Book(book),
        ),
        (
            "Section",
            section.to_string(),
            "Part One",
            story_core::CustomFieldOwner::Section(section),
        ),
        (
            "Chapter",
            chapter.to_string(),
            "Chapter One",
            story_core::CustomFieldOwner::Chapter(chapter),
        ),
        (
            "Scene",
            scene.to_string(),
            "Scene One",
            story_core::CustomFieldOwner::Scene(scene),
        ),
    ] {
        let owner_row = format!("    Metadata owner · {kind} · {id} · {title}");
        assert!(rows.contains(&owner_row), "missing {owner_row}");
        assert_eq!(
            analytics_result_custom_metadata_owner(&owner_row).unwrap(),
            Some(expected_owner)
        );
    }
}

#[test]
fn analytics_metadata_drilldown_selects_stable_structural_owner() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());

    assert_eq!(
        open_analytics_custom_metadata_owner(
            &mut state,
            story_core::CustomFieldOwner::Chapter(chapter),
        )
        .unwrap(),
        "Selected Chapter One in the Outline"
    );
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Chapter { id, .. }) if *id == chapter
    ));
    let book = state.app.get_project().unwrap().id;
    assert_eq!(
        open_analytics_custom_metadata_owner(&mut state, story_core::CustomFieldOwner::Book(book),)
            .unwrap(),
        "Opened Book in the Outline"
    );
    assert!(matches!(
        outline_rows(&state).get(state.selected),
        Some(OutlineRow::Book(id)) if *id == book
    ));
}

#[test]
fn analytics_required_metadata_reports_only_missing_applicable_owner_values() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First scene", 0).unwrap();
    app.create_scene(chapter, "Missing scene", 1).unwrap();
    let required = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: required,
            name: "Source reviewed".into(),
            field_type: story_core::FieldType::Text,
            required: true,
            default_value: Some(story_core::FieldValue::Text(String::new())),
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[
            story_core::CustomFieldOwnerKind::Section,
            story_core::CustomFieldOwnerKind::Scene,
        ],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Section(section),
        required,
        &story_core::FieldValue::Text("Reviewed".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        required,
        &story_core::FieldValue::Text("Yes".into()),
    )
    .unwrap();
    let optional = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: optional,
            name: "Optional note".into(),
            field_type: story_core::FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    let state = AppState::new(app, default_bindings());
    let rows = analytics_required_metadata_completeness_rows(&state);
    assert!(rows.iter().any(|row| {
        row == "Required field · Section · Source reviewed · 1/1 set (100.0%) · 0 missing"
    }));
    assert!(rows.iter().any(|row| {
        row == "Required field · Scene · Source reviewed · 1/2 set (50.0%) · 1 missing"
    }));
    assert!(rows.iter().any(|row| {
        row == "Missing required metadata · Scene · Missing scene · Source reviewed"
    }));
    assert!(rows.iter().all(|row| !row.contains("Optional note")));
    let structural_rows = analytics_structural_custom_metadata_rows(&state);
    assert!(
        structural_rows
            .iter()
            .any(|row| { row == "Source reviewed · Scene · set 1/2 · unset 1/2" })
    );
    let sections = analytics_sections(&rows);
    let (category, category_rows) = sections
        .iter()
        .find(|(name, _)| name == "Custom metadata")
        .unwrap();
    assert!(
        analytics_subsections(category, category_rows)
            .iter()
            .any(|subsection| subsection.title == "Required fields")
    );
}

#[test]
fn analytics_content_composition_uses_scene_choice_fields_and_live_words() {
    let directory = tempfile::tempdir().unwrap();
    let empty_app =
        WriterApp::create_project(directory.path().join("Plain Book"), "Plain Book").unwrap();
    let empty_state = AppState::new(empty_app, default_bindings());
    assert!(analytics_content_composition_rows(&empty_state, &[]).is_empty());

    let project_path = directory.path().join("Reference Book");
    let mut app = WriterApp::create_project(&project_path, "Reference Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Figure scene", 0).unwrap();
    let second = app.create_scene(chapter, "Exercise scene", 1).unwrap();
    let unclassified = app.create_scene(chapter, "Unclassified scene", 2).unwrap();
    for (scene, text) in [
        (first, "one two"),
        (second, "three four five"),
        (unclassified, "six"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let field = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: field,
            name: "Content type".into(),
            field_type: story_core::FieldType::Enum,
            required: false,
            default_value: None,
            enum_values: vec!["Narrative".into(), "Exercise".into(), "Figure".into()],
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        field,
        &story_core::FieldValue::Enum("Figure".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(second),
        field,
        &story_core::FieldValue::Enum("Exercise".into()),
    )
    .unwrap();
    let theme_field = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: theme_field,
            name: "Primary Theme".into(),
            field_type: story_core::FieldType::Enum,
            required: false,
            default_value: None,
            enum_values: vec!["Identity".into(), "Belonging".into()],
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        theme_field,
        &story_core::FieldValue::Enum("Identity".into()),
    )
    .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .editor
        .seed_loaded_buffer(format!("scene:{first}"), vec!["one two three four".into()]);
    let rows = analytics_content_composition_rows(&state, &state.app.analytics_dataset().unwrap());
    assert!(rows.iter().any(|row| {
            row == "Content composition field · Content type · denominator 3 applicable scenes · 8 actual words"
        }), "{rows:#?}");
    assert!(rows.iter().any(|row| {
            row == "Composition category · Content type · Exercise · 1/3 scenes (33.3%) · 3/8 words (37.5%)"
        }), "{rows:#?}");
    assert!(rows.iter().any(|row| {
            row == "Composition category · Content type · Figure · 1/3 scenes (33.3%) · 4/8 words (50.0%)"
        }), "{rows:#?}");
    assert!(rows.iter().any(|row| {
            row == "Composition category · Content type · Narrative · 0/3 scenes (0.0%) · 0/8 words (0.0%)"
        }), "{rows:#?}");
    assert!(rows.iter().any(|row| {
            row == "Composition category · Content type · (not set) · 1/3 scenes (33.3%) · 1/8 words (12.5%)"
        }), "{rows:#?}");
    assert!(
        rows.iter()
            .any(|row| row == "Topics and themes · author-defined scene metadata")
    );
    assert!(rows.iter().any(|row| {
            row == "Topics and themes field · Primary Theme · denominator 3 applicable scenes · 8 actual words"
        }), "{rows:#?}");
    assert!(rows.iter().any(|row| {
            row == "Topic/theme category · Primary Theme · Identity · 1/3 scenes (33.3%) · 4/8 words (50.0%)"
        }), "{rows:#?}");
    let sections = analytics_sections(&rows);
    assert!(
        sections
            .iter()
            .any(|(name, _)| name == "Content Composition")
    );
    assert!(sections.iter().any(|(name, _)| name == "Topics and Themes"));
    assert_eq!(
        state.app.load_scene_text(first).unwrap().0,
        "one two",
        "metadata-driven analysis must not save loaded prose"
    );
}

#[test]
fn analytics_pov_distribution_reports_each_character_and_unassigned_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    app.create_scene(chapter, "Third", 2).unwrap();
    let mara = app.create_character("Mara").unwrap();
    let orin = app.create_character("Orin").unwrap();
    app.set_scene_characters(first, &[(mara, story_core::ParticipationRole::Pov)])
        .unwrap();
    app.set_scene_characters(second, &[(orin, story_core::ParticipationRole::Pov)])
        .unwrap();

    let rows = analytics_pov_distribution_rows(&app.analytics_dataset().unwrap());
    assert_eq!(
        rows[0],
        "POV distribution · denominator 3 manuscript scenes"
    );
    assert!(
        rows.iter()
            .any(|row| row == "POV · Mara · 1/3 scenes (33.3%)")
    );
    assert!(
        rows.iter()
            .any(|row| row == "POV · Orin · 1/3 scenes (33.3%)")
    );
    assert!(rows.iter().any(|row| row == "  Scene · First"));
    assert!(rows.iter().any(|row| row == "  Scene · Second"));
    assert!(
        rows.iter()
            .any(|row| row == "No recorded POV · 1/3 scenes (33.3%)")
    );
    assert!(rows.iter().any(|row| row == "  Scene · Third"));

    let empty = WriterApp::create_project(directory.path().join("Empty"), "Empty").unwrap();
    assert_eq!(
        analytics_pov_distribution_rows(&empty.analytics_dataset().unwrap()),
        [
            "POV distribution · denominator 0 manuscript scenes",
            "No scenes have a recorded POV character",
            "No recorded POV · 0/0 scenes (n/a)"
        ]
    );
}

#[test]
fn analytics_hierarchical_word_budget_counts_descendants_and_modes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let project = app.get_project().unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let book_scene = app.create_book_scene("Prologue", 0).unwrap();
    for (id, text) in [(scene, "one two three"), (book_scene, "four five")] {
        let hash = app.get_scene(id).unwrap().content_hash;
        app.save_scene_text(id, Some(&hash), text).unwrap();
    }
    app.set_word_budget_target(story_core::WordBudgetOwner::Book(project.id), Some(100))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Section(section), Some(80))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Chapter(chapter), Some(40))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Scene(scene), Some(20))
        .unwrap();
    let data = app.analytics_dataset().unwrap();
    let rows = analytics_hierarchical_word_budget_rows(
        &app,
        &data,
        &app.list_content_units(false).unwrap(),
    );
    assert!(
        rows.iter().any(|row| row.starts_with("Book · 5/100 words")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Part One · 3/80 words") && row.contains("manual")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Chapter One · 3/40 words") && row.contains("manual")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Scene · Opening · 3/20 words") && row.contains("manual")),
        "{rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Prologue · 2/20 words") && row.contains("calculated")),
        "{rows:#?}"
    );
}

#[test]
fn analytics_hierarchical_word_budget_rolls_up_scene_parented_items_once() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let project = app.get_project().unwrap();
    let parent_scene = app.create_book_scene("Parent Scene", 0).unwrap();
    let section = app
        .create_structural_node_under_scene(
            parent_scene,
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let chapter = app
        .create_chapter(Some(section), "Nested Chapter", 0)
        .unwrap();
    let child_scene = app
        .create_scene_under_scene(parent_scene, "Child Scene", 1)
        .unwrap();
    let book_scene = app.create_book_scene("Book Scene", 1).unwrap();
    let unplaced = app.create_unplaced_scene("Unplaced Scene").unwrap();

    for (scene, text) in [
        (parent_scene, "parent prose words"),
        (child_scene, "child scene prose words"),
        (book_scene, "book scene prose"),
        (unplaced, "outside the book"),
    ] {
        let hash = app.get_scene(scene).unwrap().content_hash;
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    for (kind, owner, title, text) in [
        (
            story_core::ContentUnitKind::SectionBody,
            section,
            "Nested Section",
            "section owns four words",
        ),
        (
            story_core::ContentUnitKind::ChapterBody,
            chapter,
            "Nested Chapter",
            "chapter owns three",
        ),
    ] {
        let unit = app
            .create_content_unit(kind, title, Some(owner), 0, None)
            .unwrap();
        let (_, hash) = app.load_content_unit_text(unit).unwrap();
        app.save_content_unit_text(unit, Some(&hash), text).unwrap();
    }
    app.set_word_budget_target(story_core::WordBudgetOwner::Book(project.id), Some(100))
        .unwrap();

    let data = app.analytics_dataset().unwrap();
    let rows = analytics_hierarchical_word_budget_rows(
        &app,
        &data,
        &app.list_content_units(false).unwrap(),
    );
    assert!(
        rows.iter()
            .any(|row| row.starts_with("Book · 17/100 words")),
        "placed Scene and container prose must be counted once; unplaced prose is separate: {rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Scene · Parent Scene · 14/50 words")),
        "a Scene's total must include all nested outline prose: {rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Nested Section · 7/25 words")),
        "a Section beneath a Scene must aggregate its own and descendant prose: {rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Nested Chapter · 3/25 words")),
        "a Chapter below a Scene-parented Section must remain in the tree: {rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Scene · Child Scene · 4/25 words")),
        "a Scene nested directly beneath a Scene must retain its budget row: {rows:#?}"
    );
    assert!(
        rows.iter()
            .any(|row| row == "Unplaced scenes · excluded from Book totals")
            && rows
                .iter()
                .any(|row| row.contains("Scene · Unplaced Scene · 3 words")),
        "unplaced Scenes must not be rendered as Book children or counted in its total: {rows:#?}"
    );

    let structure = analytics_sections(&rows)
        .into_iter()
        .find(|(category, _)| category == "Structure & budgets")
        .expect("word-budget rows belong to Structure & budgets");
    let subsections = analytics_subsections(&structure.0, &structure.1);
    let word_budgets = subsections
        .iter()
        .find(|subsection| subsection.title == "Word budgets")
        .expect("hierarchical budget has a dedicated subsection");
    for expected in [
        "Scene · Parent Scene · 14/50 words",
        "Nested Section · 7/25 words",
        "Nested Chapter · 3/25 words",
        "Scene · Child Scene · 4/25 words",
    ] {
        assert!(
            word_budgets.rows.iter().any(|row| row.contains(expected)),
            "recursive budget result must stay in Word budgets: {expected}; {word_budgets:#?}"
        );
    }
    let structural_distribution = subsections
        .iter()
        .find(|subsection| subsection.title == "Structural distribution")
        .expect("structural distribution subsection remains available");
    assert!(
        structural_distribution
            .rows
            .iter()
            .all(|row| !row.contains("/50 words")),
        "budget allocations must not leak into structural distribution: {structural_distribution:#?}"
    );
}

#[test]
fn analytics_workspace_rows_include_full_read_only_analysis() {
    let scenes = (0..5)
        .map(|index| story_analysis::SceneAnalysisInput {
            scene_id: format!("scene-{index}"),
            title: format!("Scene {index}"),
            chapter_id: None,
            structural_path: Vec::new(),
            actual_words: 100,
            target_words: None,
            start_time: story_core::StoryTime::unknown(),
            end_time: story_core::StoryTime::unknown(),
            start_boundary: story_core::IntervalBoundary::Inclusive,
            end_boundary: story_core::IntervalBoundary::Inclusive,
            characters: if index == 0 {
                vec![
                    story_analysis::CharacterOnScene {
                        id: "mara".into(),
                        name: "Mara".into(),
                        role: story_core::ParticipationRole::Pov,
                    },
                    story_analysis::CharacterOnScene {
                        id: "orin".into(),
                        name: "Orin".into(),
                        role: story_core::ParticipationRole::Major,
                    },
                ]
            } else {
                Vec::new()
            },
            plotlines: if index == 0 || index == 4 {
                vec![story_analysis::PlotlineOnScene {
                    id: "rebellion".into(),
                    name: "Rebellion".into(),
                }]
            } else {
                Vec::new()
            },
            locations: Vec::new(),
            events: Vec::new(),
        })
        .collect::<Vec<_>>();
    let rows = analytics_report_rows(&scenes, Some(2_000), 500, 2, true);
    assert!(rows.iter().any(|row| row == "Heatmap · Scene 4 │ "));
    assert!(
        rows.iter()
            .any(|row| row.contains("Interaction · Mara ↔ Orin · 1 scenes"))
    );
    assert!(rows.iter().any(|row| row == "  Shared scene · Scene 0"));
    assert!(
        rows.iter()
            .any(|row| row.contains("Gap · Rebellion · Scene 0 → Scene 4 · 3 intervening scenes"))
    );
    let gap_row = rows
        .iter()
        .position(|row| row.starts_with("Gap · Rebellion"))
        .unwrap();
    assert_eq!(rows[gap_row + 1], "  Scene · Scene 0");
    assert_eq!(rows[gap_row + 2], "  Scene · Scene 4");
    assert!(
        rows.iter()
            .any(|row| row.contains("Chronology · Scene 0 ↔ Scene 1 · uncertain"))
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Budget suggestion · Scene 4 · 400 words"))
    );
    assert!(scenes.iter().all(|scene| scene.target_words.is_none()));
}

#[test]
fn analytics_subplot_gap_boundary_results_resolve_to_their_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First boundary", 0).unwrap();
    app.create_scene(chapter, "Middle one", 1).unwrap();
    app.create_scene(chapter, "Middle two", 2).unwrap();
    app.create_scene(chapter, "Middle three", 3).unwrap();
    let last = app.create_scene(chapter, "Last boundary", 4).unwrap();
    let subplot = app.create_plotline("Subplot").unwrap();
    for scene in [first, last] {
        app.set_scene_plotlines(
            scene,
            &[story_core::ScenePlotline {
                plotline_id: subplot,
                role: "subplot".into(),
                share_basis_points: None,
            }],
            story_core::WordAttributionPolicy::Overlap,
        )
        .unwrap();
    }
    let report = analytics_report_rows(&app.analytics_dataset().unwrap(), None, 0, 0, false);
    let gap = report
        .iter()
        .position(|row| row.starts_with("Gap ·"))
        .expect("the gap report identifies the subplot's absence");
    assert_eq!(report[gap + 1], "  Scene · First boundary");
    assert_eq!(report[gap + 2], "  Scene · Last boundary");
    assert_eq!(
        analytics_result_scene_id(&app, &report[gap + 1]).unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(&app, &report[gap + 2]).unwrap(),
        Some(last)
    );
}

#[test]
fn analytics_chronology_findings_resolve_to_both_contributing_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First interval", 0).unwrap();
    let second = app.create_scene(chapter, "Second interval", 1).unwrap();
    app.update_scene_story_time(
        first,
        story_core::StoryTime::exact(10),
        story_core::StoryTime::exact(40),
    )
    .unwrap();
    app.update_scene_story_time(
        second,
        story_core::StoryTime::exact(20),
        story_core::StoryTime::exact(50),
    )
    .unwrap();
    let report = analytics_report_rows(&app.analytics_dataset().unwrap(), None, 0, 0, true);
    let finding = report
        .iter()
        .position(|row| row.starts_with("Chronology · First interval"))
        .expect("overlapping intervals produce a chronology finding");
    assert_eq!(report[finding + 1], "  Scene · First interval");
    assert_eq!(report[finding + 2], "  Scene · Second interval");
    assert_eq!(
        analytics_result_scene_id(&app, &report[finding + 1]).unwrap(),
        Some(first)
    );
    assert_eq!(
        analytics_result_scene_id(&app, &report[finding + 2]).unwrap(),
        Some(second)
    );
}

#[test]
fn analytics_continuity_exposes_explicit_results_and_stable_navigation_targets() {
    use story_core::{
        ContinuityRuleId, LocationIncompatibilityRule, StoryEvent, StoryEventDependency, StoryTime,
    };

    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut preferences = app.chronology_preferences().unwrap();
    preferences.enabled = true;
    app.set_chronology_preferences(preferences).unwrap();

    let arrival = story_core::EventId::new();
    let departure = story_core::EventId::new();
    app.add_story_event(&StoryEvent {
        id: arrival,
        title: "Arrival".into(),
        description: String::new(),
        start: StoryTime::exact(10),
        end: StoryTime::exact(20),
        source_time_text: "day one".into(),
    })
    .unwrap();
    app.add_story_event(&StoryEvent {
        id: departure,
        title: "Departure".into(),
        description: String::new(),
        start: StoryTime::exact(15),
        end: StoryTime::exact(30),
        source_time_text: "day one".into(),
    })
    .unwrap();
    app.add_event_dependency(&StoryEventDependency {
        predecessor: departure,
        successor: arrival,
        kind: "precedes".into(),
        notes: String::new(),
    })
    .unwrap();

    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Station", 0).unwrap();
    let second = app.create_scene(chapter, "Harbour", 1).unwrap();
    let character = app.create_character("Mara").unwrap();
    app.set_scene_characters(first, &[(character, story_core::ParticipationRole::Major)])
        .unwrap();
    app.set_scene_characters(second, &[(character, story_core::ParticipationRole::Major)])
        .unwrap();
    let station = app.create_location("Station").unwrap();
    let harbour = app.create_location("Harbour").unwrap();
    app.update_scene_start_locations(&[first], Some(station))
        .unwrap();
    app.update_scene_start_locations(&[second], Some(harbour))
        .unwrap();
    for scene in [first, second] {
        app.update_scene_story_time(scene, StoryTime::exact(10), StoryTime::exact(20))
            .unwrap();
    }
    app.add_location_incompatibility_rule(&LocationIncompatibilityRule {
        id: ContinuityRuleId::new(),
        first_location: station,
        second_location: harbour,
        description: "Mara cannot be in both places at once".into(),
        enabled: true,
    })
    .unwrap();

    let mut state = AppState::new(app, default_bindings());
    let rows = analytics_workspace_items(&state, None);
    let dataset = state.app.analytics_dataset().unwrap();
    assert!(
        !story_analysis::character_chronology_findings(&dataset).is_empty(),
        "overlapping explicitly assigned character intervals should reach Analysis: {dataset:#?}"
    );
    let dependency = rows
        .iter()
        .find(|row| row.starts_with("Event order · FAIL"))
        .expect("contradictory explicit dependency is visible as FAIL");
    assert!(dependency.contains("Departure precedes Arrival"));
    let event_row = rows
        .iter()
        .find(|row| row.starts_with(&format!("  Event · {departure}")))
        .expect("dependency result exposes its event by stable identity");
    assert_eq!(
        analytics_result_event_id(&state.app, event_row).unwrap(),
        Some(departure)
    );
    let location_rule = rows
        .iter()
        .position(|row| row.starts_with("Location rule · FAIL · definite conflict"))
        .expect("explicit incompatible locations report a definite conflict");
    let first_scene_row = &rows[location_rule + 1];
    assert_eq!(
        analytics_result_scene_id(&state.app, first_scene_row).unwrap(),
        Some(first)
    );
    let character_overlap = rows
        .iter()
        .find(|row| row.starts_with("Character chronology ·"))
        .expect("shared character intervals are reported");
    assert!(
        character_overlap.contains("Mara")
            && character_overlap.contains("overlapping scene intervals"),
        "character interval report lost its author-facing facts: {character_overlap:?}"
    );
    let character_scene_index = rows
        .iter()
        .position(|row| row == character_overlap)
        .expect("character overlap row exists")
        + 1;
    let character_scene_row = &rows[character_scene_index];
    assert!(character_scene_row.starts_with(&format!("  Continuity scene · {first}")));
    assert_eq!(
        analytics_result_scene_id(&state.app, character_scene_row).unwrap(),
        Some(first)
    );
    let continuity = analytics_sections(&rows)
        .into_iter()
        .find(|(category, _)| category == "Continuity")
        .expect("continuity findings have their own Analysis category");
    assert!(continuity.1.iter().any(|row| row == dependency));
    assert!(continuity.1.iter().any(|row| row == character_overlap));
    assert!(
        analytics_subsections("Continuity", &continuity.1)
            .iter()
            .any(|section| section.title == "Character interval overlaps")
    );

    state.switch(Workspace::Analytics);
    let pane_id = state.focused_pane_id();
    let pane = state.pane_states.get_mut(pane_id).unwrap();
    pane.analytics_expanded_categories
        .insert("Continuity".into());
    pane.analytics_results_focused = true;
    let sections = analytics_sections(&workspace_items(&state));
    let navigation = analytics_navigation_entries(
        &sections,
        &state
            .focused_registered_pane()
            .unwrap()
            .analytics_expanded_categories,
    );
    let category_index = navigation
        .iter()
        .position(|entry| entry.label.contains("Continuity") && entry.subsection_index.is_none())
        .unwrap();
    let result_entry = navigation
        .iter()
        .position(|entry| {
            entry.category_index == navigation[category_index].category_index
                && entry.label.contains("Event dependencies")
        })
        .unwrap();
    let (_, result_rows) = analytics_selected_rows(&sections, navigation.get(result_entry));
    let result_index = result_rows.iter().position(|row| row == event_row).unwrap();
    state.selected = result_entry;
    state.scroll = result_index;
    state
        .focused_registered_pane_mut()
        .unwrap()
        .analytics_selected_result = Some(event_row.clone());
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(state.workspace, Workspace::StoryBible);
    assert!(workspace_items(&state)[state.selected].starts_with("Event · Departure"));

    state
        .app
        .set_chronology_preferences(story_app::ChronologyPreferences::default())
        .unwrap();
    let disabled = analytics_continuity_rows(&state);
    assert_eq!(
        disabled,
        ["Continuity · chronology is disabled; timing checks were not run"]
    );
}

#[test]
fn analytics_interaction_evidence_resolves_to_the_shared_scene() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let shared = app.create_scene(chapter, "Shared", 0).unwrap();
    app.create_scene(chapter, "Separate", 1).unwrap();
    let first = app.create_character("First").unwrap();
    let second = app.create_character("Second").unwrap();
    app.set_scene_characters(
        shared,
        &[
            (first, story_core::ParticipationRole::Major),
            (second, story_core::ParticipationRole::Mentioned),
        ],
    )
    .unwrap();
    let report = analytics_report_rows(&app.analytics_dataset().unwrap(), None, 0, 0, false);
    let evidence = report
        .iter()
        .find(|row| row.starts_with("  Shared scene ·"))
        .expect("interaction summary lists its contributing scene");
    assert_eq!(evidence, "  Shared scene · Shared");
    assert_eq!(
        analytics_result_scene_id(&app, evidence).unwrap(),
        Some(shared)
    );
}

#[test]
fn analytics_parallel_character_events_keeps_event_only_rows_and_shared_lanes() {
    use story_core::{EventCharacterParticipation, EventParticipationRole, StoryEvent, StoryTime};

    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let linked_scene = app.create_scene(chapter, "The council", 0).unwrap();
    let duplicate_title_scene = app.create_scene(chapter, "The council", 1).unwrap();
    let mara = app.create_character("Mara").unwrap();
    let lee = app.create_character("Lee").unwrap();
    let earlier = StoryEvent {
        id: story_core::EventId::new(),
        title: "The signal".into(),
        description: String::new(),
        start: StoryTime::exact(10),
        end: StoryTime::exact(20),
        source_time_text: "before dawn".into(),
    };
    let later = StoryEvent {
        id: story_core::EventId::new(),
        title: "The council".into(),
        description: String::new(),
        start: StoryTime::exact(15),
        end: StoryTime::exact(30),
        source_time_text: "morning".into(),
    };
    let unlinked = StoryEvent {
        id: story_core::EventId::new(),
        title: "The distant fire".into(),
        description: String::new(),
        start: StoryTime::unknown(),
        end: StoryTime::unknown(),
        source_time_text: "time unknown".into(),
    };
    for event in [&earlier, &later, &unlinked] {
        app.add_story_event(event).unwrap();
    }
    app.set_event_characters(
        earlier.id,
        &[EventCharacterParticipation {
            character_id: mara,
            role: EventParticipationRole::Witness,
        }],
    )
    .unwrap();
    app.set_event_characters(
        later.id,
        &[
            EventCharacterParticipation {
                character_id: mara,
                role: EventParticipationRole::Participant,
            },
            EventCharacterParticipation {
                character_id: lee,
                role: EventParticipationRole::Affected,
            },
        ],
    )
    .unwrap();
    app.link_event(linked_scene, later.id, "depicts").unwrap();
    app.link_event(duplicate_title_scene, later.id, "depicts")
        .unwrap();
    let characters = vec![
        (mara.to_string(), "Mara".to_owned()),
        (lee.to_string(), "Lee".to_owned()),
    ];
    let rows = analytics_parallel_character_event_rows(&app, &characters);
    assert!(rows.iter().any(|row| row == "Parallel character events · 3 story events · lanes can overlap · known start times first"));
    let mara_lane = rows
        .iter()
        .position(|row| row == "Character event lane · Mara · 2 event associations")
        .unwrap();
    let signal = rows
        .iter()
        .position(|row| {
            row == &format!(
                "  Event · {} · The signal · witness · before dawn",
                earlier.id
            )
        })
        .unwrap();
    let council = rows
        .iter()
        .position(|row| {
            row == &format!(
                "  Event · {} · The council · participant · morning",
                later.id
            )
        })
        .unwrap();
    assert!(mara_lane < signal && signal < council, "{rows:#?}");
    assert!(
        rows.iter()
            .any(|row| row == "Character event lane · Lee · 1 event associations")
    );
    assert!(rows.iter().any(|row| {
        row == "Event lanes use story-time order; linked manuscript scenes retain manuscript order"
    }));
    assert!(
        rows.iter()
            .any(|row| row == "Unassigned character events · 1")
    );
    assert!(rows.iter().any(|row| row
        == &format!(
            "  Event · {} · The distant fire · time unknown",
            unlinked.id
        )));
    let linked_row = format!("    Character timeline scene · {linked_scene} · The council");
    let duplicate_row =
        format!("    Character timeline scene · {duplicate_title_scene} · The council");
    assert!(rows.iter().any(|row| row == &linked_row));
    assert!(rows.iter().any(|row| row == &duplicate_row));
    assert_eq!(
        analytics_result_scene_id(&app, &linked_row).unwrap(),
        Some(linked_scene)
    );
    assert_eq!(
        analytics_result_scene_id(&app, &duplicate_row).unwrap(),
        Some(duplicate_title_scene)
    );
    let council_event_row = format!(
        "  Event · {} · The council · participant · morning",
        later.id
    );
    assert_eq!(
        analytics_result_event_id(&app, &council_event_row).unwrap(),
        Some(later.id)
    );
    assert_eq!(
        analytics_sections(&rows)
            .iter()
            .find(|(name, _)| name == "Characters")
            .map(|(name, _)| name.as_str()),
        Some("Characters")
    );
    let characters = analytics_sections(&rows)
        .into_iter()
        .find(|(name, _)| name == "Characters")
        .unwrap();
    let timeline = analytics_subsections(&characters.0, &characters.1)
        .into_iter()
        .find(|subsection| subsection.title == "Timeline")
        .expect("character events have a navigable Timeline report");
    assert!(timeline.rows.iter().any(|row| row
        == &format!(
            "  Event · {} · The signal · witness · before dawn",
            earlier.id
        )));
    assert!(
        timeline.rows.iter().any(|row| row == &linked_row),
        "parallel event Timeline subsection omitted its stable scene row: {:#?}",
        timeline.rows
    );
}

#[test]
fn analytics_character_conflicts_reports_recorded_profiles_and_scene_evidence() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let linked = app.create_scene(chapter, "The argument", 0).unwrap();
    let first = app.create_character("Mara").unwrap();
    let second = app.create_character("Lee").unwrap();
    app.set_character_field(first, "internal_conflict", "Protecting the family")
        .unwrap();
    app.set_character_field(first, "external_conflict", "The council")
        .unwrap();
    app.set_scene_characters(linked, &[(first, story_core::ParticipationRole::Major)])
        .unwrap();
    let data = app.analytics_dataset().unwrap();
    let rows = analytics_character_conflict_rows(&app, &data);
    assert!(rows.iter().any(|row| {
            row == "Character conflict analysis · 2 defined characters · internal recorded 1/2 · external recorded 1/2 · author-entered text, not inferred classifications"
        }));
    assert!(rows.iter().any(|row| {
        row == "Character conflict · Mara · internal recorded · external recorded"
    }));
    assert!(rows.iter().any(|row| {
        row == "Character conflict · Lee · internal not recorded · external not recorded"
    }));
    assert!(
        rows.iter()
            .any(|row| row == "Characters without recorded conflict text · 1/2")
    );
    assert_eq!(
        analytics_result_scene_id(&app, "  Scene · The argument").unwrap(),
        Some(linked)
    );
    let sections = analytics_sections(&rows);
    let (_, category_rows) = sections
        .iter()
        .find(|(name, _)| name == "Conflict Analysis")
        .unwrap();
    assert!(
        analytics_subsections("Conflict Analysis", category_rows)
            .iter()
            .any(|subsection| subsection.title == "Recorded conflict details")
    );
    assert_eq!(app.get_character(second).unwrap().full_name, "Lee");
}

#[test]
fn saved_custom_report_supports_multiple_filters_and_drills_down_by_scene_identity() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Custom Reports");
    let mut app = WriterApp::create_project(&project, "Custom Reports").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Station", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "One two three four.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "One two.")
        .unwrap();
    let plot = app.create_plotline("Harbor thread").unwrap();
    app.set_scene_plotlines(
        first,
        &[story_core::ScenePlotline {
            plotline_id: plot,
            role: "primary".into(),
            share_basis_points: None,
        }],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let pov = app.create_character("Mara").unwrap();
    app.set_scene_characters(first, &[(pov, story_core::ParticipationRole::Pov)])
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    let filters = report_filter_choices(&state.app).unwrap();
    let plot_filter = filters
        .iter()
        .find_map(|choice| {
            choice.filter.as_ref().filter(|filter| {
                filter.dimension == story_analysis::report_builder::ReportDimension::Plotline
                    && filter.value == plot.to_string()
            })
        })
        .unwrap()
        .clone();
    let pov_filter_index = filters
        .iter()
        .position(|choice| {
            choice.filter.as_ref().is_some_and(|filter| {
                filter.dimension == story_analysis::report_builder::ReportDimension::PointOfView
                    && filter.value == pov.to_string()
            })
        })
        .unwrap();
    state
        .analytics_dialog_state
        .set_report_dialog(AnalyticsReportDialog::Builder {
            name: "Words by plotline".into(),
            previous_name: None,
            dimension: story_analysis::report_builder::ReportDimension::Plotline,
            cross_tab_by: Some(story_analysis::report_builder::ReportDimension::Character),
            measure: story_analysis::report_builder::ReportMeasure::ActualWords,
            scope_choices: report_scope_choices(&state.app).unwrap(),
            scope_node_id: None,
            publication_profile_name: None,
            scope_index: 0,
            filters,
            selected_filters: vec![plot_filter.clone()],
            filter_index: pov_filter_index,
            focus: 5,
        });
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::ALT),
    )
    .unwrap();
    assert!(matches!(
        state.analytics_dialog_state.report_dialog(),
        Some(AnalyticsReportDialog::Builder { selected_filters, .. })
            if selected_filters.len() == 2
    ));
    state.finish_analytics_report_builder().unwrap();
    assert_eq!(state.workspace, Workspace::Analytics);
    assert!(state.analytics_dialog_state.report_dialog().is_none());
    let rows = workspace_items(&state);
    assert!(
        rows.iter()
            .any(|row| row.starts_with("Custom report · Words by plotline"))
    );
    assert!(
        rows.iter()
            .any(|row| row.contains("Harbor thread × Mara · 4/4 Actual words")),
        "unexpected multi-filter report rows: {rows:?}"
    );
    let drill = rows
        .iter()
        .find(|row| row.starts_with("Custom report Scene ·"))
        .unwrap();
    assert_eq!(
        analytics_result_scene_id(&state.app, drill).unwrap(),
        Some(first)
    );
    let saved = state.app.list_analysis_report_definitions().unwrap();
    assert_eq!(saved[0].filters.len(), 2);
    assert!(saved[0].filters.contains(&plot_filter));
    assert_eq!(
        saved[0].cross_tab_by,
        Some(story_analysis::report_builder::ReportDimension::Character)
    );
    state.edit_saved_analysis_report(saved[0].clone()).unwrap();
    assert!(matches!(
        state.analytics_dialog_state.report_dialog(),
        Some(AnalyticsReportDialog::Builder { selected_filters, .. })
            if selected_filters == &saved[0].filters
    ));
    state
        .dispatch_registered_command_id_with_args("analysis.saved-reports", None)
        .unwrap();
    assert!(matches!(
        state.analytics_dialog_state.report_dialog(),
        Some(AnalyticsReportDialog::Saved { reports, selected: 0, .. }) if reports.len() == 1
    ));
    assert_eq!(state.app.load_scene_text(second).unwrap().0, "One two.");
}

#[test]
fn plotline_coverage_reports_explicit_denominators_overlaps_and_absence() {
    let scene = |id: &str, title: &str, words: u32, plotlines: &[(&str, &str)]| {
        story_analysis::SceneAnalysisInput {
            scene_id: id.into(),
            title: title.into(),
            chapter_id: None,
            structural_path: Vec::new(),
            actual_words: words,
            target_words: None,
            start_time: story_core::StoryTime::unknown(),
            end_time: story_core::StoryTime::unknown(),
            start_boundary: story_core::IntervalBoundary::Inclusive,
            end_boundary: story_core::IntervalBoundary::Inclusive,
            characters: Vec::new(),
            plotlines: plotlines
                .iter()
                .map(|(id, name)| story_analysis::PlotlineOnScene {
                    id: (*id).into(),
                    name: (*name).into(),
                })
                .collect(),
            locations: Vec::new(),
            events: Vec::new(),
        }
    };
    let data = vec![
        scene("one", "One", 100, &[("main", "Main Plot")]),
        scene(
            "two",
            "Two",
            200,
            &[("main", "Main Plot"), ("subplot", "Subplot")],
        ),
        scene("three", "Three", 0, &[]),
    ];
    let plotlines = vec![
        ("main".into(), "Main Plot".into()),
        ("subplot".into(), "Subplot".into()),
        ("unused".into(), "Unstarted Plot".into()),
    ];
    let rows = analytics_plotline_coverage_rows(&data, &plotlines);
    assert!(rows[0].contains("denominator 3 manuscript scenes, 300 scene words"));
    assert!(rows.iter().any(|row| row == "Plotline · Main Plot · 2/3 scenes (66.7%) · 300 associated words (100.0% of scene words)"));
    assert!(rows.iter().any(|row| row == "  Scene · One"));
    assert_eq!(rows.iter().filter(|row| *row == "  Scene · Two").count(), 2);
    assert!(rows.iter().any(|row| row == "  Unassigned scene · Three"));
    assert!(rows.iter().any(|row| row == "Plotline · Subplot · 1/3 scenes (33.3%) · 200 associated words (66.7% of scene words)"));
    assert!(rows.iter().any(|row| row == "Plotline · Unstarted Plot · 0/3 scenes (0.0%) · 0 associated words (0.0% of scene words)"));
    assert!(rows.iter().any(|row| row == "Unassigned · 1/3 scenes"));
    assert!(rows.iter().any(|row| row.contains("may exceed 100%")));
    assert!(
        analytics_plotline_coverage_rows(&[], &[("empty".into(), "Empty".into())])
            .iter()
            .any(|row| row.contains("0/0 scenes (n/a)"))
    );
}

#[test]
fn plotline_timeline_lanes_sort_by_fictional_time_and_link_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Lanes"), "Lanes").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 0).unwrap();
    let earlier = app.create_scene(chapter, "Earlier", 1).unwrap();
    app.create_scene(chapter, "Undated", 2).unwrap();
    let main = app.create_plotline("Main").unwrap();
    let subplot = app.create_plotline("Subplot").unwrap();
    for (scene, links) in [
        (
            later,
            vec![
                story_core::ScenePlotline {
                    plotline_id: main,
                    role: "advances".into(),
                    share_basis_points: None,
                },
                story_core::ScenePlotline {
                    plotline_id: subplot,
                    role: "advances".into(),
                    share_basis_points: None,
                },
            ],
        ),
        (
            earlier,
            vec![story_core::ScenePlotline {
                plotline_id: main,
                role: "advances".into(),
                share_basis_points: None,
            }],
        ),
    ] {
        app.set_scene_plotlines(scene, &links, story_core::WordAttributionPolicy::Overlap)
            .unwrap();
    }
    let origin = story_core::StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap();
    app.set_story_calendar_origin(origin).unwrap();
    for (scene_id, text) in [(later, "1960-07-13 18:00"), (earlier, "1960-07-12 10:00")] {
        let mut scene = app.get_scene(scene_id).unwrap().scene;
        scene.start_time = origin.parse_time(text).unwrap();
        app.update_scene_metadata(&scene).unwrap();
    }
    let data = app.analytics_dataset().unwrap();
    let plotlines = app
        .list_plotlines()
        .unwrap()
        .into_iter()
        .map(|plotline| (plotline.id.to_string(), plotline.name))
        .collect::<Vec<_>>();
    let rows = analytics_plotline_timeline_lane_rows(&app, &data, &plotlines);
    let main_lane = rows
        .iter()
        .position(|row| row == "Timeline lane · Main · 2 scenes")
        .unwrap();
    let earlier_row = rows
        .iter()
        .position(|row| row.starts_with("  Timeline scene · Earlier · at 1960-07-12 10:00 · #"))
        .unwrap();
    let later_row = rows
        .iter()
        .position(|row| row.starts_with("  Timeline scene · Later · at 1960-07-13 18:00 · #"))
        .unwrap();
    assert!(main_lane < earlier_row && earlier_row < later_row);
    assert!(
        rows.iter()
            .any(|row| row == "Timeline lane · Subplot · 1 scenes")
    );
    let unassigned_row = rows
        .iter()
        .position(|row| row == "Timeline lane · No plotline association · 1 scenes")
        .unwrap();
    assert!(rows[unassigned_row + 1].contains("Undated"));
    assert_eq!(
        analytics_result_scene_id(&app, &rows[later_row]).unwrap(),
        Some(later)
    );
    let sections = analytics_sections(&rows);
    let plots = sections
        .iter()
        .find(|(category, _)| category == "Plots and subplots")
        .unwrap();
    assert!(
        analytics_subsections(&plots.0, &plots.1)
            .iter()
            .any(|subsection| subsection.title == "Timeline lanes")
    );
    let preferences = app.chronology_preferences().unwrap();
    app.set_chronology_preferences(story_app::ChronologyPreferences {
        enabled: false,
        ..preferences
    })
    .unwrap();
    assert!(
        analytics_plotline_timeline_lane_rows(&app, &data, &plotlines)[0]
            .contains("chronology is disabled")
    );
}

#[test]
fn plotline_timeline_drilldown_uses_stable_identity_for_duplicate_scene_labels() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Same title", 0).unwrap();
    let second = app.create_scene(chapter, "Same title", 1).unwrap();
    let plotline = app.create_plotline("Main").unwrap();
    for scene in [first, second] {
        app.set_scene_plotlines(
            scene,
            &[story_core::ScenePlotline {
                plotline_id: plotline,
                role: "advances".into(),
                share_basis_points: None,
            }],
            story_core::WordAttributionPolicy::Overlap,
        )
        .unwrap();
    }
    let origin = story_core::StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap();
    app.set_story_calendar_origin(origin).unwrap();
    for scene_id in [first, second] {
        let mut scene = app.get_scene(scene_id).unwrap().scene;
        scene.start_time = origin.parse_time("1960-07-13 18:00").unwrap();
        app.update_scene_metadata(&scene).unwrap();
    }
    let data = app.analytics_dataset().unwrap();
    let rows = analytics_plotline_timeline_lane_rows(
        &app,
        &data,
        &[(plotline.to_string(), "Main".into())],
    );
    let duplicate_rows = rows
        .iter()
        .filter(|row| row.starts_with("  Timeline scene · Same title · at 1960-07-13 18:00 · #"))
        .collect::<Vec<_>>();
    assert_eq!(duplicate_rows.len(), 2);
    assert_ne!(duplicate_rows[0], duplicate_rows[1]);
    let resolved = duplicate_rows
        .iter()
        .map(|row| analytics_result_scene_id(&app, row).unwrap().unwrap())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(resolved, [first, second].into_iter().collect());
}

#[test]
fn timeline_navigation_uses_manuscript_pane_and_keeps_unsaved_buffer_and_timeline() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let current = app.create_scene(chapter, "Current", 0).unwrap();
    let destination = app.create_scene(chapter, "Destination", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(current).unwrap();
    let current_key = format!("scene:{current}");
    let current_buffer = state.editor.get_buffer_mut(&current_key).unwrap();
    current_buffer.replace_lines(vec!["Uncommitted author prose".into()]);
    current_buffer.dirty = true;

    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let timeline_pane = state
        .pane_states
        .panes()
        .iter()
        .find(|pane| pane.pane_id != state.pane_states.focused_id())
        .map(|pane| pane.pane_id)
        .unwrap();
    assert!(state.focus_manual_pane(timeline_pane));
    state
        .switch_view_in_focused_window(Workspace::Timeline)
        .unwrap();
    state.refresh().unwrap();
    let destination_index = timeline_items(&state.app)
        .iter()
        .position(
            |item| matches!(item, TimelineItem::Scene(scene) if scene.scene.id == destination),
        )
        .unwrap();
    state.selected = destination_index;
    state.pane_states.get_mut(timeline_pane).unwrap().selected = destination_index;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    let timeline = state.pane_states.get(timeline_pane).unwrap();
    assert_eq!(timeline.workspace, Workspace::Timeline);
    assert_eq!(
        timeline.source_key,
        workspace_source_key(Workspace::Timeline)
    );
    let editor = state
        .pane_states
        .get(state.pane_states.focused_id())
        .unwrap();
    assert_eq!(editor.workspace, Workspace::Editor);
    assert_eq!(editor.source_key, format!("scene:{destination}"));
    let preserved = state.editor.get_buffer(&current_key).unwrap();
    assert_eq!(preserved.join("\n"), "Uncommitted author prose");
    assert!(preserved.dirty);
}

#[test]
fn timeline_refresh_preserves_selected_scene_identity_when_chronology_reorders_rows() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Alpha", 0).unwrap();
    let selected = app.create_scene(chapter, "Zulu", 1).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(selected).unwrap();
    state
        .switch_view_in_focused_window(Workspace::Timeline)
        .unwrap();
    let timeline_pane = state.focused_pane_id();
    let selected_index = timeline_items(&state.app)
        .iter()
        .position(|item| matches!(item, TimelineItem::Scene(scene) if scene.scene.id == selected))
        .unwrap();
    assert_eq!(selected_index, 1);
    state.selected = selected_index;
    let selected_key = timeline_items(&state.app)
        .get(selected_index)
        .map(timeline_item_selection_key);
    let timeline_state = state.pane_states.get_mut(timeline_pane).unwrap();
    timeline_state.selected = selected_index;
    timeline_state.selection_key = selected_key;

    let origin = story_core::StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap();
    state.app.set_story_calendar_origin(origin).unwrap();
    let mut scene = state.app.get_scene(selected).unwrap().scene;
    scene.start_time = origin.parse_time("1958-04-02 10:00").unwrap();
    state.app.update_scene_metadata(&scene).unwrap();
    state.refresh().unwrap();

    assert_eq!(state.selected, 0);
    assert_eq!(state.pane_states.get(timeline_pane).unwrap().selected, 0);
    assert!(
        matches!(timeline_items(&state.app).first(), Some(TimelineItem::Scene(row)) if row.scene.id == selected)
    );
    assert_eq!(state.active_scene(), Some(selected));
    handle(&mut state, KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)).unwrap();
    assert_eq!(state.selected, 1);
    assert_eq!(state.pane_states.get(timeline_pane).unwrap().selected, 1);
    assert_eq!(state.active_scene(), Some(first));
    assert!(
        timeline_items(&state.app)
            .iter()
            .any(|item| matches!(item, TimelineItem::Scene(row) if row.scene.id == first))
    );
    assert!(
        timeline_workspace_rows_for_state(&state, 0)
            .iter()
            .any(|row| row.contains("1958-04-02 10:00"))
    );
}

#[test]
fn timeline_drilldown_uses_the_preferred_editor_pane_without_touching_other_editors() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first_scene = app.create_scene(chapter, "First editor", 0).unwrap();
    let second_scene = app.create_scene(chapter, "Preferred editor", 1).unwrap();
    let destination = app
        .create_scene(chapter, "Timeline destination", 2)
        .unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(first_scene).unwrap();
    let first_editor_pane = state.focused_pane_id();
    let first_buffer_key = format!("scene:{first_scene}");
    let first_buffer = state.editor.get_buffer_mut(&first_buffer_key).unwrap();
    first_buffer.replace_lines(vec!["Unsaved first-pane prose".into()]);
    first_buffer.dirty = true;

    state.pane_layout_state.set_bounds(pane_layout::PaneRect {
        x: 0,
        y: 1,
        width: 160,
        height: 50,
    });
    state
        .split_focused_window(pane_layout::Orientation::Vertical)
        .unwrap();
    let preferred_editor_pane = state.pane_states.additional()[0].pane_id;
    assert!(state.focus_manual_pane(preferred_editor_pane));
    state.open_scene(second_scene).unwrap();
    let second_buffer_key = format!("scene:{second_scene}");
    let second_buffer = state.editor.get_buffer_mut(&second_buffer_key).unwrap();
    second_buffer.replace_lines(vec!["Unsaved preferred-pane prose".into()]);
    second_buffer.dirty = true;

    state
        .split_focused_window(pane_layout::Orientation::Horizontal)
        .unwrap();
    let timeline_pane = state.pane_states.additional()[1].pane_id;
    assert!(state.focus_manual_pane(timeline_pane));
    state
        .switch_view_in_focused_window(Workspace::Timeline)
        .unwrap();
    state.refresh().unwrap();
    assert_eq!(
        state.pane_states.preferred_other_pane_id,
        Some(preferred_editor_pane)
    );
    let destination_index = timeline_items(&state.app)
        .iter()
        .position(
            |item| matches!(item, TimelineItem::Scene(scene) if scene.scene.id == destination),
        )
        .unwrap();
    state.selected = destination_index;
    state.pane_states.get_mut(timeline_pane).unwrap().selected = destination_index;
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    )
    .unwrap();

    assert_eq!(state.pane_states.focused_id(), preferred_editor_pane);
    assert_eq!(
        state
            .pane_states
            .get(preferred_editor_pane)
            .unwrap()
            .source_key,
        format!("scene:{destination}")
    );
    assert_eq!(
        state.pane_states.get(first_editor_pane).unwrap().source_key,
        first_buffer_key
    );
    assert_eq!(
        state.pane_states.get(timeline_pane).unwrap().workspace,
        Workspace::Timeline
    );
    assert_eq!(
        state
            .editor
            .get_buffer(&first_buffer_key)
            .unwrap()
            .join("\n"),
        "Unsaved first-pane prose"
    );
    assert!(state.editor.get_buffer(&first_buffer_key).unwrap().dirty);
    assert_eq!(
        state
            .editor
            .get_buffer(&second_buffer_key)
            .unwrap()
            .join("\n"),
        "Unsaved preferred-pane prose"
    );
    assert!(state.editor.get_buffer(&second_buffer_key).unwrap().dirty);
}

#[test]
fn plotline_outline_progress_reports_section_chapter_book_and_unplaced_scenes() {
    let scene =
        |id: &str, title: &str, chapter: Option<&str>, words, plotlines: &[(&str, &str)]| {
            story_analysis::SceneAnalysisInput {
                scene_id: id.into(),
                title: title.into(),
                chapter_id: chapter.map(str::to_owned),
                structural_path: chapter.into_iter().map(str::to_owned).collect(),
                actual_words: words,
                target_words: None,
                start_time: story_core::StoryTime::unknown(),
                end_time: story_core::StoryTime::unknown(),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
                characters: Vec::new(),
                plotlines: plotlines
                    .iter()
                    .map(|(id, name)| story_analysis::PlotlineOnScene {
                        id: (*id).into(),
                        name: (*name).into(),
                    })
                    .collect(),
                locations: Vec::new(),
                events: Vec::new(),
            }
        };
    let data = vec![
        scene(
            "one",
            "Opening",
            Some("chapter-one"),
            100,
            &[("main", "Main")],
        ),
        scene(
            "two",
            "Turn",
            Some("chapter-one"),
            50,
            &[("main", "Main"), ("subplot", "Subplot")],
        ),
        scene(
            "three",
            "Finale",
            Some("chapter-two"),
            75,
            &[("main", "Main")],
        ),
        scene("four", "Section scene", None, 25, &[]),
        scene("five", "Book-level", None, 10, &[]),
        scene("six", "Unplaced", None, 5, &[]),
        scene("seven", "Nested scene", None, 15, &[("main", "Main")]),
    ];
    let containers = BTreeMap::from([
        ("chapter-one".into(), ("Chapter".into(), "One".into())),
        ("chapter-two".into(), ("Chapter".into(), "Two".into())),
        ("section-one".into(), ("Section".into(), "Act One".into())),
        ("two".into(), ("Scene".into(), "Turn".into())),
    ]);
    let placements = BTreeMap::from([
        ("one".into(), Some("chapter-one".into())),
        ("two".into(), Some("chapter-one".into())),
        ("three".into(), Some("chapter-two".into())),
        ("four".into(), Some("section-one".into())),
        ("five".into(), None),
        ("seven".into(), Some("two".into())),
    ]);
    let rows = analytics_plotline_container_progress_rows(
        &data,
        &[
            ("main".into(), "Main".into()),
            ("subplot".into(), "Subplot".into()),
        ],
        &containers,
        &placements,
    );
    assert!(
        rows.iter()
            .any(|row| row == "Plotline progression · Chapter One · 2 scenes · 150 words")
    );
    assert!(rows.iter().any(|row| row
        == "Plotline in Chapter One · Main · 2/2 scenes · 150 associated words / 150 words"));
    assert!(rows.iter().any(|row| row
        == "Plotline in Chapter One · Subplot · 1/2 scenes · 50 associated words / 150 words"));
    assert!(
        rows.iter()
            .any(|row| row == "Plotline absent from Chapter Two · Subplot · 0/1 scenes")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Plotline progression · Section Act One · 1 scene · 25 words")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Plotline progression · Book-level Scenes · 1 scene · 10 words")
    );
    assert!(
        rows.iter()
            .any(|row| { row == "Plotline progression · Scene Turn · 1 scene · 15 words" })
    );
    assert!(rows.iter().any(|row| {
        row == "Plotline in Scene Turn · Main · 1/1 scenes · 15 associated words / 15 words"
    }));
    assert!(
        rows.iter()
            .any(|row| row == "Plotline progression · Unplaced Scenes · 1 scene · 5 words")
    );
    assert!(rows.iter().any(|row| row == "  Scene · Finale"));
    let subsections = analytics_subsections("Plots and subplots", &rows);
    let progression = subsections
        .iter()
        .find(|subsection| subsection.title == "Outline progression")
        .expect("outline-container progression is independently navigable");
    assert!(progression.rows.iter().any(|row| row == "  Scene · Finale"));
    assert!(progression.rows.iter().any(|row| {
        row == "Plotline in Scene Turn · Main · 1/1 scenes · 15 associated words / 15 words"
    }));
    assert!(progression.rows.iter().any(|row| {
        row == "Plotline progression · associations overlap · container-local denominators"
    }));
}

#[test]
fn character_coverage_reports_words_roles_and_unrepresented_characters() {
    let scene = |id: &str,
                 title: &str,
                 words: u32,
                 characters: &[(&str, &str, story_core::ParticipationRole)]| {
        story_analysis::SceneAnalysisInput {
            scene_id: id.into(),
            title: title.into(),
            chapter_id: None,
            structural_path: Vec::new(),
            actual_words: words,
            target_words: None,
            start_time: story_core::StoryTime::unknown(),
            end_time: story_core::StoryTime::unknown(),
            start_boundary: story_core::IntervalBoundary::Inclusive,
            end_boundary: story_core::IntervalBoundary::Inclusive,
            characters: characters
                .iter()
                .map(|(id, name, role)| story_analysis::CharacterOnScene {
                    id: (*id).into(),
                    name: (*name).into(),
                    role: *role,
                })
                .collect(),
            plotlines: Vec::new(),
            locations: Vec::new(),
            events: Vec::new(),
        }
    };
    let data = vec![
        scene(
            "one",
            "One",
            2,
            &[
                ("mara", "Mara", story_core::ParticipationRole::Pov),
                ("orin", "Orin", story_core::ParticipationRole::Major),
            ],
        ),
        scene(
            "two",
            "Two",
            4,
            &[("mara", "Mara", story_core::ParticipationRole::Major)],
        ),
        scene("three", "Three", 1, &[]),
    ];
    let characters = vec![
        ("mara".into(), "Mara".into()),
        ("orin".into(), "Orin".into()),
        ("absent".into(), "Absent Character".into()),
    ];
    let rows = analytics_character_coverage_rows(&data, &characters);
    assert_eq!(
        rows[0],
        "Character coverage · 3 scenes · 7 scene words · associations overlap"
    );
    assert!(
        rows.iter().any(|row| row
            == "Mara · 2/3 scenes (66.7%) · 6/7 words (85.7% of scene words) · POV 1, major 1"),
        "{rows:?}"
    );
    assert!(
        rows.iter()
            .any(|row| row
                == "Absent Character · 0/3 scenes (0.0%) · 0/7 words (0.0% of scene words)")
    );
    assert!(
        rows.iter()
            .any(|row| row == "No-character scenes · 1/3 (33.3%)")
    );
    assert!(rows.last().unwrap().contains("overlap"));
    assert!(
        analytics_character_coverage_rows(&[], &[("empty".into(), "Empty".into())])
            .iter()
            .any(|row| row.contains("0/0 scenes"))
    );
}

#[test]
fn character_timeline_counts_presence_and_longest_internal_absence_in_manuscript_order() {
    let scene =
        |id: &str, title: &str, characters: &[(&str, &str, story_core::ParticipationRole)]| {
            story_analysis::SceneAnalysisInput {
                scene_id: id.into(),
                title: title.into(),
                chapter_id: None,
                structural_path: Vec::new(),
                actual_words: 10,
                target_words: None,
                start_time: story_core::StoryTime::unknown(),
                end_time: story_core::StoryTime::unknown(),
                start_boundary: story_core::IntervalBoundary::Inclusive,
                end_boundary: story_core::IntervalBoundary::Inclusive,
                characters: characters
                    .iter()
                    .map(|(id, name, role)| story_analysis::CharacterOnScene {
                        id: (*id).into(),
                        name: (*name).into(),
                        role: *role,
                    })
                    .collect(),
                plotlines: Vec::new(),
                locations: Vec::new(),
                events: Vec::new(),
            }
        };
    let data = vec![
        scene(
            "one",
            "Opening",
            &[("mara", "Mara", story_core::ParticipationRole::Pov)],
        ),
        scene(
            "two",
            "Mention",
            &[("orin", "Orin", story_core::ParticipationRole::Mentioned)],
        ),
        scene(
            "three",
            "Return",
            &[
                ("mara", "Mara", story_core::ParticipationRole::OffCamera),
                ("orin", "Orin", story_core::ParticipationRole::Mentioned),
            ],
        ),
    ];
    let rows = analytics_character_timeline_rows(
        &data,
        &[
            ("mara".into(), "Mara".into()),
            ("orin".into(), "Orin".into()),
            ("absent".into(), "Absent".into()),
        ],
    );
    assert!(
        rows.iter()
            .any(|row| row == "Appearance · Mara · 2/3 scenes")
    );
    assert!(rows.iter().any(|row| row == "  First: Opening"));
    assert!(rows.iter().any(|row| row == "  Last: Return"));
    assert!(rows.iter().any(|row| row == "Mentioned only · Orin · 0/3"));
    assert!(rows.iter().any(|row| row == "No presence · Absent · 0/3"));
    assert!(rows.iter().any(|row| row == "Longest gap · Mara · 1 scene"));
    assert!(rows.iter().any(|row| row == "Between: Opening → Return"));
    assert!(rows.iter().any(|row| row == "  Scene · Opening"));
    assert!(rows.iter().any(|row| row == "  Scene · Return"));
    assert!(
        analytics_character_timeline_rows(&[], &[("empty".into(), "Empty".into())])
            .iter()
            .any(|row| row == "No presence · Empty · 0/0")
    );
}

#[test]
fn scene_length_report_uses_live_word_counts_and_handles_empty_manuscripts() {
    let scene = |id: &str, title: &str, actual_words| story_analysis::SceneAnalysisInput {
        scene_id: id.into(),
        title: title.into(),
        chapter_id: None,
        structural_path: Vec::new(),
        actual_words,
        target_words: None,
        start_time: story_core::StoryTime::unknown(),
        end_time: story_core::StoryTime::unknown(),
        start_boundary: story_core::IntervalBoundary::Inclusive,
        end_boundary: story_core::IntervalBoundary::Inclusive,
        characters: vec![],
        plotlines: vec![],
        locations: vec![],
        events: vec![],
    };
    let rows = analytics_scene_length_rows(&[
        scene("empty", "Empty", 0),
        scene("short", "Short", 1),
        scene("middle", "Middle", 4),
        scene("long", "Long", 9),
    ]);
    assert_eq!(
        rows[0],
        "Scene length statistics · 4 manuscript scenes · actual words"
    );
    assert!(rows.iter().any(|row| row == "Mean · 3.5 words"));
    assert!(rows.iter().any(|row| row == "Median · 2.5 words"));
    assert!(
        rows.iter()
            .any(|row| row == "Shortest scene · Empty · 0 words")
    );
    assert!(
        rows.iter()
            .any(|row| row == "Longest scene · Long · 9 words")
    );
    assert!(rows.iter().any(|row| row == "Empty scenes · 1/4"));
    assert_eq!(
        analytics_scene_length_rows(&[]),
        [
            "Scene length statistics · 0 manuscript scenes · actual words",
            "No manuscript scenes to measure"
        ]
    );
}

#[test]
fn scene_purpose_report_has_exclusive_scene_and_word_denominators() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Book"), "Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Setup One", 0).unwrap();
    let second = app.create_scene(chapter, "Setup Two", 1).unwrap();
    let unspecified = app.create_scene(chapter, "Unassigned", 2).unwrap();
    for (scene, purpose, prose) in [
        (first, "Setup", "alpha beta"),
        (second, "Setup", "gamma delta epsilon"),
        (unspecified, "", ""),
    ] {
        let mut metadata = app.get_scene(scene).unwrap().scene;
        metadata.purpose = purpose.into();
        app.update_scene_metadata(&metadata).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    let data = app.analytics_dataset().unwrap();
    let rows = analytics_scene_purpose_rows(&app, &data);
    assert!(rows.iter().any(|row| {
            row == "Scene purpose coverage · 3 active manuscript scenes · 5 scene words · one purpose per scene"
        }));
    assert!(rows.iter().any(|row| {
        row == "Scene purpose · Setup · 2/3 scenes (66.7%) · 5/5 words (100.0%)"
    }));
    assert!(
        rows.iter()
            .any(|row| row == "Unspecified scene purpose · 1/3 scenes (33.3%)")
    );
    assert_eq!(
        analytics_result_scene_id(&app, "  Scene · Setup One").unwrap(),
        Some(first)
    );
    assert!(rows.iter().any(|row| row == "  Scene · Setup Two"));
    assert!(rows.iter().any(|row| row == "  Scene · Unassigned"));
    let sections = analytics_sections(&rows);
    let (category, category_rows) = sections
        .iter()
        .find(|(name, _)| name == "Structure & budgets")
        .unwrap();
    let purpose = analytics_subsections(category, category_rows)
        .into_iter()
        .find(|subsection| subsection.title == "Scene purpose")
        .expect("scene-purpose results have a dedicated report");
    assert!(purpose.rows.iter().any(|row| row == "  Scene · Setup One"));
    assert!(purpose.rows.iter().any(|row| row == "  Scene · Unassigned"));
}

#[test]
fn timeline_sorts_by_story_time_and_labels_uncertainty() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 0).unwrap();
    let unknown = app.create_scene(chapter, "Unknown", 1).unwrap();
    let earlier = app.create_scene(chapter, "Earlier", 2).unwrap();
    let mut scene = app.get_scene(later).unwrap().scene;
    scene.start_time = story_core::StoryTime::exact(50);
    app.update_scene_metadata(&scene).unwrap();
    let mut scene = app.get_scene(earlier).unwrap().scene;
    scene.start_time = story_core::StoryTime::exact(-story_core::STORY_TICKS_PER_DAY);
    app.update_scene_metadata(&scene).unwrap();
    let event = story_core::StoryEvent {
        id: story_core::EventId::new(),
        title: "The signal".into(),
        description: String::new(),
        start: story_core::StoryTime::exact(0),
        end: story_core::StoryTime::exact(30),
        source_time_text: "first night".into(),
    };
    app.add_story_event(&event).unwrap();
    assert_eq!(
        app.get_scene(earlier).unwrap().scene.start_time.nominal,
        Some(-story_core::STORY_TICKS_PER_DAY)
    );
    let ordered = timeline_scene_order(&app);
    assert_eq!(ordered[0].scene.id, earlier);
    assert_eq!(ordered[1].scene.id, later);
    assert_eq!(ordered[2].scene.id, unknown);
    let items = timeline_items(&app);
    assert!(matches!(&items[0], TimelineItem::Scene(row) if row.scene.id == earlier));
    assert!(matches!(&items[1], TimelineItem::Event(row) if row.id == event.id));
    assert!(matches!(&items[2], TimelineItem::Scene(row) if row.scene.id == later));
    assert!(matches!(&items[3], TimelineItem::Scene(row) if row.scene.id == unknown));
    let saved_event = app.list_events().unwrap().remove(0);
    assert_eq!(saved_event.start, event.start);
    assert_eq!(saved_event.end, event.end);
    assert_eq!(saved_event.source_time, "first night");
    assert_eq!(format_story_tick(-1), "D-1 23:59:59");
    assert_eq!(
        format_story_interval(story_core::StoryTime::unknown()),
        "unknown"
    );
    let bounded = story_core::StoryTime::new(
        Some(10),
        Some(5),
        Some(15),
        story_core::TimePrecision::Bounded,
    )
    .unwrap();
    assert_eq!(format_story_interval(bounded), "[D0 00:00:05–D0 00:00:15]");
    let approximate = story_core::StoryTime::new(
        Some(10),
        Some(5),
        Some(15),
        story_core::TimePrecision::Approximate,
    )
    .unwrap();
    assert_eq!(
        format_story_interval(approximate),
        "~D0 00:00:10 [D0 00:00:05–D0 00:00:15]"
    );
    assert_eq!(
        parse_story_time_input("?").unwrap(),
        story_core::StoryTime::unknown()
    );
    assert_eq!(
        parse_story_time_input("-7").unwrap(),
        story_core::StoryTime::exact(-7)
    );
    assert_eq!(
        parse_story_time_input("2..9").unwrap(),
        story_core::StoryTime::new(None, Some(2), Some(9), story_core::TimePrecision::Bounded)
            .unwrap()
    );
    assert_eq!(parse_story_time_input("~6,2,8").unwrap().nominal, Some(6));
    assert!(parse_story_time_input("~6,8,2").is_err());
    assert!(parse_story_time_input("not-a-tick").is_err());
}

#[test]
fn story_clock_uses_fictional_calendar_and_timeline_edits_persist() {
    let dir = tempfile::tempdir().unwrap();
    let project_path = dir.path().join("Historical Novel");
    let mut app = WriterApp::create_project(&project_path, "Historical Novel").unwrap();
    let chapter = app.create_chapter(None, "Wednesday", 0).unwrap();
    let scene = app.create_scene(chapter, "Station", 0).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.refresh().unwrap();
    state.switch(Workspace::Outline);
    state.selected = outline_rows(&state)
        .iter()
        .position(|row| *row == OutlineRow::Scene(scene))
        .unwrap();
    state
        .execute_legacy_palette_command("story-clock-origin 1960-07-11 09:00")
        .unwrap();
    state
        .execute_legacy_palette_command("story-clock-deadline Four-day deadline | 1960-07-15 09:00")
        .unwrap();
    state
        .execute_legacy_palette_command("scene-time-set 1960-07-13 18:00 | 1960-07-14 02:00")
        .unwrap();
    let rows = timeline_workspace_rows(&state.app, 0);
    assert!(rows[0].contains("remaining 39h"), "{rows:?}");
    assert!(rows[1].contains("1960-07-13 18:00"), "{rows:?}");
    assert!(rows[1].contains("8h 0m"), "{rows:?}");
    state.outliner_columns = vec![
        OutlinerColumn::Inclusion,
        OutlinerColumn::StoryTime,
        OutlinerColumn::StoryDuration,
        OutlinerColumn::DeadlineRemaining,
    ];
    let column_values = outline_scene_column_suffix(&state, scene, &state.outliner_columns, &[]);
    assert!(
        column_values.contains("1960-07-13 18:00"),
        "{column_values}"
    );
    assert!(column_values.contains("Duration 8h 0m"), "{column_values}");
    assert!(column_values.contains("remaining 39h"), "{column_values}");
    state
        .execute_legacy_palette_command(&format!(
            "scene-time-set {scene} | 1960-07-15 10:00 | 1960-07-15 11:00"
        ))
        .unwrap();
    assert!(timeline_workspace_rows(&state.app, 0)[0].contains("expired 1h ago"));
    state
        .execute_legacy_palette_command(&format!(
            "scene-time-set {scene} | 1960-07-12 | 1960-07-13"
        ))
        .unwrap();
    assert!(timeline_workspace_rows(&state.app, 0)[1].contains("23:59"));
    let preferences = state.app.chronology_preferences().unwrap();
    state
        .app
        .set_chronology_preferences(story_app::ChronologyPreferences {
            enabled: false,
            ..preferences.clone()
        })
        .unwrap();
    assert_eq!(
        state.app.chronology_preferences().unwrap().deadlines,
        preferences.deadlines
    );
    drop(state);
    let reopened = WriterApp::open_project(&project_path).unwrap();
    let prefs = reopened.chronology_preferences().unwrap();
    assert!(!prefs.enabled);
    assert_eq!(prefs.active_deadline.as_deref(), Some("Four-day deadline"));
    assert_eq!(
        reopened
            .get_scene(scene)
            .unwrap()
            .scene
            .start_time
            .precision,
        story_core::TimePrecision::Bounded
    );
}

#[test]
fn grammar_check_command_opens_report_without_changing_scene_text() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "Élodie said, \"They is ready.\"";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut proofreading = app.proofreading_config().unwrap();
    proofreading
        .grammar
        .categories
        .get_mut("Agreement")
        .unwrap()
        .severity = "warning".into();
    app.save_proofreading_config(&proofreading).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();

    state
        .dispatch_registered_command_id("proofread.grammar-check")
        .unwrap();

    assert!(state.pane_states.focused_id() != 1);
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Agreement")
    );
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Suggestion: are")
    );
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("[en-GB · warning]"),
        "grammar review should expose severity alongside finding category"
    );
    assert!(
        state.pane_states.additional()[0]
            .content
            .contains("Text: “is”")
    );
    assert!(!state.pane_states.additional()[0].content.contains("bytes "));
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, original);
}

#[test]
fn grammar_report_acceptance_uses_the_editor_undo_stack_and_ignores_once() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "Mara said, \"They is ready.\"";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .dispatch_registered_command_id("proofread.grammar-check")
        .unwrap();

    assert!(
        !state.pane_states.additional()[0]
            .proofreading
            .as_ref()
            .unwrap()
            .findings
            .is_empty()
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
    )
    .unwrap();
    let accepted = state.app.load_scene_text(scene).unwrap().0;
    assert!(accepted.contains("They are ready."), "{accepted}");
    let review_pane_id = state.focused_pane_id();
    assert_ne!(review_pane_id, 1);
    assert!(
        state
            .pane_states
            .get(review_pane_id)
            .is_some_and(|pane| pane.proofreading.is_some())
    );
    assert_eq!(state.selected_scene(), "Novel > Chapter > Scene");
    assert_eq!(
        state.focused_proofreading_source_buffer_identity(),
        Some(format!("scene:{scene}"))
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

    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.message, "Edit undone");
    let source_buffer = state.editor.get_buffer(&format!("scene:{scene}")).unwrap();
    assert_eq!(source_buffer.lines(), original.lines().collect::<Vec<_>>());
    assert!(source_buffer.dirty);
    assert_eq!(
        state
            .pane_states
            .get(review_pane_id)
            .unwrap()
            .proofreading
            .as_ref()
            .unwrap()
            .findings[0]
            .status,
        ProofreadingActionStatus::Pending
    );
    assert!(
        proofreading_review_text(
            state
                .pane_states
                .get(review_pane_id)
                .unwrap()
                .proofreading
                .as_ref()
                .unwrap()
        )
        .starts_with("○")
    );
    assert!(
        state
            .pane_states
            .get(review_pane_id)
            .unwrap()
            .content
            .starts_with("○")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        ["Mara said, \"They are ready.\""]
    );
    assert_eq!(
        state
            .pane_states
            .get(review_pane_id)
            .unwrap()
            .proofreading
            .as_ref()
            .unwrap()
            .findings[0]
            .status,
        ProofreadingActionStatus::Accepted
    );
    assert!(
        state
            .pane_states
            .get(review_pane_id)
            .unwrap()
            .content
            .starts_with("✓")
    );
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(
        state
            .editor
            .get_buffer(&format!("scene:{scene}"))
            .unwrap()
            .lines(),
        original.lines().collect::<Vec<_>>()
    );
    // Undo is the normal in-memory editor operation; saving it restores
    // the pre-suggestion manuscript through the journalled write path.
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL),
    )
    .unwrap();
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, original);
}

#[test]
fn grammar_report_ignore_once_keeps_prose_unchanged() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "They is ready.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .dispatch_registered_command_id("proofread.grammar-check")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.pane_states.additional()[0]
            .proofreading
            .as_ref()
            .unwrap()
            .findings[0]
            .status,
        ProofreadingActionStatus::Ignored
    );
    assert_eq!(state.app.load_scene_text(scene).unwrap().0, original);
}

#[test]
fn grammar_report_rejects_stale_suggestion_after_external_revision() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let original = "They is ready.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    let mut state = AppState::new(app, default_bindings());
    state.open_scene(scene).unwrap();
    state
        .dispatch_registered_command_id("proofread.grammar-check")
        .unwrap();
    let (_, current_hash) = state.app.load_scene_text(scene).unwrap();
    state
        .app
        .save_scene_text(scene, Some(&current_hash), "They were ready.")
        .unwrap();
    handle(
        &mut state,
        KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE),
    )
    .unwrap();
    assert_eq!(
        state.app.load_scene_text(scene).unwrap().0,
        "They were ready."
    );
    assert!(state.message.contains("stale") || state.message.contains("not applied"));
}

#[test]
fn file_browser_keeps_the_current_folder_and_reports_navigation_errors() {
    let directory = tempfile::tempdir().unwrap();
    let current = directory.path().join("current");
    fs::create_dir(&current).unwrap();
    let not_a_folder = directory.path().join("document.txt");
    fs::write(&not_a_folder, "text").unwrap();
    let app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mut state = AppState::new(app, default_bindings());
    state
        .start_file_browser(FileBrowserPurpose::NewProject)
        .unwrap();
    let browser = state.file_browser.as_mut().unwrap();
    set_file_browser_directory(browser, current.clone()).unwrap();

    let error = set_file_browser_directory(browser, not_a_folder.clone()).unwrap_err();

    assert_eq!(browser.current_dir, current);
    assert_eq!(error.kind(), io::ErrorKind::NotADirectory);
}

#[test]
fn author_facing_outline_timeline_and_search_buffers_hide_internal_uuids() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "The Arrival", 0).unwrap();
    app.update_scene_story_time(
        scene,
        story_core::StoryTime::exact(1),
        story_core::StoryTime::exact(2),
    )
    .unwrap();

    for rendered in [
        outline_reference_text(&app).unwrap(),
        timeline_reference_text(&app),
        search_reference_text(&app, "Arrival").unwrap(),
    ] {
        assert!(rendered.contains("The Arrival"), "{rendered}");
        assert!(
            !rendered.contains(&scene.to_string()),
            "author-facing reference text exposed scene UUID: {rendered}"
        );
        assert!(
            !rendered.contains(&chapter.to_string()),
            "author-facing reference text exposed chapter UUID: {rendered}"
        );
    }
}
