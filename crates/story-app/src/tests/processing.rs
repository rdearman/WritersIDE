use super::*;

#[test]
fn suggestion_replacement_is_journalled_unicode_safe_and_rejects_stale_sources() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, initial_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&initial_hash), "Mara said teh word.")
        .unwrap();
    let (source, analyzed_hash) = app.load_scene_text(scene).unwrap();
    let start = source.find("teh").unwrap();
    let replacement_hash = app
        .apply_scene_text_suggestion(
            scene,
            &analyzed_hash,
            start..start + "teh".len(),
            "teh",
            "the",
        )
        .unwrap();
    assert_eq!(app.load_scene_text(scene).unwrap().0, "Mara said the word.");

    assert!(matches!(
        app.apply_scene_text_suggestion(scene, &analyzed_hash, start..start + 3, "teh", "the",),
        Err(AppError::Storage(StorageError::Conflict(_)))
    ));
    assert!(matches!(
        app.apply_scene_text_suggestion(scene, &replacement_hash, start..start + 3, "teh", "the",),
        Err(AppError::Storage(StorageError::Conflict(_)))
    ));
    assert!(matches!(
        app.apply_scene_text_suggestion(
            scene,
            &replacement_hash,
            1..2,
            "not the selected passage",
            "á",
        ),
        Err(AppError::Storage(StorageError::Conflict(_)))
    ));
    assert_eq!(app.load_scene_text(scene).unwrap().0, "Mara said the word.");
}
#[test]
fn content_unit_suggestion_is_revision_checked_and_persisted() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let unit = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, initial_hash) = app.load_content_unit_text(unit).unwrap();
    app.save_content_unit_text(unit, Some(&initial_hash), "They is ready.")
        .unwrap();
    let (source, analyzed_hash) = app.load_content_unit_text(unit).unwrap();
    let start = source.find("is").unwrap();
    app.apply_content_unit_text_suggestion(unit, &analyzed_hash, start..start + 2, "is", "are")
        .unwrap();
    assert_eq!(
        app.load_content_unit_text(unit).unwrap().0,
        "They are ready."
    );
    assert!(matches!(
        app.apply_content_unit_text_suggestion(
            unit,
            &analyzed_hash,
            start..start + 2,
            "is",
            "are",
        ),
        Err(AppError::Storage(StorageError::Conflict(_)))
    ));
}
#[test]
fn suggestion_replacement_preserves_grapheme_bytes_and_persists_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Élodie has teh map.")
        .unwrap();
    let (source, analyzed_hash) = app.load_scene_text(scene).unwrap();
    let start = source.find("teh").unwrap();
    let updated_hash = app
        .apply_scene_text_suggestion(scene, &analyzed_hash, start..start + 3, "teh", "the")
        .unwrap();
    assert!(matches!(
        app.apply_scene_text_suggestion(scene, &updated_hash, 1..2, "", "x"),
        Err(AppError::Domain(_))
    ));
    drop(app);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Élodie has the map."
    );
}

#[test]
fn optional_processing_transclusion_expands_a_derived_compile_view() {
    let dir = tempfile::tempdir().unwrap();
    let project_path = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project_path, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let source = app.create_scene(chapter, "Source", 0).unwrap();
    let target = app.create_scene(chapter, "Target", 1).unwrap();
    let (_, source_hash) = app.load_scene_text(source).unwrap();
    app.save_scene_text(source, Some(&source_hash), "Source passage.")
        .unwrap();
    let (_, target_hash) = app.load_scene_text(target).unwrap();
    app.save_scene_text(target, Some(&target_hash), "Included passage.")
        .unwrap();
    app.create_story_link(&StoryLink {
        id: LinkId::new(),
        source: EntityRef::Scene(source),
        source_anchor: None,
        target: EntityRef::Scene(target),
        target_anchor: None,
        kind: LinkKind::Transcludes,
        label: String::new(),
    })
    .unwrap();
    let research = app
        .create_research_item(
            "Background document",
            "Document body included in the compilation.",
            "text/markdown",
            None,
            None,
        )
        .unwrap();
    app.create_story_link(&StoryLink {
        id: LinkId::new(),
        source: EntityRef::Scene(target),
        source_anchor: None,
        target: EntityRef::Research(research),
        target_anchor: None,
        kind: LinkKind::Includes,
        label: "appendix excerpt".into(),
    })
    .unwrap();
    let source_bytes = b"Reference body is read-only.".to_vec();
    let reference = story_reading::ReferenceDocument {
        title: "Imported reference".into(),
        media_type: "text/plain".into(),
        sha256: format!("{:x}", Sha256::digest(&source_bytes)),
        extracted_text: "Reference body is read-only.".into(),
        source_bytes,
        language_code: None,
        original_source: None,
    };
    let reading = app
        .import_reading_document(&reference, "fixture:read-only")
        .unwrap();
    app.create_story_link(&StoryLink {
        id: LinkId::new(),
        source: EntityRef::Scene(target),
        source_anchor: None,
        target: EntityRef::Reading(reading),
        target_anchor: None,
        kind: LinkKind::Includes,
        label: "quoted source".into(),
    })
    .unwrap();

    app.run_processing().unwrap();
    let ordinary = fs::read_to_string(project_path.join("exports/compiled.md")).unwrap();
    assert_eq!(ordinary.matches("Included passage.").count(), 1);

    let reports = app.run_processing_with_transclusions().unwrap();
    assert!(reports[0].message.contains("inclusions expanded"));
    let expanded = fs::read_to_string(project_path.join("exports/compiled.md")).unwrap();
    assert_eq!(expanded.matches("Included passage.").count(), 2);
    assert!(expanded.contains("Source passage.\n\n---\n\nIncluded passage."));
    assert!(expanded.contains("Document body included in the compilation."));
    assert!(expanded.contains("Reference body is read-only."));
    let reading_record = app.get_reading_document(reading).unwrap();
    assert_eq!(
        fs::read(project_path.join(reading_record.relative_path)).unwrap(),
        reference.source_bytes
    );
    assert_eq!(app.load_scene_text(source).unwrap().0, "Source passage.");
    assert_eq!(app.load_scene_text(target).unwrap().0, "Included passage.");
}

