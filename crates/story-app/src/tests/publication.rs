use super::*;

#[test]
fn one_off_compile_publication_protects_sources_and_requires_explicit_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, source_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&source_hash), "Canonical source text.")
        .unwrap();
    let (source, expected_hash) = app.load_scene_text(scene).unwrap();
    let mut artifact = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    artifact
        .diagnostics
        .push(story_document::CompileDiagnostic {
            code: "TESTGEN".into(),
            category: "renderer".into(),
            effective_level: None,
            severity: story_document::DiagnosticSeverity::Warning,
            message: "Generated TeX diagnostic".into(),
            remediation_hint: None,
            source_entity_id: None,
            source_range: None,
            generated_file: Some("lualatex.log".into()),
            generated_line: Some(2),
            suppressed_by: None,
            suppressed: false,
        });
    let source_path = app
        .list_project_symbols()
        .unwrap()
        .into_iter()
        .find(|symbol| symbol.entity_id == scene.to_string())
        .unwrap()
        .source_path
        .unwrap();
    let canonical = project.join(source_path);
    assert!(
        app.publish_compile_artifact(&canonical, &artifact, true)
            .is_err()
    );
    assert_eq!(
        app.load_scene_text(scene).unwrap(),
        (source.clone(), expected_hash.clone())
    );

    let output = project.join("exports/one-off.md");
    let files = app
        .publish_compile_artifact(&output, &artifact, false)
        .unwrap();
    assert!(app.list_compile_results().unwrap().iter().any(|record| {
        record.succeeded
            && record.version == 6
            && record.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "TESTGEN"
                    && diagnostic.generated_file.as_deref() == Some("lualatex.log")
                    && diagnostic.generated_line == Some(2)
            })
    }));
    assert_eq!(files.len(), 2);
    let original = fs::read(&output).unwrap();
    assert!(
        app.publish_compile_artifact(&output, &artifact, false)
            .is_err()
    );
    assert_eq!(fs::read(&output).unwrap(), original);
    assert!(
        app.publish_compile_artifact(&output, &artifact, true)
            .is_ok()
    );
    assert_eq!(app.load_scene_text(scene).unwrap(), (source, expected_hash));

    let edition_output = project.join("exports/edition.md");
    let sidecar_name = "edition.md.spellcheck.json".to_owned();
    let sidecar_bytes = br#"[{"scene":"reviewed"}]"#.to_vec();
    let published = app
        .publish_compile_artifact_with_sidecars(
            &edition_output,
            &artifact,
            false,
            &[(sidecar_name.clone(), sidecar_bytes.clone())],
        )
        .unwrap();
    assert_eq!(published.len(), 3);
    let sidecar = project.join("exports").join(&sidecar_name);
    assert_eq!(fs::read(&sidecar).unwrap(), sidecar_bytes);
    assert!(
        app.publish_compile_artifact_with_sidecars(
            &edition_output,
            &artifact,
            false,
            &[(sidecar_name, b"replacement".to_vec())],
        )
        .is_err()
    );
    assert_eq!(fs::read(&sidecar).unwrap(), br#"[{"scene":"reviewed"}]"#);
    assert!(
        app.publish_compile_artifact_with_sidecars(
            project.join("exports/unsafe.md"),
            &artifact,
            false,
            &[("../outside.json".into(), b"escape".to_vec())],
        )
        .is_err()
    );
    let results = app.list_compile_results().unwrap();
    assert!(results.iter().any(|record| {
        record.configuration == "One-off Compile"
            && record.format.as_deref() == Some("MD")
            && record.succeeded
            && record
                .outputs
                .iter()
                .any(|path| path.ends_with("one-off.md"))
    }));
    assert!(results.iter().any(|record| {
        record.configuration == "One-off Compile"
            && record.format.as_deref() == Some("MD")
            && !record.succeeded
            && record
                .error
                .as_deref()
                .is_some_and(|message| message.contains("already exists"))
    }));
}

#[test]
fn compile_publication_journal_rolls_back_after_crash_and_project_relocation() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Journal project");
    let app = WriterApp::create_project(&project, "Journal project").unwrap();
    let project_id = app.get_project().unwrap().id;
    let first = project.join("exports/book.epub");
    let second = project.join("exports/book.epub.source-map.json");
    fs::create_dir_all(first.parent().unwrap()).unwrap();
    fs::write(&first, b"previous epub").unwrap();
    let files = vec![
        (first.clone(), b"proposed epub".to_vec()),
        (second.clone(), b"proposed source map".to_vec()),
    ];
    assert!(
        publish_compile_file_set_with_failpoint(
            &project,
            project_id,
            &files,
            Some(CompilePublishFailpoint::OutputPublished(0)),
        )
        .is_err()
    );
    assert_eq!(fs::read(&first).unwrap(), b"proposed epub");
    assert!(!second.exists());
    drop(app);

    let relocated = directory.path().join("Moved project");
    fs::rename(&project, &relocated).unwrap();
    let reopened = WriterApp::open_project(&relocated).unwrap();
    assert_eq!(
        fs::read(relocated.join("exports/book.epub")).unwrap(),
        b"previous epub"
    );
    assert!(!relocated.join("exports/book.epub.source-map.json").exists());
    // This fixture was created at the current schema version, so opening
    // it must not claim that a migration backup was made. The compile
    // journal recovery is established by the restored output bytes and
    // removal of the journal and sidecars below.
    assert!(reopened.compile_recovery_notice().is_none());
    assert!(!compile_publication_journal_path(&relocated).exists());
    assert!(
        fs::read_dir(relocated.join("exports"))
            .unwrap()
            .all(|entry| !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .contains("writers-ide-compile-"))
    );
}

