use super::*;

#[test]
fn chronology_is_disabled_by_default_and_preferences_survive_reopen_and_relocation() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    assert_eq!(
        app.chronology_preferences().unwrap(),
        ChronologyPreferences::default()
    );
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene_id = app.create_scene(chapter, "Opening", 0).unwrap();
    assert!(!app.should_prompt_for_missing_scene_time(scene_id).unwrap());
    let scene_text = app.load_scene_text(scene_id).unwrap();
    let prompt_preferences = ChronologyPreferences {
        enabled: true,
        prompt_for_missing_scene_time: true,
        missing_scene_time_prompt_dismissed: false,
        calendar_origin: Some(StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap()),
        deadlines: vec![StoryDeadline {
            name: "Four-day deadline".into(),
            calendar_time: "1960-07-15 09:00".into(),
        }],
        active_deadline: Some("Four-day deadline".into()),
    };
    app.set_chronology_preferences(prompt_preferences.clone())
        .unwrap();
    assert!(app.should_prompt_for_missing_scene_time(scene_id).unwrap());
    app.update_scene_story_time(scene_id, StoryTime::exact(60), StoryTime::exact(120))
        .unwrap();
    assert!(!app.should_prompt_for_missing_scene_time(scene_id).unwrap());
    assert_eq!(app.load_scene_text(scene_id).unwrap(), scene_text);
    drop(app);

    let app = WriterApp::open_project(&project).unwrap();
    assert_eq!(app.chronology_preferences().unwrap(), prompt_preferences);
    let mut app = app;
    app.set_chronology_preferences(ChronologyPreferences {
        enabled: false,
        ..prompt_preferences.clone()
    })
    .unwrap();
    assert_eq!(
        app.chronology_preferences().unwrap().calendar_origin,
        prompt_preferences.calendar_origin
    );
    assert_eq!(
        app.chronology_preferences().unwrap().deadlines,
        prompt_preferences.deadlines
    );
    let archive = dir.path().join("chronology-backup.zip");
    app.backup_project_archive(&archive).unwrap();
    let restored = dir.path().join("Restored Novel");
    WriterApp::restore_project_archive(&archive, &restored).unwrap();
    let restored_app = WriterApp::open_project(&restored).unwrap();
    assert_eq!(
        restored_app.chronology_preferences().unwrap().deadlines,
        prompt_preferences.deadlines
    );
    assert_eq!(
        restored_app
            .chronology_preferences()
            .unwrap()
            .calendar_origin,
        prompt_preferences.calendar_origin
    );
    drop(app);

    let relocated = dir.path().join("Relocated Novel");
    fs::rename(&project, &relocated).unwrap();
    let reopened = WriterApp::open_project(&relocated).unwrap();
    assert_eq!(
        reopened.chronology_preferences().unwrap(),
        ChronologyPreferences {
            enabled: false,
            ..prompt_preferences
        }
    );
}

#[test]
fn unicode_hygiene_policy_is_project_local_validated_and_survives_relocation() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let mut policy = app.unicode_hygiene_policy().unwrap();
    assert_eq!(
        policy.default,
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise
    );
    policy.default = story_core::unicode_hygiene::UnicodeInputPolicy::Preserve;
    policy.language_overrides.insert(
        "en-GB".into(),
        story_core::unicode_hygiene::UnicodeInputPolicy::Review,
    );
    policy.language_overrides.insert(
        "fr".into(),
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise,
    );
    app.set_unicode_hygiene_policy(&policy).unwrap();
    drop(app);

    let relocated = dir.path().join("Relocated Novel");
    fs::rename(&project, &relocated).unwrap();
    let mut reopened = WriterApp::open_project(&relocated).unwrap();
    assert_eq!(reopened.unicode_hygiene_policy().unwrap(), policy);

    let mut invalid = policy.clone();
    invalid.language_overrides.insert(
        "en--GB".into(),
        story_core::unicode_hygiene::UnicodeInputPolicy::Review,
    );
    assert!(reopened.set_unicode_hygiene_policy(&invalid).is_err());
    assert_eq!(reopened.unicode_hygiene_policy().unwrap(), policy);
    assert!(invalid.validate().is_err());
}

