use super::*;

#[test]
fn compile_artifact_exposes_portable_markdown_and_source_map() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
    app.set_project_language("it-IT").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    app.set_scene_language(scene, Some("fr-FR")).unwrap();
    let chapter_prose = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    app.set_content_unit_language(chapter_prose, Some("ko-KR"))
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(chapter_prose).unwrap();
    app.save_content_unit_text(chapter_prose, Some(&prose_hash), "한국어")
        .unwrap();
    let (_, expected) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&expected), "Élodie arrives.")
        .unwrap();
    app.tag_passage_language(scene, 8, 15, "it-IT").unwrap();
    let artifact = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let markdown = String::from_utf8(artifact.bytes).unwrap();
    assert!(markdown.starts_with("---\nlang: it-IT\n---"));
    assert!(markdown.contains("::: {lang=fr-FR}"));
    assert!(markdown.contains("::: {lang=ko-KR}"));
    assert!(markdown.contains("## Opening"));
    assert!(
        !markdown.contains("### Arrival"),
        "the approved default hides Scene headings without removing Scene prose"
    );
    assert!(markdown.contains("Élodie [arrives]"));
    assert!(markdown.contains("[arrives]{lang=it-IT}"));
    assert_eq!(artifact.source_map.len(), 2);
    assert!(
        artifact
            .source_map
            .iter()
            .any(|entry| entry.source_entity_id == scene.to_string())
    );
    let plain = app
        .compile_artifact(story_document::CompileFormat::PlainText, false)
        .unwrap();
    let plain = String::from_utf8(plain.bytes).unwrap();
    assert!(plain.contains("Élodie arrives."));
    assert!(!plain.contains("{lang=it-IT}"));
}

#[test]
fn scoped_print_artifacts_include_only_captured_documents_or_selection() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "Arrival", 0).unwrap();
    let second = app.create_scene(chapter, "Departure", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "Only the arrival is selected.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(
        second,
        Some(&second_hash),
        "The departure remains elsewhere.",
    )
    .unwrap();

    let scope = std::collections::BTreeSet::from([first.to_string()]);
    let current_document = app
        .compile_artifact_for_source_ids(
            story_document::CompileFormat::Markdown,
            false,
            story_document::BookDesign::default().profile(),
            &scope,
        )
        .unwrap();
    let current_document = String::from_utf8(current_document.bytes).unwrap();
    assert!(current_document.contains("Only the arrival is selected."));
    assert!(!current_document.contains("The departure remains elsewhere."));

    let continuous_scope =
        std::collections::BTreeSet::from([first.to_string(), second.to_string()]);
    let continuous = app
        .compile_artifact_for_source_ids(
            story_document::CompileFormat::Markdown,
            false,
            story_document::BookDesign::default().profile(),
            &continuous_scope,
        )
        .unwrap();
    let continuous = String::from_utf8(continuous.bytes).unwrap();
    assert!(continuous.contains("Only the arrival is selected."));
    assert!(continuous.contains("The departure remains elsewhere."));

    let selection = app
        .compile_artifact_from_selection(
            story_document::CompileFormat::Markdown,
            &first.to_string(),
            "Arrival",
            "A captured selection.",
            story_document::BookDesign::default().profile(),
        )
        .unwrap();
    let selection = String::from_utf8(selection.bytes).unwrap();
    assert!(selection.contains("A captured selection."));
    assert!(!selection.contains("Only the arrival is selected."));
    assert!(!selection.contains("The departure remains elsewhere."));
    assert_eq!(
        app.load_scene_text(first).unwrap().0,
        "Only the arrival is selected."
    );
}

#[test]
fn custom_scene_metadata_stays_private_when_manuscript_is_compiled() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let field = story_core::FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: field,
        name: "Private author notes".into(),
        field_type: FieldType::LongText,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        scene,
        field,
        &FieldValue::Text("Do not reveal the surprise ending".into()),
    )
    .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The visitor entered quietly.")
        .unwrap();

    for format in [
        story_document::CompileFormat::Markdown,
        story_document::CompileFormat::PlainText,
    ] {
        let artifact = app.compile_artifact(format, false).unwrap();
        let output = String::from_utf8(artifact.bytes).unwrap();
        assert!(output.contains("The visitor entered quietly."));
        assert!(!output.contains("Private author notes"));
        assert!(!output.contains("Do not reveal the surprise ending"));
    }
}

#[test]
fn book_custom_metadata_resolves_compiler_variables_without_mutating_source() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Book Metadata");
    let mut app = WriterApp::create_project(&project, "A Novel").unwrap();
    let book = app.get_project().unwrap().id;
    let field = FieldId::new();
    app.define_custom_field_for_owners(
        &CustomFieldDefinition {
            id: field,
            name: "cover-artist".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[CustomFieldOwnerKind::Book],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Book(book),
        field,
        &FieldValue::Text("Alfred Artist".into()),
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Copyright", 0).unwrap();
    let scene = app.create_scene(chapter, "Title page", 0).unwrap();
    let source = "Cover art: <$cover-artist>";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let artifact = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let output = String::from_utf8(artifact.bytes).unwrap();
    assert!(output.contains("Cover art: Alfred Artist"), "{output}");
    assert!(!output.contains("<$cover-artist>"), "{output}");
    assert_eq!(app.load_scene_text(scene).unwrap().0, source);
    drop(app);
    let reopened = WriterApp::open_project(project).unwrap();
    let artifact = reopened
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        String::from_utf8(artifact.bytes)
            .unwrap()
            .contains("Cover art: Alfred Artist")
    );
}

#[test]
fn standard_book_publication_fields_are_idempotent_and_resolve_from_shared_metadata() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Book Publication Fields");
    let mut app = WriterApp::create_project(&project_path, "A Novel").unwrap();
    let book = app.get_project().unwrap().id;
    assert!(
        app.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)
            .unwrap()
            .is_empty()
    );

    let created = app.ensure_standard_book_publication_fields().unwrap();
    assert_eq!(
        created,
        [
            "sub-title",
            "publication-date",
            "publication-year",
            "publisher-imprint",
            "publisher-details",
            "isbn",
            "edition",
            "copyright-holder",
            "rights-statement",
            "disclaimer",
        ]
    );
    assert!(
        app.ensure_standard_book_publication_fields()
            .unwrap()
            .is_empty()
    );
    let fields = app
        .custom_field_values_for_owner(CustomFieldOwner::Book(book))
        .unwrap();
    assert_eq!(fields.len(), 10);
    let field_id = |name: &str| {
        fields
            .iter()
            .find(|(definition, _)| definition.name == name)
            .map(|(definition, _)| definition.id)
            .unwrap()
    };
    app.set_custom_field_for_owner(
        CustomFieldOwner::Book(book),
        field_id("sub-title"),
        &FieldValue::Text("The Long Journey".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Book(book),
        field_id("publication-year"),
        &FieldValue::Integer(2026),
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Front Matter", 0).unwrap();
    let scene = app.create_scene(chapter, "Title page", 0).unwrap();
    let source = "<$sub-title> · <$publication-year>";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("The Long Journey · 2026")
    );
    assert_eq!(app.load_scene_text(scene).unwrap().0, source);

    drop(app);
    let reopened = WriterApp::open_project(&project_path).unwrap();
    let persisted = reopened
        .custom_field_values_for_owner(CustomFieldOwner::Book(book))
        .unwrap();
    assert!(persisted.iter().any(|(definition, value)| {
        definition.name == "sub-title"
            && value == &Some(FieldValue::Text("The Long Journey".into()))
    }));
    assert!(persisted.iter().any(|(definition, value)| {
        definition.name == "publication-year" && value == &Some(FieldValue::Integer(2026))
    }));
}