#[test]
fn compile_publication_journal_finishes_committed_cleanup_and_preserves_conflicts() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Committed project");
    let app = WriterApp::create_project(&project, "Committed project").unwrap();
    let project_id = app.get_project().unwrap().id;
    let output = project.join("exports/book.epub");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    fs::write(&output, b"previous").unwrap();
    let files = vec![(output.clone(), b"committed".to_vec())];
    assert!(
        publish_compile_file_set_with_failpoint(
            &project,
            project_id,
            &files,
            Some(CompilePublishFailpoint::CommitWritten),
        )
        .is_err()
    );
    drop(app);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(fs::read(&output).unwrap(), b"committed");
    // A newly created current-schema project has no upgrade backup. The
    // committed journal recovery is established by the output bytes and
    // cleanup assertions below; migration-backup verification belongs to
    // the dedicated storage migration tests.
    assert!(reopened.compile_recovery_notice().is_none());
    assert!(!compile_publication_journal_path(&project).exists());
    drop(reopened);

    let project = directory.path().join("Conflict project");
    let app = WriterApp::create_project(&project, "Conflict project").unwrap();
    let project_id = app.get_project().unwrap().id;
    let output = project.join("exports/book.epub");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    fs::write(&output, b"previous").unwrap();
    let files = vec![(output.clone(), b"proposed".to_vec())];
    assert!(
        publish_compile_file_set_with_failpoint(
            &project,
            project_id,
            &files,
            Some(CompilePublishFailpoint::IntentWritten),
        )
        .is_err()
    );
    fs::write(&output, b"external edit").unwrap();
    drop(app);
    let app = WriterApp::open_project(&project).unwrap();
    let notice = app.compile_recovery_notice().unwrap();
    assert!(notice.contains("conflicting versions"));
    assert_eq!(fs::read(&output).unwrap(), b"external edit");
    let recovery_files = fs::read_dir(output.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert!(recovery_files.iter().any(|name| name.ends_with(".old")));
    assert!(compile_publication_journal_path(&project).exists());
    let artifact = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        app.publish_compile_artifact(&output, &artifact, true)
            .unwrap_err()
            .to_string()
            .contains("conflicting versions")
    );
    assert_eq!(fs::read(&output).unwrap(), b"external edit");
    fs::write(&output, b"previous").unwrap();
    assert_eq!(app.retry_compile_publication_recovery().unwrap(), None);
    assert_eq!(fs::read(&output).unwrap(), b"previous");
    assert!(!compile_publication_journal_path(&project).exists());
}

#[cfg(unix)]
#[test]
fn one_off_compile_publication_rejects_symlinked_output_directories() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let artifact = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let outside = dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::remove_dir(project.join("exports")).unwrap();
    symlink(&outside, project.join("exports")).unwrap();
    assert!(
        app.publish_compile_artifact(project.join("exports/escaped.md"), &artifact, false)
            .is_err()
    );
    assert!(fs::read_dir(outside).unwrap().next().is_none());
    assert!(app.load_scene_text(scene).unwrap().0.is_empty());
}