#[test]
fn emacs_tags_export_points_to_stable_symbol_index_entries_and_keeps_utf8_offsets() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Mára arrives", 0).unwrap();
    let character = app.create_character("Mára Venn").unwrap();
    app.add_character_alias(character, "Mára").unwrap();

    let definitions = app.list_project_symbols().unwrap();
    assert!(definitions.iter().any(|symbol| {
        symbol.entity_kind == "scene"
            && symbol.entity_id == scene.to_string()
            && symbol
                .source_path
                .as_ref()
                .is_some_and(|path| path.starts_with("manuscript"))
    }));
    let export = app.build_emacs_tags_export().unwrap();
    assert!(
        export
            .symbols_markdown
            .contains("## character: Mára Venn [")
    );
    assert!(export.symbols_markdown.contains("## scene: Mára arrives ["));
    assert!(export.tags_file.starts_with("\u{c}\nsymbols.md,"));
    assert!(export.tags_file.contains("\u{7f}Mára\u{1}"));
    assert!(export.tags_file.contains("\u{7f}Mára Venn\u{1}"));

    let record = export
        .tags_file
        .split('\n')
        .find(|line| line.contains("\u{7f}Mára\u{1}"))
        .unwrap();
    let (_, coordinates) = record.split_once('\u{1}').unwrap();
    let (line, offset) = coordinates.split_once(',').unwrap();
    let line: usize = line.parse().unwrap();
    let offset: usize = offset.parse().unwrap();
    assert!(line > 1);
    assert!(export.symbols_markdown.is_char_boundary(offset));
    assert!(export.symbols_markdown[offset..].starts_with("## character: Mára Venn ["));

    let path = app.export_emacs_tags().unwrap();
    assert!(path.ends_with(".writers-ide/tags/TAGS"));
    assert_eq!(fs::read_to_string(path).unwrap(), export.tags_file);
}

#[test]
fn declarative_nonfiction_template_creates_direct_prose_and_round_trips() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("Reference Book");
    let template = BuiltinTemplate::NonfictionBook.definition();
    let mut app =
        WriterApp::create_project_from_definition(&path, "Reference Book", &template).unwrap();
    let project = app.get_project().unwrap();
    assert_eq!(project.book_type, BookType::Nonfiction);
    assert_eq!(project.template_id.as_deref(), Some("nonfiction-book"));
    let chapters = app.list_structural_nodes().unwrap();
    assert_eq!(chapters.len(), 1);
    let bodies = app.list_content_units(false).unwrap();
    assert_eq!(bodies.len(), 1);
    let body = bodies[0].id;
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "Direct chapter prose.")
        .unwrap();
    drop(app);
    let reopened = WriterApp::open_project(&path).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(body).unwrap().0,
        "Direct chapter prose."
    );
    assert!(reopened.list_scenes(false).unwrap().is_empty());
    let compiled = reopened
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8(compiled.bytes).unwrap();
    assert!(compiled.contains("Direct chapter prose."));
}