#[test]
fn standard_character_gender_choices_use_shared_metadata_and_remain_optional() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Character Gender Metadata");
    let mut app = WriterApp::create_project(&project_path, "A Novel").unwrap();
    let first = app.create_character("Mara Vale").unwrap();
    let second = app.create_character("Eli Orin").unwrap();

    assert!(app.ensure_standard_character_gender_field().unwrap());
    assert!(!app.ensure_standard_character_gender_field().unwrap());
    let field = app
        .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)
        .unwrap()
        .into_iter()
        .find(|field| field.name == "Gender")
        .expect("standard optional Gender metadata is available to Characters");
    assert_eq!(field.field_type, FieldType::Enum);
    assert!(!field.required);
    assert_eq!(field.enum_values, vec!["Male", "Female", "Other"]);
    assert_eq!(field.default_value, None);
    for character in [first, second] {
        assert_eq!(
            app.custom_field_values_for_owner(CustomFieldOwner::Character(character))
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == field.id)
                .and_then(|(_, value)| value),
            None
        );
    }
    app.set_custom_field_for_owner(
        CustomFieldOwner::Character(first),
        field.id,
        &FieldValue::Enum("Female".into()),
    )
    .unwrap();
    let third = app.create_character("Noa").unwrap();
    assert_eq!(
        app.custom_field_values_for_owner(CustomFieldOwner::Character(third))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field.id)
            .and_then(|(_, value)| value),
        None
    );
    drop(app);

    let reopened = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(
        reopened
            .custom_field_values_for_owner(CustomFieldOwner::Character(first))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field.id)
            .and_then(|(_, value)| value),
        Some(FieldValue::Enum("Female".into()))
    );
}

#[test]
fn standard_character_dossier_fields_reuse_optional_typed_metadata() {
    let directory = tempfile::tempdir().unwrap();
    let project_path = directory.path().join("Character Dossier Fields");
    let mut app = WriterApp::create_project(&project_path, "A Novel").unwrap();
    let character = app.create_character("Mara Vale").unwrap();
    let created = app.ensure_standard_character_dossier_fields().unwrap();
    assert_eq!(created.len(), 11);
    assert!(
        app.ensure_standard_character_dossier_fields()
            .unwrap()
            .is_empty()
    );

    let expected = [
        ("Gender", FieldType::Enum),
        ("Age / age range", FieldType::Text),
        ("Pronunciation", FieldType::Text),
        ("Initials", FieldType::Text),
        ("Pronouns", FieldType::Text),
        ("Occupation / function", FieldType::LongText),
        ("Personality", FieldType::LongText),
        ("Birthplace / origin", FieldType::LongText),
        ("Family situation", FieldType::LongText),
        ("Education", FieldType::LongText),
        ("Formative experience", FieldType::LongText),
    ];
    let definitions = app
        .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)
        .unwrap();
    for (name, field_type) in expected {
        let field = definitions
            .iter()
            .find(|field| field.name == name)
            .expect("standard dossier field is available");
        assert_eq!(field.field_type, field_type);
        assert!(!field.required);
    }
    let pronouns = definitions
        .iter()
        .find(|field| field.name == "Pronouns")
        .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Character(character),
        pronouns.id,
        &FieldValue::Text("she/her".into()),
    )
    .unwrap();
    drop(app);
    let reopened = WriterApp::open_project(&project_path).unwrap();
    let persisted = reopened
        .custom_field_values_for_owner(CustomFieldOwner::Character(character))
        .unwrap();
    assert!(persisted.iter().any(|(field, value)| {
        field.name == "Pronouns" && value == &Some(FieldValue::Text("she/her".into()))
    }));
}

#[test]
fn standard_gender_choices_extend_legacy_schema_without_removing_existing_values() {
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(directory.path().join("Legacy Gender"), "A Novel").unwrap();
    let character = app.create_character("Mara Vale").unwrap();
    let legacy = CustomFieldDefinition {
        id: FieldId::new(),
        name: "Gender".into(),
        field_type: FieldType::Enum,
        required: false,
        default_value: Some(FieldValue::Enum("Unspecified".into())),
        enum_values: vec!["Unspecified".into(), "Woman".into(), "Man".into()],
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&legacy, &[CustomFieldOwnerKind::Character])
        .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Character(character),
        legacy.id,
        &FieldValue::Enum("Woman".into()),
    )
    .unwrap();

    assert!(app.ensure_standard_character_gender_field().unwrap());
    let updated = app
        .custom_field_definitions_for_owner(CustomFieldOwnerKind::Character)
        .unwrap()
        .into_iter()
        .find(|field| field.id == legacy.id)
        .unwrap();
    assert!(updated.enum_values.iter().any(|value| value == "Woman"));
    assert!(updated.enum_values.iter().any(|value| value == "Man"));
    assert!(!updated.required);
    assert_eq!(updated.default_value, None);
    for standard in ["Male", "Female", "Other"] {
        assert!(updated.enum_values.iter().any(|value| value == standard));
    }
    assert_eq!(
        app.custom_field_values_for_owner(CustomFieldOwner::Character(character))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == legacy.id)
            .and_then(|(_, value)| value),
        Some(FieldValue::Enum("Woman".into())),
        "ensuring the standard field must preserve existing author metadata"
    );
    let later_character = app.create_character("Eli Vale").unwrap();
    assert_eq!(
        app.custom_field_values_for_owner(CustomFieldOwner::Character(later_character))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == legacy.id)
            .and_then(|(_, value)| value),
        None,
        "legacy Unspecified must not seed a non-empty value on new characters"
    );
}