#[test]
fn assembly_compile_uses_alternate_order_and_exclusion_without_mutating_canonical_order() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let part = app.create_section("Part", 1).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let section_scene = app.create_scene(part, "Section Scene", 0).unwrap();
    for (scene, content) in [
        (first, "First canonical prose."),
        (second, "Second canonical prose."),
        (section_scene, "Section scene prose."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), content).unwrap();
    }
    let assembly = app.create_assembly("Audio Edition").unwrap();
    let front_matter = app
        .create_content_unit(ContentUnitKind::FrontMatter, "Dedication", None, 0, None)
        .unwrap();
    let (_, front_hash) = app.load_content_unit_text(front_matter).unwrap();
    app.save_content_unit_text(front_matter, Some(&front_hash), "For the readers.")
        .unwrap();
    app.add_assembly_content_unit(assembly, front_matter, 0)
        .unwrap();
    let first_item = app.add_assembly_scene(assembly, first, 1).unwrap();
    let second_item = app.add_assembly_scene(assembly, second, 2).unwrap();
    let section_item = app.add_assembly_scene(assembly, section_scene, 3).unwrap();
    app.move_assembly_item(assembly, second_item, 1).unwrap();
    app.set_assembly_item_included(first_item, false).unwrap();
    let ir = app.compile_assembly_ir(assembly).unwrap();
    let chapter_id = chapter.to_string();
    assert_eq!(ir.groups.len(), 2);
    assert!(ir.groups.iter().any(|group| group.id == chapter_id));
    let part_id = part.to_string();
    assert!(ir.groups.iter().any(|group| group.id == part_id));
    assert!(ir.units.iter().any(|unit| {
        unit.id == second_item.to_string() && unit.parent_id.as_deref() == Some(chapter_id.as_str())
    }));
    assert!(ir.units.iter().any(|unit| {
        unit.id == section_item.to_string() && unit.parent_id.as_deref() == Some(part_id.as_str())
    }));
    assert!(!ir.units.iter().any(|unit| {
        unit.segments
            .iter()
            .any(|segment| segment.document.source.contains("First canonical prose."))
    }));
    let compiled = app.compile_assembly_markdown(assembly).unwrap();
    assert!(compiled.contains("Audio Edition"));
    assert!(compiled.contains("For the readers."));
    assert!(compiled.contains("Second canonical prose."));
    assert!(compiled.contains("Section scene prose."));
    assert!(!compiled.contains("First canonical prose."));
    assert!(
        compiled.find("For the readers.").unwrap()
            < compiled.find("Second canonical prose.").unwrap()
    );
    assert_eq!(
        app.list_scenes(false)
            .unwrap()
            .into_iter()
            .map(|scene| scene.scene.id)
            .collect::<Vec<_>>(),
        [first, second, section_scene]
    );

    let recipe = story_document::EditionRecipe {
        version: 1,
        name: "Audio Edition".into(),
        format: story_document::CompileFormat::Markdown,
        assembly_id: Some(assembly.to_string()),
        output: "exports/compile/audio/manuscript.md".into(),
        metadata_title: None,
        metadata_author: None,
        cover_image: None,
        design: story_document::BookDesign::Manuscript,
        expand_transclusions: false,
        spellcheck: false,
        language: None,
        dictionary: None,
        spelling_engine: story_document::SpellcheckEngine::default(),
        diagnostics: story_document::DiagnosticPolicy::default(),
        presentation: story_document::CompilePresentation::default(),
    };
    app.create_compile_configuration("audio", &recipe).unwrap();
    app.compile_configuration("audio", false).unwrap();
    let artifact =
        fs::read_to_string(dir.path().join("Novel/exports/compile/audio/manuscript.md")).unwrap();
    assert!(artifact.contains("Second canonical prose."));
    assert!(!artifact.contains("First canonical prose."));
}

