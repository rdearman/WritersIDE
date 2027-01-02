use super::*;

#[test]
fn staged_manuscript_import_creates_scenes_and_provenance() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    let staging = story_import::ManuscriptStaging {
        source_type: story_import::SourceType::Rtf,
        source_path: "/fixtures/source.rtf".into(),
        source_fingerprint: "a".repeat(64),
        title: "Source book".into(),
        units: vec![story_import::ManuscriptUnit {
            source_document_id: "source.rtf:unit:0".into(),
            title: "Opening scene".into(),
            heading_level: None,
            body_markdown: "Imported prose.".into(),
            unsupported: vec!["Formatting needs review".into()],
        }],
        warnings: Vec::new(),
        unsupported: vec!["Some formatting is unsupported".into()],
    };
    let (run, scenes) = app.import_staged_manuscript(&staging).unwrap();
    assert_eq!(scenes.len(), 1);
    assert_eq!(app.load_scene_text(scenes[0]).unwrap().0, "Imported prose.");
    let summary = app.get_import_run_summary(run).unwrap();
    assert_eq!(summary.source_items, 1);
    assert_eq!(summary.provenance_records, 2);
    assert_eq!(summary.status, "incomplete");
}

#[test]
fn staged_import_applies_project_unicode_policy_and_records_feedback() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    let mut policy = app.unicode_hygiene_policy().unwrap();
    policy.default = story_core::unicode_hygiene::UnicodeInputPolicy::Normalise;
    app.set_unicode_hygiene_policy(&policy).unwrap();
    let source = dir.path().join("source.txt");
    fs::write(&source, b"First\r\nSecond").unwrap();
    let staging = story_import::ManuscriptStaging {
        source_type: story_import::SourceType::PlainText,
        source_path: source.display().to_string(),
        source_fingerprint: format!("{:x}", Sha256::digest(fs::read(&source).unwrap())),
        title: "Source book".into(),
        units: vec![story_import::ManuscriptUnit {
            source_document_id: "source.txt:unit:0".into(),
            title: "Opening".into(),
            heading_level: None,
            body_markdown: "First\r\nSecond".into(),
            unsupported: Vec::new(),
        }],
        warnings: Vec::new(),
        unsupported: Vec::new(),
    };

    let (run, scenes) = app.import_staged_manuscript(&staging).unwrap();

    assert_eq!(app.load_scene_text(scenes[0]).unwrap().0, "First\nSecond");
    assert_eq!(fs::read(&source).unwrap(), b"First\r\nSecond");
    let summary = app.get_import_run_summary(run).unwrap();
    assert_eq!(summary.status, "completed");
    assert!(summary.warnings.contains("Unicode import policy applied 1"));
}
#[test]
fn text_and_org_staging_import_into_scenes_without_touching_source_files() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("outside.txt");
    let org = dir.path().join("outline.org");
    fs::write(&plain, "Outside reference prose.\n\nSecond paragraph.").unwrap();
    fs::write(&org, "* Opening\n\nAn /important/ beat.").unwrap();
    let plain_before = fs::read(&plain).unwrap();
    let org_before = fs::read(&org).unwrap();
    let plain_staging = story_import::inspect_manuscript(&plain).unwrap();
    let org_staging = story_import::inspect_manuscript(&org).unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();

    let (plain_run, plain_scenes) = app.import_staged_manuscript(&plain_staging).unwrap();
    let (org_run, org_scenes) = app.import_staged_manuscript(&org_staging).unwrap();

    assert_eq!(plain_scenes.len(), 1);
    assert_eq!(org_scenes.len(), 1);
    assert_eq!(
        app.load_scene_text(plain_scenes[0]).unwrap().0,
        "Outside reference prose.\n\nSecond paragraph."
    );
    assert!(
        app.load_scene_text(org_scenes[0])
            .unwrap()
            .0
            .contains("*important*")
    );
    assert_eq!(
        app.get_import_run_summary(plain_run).unwrap().status,
        "completed"
    );
    assert_eq!(
        app.get_import_run_summary(org_run).unwrap().status,
        "completed"
    );
    assert_eq!(fs::read(plain).unwrap(), plain_before);
    assert_eq!(fs::read(org).unwrap(), org_before);
}

#[test]
fn org_heading_import_maps_level_one_to_chapters_and_level_two_to_scenes() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("outline.org");
    fs::write(
        &source,
        "* Act One\nIntroduction prose.\n** Opening\nThe door opens.\n** Decision\nMara chooses.",
    )
    .unwrap();
    let preview =
        story_import::inspect_text_document(&source, story_import::OrgImportMode::HeadingHierarchy)
            .unwrap();
    let staging = story_import::ManuscriptStaging {
        source_type: story_import::SourceType::Org,
        source_path: preview.source_path,
        source_fingerprint: preview.source_fingerprint,
        title: preview.title,
        units: preview
            .units
            .into_iter()
            .map(|unit| story_import::ManuscriptUnit {
                source_document_id: unit.source_document_id,
                title: unit.title,
                heading_level: unit.heading_level,
                body_markdown: unit.body_markdown,
                unsupported: Vec::new(),
            })
            .collect(),
        warnings: preview.warnings,
        unsupported: preview.unsupported,
    };
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    let (_, scenes) = app.import_staged_manuscript(&staging).unwrap();
    let chapters = app
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.kind == "chapter")
        .collect::<Vec<_>>();
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].title, "Act One");
    assert_eq!(scenes.len(), 3);
    assert!(
        scenes
            .iter()
            .all(|scene| app.get_scene(*scene).unwrap().chapter_id == Some(chapters[0].id))
    );
    assert!(
        scenes
            .iter()
            .any(|scene| { app.get_scene(*scene).unwrap().scene.title == "Opening" })
    );
    assert!(
        scenes
            .iter()
            .any(|scene| { app.get_scene(*scene).unwrap().scene.title == "Decision" })
    );
}