#[test]
fn standard_book_publication_fields_reject_name_conflicts_without_partial_changes() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Conflict"), "A Novel").unwrap();
    app.define_custom_field(&CustomFieldDefinition {
        id: FieldId::new(),
        name: "isbn".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    let error = app.ensure_standard_book_publication_fields().unwrap_err();
    assert!(error.to_string().contains("isbn"));
    assert!(
        app.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn archived_book_publication_field_is_not_silently_recreated() {
    let directory = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(directory.path().join("Archived Field"), "A Novel").unwrap();
    let field = FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: field,
        name: "isbn".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.archive_custom_field(field).unwrap();

    let error = app.ensure_standard_book_publication_fields().unwrap_err();
    assert!(error.to_string().contains("isbn"));
    assert!(
        app.custom_field_definitions_for_owner(CustomFieldOwnerKind::Book)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        app.list_archived_custom_field_definitions()
            .unwrap()
            .iter()
            .map(|definition| definition.name.as_str())
            .collect::<Vec<_>>(),
        ["isbn"]
    );
}

#[test]
fn generated_epub_text_is_scanned_after_xml_entity_decoding_with_language_context() {
    use std::io::Write;

    let mut buffer = std::io::Cursor::new(Vec::new());
    {
        let mut archive = zip::ZipWriter::new(&mut buffer);
        archive
            .start_file("EPUB/chapter.xhtml", zip::write::FileOptions::default())
            .unwrap();
        archive
                .write_all(
                    b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>A&#x200B;B</p><p>Oui&#x00A0;: bonjour</p></body></html>",
                )
                .unwrap();
        archive.finish().unwrap();
    }
    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Epub,
        media_type: story_document::CompileFormat::Epub.media_type(),
        bytes: buffer.into_inner(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };

    validate_generated_unicode(&mut artifact, Some("fr-FR")).unwrap();

    let zero_width = artifact
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "generated-u200b")
        .unwrap();
    assert_eq!(zero_width.category, "generated-text-unicode-hygiene");
    assert_eq!(
        zero_width.generated_file.as_deref(),
        Some("EPUB/chapter.xhtml")
    );
    assert!(zero_width.generated_line.is_some());
    assert_eq!(
        zero_width.severity,
        story_document::DiagnosticSeverity::Warning
    );
    assert!(
        !artifact
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "generated-u00a0"),
        "French non-breaking punctuation must remain language-aware"
    );
}

#[test]
fn generated_unicode_validation_does_not_claim_binary_formats_were_inspected() {
    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Mobi,
        media_type: story_document::CompileFormat::Mobi.media_type(),
        bytes: b"binary publication payload".to_vec(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };

    validate_generated_unicode_with_extractors(
        &mut artifact,
        Some("en-GB"),
        std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
        std::ffi::OsStr::new("wide-missing-ebook-convert-test-utility"),
    )
    .unwrap();

    let status = artifact.diagnostics.first().unwrap();
    assert_eq!(status.code, "generated-text-validation-unavailable");
    assert_eq!(
        status.severity,
        story_document::DiagnosticSeverity::Information
    );
    assert!(status.message.contains("MOBI text was not inspected"));
    assert!(status.message.contains("ebook-convert"));
}

#[test]
fn generated_rtf_text_is_scanned_with_the_shared_unicode_policy() {
    let bytes = br#"{\rtf1\ansi\ansicpg1252 Before\u8203?After}"#;
    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Rtf,
        media_type: story_document::CompileFormat::Rtf.media_type(),
        bytes: bytes.to_vec(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };

    validate_generated_unicode(&mut artifact, Some("en-GB")).unwrap();

    let finding = artifact
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "generated-u200b")
        .expect("RTF output is decoded before applying the shared Unicode scanner");
    assert_eq!(finding.generated_file.as_deref(), Some("generated.rtf"));
    assert!(finding.generated_line.is_some());
    assert_eq!(artifact.bytes, bytes);
}

#[cfg(unix)]
#[test]
fn generated_kindle_text_uses_only_the_supplied_local_converter_and_private_staging() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let converter = directory.path().join("ebook-convert");
    std::fs::write(
        &converter,
        "#!/bin/sh\ntest -f \"$1\" || exit 2\nprintf 'A\\342\\200\\213B' > \"$2\"\n",
    )
    .unwrap();
    let mut permissions = std::fs::metadata(&converter).unwrap().permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&converter, permissions).unwrap();

    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Mobi,
        media_type: story_document::CompileFormat::Mobi.media_type(),
        bytes: b"synthetic MOBI bytes".to_vec(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };
    validate_generated_unicode_with_extractors(
        &mut artifact,
        Some("en-GB"),
        std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
        converter.as_os_str(),
    )
    .unwrap();

    let finding = artifact
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "generated-u200b")
        .expect("extracted Kindle text uses the shared Unicode scanner");
    assert_eq!(finding.generated_file.as_deref(), Some("generated.mobi"));
}

#[cfg(unix)]
#[test]
fn failed_kindle_inspection_is_reported_without_discarding_the_publication() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let converter = directory.path().join("ebook-convert");
    std::fs::write(&converter, "#!/bin/sh\nexit 3\n").unwrap();
    let mut permissions = std::fs::metadata(&converter).unwrap().permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&converter, permissions).unwrap();

    let original_bytes = b"generated Kindle publication".to_vec();
    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Azw3,
        media_type: story_document::CompileFormat::Azw3.media_type(),
        bytes: original_bytes.clone(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };
    validate_generated_unicode_with_extractors(
        &mut artifact,
        Some("en-GB"),
        std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
        converter.as_os_str(),
    )
    .unwrap();

    let status = artifact.diagnostics.first().unwrap();
    assert_eq!(status.code, "generated-text-validation-unavailable");
    assert!(status.message.contains("ebook-convert"));
    assert!(status.message.contains("could not read the artifact"));
    assert_eq!(artifact.bytes, original_bytes);
}

#[test]
fn generated_kindle_text_round_trips_through_local_calibre_when_available() {
    use std::process::{Command, Stdio};

    if Command::new("pandoc").arg("--version").output().is_err()
        || Command::new("ebook-convert")
            .arg("--version")
            .output()
            .is_err()
    {
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(
        scene,
        Some(&expected_hash),
        "The tiny lighthouse manuscript is ready.",
    )
    .unwrap();
    let epub = app
        .compile_artifact(story_document::CompileFormat::Epub, false)
        .unwrap();
    let source = directory.path().join("source.epub");
    let config = directory.path().join("calibre-config");
    std::fs::create_dir(&config).unwrap();
    std::fs::write(&source, epub.bytes).unwrap();
    for (format, extension) in [
        (story_document::CompileFormat::Azw3, "azw3"),
        (story_document::CompileFormat::Mobi, "mobi"),
    ] {
        let output_path = directory.path().join(format!("converted.{extension}"));
        let conversion = Command::new("ebook-convert")
            .arg(&source)
            .arg(&output_path)
            .env("CALIBRE_CONFIG_DIRECTORY", &config)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("start local Calibre conversion");
        assert!(
            conversion.success(),
            "local Calibre EPUB-to-{} conversion failed",
            extension.to_ascii_uppercase()
        );

        let bytes = std::fs::read(output_path).unwrap();
        let payloads = generated_text_payloads_with_extractors(
            format,
            &bytes,
            std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
            std::ffi::OsStr::new("ebook-convert"),
        )
        .unwrap();
        assert_eq!(payloads.len(), 1);
        assert!(payloads[0].1.contains("The tiny lighthouse manuscript"));
    }
}

#[test]
fn generated_rtf_compilation_scans_the_actual_rendered_artifact() {
    if std::process::Command::new("pandoc")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&expected_hash), "A\u{200b}B")
        .unwrap();

    let artifact = app
        .compile_artifact(story_document::CompileFormat::Rtf, false)
        .unwrap();
    assert!(artifact.bytes.starts_with(b"{\\rtf"));
    assert!(artifact.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "generated-u200b"
            && diagnostic.generated_file.as_deref() == Some("generated.rtf")
    }));
}

#[test]
fn generated_docx_and_odt_scan_rendered_xml_without_mutating_prose() {
    if std::process::Command::new("pandoc")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, expected_hash) = app.load_scene_text(scene).unwrap();
    let source = "Before\u{200b}After";
    app.save_scene_text(scene, Some(&expected_hash), source)
        .unwrap();

    for (format, generated_file) in [
        (story_document::CompileFormat::Docx, "word/document.xml"),
        (story_document::CompileFormat::Odt, "content.xml"),
    ] {
        let artifact = app.compile_artifact(format, false).unwrap();
        assert!(
            artifact.diagnostics.iter().any(|diagnostic| {
                diagnostic.code == "generated-u200b"
                    && diagnostic.generated_file.as_deref() == Some(generated_file)
                    && diagnostic.generated_line.is_some()
            }),
            "{format:?} output did not expose the U+200B finding"
        );
        assert_eq!(app.load_scene_text(scene).unwrap().0, source);
    }
}

