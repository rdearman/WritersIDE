use super::*;

#[test]
fn analytics_reads_relationships_without_mutating_story_data() {
    let d = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(d.path().join("Novel"), "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "One", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let _second = app.create_scene(chapter, "Second", 1).unwrap();
    let character = app.create_character("Mara").unwrap();
    app.link_character(first, character, ParticipationRole::Pov)
        .unwrap();
    let plot = app.create_plotline("A thread").unwrap();
    app.set_scene_plotlines(
        first,
        &[ScenePlotline {
            plotline_id: plot,
            role: "primary".into(),
            share_basis_points: None,
        }],
        WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let location = app.create_location("Harbor").unwrap();
    let mut scene_metadata = app.get_scene(first).unwrap().scene;
    scene_metadata.start_location = Some(location);
    app.update_scene_metadata(&scene_metadata).unwrap();
    let event = app.add_event("The signal", "day 1").unwrap();
    app.link_event(first, event, "depicts").unwrap();
    let before = app
        .list_scenes(false)
        .unwrap()
        .iter()
        .map(|s| s.scene.id)
        .collect::<Vec<_>>();
    let data = app.analytics_dataset().unwrap();
    let after = app
        .list_scenes(false)
        .unwrap()
        .iter()
        .map(|s| s.scene.id)
        .collect::<Vec<_>>();
    assert_eq!(before, after);
    assert_eq!(data[0].characters[0].name, "Mara");
    assert_eq!(data[0].plotlines[0].name, "A thread");
    assert_eq!(data[0].locations[0].name, "Harbor");
    assert_eq!(data[0].events[0].name, "The signal");
    assert_eq!(
        data[0].structural_path,
        vec![section.to_string(), chapter.to_string()]
    );
}

#[test]
fn portable_analysis_report_definitions_save_list_and_reopen_with_project() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let definition = story_analysis::report_builder::ReportDefinition {
        version: 1,
        name: "Words by Plotline".into(),
        group_by: story_analysis::report_builder::ReportDimension::Plotline,
        cross_tab_by: Some(story_analysis::report_builder::ReportDimension::Character),
        scope_node_id: Some(section.to_string()),
        publication_profile_name: None,
        measure: story_analysis::report_builder::ReportMeasure::ActualWords,
        filters: Vec::new(),
    };
    let path = app.save_analysis_report_definition(&definition).unwrap();
    assert!(path.ends_with(".writers-ide/reports/words-by-plotline.toml"));
    assert_eq!(
        app.load_analysis_report_definition("Words by Plotline")
            .unwrap(),
        Some(definition.clone())
    );
    assert_eq!(
        app.list_analysis_report_definitions().unwrap(),
        vec![definition.clone()]
    );
    drop(app);

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.list_analysis_report_definitions().unwrap(),
        vec![definition]
    );
    assert_eq!(
        reopened
            .load_analysis_report_definition("../outside")
            .unwrap(),
        None,
        "unsafe path text remains inside the managed report namespace"
    );
}

#[test]
fn analysis_publication_scope_matches_canonical_and_assembly_inclusion() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Profile Scoped Reports");
    let mut app = WriterApp::create_project(&project, "Profile Scoped Reports").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let included = app
        .create_scene(chapter, "Included canonically", 0)
        .unwrap();
    let excluded = app
        .create_scene(chapter, "Excluded canonically", 1)
        .unwrap();
    app.set_scene_included(excluded, false).unwrap();

    let canonical = story_document::EditionRecipe {
        version: 1,
        name: "Canonical EPUB".into(),
        format: story_document::CompileFormat::Epub,
        assembly_id: None,
        output: "exports/compile/canonical/book.epub".into(),
        metadata_title: None,
        metadata_author: None,
        cover_image: None,
        design: story_document::BookDesign::TradePaperback,
        expand_transclusions: false,
        spellcheck: false,
        language: None,
        dictionary: None,
        spelling_engine: story_document::SpellcheckEngine::default(),
        diagnostics: story_document::DiagnosticPolicy::default(),
        presentation: story_document::CompilePresentation::default(),
    };
    app.create_compile_configuration("canonical", &canonical)
        .unwrap();
    assert_eq!(
        app.analytics_scene_ids_for_publication_profile("canonical")
            .unwrap(),
        [included.to_string()].into_iter().collect()
    );

    let assembly = app.create_assembly("Selected scenes").unwrap();
    let first = app.add_assembly_scene(assembly, excluded, 0).unwrap();
    let second = app.add_assembly_scene(assembly, included, 1).unwrap();
    app.set_assembly_item_included(first, false).unwrap();
    let mut alternate = canonical;
    alternate.name = "Alternate EPUB".into();
    alternate.assembly_id = Some(assembly.to_string());
    alternate.output = "exports/compile/alternate/book.epub".into();
    app.create_compile_configuration("alternate", &alternate)
        .unwrap();
    assert_eq!(
        app.analytics_scene_ids_for_publication_profile("alternate")
            .unwrap(),
        [included.to_string()].into_iter().collect()
    );
    app.set_assembly_item_included(second, false).unwrap();
    assert!(
        app.analytics_scene_ids_for_publication_profile("alternate")
            .unwrap()
            .is_empty()
    );
}