#[test]
fn extracted_claims_require_current_exact_evidence_before_authoritative_promotion() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "One", 0).unwrap();
    let scene = app.create_scene(chapter, "Discovery", 0).unwrap();
    let source = "Mara knows the ward opens at dawn.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let proposal = story_ollama::attach_provenance(
        "scene",
        &scene.to_string(),
        source,
        "fixture-model",
        story_ollama::ExtractionResult {
            claims: vec![story_ollama::CandidateClaim {
                kind: "character_knowledge".into(),
                name: "Mara".into(),
                claim: "Mara knows the ward opens at dawn.".into(),
                evidence_quote: "Mara knows the ward opens at dawn.".into(),
                approximate_story_time: Some("day 1 morning".into()),
            }],
        },
    );
    let mut invalid_evidence = proposal.clone();
    invalid_evidence.claims[0].evidence_start_byte = Some(1);
    assert!(app.approve_extraction_claim(&invalid_evidence, 0).is_err());
    let id = app.approve_extraction_claim(&proposal, 0).unwrap();
    assert_eq!(app.approve_extraction_claim(&proposal, 0).unwrap(), id);
    let approved = app.list_approved_knowledge_claims().unwrap();
    assert_eq!(approved.len(), 1);
    assert_eq!(approved[0].id, id);
    assert_eq!(
        approved[0].evidence_quote,
        "Mara knows the ward opens at dawn."
    );
    assert_eq!(approved[0].source_id, scene.to_string());
    assert_eq!(approved[0].model, "fixture-model");
    assert!(
        app.search_project("character_knowledge dawn", 20)
            .unwrap()
            .iter()
            .any(|hit| hit.entity_kind == "knowledge_claim" && hit.entity_id == id.to_string())
    );

    let (_, latest_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&latest_hash), "Mara learned this yesterday.")
        .unwrap();
    assert!(app.approve_extraction_claim(&proposal, 0).is_err());
    assert_eq!(app.list_approved_knowledge_claims().unwrap().len(), 1);

    let reading_path = dir.path().join("reference.txt");
    std::fs::write(&reading_path, "The bell sounds at noon.").unwrap();
    let reference = story_reading::import_reference(&reading_path).unwrap();
    let reading_id = app
        .import_reading_document(&reference, reading_path.to_str().unwrap())
        .unwrap();
    let reading_proposal = story_ollama::attach_provenance(
        "reading",
        &reading_id.to_string(),
        &reference.extracted_text,
        "fixture-model",
        story_ollama::ExtractionResult {
            claims: vec![story_ollama::CandidateClaim {
                kind: "event".into(),
                name: "Noon bell".into(),
                claim: "A bell sounds at noon.".into(),
                evidence_quote: "The bell sounds at noon.".into(),
                approximate_story_time: Some("noon".into()),
            }],
        },
    );
    let reading_claim = app.approve_extraction_claim(&reading_proposal, 0).unwrap();
    assert!(
        app.list_approved_knowledge_claims()
            .unwrap()
            .iter()
            .any(|record| record.id == reading_claim && record.source_kind == "reading")
    );
    assert_eq!(
        std::fs::read(&reading_path).unwrap(),
        reference.source_bytes
    );
    drop(app);
    let app = WriterApp::open_project(dir.path().join("Novel")).unwrap();
    let persisted = app.list_approved_knowledge_claims().unwrap();
    assert_eq!(persisted.len(), 2);
    assert_eq!(persisted[1].source_kind, "reading");
}