#[cfg(unix)]
#[test]
fn generated_pdf_text_is_validated_with_the_optional_local_extractor() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let extractor = directory.path().join("pdftotext");
    std::fs::write(
        &extractor,
        "#!/bin/sh\ncat >/dev/null\nprintf 'A\\342\\200\\213B'\n",
    )
    .unwrap();
    let mut permissions = std::fs::metadata(&extractor).unwrap().permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&extractor, permissions).unwrap();

    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Pdf,
        media_type: story_document::CompileFormat::Pdf.media_type(),
        bytes: b"%PDF synthetic input".to_vec(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };
    validate_generated_unicode_with_pdf_extractor(
        &mut artifact,
        Some("en-GB"),
        extractor.as_os_str(),
    )
    .unwrap();

    let finding = artifact
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "generated-u200b")
        .expect("extracted PDF text is checked by the shared Unicode scanner");
    assert_eq!(finding.generated_file.as_deref(), Some("generated.pdf"));
    assert!(finding.generated_line.is_some());
}

#[test]
fn generated_pdf_text_reports_an_unavailable_optional_extractor() {
    let mut artifact = story_document::CompileArtifact {
        format: story_document::CompileFormat::Pdf,
        media_type: story_document::CompileFormat::Pdf.media_type(),
        bytes: b"%PDF synthetic input".to_vec(),
        source_map: Vec::new(),
        auxiliary_files: Vec::new(),
        diagnostics: Vec::new(),
    };
    validate_generated_unicode_with_pdf_extractor(
        &mut artifact,
        Some("en-GB"),
        std::ffi::OsStr::new("wide-missing-pdftotext-test-utility"),
    )
    .unwrap();

    let status = artifact.diagnostics.first().unwrap();
    assert_eq!(status.code, "generated-text-validation-unavailable");
    assert!(status.message.contains("pdftotext utility is unavailable"));
}

#[test]
fn rendered_html_artifact_receives_generated_text_hygiene_diagnostics() {
    if std::process::Command::new("pandoc")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&expected_hash), "A\u{200b}B")
        .unwrap();

    for format in [
        story_document::CompileFormat::Html,
        story_document::CompileFormat::Epub,
        story_document::CompileFormat::Docx,
        story_document::CompileFormat::Odt,
    ] {
        let artifact = app.compile_artifact(format, false).unwrap();
        assert!(
            artifact
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "generated-u200b"
                    && diagnostic.category == "generated-text-unicode-hygiene"),
            "post-render {} scan should report the unexpected generated zero-width character",
            format.extension()
        );
    }
    if std::process::Command::new("lualatex")
        .arg("--version")
        .output()
        .is_ok()
        && std::process::Command::new("pdftotext")
            .arg("-v")
            .output()
            .is_ok()
    {
        let pdf = app
            .compile_artifact(story_document::CompileFormat::Pdf, false)
            .unwrap();
        assert!(
            !pdf.diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == "generated-text-validation-unavailable" }),
            "PDF output should be inspected when the local extractor is available"
        );
    }
    assert_eq!(app.load_scene_text(scene).unwrap().0, "A\u{200b}B");
}

#[test]
fn excluded_scenes_remain_editable_but_are_absent_from_default_compile() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let included = app.create_scene(chapter, "Included", 0).unwrap();
    let excluded = app.create_scene(chapter, "Set Aside", 1).unwrap();
    for (scene, text) in [
        (included, "This stays in the book."),
        (excluded, "This draft is set aside."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }

    app.set_scene_included(excluded, false).unwrap();
    assert!(!app.scene_is_included(excluded).unwrap());
    assert_eq!(
        app.load_scene_text(excluded).unwrap().0,
        "This draft is set aside."
    );
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8(compiled.bytes).unwrap();
    assert!(compiled.contains("This stays in the book."));
    assert!(!compiled.contains("This draft is set aside."));

    app.set_scene_included(excluded, true).unwrap();
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("This draft is set aside.")
    );
}

#[test]
fn excluded_chapter_prose_is_retained_but_omitted_from_default_compile() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter One",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "Private introduction remains editable.")
        .unwrap();

    app.set_content_unit_included(body, false).unwrap();
    assert!(!app.get_content_unit(body).unwrap().included);
    assert_eq!(
        app.load_content_unit_text(body).unwrap().0,
        "Private introduction remains editable."
    );
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        !String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("Private introduction remains editable.")
    );

    let assembly = app.create_assembly("Selected draft excerpt").unwrap();
    app.add_assembly_content_unit(assembly, body, 0).unwrap();
    assert!(
        app.compile_assembly_markdown(assembly)
            .unwrap()
            .contains("Private introduction remains editable.")
    );

    app.set_content_unit_included(body, true).unwrap();
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("Private introduction remains editable.")
    );
}

#[test]
fn unplaced_scene_is_persistent_but_omitted_until_explicitly_placed() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let scene = app.create_unplaced_scene("Unplaced idea").unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Drafted before choosing a chapter.")
        .unwrap();
    assert_eq!(app.get_scene(scene).unwrap().chapter_id, None);

    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        !String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("Drafted before choosing a chapter.")
    );

    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    app.move_scene(scene, chapter, 0).unwrap();
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("Drafted before choosing a chapter.")
    );
    drop(app);

    let reopened = WriterApp::open_project(project).unwrap();
    let record = reopened.get_scene(scene).unwrap();
    assert_eq!(record.scene.title, "Unplaced idea");
    assert_eq!(record.chapter_id, Some(chapter));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Drafted before choosing a chapter."
    );
}

#[test]
fn failed_one_off_renderer_attempt_is_recorded_without_an_artifact() {
    let dir = tempfile::tempdir().unwrap();
    let app = WriterApp::create_project(dir.path().join("Novel"), "A Novel").unwrap();
    let result = app.render_artifact_recording_failure(
        "One-off Compile",
        story_document::CompileFormat::Epub,
        || Err(AppError::Domain("synthetic renderer failure".into())),
    );
    assert!(
        matches!(result, Err(AppError::Domain(message)) if message == "synthetic renderer failure")
    );

    let runs = app.list_compile_results().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].configuration, "One-off Compile");
    assert_eq!(runs[0].format.as_deref(), Some("EPUB"));
    assert!(!runs[0].succeeded);
    assert!(runs[0].outputs.is_empty());
    assert!(uuid::Uuid::parse_str(&runs[0].run_id).is_ok());
    assert_eq!(
        runs[0].error.as_deref(),
        Some("invalid domain input: synthetic renderer failure")
    );
    assert!(runs[0].source_fingerprint.is_some());
}