#[test]
fn saved_analysis_report_can_be_edited_renamed_and_deleted_safely() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let original = story_analysis::report_builder::ReportDefinition {
        version: 1,
        name: "Words by Plotline".into(),
        group_by: story_analysis::report_builder::ReportDimension::Plotline,
        cross_tab_by: None,
        scope_node_id: None,
        publication_profile_name: None,
        measure: story_analysis::report_builder::ReportMeasure::ActualWords,
        filters: Vec::new(),
    };
    app.save_analysis_report_definition(&original).unwrap();
    let edited = story_analysis::report_builder::ReportDefinition {
        version: 1,
        name: "Chapter Word Budget".into(),
        group_by: story_analysis::report_builder::ReportDimension::Character,
        cross_tab_by: None,
        scope_node_id: None,
        publication_profile_name: None,
        measure: story_analysis::report_builder::ReportMeasure::PlannedWords,
        filters: Vec::new(),
    };
    let renamed = app
        .update_analysis_report_definition(&original.name, &edited)
        .unwrap();
    assert!(renamed.ends_with("chapter-word-budget.toml"));
    assert_eq!(
        app.load_analysis_report_definition(&original.name).unwrap(),
        None
    );
    assert_eq!(
        app.load_analysis_report_definition(&edited.name).unwrap(),
        Some(edited.clone())
    );

    app.delete_analysis_report_definition(&edited.name).unwrap();
    assert!(app.list_analysis_report_definitions().unwrap().is_empty());
}

#[test]
fn saved_analysis_report_rename_refuses_existing_destination_and_symlinks() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let make = |name: &str| story_analysis::report_builder::ReportDefinition {
        version: 1,
        name: name.into(),
        group_by: story_analysis::report_builder::ReportDimension::Plotline,
        cross_tab_by: None,
        scope_node_id: None,
        publication_profile_name: None,
        measure: story_analysis::report_builder::ReportMeasure::SceneCount,
        filters: Vec::new(),
    };
    let first = make("First report");
    let second = make("Second report");
    app.save_analysis_report_definition(&first).unwrap();
    app.save_analysis_report_definition(&second).unwrap();
    assert!(
        app.update_analysis_report_definition(&first.name, &make("Second report"))
            .is_err()
    );
    assert_eq!(
        app.load_analysis_report_definition(&first.name).unwrap(),
        Some(first)
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let report_directory = project.join(".writers-ide/reports");
        let symlink_name = report_directory.join("linked-report.toml");
        symlink(directory.path().join("outside.toml"), &symlink_name).unwrap();
        assert!(
            app.delete_analysis_report_definition("Linked report")
                .is_err()
        );
        assert!(
            symlink_name
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }
}

#[test]
fn planning_board_svg_exports_cards_connectors_and_escaped_text() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Board"), "Board").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first_scene = app.create_scene(chapter, "First", 0).unwrap();
    let second_scene = app.create_scene(chapter, "Second", 1).unwrap();
    let board = app.create_planning_board("<Idea & map>\u{1}").unwrap();
    let first = app
        .add_planning_board_item(board, "scene", &first_scene.to_string(), 0.0, 0.0, "A & B")
        .unwrap();
    let second = app
        .add_planning_board_item(
            board,
            "scene",
            &second_scene.to_string(),
            42.0,
            0.0,
            "Ending",
        )
        .unwrap();
    app.connect_planning_board_items(board, first, second, "<leads>")
        .unwrap();
    let svg = app.planning_board_svg(board).unwrap();
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(svg.contains("&lt;Idea &amp; map&gt;\u{fffd}"));
    assert!(!svg.contains('\u{1}'));
    assert!(svg.contains("A &amp; B"));
    assert!(svg.contains("&lt;leads&gt;"));
    assert!(svg.contains("marker-end=\"url(#arrow)\""));
}