#[test]
fn provisional_claims_can_be_reviewed_and_dismissed_without_losing_evidence() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "One", 0).unwrap();
    let scene = app.create_scene(chapter, "Discovery", 0).unwrap();
    let source = "Mara found the silver key.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut proposal = story_ollama::attach_provenance(
        "scene",
        &scene.to_string(),
        source,
        "fixture-model",
        story_ollama::ExtractionResult {
            claims: vec![story_ollama::CandidateClaim {
                kind: "object".into(),
                name: "Silver key".into(),
                claim: "Mara found the key.".into(),
                evidence_quote: "Mara found the silver key.".into(),
                approximate_story_time: None,
            }],
        },
    );
    let filename = "review.json";
    let path = app
        .save_extraction_proposal(filename, &serde_json::to_vec(&proposal).unwrap())
        .unwrap();
    let (original, fingerprint) = app.load_extraction_proposal_file(&path).unwrap();
    let review: story_ollama::ProvisionalExtraction = serde_json::from_slice(&original).unwrap();
    assert!(!review.claims[0].approved);
    assert!(!review.claims[0].dismissed);
    assert!(review.claims[0].evidence_start_byte.is_some());

    app.dismiss_extraction_claim(&mut proposal, 0).unwrap();
    assert!(proposal.claims[0].dismissed);
    app.update_extraction_proposal_file(
        &path,
        &fingerprint,
        &serde_json::to_vec(&proposal).unwrap(),
    )
    .unwrap();
    let (updated, _) = app.load_extraction_proposal_file(&path).unwrap();
    let persisted: story_ollama::ProvisionalExtraction = serde_json::from_slice(&updated).unwrap();
    assert!(persisted.claims[0].dismissed);
    assert_eq!(
        persisted.claims[0].claim.evidence_quote,
        "Mara found the silver key."
    );
    assert_eq!(app.load_scene_text(scene).unwrap().0, source);
    assert!(app.approve_extraction_claim(&persisted, 0).is_err());
    assert!(
        app.list_extraction_proposal_files()
            .unwrap()
            .contains(&path)
    );

    proposal.claims[0].approved = true;
    assert!(app.dismiss_extraction_claim(&mut proposal, 0).is_err());
}

#[test]
fn unicode_diagnostics_inspect_external_manuscript_changes_without_rewriting_them() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original prose.")
        .unwrap();
    let scene_external = "Externally revised\u{200b} prose.";
    let scene_path = project.join(format!("manuscript/{scene}.md"));
    fs::write(&scene_path, scene_external).unwrap();
    let direct_prose = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(direct_prose).unwrap();
    app.save_content_unit_text(direct_prose, Some(&hash), "Original chapter prose.")
        .unwrap();
    let prose_external = "Externally revised\u{202f} chapter prose.";
    let prose_path = project.join(format!("manuscript/content-{direct_prose}.md"));
    fs::write(&prose_path, prose_external).unwrap();

    let diagnostics = app.compile_diagnostics().unwrap();

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "external-manuscript-change"
            && diagnostic.source_entity_id.as_deref() == Some(scene.to_string().as_str())
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.category == "unicode-hygiene"
            && diagnostic.code == "external-unicode-u200b"
            && diagnostic.source_entity_id.as_deref() == Some(scene.to_string().as_str())
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.category == "unicode-hygiene"
            && diagnostic.code == "external-unicode-u202f"
            && diagnostic.source_entity_id.as_deref() == Some(direct_prose.to_string().as_str())
    }));
    assert_eq!(app.get_scene(scene).unwrap().scene.title, "Opening");
    assert_eq!(
        app.external_manuscript_text_versions()
            .unwrap()
            .into_iter()
            .find(|document| document.document_id == scene.to_string())
            .unwrap()
            .text,
        scene_external
    );
    assert!(app.load_scene_text(scene).is_err());
    assert!(
        app.compile_artifact(story_document::CompileFormat::Markdown, false)
            .is_err()
    );
    assert_eq!(fs::read_to_string(scene_path).unwrap(), scene_external);
    assert_eq!(fs::read_to_string(prose_path).unwrap(), prose_external);
}