#[test]
fn named_compile_configuration_tracks_only_managed_outputs_and_preserves_sources() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Compile project");
    let mut app = WriterApp::create_project(&project, "Compile project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "First scene", 0).unwrap();
    let (_, source_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&source_hash),
        "Canonical prose remains here. TODO",
    )
    .unwrap();
    let (_, expected_hash) = app.load_scene_text(scene).unwrap();
    let recipe = story_document::EditionRecipe {
        version: 1,
        name: "Plain Manuscript".into(),
        format: story_document::CompileFormat::Markdown,
        assembly_id: None,
        output: "exports/compile/plain/manuscript.md".into(),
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
    app.create_compile_configuration("plain", &recipe).unwrap();
    assert!(app.create_compile_configuration("plain", &recipe).is_err());
    assert_eq!(app.list_compile_configurations().unwrap(), vec!["plain"]);

    let output = project.join(&recipe.output);
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    fs::write(output.parent().unwrap().join("author-note.txt"), "keep me").unwrap();
    fs::write(&output, "unmanaged content").unwrap();
    assert!(app.compile_configuration("plain", false).is_err());
    assert_eq!(fs::read_to_string(&output).unwrap(), "unmanaged content");
    let failed = app.list_compile_results().unwrap();
    assert_eq!(failed.len(), 1);
    assert!(!failed[0].succeeded);
    assert_eq!(failed[0].format.as_deref(), Some("MD"));
    assert!(
        failed[0]
            .error
            .as_deref()
            .is_some_and(|message| message.contains("not managed"))
    );

    fs::remove_file(&output).unwrap();
    let result = app.compile_configuration("plain", false).unwrap();
    assert_eq!(result.configuration, "plain");
    assert!(result.outputs.contains(&recipe.output));
    assert!(output.exists());
    assert!(Path::new(&format!("{}.source-map.json", output.display())).exists());
    assert!(app.compile_configuration("plain", false).is_ok());
    assert!(app.list_compile_results().unwrap().iter().any(|record| {
        record.succeeded
            && record.outputs.contains(&recipe.output)
            && record.version == 6
            && record.format.as_deref() == Some("MD")
            && record.diagnostics.iter().any(|item| {
                item.code == "PUB004"
                    && item.source_entity_id.as_deref() == Some(&scene.to_string())
            })
    }));
    assert!(
        app.list_compile_results()
            .unwrap()
            .iter()
            .all(|record| !record.stale)
    );
    let (compiled_text, compiled_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&compiled_hash), "Changed after compile.")
        .unwrap();
    assert!(
        app.list_compile_results()
            .unwrap()
            .iter()
            .all(|record| record.stale)
    );
    let (_, changed_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&changed_hash), &compiled_text)
        .unwrap();
    assert!(
        app.list_compile_results()
            .unwrap()
            .iter()
            .all(|record| !record.stale)
    );

    fs::write(&output, "author edited generated output").unwrap();
    assert!(app.clean_compile_configuration("plain").is_err());
    assert_eq!(
        fs::read_to_string(&output).unwrap(),
        "author edited generated output"
    );
    assert!(app.compile_configuration("plain", false).is_err());
    app.compile_configuration("plain", true).unwrap();

    let cleaned = app.clean_compile_configuration("plain").unwrap();
    assert!(cleaned.contains(&recipe.output));
    assert!(!output.exists());
    assert!(output.parent().unwrap().join("author-note.txt").exists());
    let (source, actual_hash) = app.load_scene_text(scene).unwrap();
    assert_eq!(source, "Canonical prose remains here. TODO");
    assert_eq!(actual_hash, expected_hash);
}

#[test]
fn compile_configuration_applies_presentation_rules_without_mutating_manuscript() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let section = app.create_section("Internal container", 0).unwrap();
    let first_chapter = app.create_chapter(Some(section), "...", 0).unwrap();
    let second_chapter = app.create_chapter(Some(section), "...", 1).unwrap();
    let first_scene = app.create_scene(first_chapter, "Event 1", 0).unwrap();
    let second_scene = app.create_scene(first_chapter, "Event 2", 1).unwrap();
    let third_scene = app.create_scene(second_chapter, "Event 3", 0).unwrap();
    for (scene, text) in [
        (first_scene, "The first paragraph."),
        (second_scene, "The second paragraph."),
        (third_scene, "The final paragraph."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let source_before = app.load_scene_text(first_scene).unwrap();
    let presentation = story_document::CompilePresentation {
        include_section_titles: false,
        include_scene_titles: false,
        chapter_title_template: Some("Chapter {number}".into()),
        scene_separator: Some("* * *".into()),
        ..story_document::CompilePresentation::default()
    };
    let recipe = story_document::EditionRecipe {
        version: 1,
        name: "Retail E-book".into(),
        format: story_document::CompileFormat::Markdown,
        assembly_id: None,
        output: "exports/compile/retail/manuscript.md".into(),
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
        presentation,
    };
    app.create_compile_configuration("retail", &recipe).unwrap();
    app.compile_configuration("retail", false).unwrap();
    let output = fs::read_to_string(project.join(&recipe.output)).unwrap();
    assert!(!output.contains("Internal container"));
    assert!(!output.contains("Event 1"));
    assert!(!output.contains("..."));
    assert!(
        output.contains("## Chapter 1\n\nThe first paragraph.\n\n* * *\n\nThe second paragraph.")
    );
    assert!(output.contains("## Chapter 2\n\nThe final paragraph."));
    assert!(!output.contains("Chapter 3"));
    assert_eq!(app.load_scene_text(first_scene).unwrap(), source_before);
}

#[test]
fn publication_profile_inclusion_overrides_are_independent_of_manuscript_state() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let included_by_profile = app.create_scene(chapter, "Profile-only", 0).unwrap();
    let excluded_by_profile = app.create_scene(chapter, "Manuscript-only", 1).unwrap();
    for (scene, text) in [
        (
            included_by_profile,
            "This appears only in the alternate edition.",
        ),
        (
            excluded_by_profile,
            "This appears only in the canonical manuscript.",
        ),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    app.set_scene_included(included_by_profile, false).unwrap();
    let mut presentation = story_document::CompilePresentation::default();
    presentation
        .item_inclusion_overrides
        .insert(format!("group:{chapter}"), false);
    presentation
        .item_inclusion_overrides
        .insert(format!("unit:{included_by_profile}"), true);
    let recipe = story_document::EditionRecipe {
        version: 1,
        name: "Alternate edition".into(),
        format: story_document::CompileFormat::Markdown,
        assembly_id: None,
        output: "exports/alternate.md".into(),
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
        presentation,
    };

    let artifact = app.compile_artifact_for_edition(&recipe).unwrap();
    let output = String::from_utf8(artifact.bytes).unwrap();
    assert!(output.contains("alternate edition"));
    assert!(!output.contains("canonical manuscript"));
    assert!(!app.store.scene_is_included(included_by_profile).unwrap());
    assert!(app.store.scene_is_included(excluded_by_profile).unwrap());
}

#[test]
fn compile_diagnostics_include_revision_mapped_proofreading_and_werror_blocks_output() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, original_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&original_hash), "Mara said said.")
        .unwrap();

    let diagnostics = app.compile_diagnostics().unwrap();
    let repeated = diagnostics
        .iter()
        .find(|item| item.code == "repeated-word")
        .unwrap();
    assert_eq!(repeated.category, "mechanical-proofreading");
    assert_eq!(
        repeated.source_entity_id.as_deref(),
        Some(scene.to_string().as_str())
    );
    let range = repeated.source_range.as_ref().unwrap();
    assert_eq!("Mara said said.".get(range.start..range.end), Some("said"));
    assert_eq!(
        repeated.severity,
        story_document::DiagnosticSeverity::Warning
    );

    app.create_builtin_compile_configuration("strict", "plain")
        .unwrap();
    let config_path = project.join(".writers-ide/compile-configurations/strict.toml");
    let mut recipe =
        story_document::EditionRecipe::from_toml(&std::fs::read_to_string(&config_path).unwrap())
            .unwrap();
    recipe.diagnostics.warnings_as_errors = true;
    std::fs::write(&config_path, recipe.to_toml().unwrap()).unwrap();
    let failed = app.compile_configuration("strict", false).unwrap();
    assert_eq!(failed.status, "failed");
    assert!(failed.outputs.is_empty());
    let repeated = failed
        .diagnostics
        .iter()
        .find(|item| item.code == "repeated-word")
        .unwrap();
    assert_eq!(
        repeated.severity,
        story_document::DiagnosticSeverity::Warning
    );
    assert_eq!(
        repeated.effective_level,
        Some(story_document::DiagnosticLevel::Error)
    );
    assert!(
        !project
            .join("exports/compile/strict/manuscript.txt")
            .exists()
    );

    app.create_builtin_compile_configuration("quiet", "plain")
        .unwrap();
    let config_path = project.join(".writers-ide/compile-configurations/quiet.toml");
    let mut recipe =
        story_document::EditionRecipe::from_toml(&std::fs::read_to_string(&config_path).unwrap())
            .unwrap();
    recipe.diagnostics.preset = story_document::DiagnosticPreset::Quiet;
    std::fs::write(config_path, recipe.to_toml().unwrap()).unwrap();
    let quiet = app.compile_configuration("quiet", false).unwrap();
    assert_eq!(quiet.status, "success");
    assert!(quiet.diagnostics.is_empty());
}