#[test]
fn template_with_required_field_without_default_does_not_publish_a_project() {
    let root = tempfile::tempdir().unwrap();
    let destination = root.path().join("Book");
    let mut template = BuiltinTemplate::NonfictionBook.definition();
    template
        .custom_fields
        .push(story_core::ProjectTemplateCustomField {
            key: "review".into(),
            name: "Review".into(),
            field_type: FieldType::Text,
            required: true,
            default_value: None,
            enum_values: vec![],
            reference_kind: None,
        });

    assert!(WriterApp::create_project_from_definition(&destination, "Book", &template).is_err());
    assert!(!destination.exists());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn saving_project_as_template_preserves_structure_but_never_copies_prose() {
    let directory = tempfile::tempdir().unwrap();
    let source_path = directory.path().join("Source");
    let mut source = WriterApp::create_project_with_type(
        &source_path,
        "Private Source Book",
        BookType::Nonfiction,
    )
    .unwrap();
    let part = source.create_section("Part One", 0).unwrap();
    let subsection = source.create_section("Background", 1).unwrap();
    source
        .move_structural_node(subsection, Some(part), 0)
        .unwrap();
    let chapter = source
        .create_chapter(Some(subsection), "Chapter One", 0)
        .unwrap();
    let chapter_section = source
        .create_structural_node(
            Some(chapter),
            story_core::NodeKind::Section,
            "Nested section",
            0,
        )
        .unwrap();
    let scene = source
        .create_scene(chapter_section, "Section scene", 0)
        .unwrap();
    let (_, scene_hash) = source.load_scene_text(scene).unwrap();
    source
        .save_scene_text(scene, Some(&scene_hash), "PRIVATE SCENE TEXT")
        .unwrap();
    let section_body = source
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Section introduction",
            Some(subsection),
            0,
            Some(450),
        )
        .unwrap();
    let (_, section_hash) = source.load_content_unit_text(section_body).unwrap();
    source
        .save_content_unit_text(
            section_body,
            Some(&section_hash),
            "UNIQUE PRIVATE SECTION PROSE",
        )
        .unwrap();
    let chapter_body = source
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter One prose",
            Some(chapter),
            0,
            Some(1200),
        )
        .unwrap();
    let (_, chapter_hash) = source.load_content_unit_text(chapter_body).unwrap();
    source
        .save_content_unit_text(
            chapter_body,
            Some(&chapter_hash),
            "UNIQUE PRIVATE CHAPTER PROSE",
        )
        .unwrap();
    source
        .create_content_unit(ContentUnitKind::FrontMatter, "Dedication", None, 0, None)
        .unwrap();
    source
        .define_custom_field(&CustomFieldDefinition {
            id: FieldId::new(),
            name: "Review state".into(),
            field_type: FieldType::Enum,
            required: false,
            default_value: Some(FieldValue::Enum("draft".into())),
            enum_values: vec!["draft".into(), "review".into()],
            reference_kind: None,
        })
        .unwrap();

    let template = source
        .project_template_from_current("field-guide", "Field Guide")
        .unwrap();
    let encoded = toml::to_string_pretty(&template).unwrap();
    assert!(!encoded.contains("UNIQUE PRIVATE"));
    assert!(!encoded.contains("PRIVATE SCENE TEXT"));
    assert!(!encoded.contains("Private Source Book"));
    assert_eq!(
        toml::from_str::<ProjectTemplate>(&encoded).unwrap(),
        template
    );
    assert_eq!(template.book_type, BookType::Nonfiction);
    assert_eq!(template.nodes.len(), 4);
    assert_eq!(template.content_units.len(), 3);
    assert_eq!(template.custom_fields.len(), 1);
    assert_eq!(template.custom_fields[0].name, "Review state");
    assert_eq!(
        template.custom_fields[0].default_value,
        Some(FieldValue::Enum("draft".into()))
    );
    assert_eq!(template.scenes.len(), 1);
    let nested_section_key = template
        .nodes
        .iter()
        .find(|node| node.title == "Nested section")
        .unwrap()
        .key
        .clone();
    assert_eq!(template.scenes[0].chapter_key, nested_section_key);
    assert!(template.nodes.iter().any(|node| node.parent_key.is_some()));

    let restored_path = directory.path().join("FromTemplate");
    let restored =
        WriterApp::create_project_from_definition(&restored_path, "New Field Guide", &template)
            .unwrap();
    assert_eq!(restored.list_scenes(false).unwrap().len(), 1);
    assert_eq!(restored.list_structural_nodes().unwrap().len(), 4);
    let restored_parent = restored
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Nested section")
        .unwrap();
    let restored_scene = restored.list_scenes(false).unwrap();
    assert_eq!(restored_scene.len(), 1);
    assert_eq!(restored_scene[0].chapter_id, Some(restored_parent.id));
    assert!(
        restored
            .load_scene_text(restored_scene[0].scene.id)
            .unwrap()
            .0
            .is_empty()
    );
    let restored_units = restored.list_content_units(false).unwrap();
    assert_eq!(restored_units.len(), 3);
    let restored_fields = restored.list_custom_field_definitions().unwrap();
    assert_eq!(restored_fields.len(), 1);
    assert_eq!(restored_fields[0].name, "Review state");
    for unit in restored_units {
        assert!(
            restored
                .load_content_unit_text(unit.id)
                .unwrap()
                .0
                .is_empty()
        );
    }
}