#[test]
fn scrivener_layout_rules_translate_using_import_roles_and_report_gaps() {
    use std::collections::BTreeMap;
    use story_import::{
        ScrivenerBinderItem, ScrivenerCompileFormatSettings, ScrivenerCompileLayout,
        ScrivenerCompileSettings, ScrivenerDestinationKind as Destination, ScrivenerImportPlan,
        ScrivenerMappingDecision, ScrivenerProjectInventory,
    };
    let item = |id: &str, type_id: &str| ScrivenerBinderItem {
        source_document_id: id.into(),
        parent_source_id: None,
        position: 0,
        title: format!("Internal {id}"),
        type_code: Some("Text".into()),
        area: "draft".into(),
        include_in_compile: Some(true),
        section_type_id: Some(type_id.into()),
        synopsis: None,
        notes_markdown: None,
        content_markdown: Some("canonical".into()),
        embedded_assets: Vec::new(),
        fields: BTreeMap::new(),
        unsupported: Vec::new(),
    };
    let format = ScrivenerCompileFormatSettings {
        source_format_id: "ebook".into(),
        section_layouts: BTreeMap::from([
            ("chapter-type".into(), "hide-chapter".into()),
            ("scene-type".into(), "hide-scene".into()),
        ]),
        text_between_separator_kind: Some("Custom".into()),
        text_between_separator: Some("- - -".into()),
        layouts: BTreeMap::from([
            (
                "hide-chapter".into(),
                ScrivenerCompileLayout {
                    source_layout_id: "hide-chapter".into(),
                    include_titles: Some(false),
                    include_text: Some(true),
                    ..ScrivenerCompileLayout::default()
                },
            ),
            (
                "hide-scene".into(),
                ScrivenerCompileLayout {
                    source_layout_id: "hide-scene".into(),
                    include_titles: Some(false),
                    include_text: Some(true),
                    between_separator_kind: Some("Custom".into()),
                    between_separator_text: Some("* * *".into()),
                    ..ScrivenerCompileLayout::default()
                },
            ),
        ]),
        ..ScrivenerCompileFormatSettings::default()
    };
    let mut private_research = item("private-research", "unmapped-type");
    private_research.area = "research".into();
    let mut excluded_chapter = item("excluded-chapter", "unmapped-type");
    excluded_chapter.include_in_compile = Some(false);
    let mut inventory = ScrivenerProjectInventory {
        source_path: "source.scriv".into(),
        source_fingerprint: "fingerprint".into(),
        title: "Book".into(),
        format_version: Some("2.0".into()),
        creator: None,
        project_metadata: BTreeMap::new(),
        compile_settings: Some(ScrivenerCompileSettings {
            formats: vec![format],
            ..ScrivenerCompileSettings::default()
        }),
        section_types: BTreeMap::from([
            ("chapter-type".into(), "Chapter Heading".into()),
            ("scene-type".into(), "Scene Break".into()),
            ("unmapped-type".into(), "Appendix Note".into()),
        ]),
        level_types: BTreeMap::from([("files".into(), "scene-type".into())]),
        status_labels: BTreeMap::new(),
        items: vec![
            item("chapter", "chapter-type"),
            item("scene", "scene-type"),
            private_research,
            excluded_chapter,
        ],
        warnings: Vec::new(),
        unsupported: Vec::new(),
    };
    let plan = ScrivenerImportPlan {
        decisions: vec![
            ScrivenerMappingDecision {
                source_document_id: "chapter".into(),
                destination_kind: Destination::Chapter,
                title_override: None,
                include_in_import: true,
            },
            ScrivenerMappingDecision {
                source_document_id: "scene".into(),
                destination_kind: Destination::Scene,
                title_override: None,
                include_in_import: true,
            },
            ScrivenerMappingDecision {
                source_document_id: "private-research".into(),
                destination_kind: Destination::Research,
                title_override: None,
                include_in_import: true,
            },
            ScrivenerMappingDecision {
                source_document_id: "excluded-chapter".into(),
                destination_kind: Destination::Chapter,
                title_override: None,
                include_in_import: true,
            },
        ],
    };
    inventory.items[1].section_type_id = None;
    assert_eq!(
        inventory.effective_section_type_id(&inventory.items[1]),
        Some("scene-type")
    );
    let mapped = scrivener_compile_presentation(&inventory, &plan, "ebook").unwrap();
    assert!(!mapped.presentation.include_chapter_titles);
    assert!(!mapped.presentation.include_scene_titles);
    assert_eq!(
        mapped.presentation.scene_separator.as_deref(),
        Some("* * *")
    );
    assert!(mapped.warnings.is_empty());
    assert_eq!(inventory.items[0].title, "Internal chapter");

    let mut ambiguous = inventory.clone();
    ambiguous.items[1].section_type_id = Some("unmapped-type".into());
    let mapped = scrivener_compile_presentation(&ambiguous, &plan, "ebook").unwrap();
    assert!(
        mapped
            .warnings
            .iter()
            .any(|warning| warning.contains("Internal scene")
                && warning.contains("Appendix Note")
                && warning.contains("no layout assignment"))
    );

    let mut numbered = inventory.clone();
    let chapter_layout = numbered.compile_settings.as_mut().unwrap().formats[0]
        .layouts
        .get_mut("hide-chapter")
        .unwrap();
    chapter_layout.include_titles = Some(true);
    chapter_layout.title_prefix = Some("Chapter <$t>\n".into());
    let mapped = scrivener_compile_presentation(&numbered, &plan, "ebook").unwrap();
    assert_eq!(
        mapped.presentation.chapter_title_template.as_deref(),
        Some("Chapter {number}")
    );
    assert!(!mapped.warnings.iter().any(|warning| {
        warning.contains("title prefix/suffix") || warning.contains("chapter title prefixes")
    }));
    assert_eq!(numbered.items[0].title, "Internal chapter");

    let mut named_layout = inventory.clone();
    let format = &mut named_layout.compile_settings.as_mut().unwrap().formats[0];
    format
        .section_layouts
        .insert("chapter-type".into(), "Numbered chapter".into());
    let mut layout = format.layouts.remove("hide-chapter").unwrap();
    layout.source_layout_id = "opaque-source-id".into();
    layout.name = Some("Numbered chapter".into());
    layout.include_titles = Some(true);
    layout.title_prefix = Some("Chapter <$t>\n".into());
    format.layouts.insert("opaque-source-id".into(), layout);
    let mapped = scrivener_compile_presentation(&named_layout, &plan, "ebook").unwrap();
    assert_eq!(
        mapped.presentation.chapter_title_template.as_deref(),
        Some("Chapter {number}")
    );
}