#[test]
fn compile_diagnostics_warn_when_a_story_cross_reference_target_is_excluded() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let source = app.create_scene(chapter, "Source", 0).unwrap();
    let target = app.create_scene(chapter, "Destination", 1).unwrap();
    app.create_story_link(&story_core::StoryLink {
        id: story_core::LinkId::new(),
        source: story_core::EntityRef::Scene(source),
        source_anchor: None,
        target: story_core::EntityRef::Scene(target),
        target_anchor: None,
        kind: story_core::LinkKind::Navigates,
        label: "Return to the first signal".into(),
    })
    .unwrap();
    app.set_scene_included(target, false).unwrap();

    let diagnostics = app.compile_diagnostics().unwrap();
    let diagnostic = diagnostics
        .iter()
        .find(|item| item.code == "xref-target-excluded")
        .expect("Compile Diagnostics should identify a cross-reference omitted by inclusion");
    assert_eq!(
        diagnostic.source_entity_id.as_deref(),
        Some(source.to_string().as_str())
    );
    assert!(diagnostic.message.contains("Return to the first signal"));
    assert!(
        diagnostic
            .remediation_hint
            .as_deref()
            .unwrap()
            .contains("Include")
    );
}

#[test]
fn compile_diagnostics_identify_index_marks_omitted_with_an_excluded_scene() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Map Room", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Maps fill the table.")
        .unwrap();
    app.create_semantic_index_entry(scene, 0, 4, "Maps", "", "", "Maps", None, None, None, None)
        .unwrap();
    let ir = story_pipeline::compile_ir(&app.processing_input().unwrap());
    assert_eq!(ir.index_entries[0].start_byte, 0);
    app.set_scene_included(scene, false).unwrap();

    let diagnostics = app.compile_diagnostics().unwrap();
    let warning = diagnostics
        .iter()
        .find(|item| item.code == "index-entry-source-unavailable")
        .expect("the omitted mark must be reported before the generated index drops it");
    assert!(warning.message.contains("Maps"));
    assert!(warning.message.contains("not in this publication"));
    assert_eq!(
        warning.source_entity_id.as_deref(),
        Some(scene.to_string().as_str())
    );
    assert!(
        warning
            .remediation_hint
            .as_deref()
            .unwrap()
            .contains("Include")
    );
}

#[test]
fn compile_diagnostics_report_stale_index_anchors_without_publishing_them() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Map Room", 0).unwrap();
    let (_, initial_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&initial_hash), "The old passage is here.")
        .unwrap();
    app.create_semantic_index_entry(
        scene,
        4,
        7,
        "old",
        "The ",
        " passage is",
        "Old clue",
        None,
        None,
        None,
        None,
    )
    .unwrap();
    let (_, marked_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&marked_hash),
        "The replacement passage is here.",
    )
    .unwrap();

    let marks = app.list_semantic_index_entries().unwrap();
    assert_eq!(marks.len(), 1);
    assert_ne!(marks[0].anchor_state, "current");
    let ir = story_pipeline::compile_ir(&app.processing_input().unwrap());
    assert_eq!(
        ir.index_entries.len(),
        1,
        "retain the stale mark for diagnostics"
    );
    assert!(ir.index_entries[0].stale);
    let diagnostic = app
        .compile_diagnostics()
        .unwrap()
        .into_iter()
        .find(|item| item.code == "index-entry-anchor-stale")
        .expect("Compile Diagnostics should disclose an invalidated passage mark");
    assert!(diagnostic.message.contains("Old clue"));
    assert_eq!(
        diagnostic.source_entity_id.as_deref(),
        Some(scene.to_string().as_str())
    );

    let compiled = String::from_utf8(
        app.compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    assert!(compiled.contains("The replacement passage is here."));
    assert!(!compiled.contains("# Index"), "{compiled}");
    assert!(!compiled.contains("Old clue"), "{compiled}");
}

#[test]
fn compile_time_grammar_is_opt_in_language_aware_and_source_mapped() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let source = "They is ready.";
    app.save_scene_text(scene, Some(&hash), source).unwrap();

    assert!(
        app.compile_diagnostics()
            .unwrap()
            .iter()
            .all(|item| item.category != "grammar")
    );

    let mut config = app.proofreading_config().unwrap();
    config.grammar.compile_enabled = true;
    app.save_proofreading_config(&config).unwrap();
    let diagnostics = app.compile_diagnostics().unwrap();
    let grammar = diagnostics
        .iter()
        .find(|item| item.category == "grammar")
        .expect("enabled compile grammar pass reports the sentence error");
    assert_eq!(
        grammar.source_entity_id.as_deref(),
        Some(scene.to_string().as_str())
    );
    let range = grammar.source_range.as_ref().unwrap();
    assert!(source.is_char_boundary(range.start));
    assert!(source.is_char_boundary(range.end));
    assert_eq!(source.get(range.start..range.end).unwrap(), "is");

    app.set_project_language("fr-FR").unwrap();
    let diagnostics = app.compile_diagnostics().unwrap();
    assert!(diagnostics.iter().any(|item| {
        item.code == "grammar-language-unsupported"
            && item.message.contains("fr-FR")
            && item.message.contains("spelling checks remain available")
    }));
}

#[test]
fn finding_suppressions_are_audited_expiring_and_revalidated_against_current_findings() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Suppressions");
    let mut app = WriterApp::create_project(&project, "Suppressions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "TODO: resolve this clue.")
        .unwrap();
    let finding = app
        .compile_diagnostics()
        .unwrap()
        .into_iter()
        .find(|diagnostic| diagnostic.code == "PUB004")
        .unwrap();
    let id = app
        .add_diagnostic_suppression(
            &finding,
            "finding",
            "Intentional placeholder during draft",
            None,
        )
        .unwrap();
    let current = app.compile_diagnostics().unwrap();
    let finding = current.iter().find(|item| item.code == "PUB004").unwrap();
    assert!(finding.suppressed);
    assert_eq!(finding.suppressed_by.as_deref(), Some(id.as_str()));
    let record = app.diagnostic_suppressions().unwrap().remove(0);
    assert_eq!(record.status, "active");
    assert_eq!(record.reason, "Intentional placeholder during draft");
    assert!(record.triggering_fingerprint.is_some());
    app.create_builtin_compile_configuration("strict", "plain")
        .unwrap();
    let config_path = project.join(".writers-ide/compile-configurations/strict.toml");
    let mut recipe =
        story_document::EditionRecipe::from_toml(&fs::read_to_string(&config_path).unwrap())
            .unwrap();
    recipe.diagnostics.warnings_as_errors = true;
    fs::write(&config_path, recipe.to_toml().unwrap()).unwrap();
    let build = app.compile_configuration("strict", false).unwrap();
    assert_eq!(build.status, "success");
    let logged_finding = build
        .diagnostics
        .iter()
        .find(|item| item.code == "PUB004")
        .unwrap();
    assert!(logged_finding.suppressed);
    assert_eq!(
        logged_finding.effective_level,
        Some(story_document::DiagnosticLevel::Error)
    );

    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The clue remains unresolved.")
        .unwrap();
    assert!(
        app.compile_diagnostics()
            .unwrap()
            .iter()
            .all(|item| item.code != "PUB004")
    );
    assert_eq!(app.diagnostic_suppressions().unwrap()[0].status, "stale");

    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "TODO: resolve this clue.")
        .unwrap();
    let restored = app
        .compile_diagnostics()
        .unwrap()
        .into_iter()
        .find(|item| item.code == "PUB004")
        .unwrap();
    assert!(restored.suppressed);
    assert_eq!(app.diagnostic_suppressions().unwrap()[0].status, "active");
    drop(app);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.diagnostic_suppressions().unwrap()[0].id, id);
}