#[test]
fn custom_template_deserialization_rejects_unmapped_keys() {
    let source = r#"
schema_version = 1
template_revision = 1
id = "custom"
name = "Custom"
book_type = "nonfiction"
unexpected_prose = "must not be silently discarded"
"#;
    assert!(toml::from_str::<ProjectTemplate>(source).is_err());
}

#[test]
fn user_writing_language_is_independent_and_seeds_new_projects() {
    let dir = tempfile::tempdir().unwrap();
    let preferences_path = dir.path().join("config/preferences.toml");
    let preferences = UserPreferences {
        ui_language: "en-GB".into(),
        default_writing_language: "it-IT".into(),
    };
    write_user_preferences_at(&preferences_path, &preferences).unwrap();
    assert_eq!(
        read_user_preferences_at(&preferences_path).unwrap(),
        preferences
    );
    let app =
        WriterApp::create_project_with_preferences(dir.path().join("Novel"), "Novel", &preferences)
            .unwrap();
    assert_eq!(app.get_project().unwrap().language_code, "it-IT");
    assert_eq!(preferences.ui_language, "en-GB");
}

#[test]
fn continuous_manuscript_source_order_includes_excluded_prose_and_omits_unplaced_scenes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Guide"), "Guide").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let section_body = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Part One prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let first_chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let chapter_body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter One opening prose",
            Some(first_chapter),
            0,
            None,
        )
        .unwrap();
    let first_scene = app.create_scene(first_chapter, "First scene", 0).unwrap();
    let excluded_scene = app
        .create_scene(first_chapter, "Excluded scene", 1)
        .unwrap();
    app.set_scene_included(excluded_scene, false).unwrap();
    let second_chapter = app.create_chapter(Some(section), "Chapter Two", 1).unwrap();
    let later_scene = app.create_scene(second_chapter, "Later scene", 0).unwrap();
    let _unplaced = app
        .create_unplaced_scene("Unplaced research draft")
        .unwrap();

    let sources = app.list_manuscript_documents(Some(section)).unwrap();
    assert_eq!(
        sources,
        vec![
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::ContentUnit(section_body),
                title: "Part One prose".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::ContentUnit(chapter_body),
                title: "Chapter One opening prose".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::Scene(first_scene),
                title: "First scene".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::Scene(excluded_scene),
                title: "Excluded scene".into(),
            },
            ManuscriptDocumentReference {
                identity: ManuscriptDocumentIdentity::Scene(later_scene),
                title: "Later scene".into(),
            },
        ],
        "the edit projection uses structural order, retains excluded author material, and does not claim unplaced prose"
    );
    assert_eq!(
        app.list_manuscript_documents(None).unwrap(),
        sources,
        "the whole-book projection includes a root section exactly once"
    );
    assert!(app.list_manuscript_documents(Some(NodeId::new())).is_err());
}