#[test]
fn compile_preflight_reports_navigable_unicode_findings_with_document_language() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let english = app.create_scene(chapter, "English", 0).unwrap();
    let (_, hash) = app.load_scene_text(english).unwrap();
    app.save_scene_text(english, Some(&hash), "A\u{00A0}word with\u{200B}spacing.")
        .unwrap();
    let french = app.create_scene(chapter, "French", 1).unwrap();
    app.set_scene_language(french, Some("fr-FR")).unwrap();
    let (_, hash) = app.load_scene_text(french).unwrap();
    app.save_scene_text(
        french,
        Some(&hash),
        "«\u{00A0}bonjour\u{202F}; texte\u{202F}! »",
    )
    .unwrap();
    let excluded = app.create_scene(chapter, "Excluded", 2).unwrap();
    let (_, hash) = app.load_scene_text(excluded).unwrap();
    app.save_scene_text(excluded, Some(&hash), "Private\u{00A0}material.")
        .unwrap();
    app.set_scene_included(excluded, false).unwrap();

    let diagnostics = app.compile_diagnostics().unwrap();
    let unicode = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.category == "unicode-hygiene")
        .collect::<Vec<_>>();
    assert_eq!(unicode.len(), 2);
    let nbsp = unicode
        .iter()
        .find(|diagnostic| diagnostic.code == "unicode-u00a0")
        .unwrap();
    assert_eq!(
        nbsp.source_entity_id.as_deref(),
        Some(english.to_string().as_str())
    );
    assert_eq!(nbsp.severity, story_document::DiagnosticSeverity::Warning);
    assert_eq!(
        nbsp.source_range,
        Some(story_document::SourceRange { start: 1, end: 3 })
    );
    assert!(unicode.iter().any(|diagnostic| {
        diagnostic.code == "unicode-u200b"
            && diagnostic.source_entity_id.as_deref() == Some(english.to_string().as_str())
    }));
    assert!(!unicode.iter().any(|diagnostic| {
        diagnostic.source_entity_id.as_deref() == Some(french.to_string().as_str())
    }));
    assert_eq!(
        app.load_scene_text(english).unwrap().0,
        "A\u{00A0}word with\u{200B}spacing."
    );
    assert_eq!(
        app.load_scene_text(french).unwrap().0,
        "«\u{00A0}bonjour\u{202F}; texte\u{202F}! »"
    );

    let recipe = story_document::EditionRecipe {
        version: 1,
        name: "Unicode Check".into(),
        format: story_document::CompileFormat::Markdown,
        assembly_id: None,
        output: "exports/compile/unicode/manuscript.md".into(),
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
    app.create_compile_configuration("unicode", &recipe)
        .unwrap();
    let build = app.compile_configuration("unicode", false).unwrap();
    assert_eq!(build.status, "success");
    assert!(build.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "unicode-u00a0"
            && diagnostic.effective_level == Some(story_document::DiagnosticLevel::Warning)
    }));
    let output = fs::read_to_string(directory.path().join("Novel").join(&recipe.output)).unwrap();
    assert!(output.contains('\u{00A0}'));
    assert!(!output.contains("Private"));

    let mut strict = recipe.clone();
    strict.name = "Strict Unicode Check".into();
    strict.output = "exports/compile/unicode-strict/manuscript.md".into();
    strict.diagnostics.warnings_as_errors = true;
    app.create_compile_configuration("unicode-strict", &strict)
        .unwrap();
    let blocked = app.compile_configuration("unicode-strict", false).unwrap();
    assert_eq!(blocked.status, "failed");
    assert!(blocked.outputs.is_empty());
    assert!(blocked.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "unicode-u00a0"
            && diagnostic.effective_level == Some(story_document::DiagnosticLevel::Error)
    }));
    assert!(!directory.path().join("Novel").join(&strict.output).exists());
}