#[test]
fn continuous_manuscript_order_recurses_through_scene_and_mixed_structural_parents() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Nested");
    let mut app = WriterApp::create_project(&project, "Nested").unwrap();
    let root_scene = app.store.create_book_scene(0, "Root scene").unwrap();
    let child_scene = app
        .store
        .create_scene_under_scene(root_scene, 0, "Scene child")
        .unwrap();
    let section = app
        .store
        .create_node_under_scene(root_scene, NodeKind::Section, "Nested section", 1)
        .unwrap();
    let section_body = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Section prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let chapter = app
        .create_chapter(Some(section), "Nested chapter", 0)
        .unwrap();
    let chapter_body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    for (document, text) in [
        (section_body, "Section prose"),
        (chapter_body, "Chapter prose"),
    ] {
        let (_, hash) = app.store.load_content_unit_text(document).unwrap();
        app.store
            .save_content_unit_text(document, Some(&hash), text)
            .unwrap();
    }
    let chapter_scene = app.create_scene(chapter, "Chapter scene", 0).unwrap();
    for (scene, text) in [
        (root_scene, "Root scene prose"),
        (child_scene, "Child scene prose"),
        (chapter_scene, "Chapter scene prose"),
    ] {
        let (_, hash) = app.store.load_text(scene).unwrap();
        app.store.save_text(scene, Some(&hash), text).unwrap();
    }

    let expected = vec![
        ManuscriptDocumentReference {
            identity: ManuscriptDocumentIdentity::Scene(root_scene),
            title: "Root scene".into(),
        },
        ManuscriptDocumentReference {
            identity: ManuscriptDocumentIdentity::Scene(child_scene),
            title: "Scene child".into(),
        },
        ManuscriptDocumentReference {
            identity: ManuscriptDocumentIdentity::ContentUnit(section_body),
            title: "Section prose".into(),
        },
        ManuscriptDocumentReference {
            identity: ManuscriptDocumentIdentity::ContentUnit(chapter_body),
            title: "Chapter prose".into(),
        },
        ManuscriptDocumentReference {
            identity: ManuscriptDocumentIdentity::Scene(chapter_scene),
            title: "Chapter scene".into(),
        },
    ];
    assert_eq!(app.list_manuscript_documents(None).unwrap(), expected);
    assert_eq!(
        app.list_manuscript_documents(Some(section)).unwrap(),
        expected[2..]
    );
    drop(app);

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_manuscript_documents(None).unwrap(), expected);
    let compile_input = reopened.processing_input().unwrap();
    assert_eq!(
        compile_input
            .scenes
            .iter()
            .find(|scene| scene.id == child_scene.to_string())
            .unwrap()
            .parent_scene_id,
        Some(root_scene.to_string()),
        "the pipeline snapshot retains Scene parent identity"
    );
    assert_eq!(
        compile_input
            .groups
            .iter()
            .find(|node| node.id == section.to_string())
            .unwrap()
            .parent_scene_id,
        Some(root_scene.to_string()),
        "the pipeline snapshot retains structural children of a Scene"
    );
    let (compiled, _) = story_pipeline::compile_ir(&compile_input).render_markdown();
    let ordered_prose = [
        "Root scene prose",
        "Child scene prose",
        "Section prose",
        "Chapter prose",
        "Chapter scene prose",
    ];
    let mut offset = 0;
    for text in ordered_prose {
        let found = compiled[offset..]
            .find(text)
            .unwrap_or_else(|| panic!("missing or misordered `{text}` in:\n{compiled}"));
        offset += found + text.len();
    }
}

#[test]
fn invalid_user_language_preferences_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("preferences.toml");
    fs::write(
        &path,
        "ui_language = 'en'\ndefault_writing_language = 'not a tag'\n",
    )
    .unwrap();
    assert!(read_user_preferences_at(&path).is_err());
}

#[test]
fn event_dependency_review_uses_uncertain_story_intervals() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Events"), "Events").unwrap();
    let first = EventId::new();
    let second = EventId::new();
    app.add_story_event(&StoryEvent {
        id: first,
        title: "Message sent".into(),
        description: String::new(),
        start: StoryTime::exact(10),
        end: StoryTime::exact(12),
        source_time_text: "day 1".into(),
    })
    .unwrap();
    let mut second_event = StoryEvent {
        id: second,
        title: "Reply received".into(),
        description: String::new(),
        start: StoryTime::new(Some(20), Some(15), Some(25), TimePrecision::Bounded).unwrap(),
        end: StoryTime::unknown(),
        source_time_text: "sometime later".into(),
    };
    app.add_story_event(&second_event).unwrap();
    app.add_event_dependency(&StoryEventDependency {
        predecessor: first,
        successor: second,
        kind: "precedes".into(),
        notes: "Communication order".into(),
    })
    .unwrap();
    let findings = app.inspect_event_dependencies().unwrap();
    assert_eq!(findings[0].1.status, story_analysis::InspectionStatus::Pass);
    second_event.start =
        StoryTime::new(Some(12), Some(11), Some(13), TimePrecision::Bounded).unwrap();
    app.update_story_event(&second_event).unwrap();
    assert_eq!(
        app.inspect_event_dependencies().unwrap()[0].1.status,
        story_analysis::InspectionStatus::Unknown
    );
}

#[test]
fn application_vertical_slice_survives_reopen_and_relocation() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("Novel");
    let mut app = WriterApp::create_project(&p, "Novel").unwrap();
    let first = app.create_chapter(None, "First", 0).unwrap();
    let second = app.create_chapter(None, "Second", 1).unwrap();
    let scene = app.create_scene(first, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate opened. Mara stepped through.")
        .unwrap();
    let mut row = app.get_scene(scene).unwrap().scene;
    row.synopsis = "Arrival and choice".into();
    row.status = SceneStatus::DraftComplete;
    row.target_words = Some(14);
    app.update_scene_metadata(&row).unwrap();
    app.move_scene(scene, second, 0).unwrap();
    drop(app);
    let moved = d.path().join("Relocated");
    fs::rename(&p, &moved).unwrap();
    let app = WriterApp::open_project(&moved).unwrap();
    app.validate_project().unwrap();
    let got = app.get_scene(scene).unwrap();
    assert_eq!(got.chapter_id, Some(second));
    assert_eq!(got.scene.synopsis, "Arrival and choice");
    assert_eq!(got.scene.status, SceneStatus::DraftComplete);
    assert_eq!(
        app.load_scene_text(scene).unwrap().0,
        "The gate opened. Mara stepped through."
    );
    let pipeline = app.processing_input().unwrap();
    assert_eq!(pipeline.scenes[0].id, scene.to_string());
    assert_eq!(
        pipeline.scenes[0].text,
        "The gate opened. Mara stepped through."
    );
    assert!(
        app.run_processing()
            .unwrap()
            .iter()
            .all(|stage| stage.status == story_pipeline::StageStatus::Complete)
    );
    assert!(
        app.run_processing()
            .unwrap()
            .iter()
            .all(|stage| stage.status == story_pipeline::StageStatus::Cached)
    );
}

#[test]
fn nonfiction_chapter_prose_is_a_content_unit_not_a_scene() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Field Guide");
    let mut app = WriterApp::create_project_from_template(
        &path,
        "Field Guide",
        BuiltinTemplate::BlankNonfiction,
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Introduction", 0).unwrap();
    let body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Introduction",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "This is direct chapter prose.")
        .unwrap();
    assert!(app.list_scenes(false).unwrap().is_empty());
    assert_eq!(
        app.get_project().unwrap().template_id.as_deref(),
        Some("blank-nonfiction")
    );
    let input = app.processing_input().unwrap();
    assert!(input.scenes.is_empty());
    assert_eq!(input.content_units.len(), 1);
    assert!(input.content_units[0].text.contains("direct chapter prose"));
    let (compiled, _) = story_pipeline::compile_ir(&input).render_markdown();
    assert_eq!(
        compiled,
        "---\nlang: en-GB\n---\n\n## Introduction\n\nThis is direct chapter prose.\n\n"
    );
}