#[test]
fn compile_diagnostics_add_thresholded_plot_gaps_and_gate_timeline_checks_by_preference() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let middle = app.create_scene(chapter, "Middle", 1).unwrap();
    let last = app.create_scene(chapter, "Last", 2).unwrap();
    let character = app.create_character("Mara").unwrap();
    app.link_character(first, character, ParticipationRole::Major)
        .unwrap();
    app.link_character(last, character, ParticipationRole::Major)
        .unwrap();
    app.update_scene_story_interval(
        first,
        StoryInterval::closed(StoryTime::exact(0), StoryTime::exact(100)),
    )
    .unwrap();
    app.update_scene_story_interval(
        last,
        StoryInterval::closed(StoryTime::exact(50), StoryTime::exact(75)),
    )
    .unwrap();
    let plotline = app.create_plotline("The Compass").unwrap();
    for scene in [first, last] {
        app.set_scene_plotlines(
            scene,
            &[ScenePlotline {
                plotline_id: plotline,
                role: "advances".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::Overlap,
        )
        .unwrap();
    }
    assert_eq!(app.get_scene(middle).unwrap().scene.title, "Middle");

    let policy = story_document::DiagnosticPolicy {
        minimum_plotline_gap_scenes: Some(1),
        ..story_document::DiagnosticPolicy::default()
    };
    let disabled = app.compile_diagnostics_with_policy(&policy).unwrap();
    assert!(disabled.iter().any(|finding| finding.code == "PLOT001"));
    assert!(!disabled.iter().any(|finding| finding.code == "CHR001"));

    app.set_chronology_preferences(ChronologyPreferences {
        enabled: true,
        ..ChronologyPreferences::default()
    })
    .unwrap();
    let bridge = app.create_location("Bridge").unwrap();
    let vault = app.create_location("Vault").unwrap();
    for (scene_id, location) in [(first, bridge), (last, vault)] {
        let mut scene = app.get_scene(scene_id).unwrap().scene;
        scene.start_location = Some(location);
        app.update_scene_metadata(&scene).unwrap();
    }
    app.add_location_incompatibility_rule(&LocationIncompatibilityRule {
        id: ContinuityRuleId::new(),
        first_location: bridge,
        second_location: vault,
        description: "Mara cannot be in both places".into(),
        enabled: true,
    })
    .unwrap();
    let predecessor = EventId::new();
    let successor = EventId::new();
    app.add_story_event(&StoryEvent {
        id: predecessor,
        title: "Arrival".into(),
        description: String::new(),
        start: StoryTime::exact(80),
        end: StoryTime::exact(90),
        source_time_text: "later".into(),
    })
    .unwrap();
    app.add_story_event(&StoryEvent {
        id: successor,
        title: "Departure".into(),
        description: String::new(),
        start: StoryTime::exact(10),
        end: StoryTime::exact(20),
        source_time_text: "earlier".into(),
    })
    .unwrap();
    app.link_event(first, predecessor, "depicts").unwrap();
    app.link_event(last, successor, "depicts").unwrap();
    app.add_event_dependency(&StoryEventDependency {
        predecessor,
        successor,
        kind: "precedes".into(),
        notes: "Arrival must precede departure".into(),
    })
    .unwrap();
    let enabled = app.compile_diagnostics_with_policy(&policy).unwrap();
    let overlap = enabled
        .iter()
        .find(|finding| finding.code == "CHR001")
        .unwrap();
    assert_eq!(
        overlap.source_entity_id.as_deref(),
        Some(first.to_string().as_str())
    );
    assert_eq!(
        overlap.severity,
        story_document::DiagnosticSeverity::Warning
    );
    assert!(enabled.iter().any(|finding| finding.code == "PLOT001"));
    assert!(enabled.iter().any(|finding| finding.code == "LOC001"));
    assert!(enabled.iter().any(|finding| finding.code == "EVT001"));
    let extended = app
        .compile_diagnostics_with_policy(&story_document::DiagnosticPolicy {
            preset: story_document::DiagnosticPreset::Extended,
            ..story_document::DiagnosticPolicy::default()
        })
        .unwrap();
    assert!(!extended.iter().any(|finding| finding.code == "PLOT001"));
    let pedantic = app
        .compile_diagnostics_with_policy(&story_document::DiagnosticPolicy {
            preset: story_document::DiagnosticPreset::Pedantic,
            ..story_document::DiagnosticPolicy::default()
        })
        .unwrap();
    assert!(pedantic.iter().any(|finding| finding.code == "PLOT001"));
}

#[test]
fn diagnostic_suppression_rejects_operational_errors_and_expires_without_hiding_a_finding() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Expiry"), "Expiry").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "TODO: review.")
        .unwrap();
    let finding = app
        .compile_diagnostics()
        .unwrap()
        .into_iter()
        .find(|diagnostic| diagnostic.code == "PUB004")
        .unwrap();
    let expiry = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
        + 5_000;
    app.add_diagnostic_suppression(&finding, "rule", "Temporary review", Some(expiry))
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5_010));
    let current = app
        .compile_diagnostics()
        .unwrap()
        .into_iter()
        .find(|item| item.code == "PUB004")
        .unwrap();
    assert!(!current.suppressed);
    assert_eq!(app.diagnostic_suppressions().unwrap()[0].status, "expired");

    let renderer_error = story_document::CompileDiagnostic {
        code: "TEX_FATAL".into(),
        category: "renderer".into(),
        severity: story_document::DiagnosticSeverity::Error,
        effective_level: Some(story_document::DiagnosticLevel::Error),
        message: "renderer failed".into(),
        remediation_hint: None,
        source_entity_id: None,
        source_range: None,
        generated_file: None,
        generated_line: None,
        suppressed_by: None,
        suppressed: false,
    };
    assert!(
        app.add_diagnostic_suppression(&renderer_error, "rule", "hide fatal", None)
            .is_err()
    );
}

#[test]
fn compile_configuration_paths_cannot_escape_managed_output_or_follow_symlinks() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let app = WriterApp::create_project(&project, "Novel").unwrap();
    let mut recipe = story_document::EditionRecipe {
        version: 1,
        name: "Unsafe".into(),
        format: story_document::CompileFormat::Markdown,
        assembly_id: None,
        output: "exports/compile/unsafe/../../manuscript/scene.md".into(),
        metadata_title: None,
        metadata_author: None,
        cover_image: None,
        design: story_document::BookDesign::default(),
        expand_transclusions: false,
        spellcheck: false,
        language: None,
        dictionary: None,
        spelling_engine: story_document::SpellcheckEngine::default(),
        diagnostics: story_document::DiagnosticPolicy::default(),
        presentation: story_document::CompilePresentation::default(),
    };
    assert!(app.create_compile_configuration("unsafe", &recipe).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let outside = dir.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let config_project = dir.path().join("Config symlink");
        let config_app = WriterApp::create_project(&config_project, "Config symlink").unwrap();
        symlink(
            &outside,
            config_project.join(".writers-ide/compile-configurations"),
        )
        .unwrap();
        let safe_recipe = story_document::EditionRecipe {
            output: "exports/compile/unsafe/manuscript.md".into(),
            ..recipe.clone()
        };
        assert!(
            config_app
                .create_compile_configuration("unsafe", &safe_recipe)
                .is_err()
        );
        assert!(fs::read_dir(&outside).unwrap().next().is_none());

        let exports = project.join("exports");
        fs::create_dir_all(&exports).unwrap();
        symlink(&outside, exports.join("compile")).unwrap();
        recipe.output = "exports/compile/unsafe/manuscript.md".into();
        app.create_compile_configuration("unsafe", &recipe).unwrap();
        assert!(app.compile_configuration("unsafe", false).is_err());
        assert!(fs::read_dir(&outside).unwrap().next().is_none());
    }
}

#[test]
fn editorial_merge_saves_disjoint_changes_and_preserves_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let base = "One.\nTwo.\nThree.\n";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "One.\nTwo local.\nThree.\n")
        .unwrap();
    let merged = app
        .merge_review_text(scene, base, "One.\nTwo.\nThree external.\n")
        .unwrap();
    assert_eq!(
        merged.merged_text.as_deref(),
        Some("One.\nTwo local.\nThree external.\n")
    );
    let conflict = app
        .merge_review_text(scene, base, "One.\nTwo reviewed.\nThree.\n")
        .unwrap();
    assert!(conflict.merged_text.is_none());
    assert_eq!(
        app.load_scene_text(scene).unwrap().0,
        "One.\nTwo local.\nThree external.\n"
    );
    let resolved = app
        .resolve_review_text(
            scene,
            base,
            "One.\nTwo reviewed.\nThree.\n",
            &[story_import::MergeConflictChoice::External],
        )
        .unwrap();
    assert_eq!(resolved, "One.\nTwo reviewed.\nThree.\n");
}

#[test]
fn docx_revision_disposition_merges_without_modifying_the_review_file() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let base = "The old door.\n";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), base).unwrap();
    let docx = dir.path().join("review.docx");
    let file = std::fs::File::create(&docx).unwrap();
    let mut archive = zip::ZipWriter::new(file);
    archive
        .start_file("word/document.xml", zip::write::FileOptions::default())
        .unwrap();
    archive
        .write_all(b"<w:document><w:body><w:p><w:r><w:t>The </w:t></w:r><w:del w:id=\"1\"><w:r><w:delText>old</w:delText></w:r></w:del><w:ins w:id=\"2\"><w:r><w:t>new</w:t></w:r></w:ins><w:r><w:t> door.</w:t></w:r></w:p></w:body></w:document>")
        .unwrap();
    archive.finish().unwrap();
    let source = std::fs::read(&docx).unwrap();

    let merged = app.merge_docx_review(scene, base, &docx, true).unwrap();
    assert_eq!(merged.merged_text.as_deref(), Some("The new door."));
    assert_eq!(app.load_scene_text(scene).unwrap().0, "The new door.");
    assert_eq!(std::fs::read(&docx).unwrap(), source);
}