#[test]
fn outline_batch_duplication_archives_earlier_copies_if_a_later_copy_fails() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Batch Duplicate");
    let mut app = WriterApp::create_project(&project, "Batch Duplicate").unwrap();
    let first = app.create_book_scene("First", 0).unwrap();
    let second = app.create_book_scene("Second", 1).unwrap();
    for (scene, text) in [(first, "First source."), (second, "Second source.")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }

    // Fail only the second copy after the first has committed. This models
    // a storage constraint/write failure that survives source preflight.
    let connection = rusqlite::Connection::open(project.join("story.db")).unwrap();
    connection
        .execute_batch(
            "CREATE TRIGGER reject_second_scene_copy BEFORE INSERT ON scene
             WHEN NEW.title='Second (copy)' BEGIN
               SELECT RAISE(ABORT,'injected later-copy failure');
             END;",
        )
        .unwrap();
    drop(connection);

    let error = app
        .duplicate_outline_items(&[
            story_storage::OutlineItemIdentity::Scene(first),
            story_storage::OutlineItemIdentity::Scene(second),
        ])
        .unwrap_err()
        .to_string();
    assert!(error.contains("recoverable Removed Documents"), "{error}");
    let active = app.store.list_scenes(false).unwrap();
    assert_eq!(active.len(), 2, "no partial duplicate remains active");
    assert!(active.iter().any(|record| record.scene.id == first));
    assert!(active.iter().any(|record| record.scene.id == second));
    assert_eq!(app.load_scene_text(first).unwrap().0, "First source.");
    assert_eq!(app.load_scene_text(second).unwrap().0, "Second source.");

    let archived = app.store.list_scenes(true).unwrap();
    let rollback_copy = archived
        .iter()
        .find(|record| record.scene.title == "First (copy)")
        .expect("compensated copy remains recoverable");
    assert!(rollback_copy.scene.archived);
    assert_eq!(
        app.load_scene_text(rollback_copy.scene.id).unwrap().0,
        "First source."
    );
}

#[test]
fn diagnostics_config_is_project_local_typed_and_used_by_application() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let config_path = app.write_default_proofreading_config().unwrap();
    assert!(config_path.starts_with(&project));
    let drafting = std::fs::read_to_string(&config_path).unwrap();
    assert!(drafting.contains("severity = \"information\""));
    assert!(app.write_default_proofreading_config().is_err());
    let mut updated = app.proofreading_config().unwrap();
    updated
        .grammar
        .excluded_terms
        .insert("writer's name".into());
    app.save_proofreading_config(&updated).unwrap();
    assert_eq!(app.proofreading_config().unwrap(), updated);
    let mut invalid = updated.clone();
    invalid.grammar.categories.insert(
        "Unknown".into(),
        story_analysis::GrammarCategorySetting {
            enabled: true,
            severity: "warning".into(),
        },
    );
    assert!(app.save_proofreading_config(&invalid).is_err());
    let default_findings = app.proofread_text("Mara was followed.").unwrap();
    assert!(default_findings.is_empty());
    std::fs::write(
        &config_path,
        "version=1\n[[rules]]\nid='passive'\nenabled=true\nkind='regex'\npattern='\\bwas\\s+\\w+ed\\b'\nseverity='warning'\nmessage='Review passive phrasing'\n",
    ).unwrap();
    let configured = app.proofread_text("Mara was followed.").unwrap();
    assert_eq!(configured.len(), 1);
    assert_eq!(configured[0].category, "passive");
    assert!(configured[0].byte_range.end <= "Mara was followed.".len());

    let copyedit_project = directory.path().join("Copyedit");
    let copyedit = WriterApp::create_project(&copyedit_project, "Copyedit").unwrap();
    let copyedit_path = copyedit
        .write_proofreading_config(story_analysis::ProofreadingPreset::Copyedit)
        .unwrap();
    let copyedit_source = std::fs::read_to_string(copyedit_path).unwrap();
    assert!(copyedit_source.contains("severity = \"warning\""));
    assert_eq!(
        copyedit.proofread_text("Mara  followed !").unwrap().len(),
        2
    );
}
