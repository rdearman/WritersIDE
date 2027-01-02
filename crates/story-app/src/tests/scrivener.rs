use super::*;

#[test]
fn scrivener_preview_import_preserves_hierarchy_prose_research_and_provenance() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("SeriesBook.scriv");
    let scene_files = source.join("Files/Data/scene-1");
    let scene_two_files = source.join("Files/Data/scene-2");
    let section_files = source.join("Files/Data/section-1");
    let chapter_files = source.join("Files/Data/chapter-1");
    fs::create_dir_all(&scene_files).unwrap();
    fs::create_dir_all(&scene_two_files).unwrap();
    fs::create_dir_all(&section_files).unwrap();
    fs::create_dir_all(&chapter_files).unwrap();
    fs::write(
            source.join("SeriesBook.scrivx"),
            r#"<ScrivenerProject Version="2.0"><StatusSettings><StatusItems><Status ID="3">Final Draft</Status></StatusItems></StatusSettings><Binder>
              <BinderItem UUID="section-1" Type="Folder"><Title>Part One</Title><Children/></BinderItem>
                <BinderItem UUID="chapter-1" Type="DraftFolder"><Title>Chapter One</Title><IncludeInCompile>No</IncludeInCompile><Children>
                  <BinderItem UUID="scene-1" Type="Text"><Title>Opening</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
                  <BinderItem UUID="scene-2" Type="Text"><Title>Decision</Title><MetaData><Status>3</Status></MetaData><Children/></BinderItem>
                </Children></BinderItem>
              <BinderItem UUID="research-1" Type="Folder"><Title>Research</Title><Children/></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
    fs::write(
            scene_files.join("content.rtf"),
            concat!(
                r#"{\rtf1\ansi Élodie"#,
                "\u{200b}",
                r#" entered.\par # Not a heading\par - Not a list item\par > Not a quotation\par `Not code`\par 1. Not a numbered list\par {\field{\*\fldinst HYPERLINK "https://example.org/source"}{\fldrslt source}} {\pict\pngblip\picw1\pich1 89504e470d0a1a0a}}"#
            ),
        )
        .unwrap();
    fs::write(
        section_files.join("content.rtf"),
        r"{\rtf1\ansi Part introduction.}",
    )
    .unwrap();
    fs::write(
        chapter_files.join("content.rtf"),
        r"{\rtf1\ansi Chapter introduction.}",
    )
    .unwrap();
    fs::write(scene_files.join("synopsis.txt"), "The door opens").unwrap();
    fs::write(
        scene_two_files.join("content.rtf"),
        r"{\rtf1\ansi The choice is made.}",
    )
    .unwrap();
    let source_before = story_import::inspect_scrivener_project(&source).unwrap();
    let source_fingerprint = source_before.source_fingerprint.clone();
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    let mut unicode_policy = app.unicode_hygiene_policy().unwrap();
    unicode_policy.default = story_core::unicode_hygiene::UnicodeInputPolicy::Review;
    app.set_unicode_hygiene_policy(&unicode_policy).unwrap();
    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    assert_eq!(
        inventory.status_labels.get("3").map(String::as_str),
        Some("Final Draft")
    );
    assert_eq!(
        inventory
            .items
            .iter()
            .find(|item| item.source_document_id == "scene-2")
            .and_then(|item| item.fields.get("Status"))
            .map(String::as_str),
        Some("3")
    );
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "chapter-1")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Chapter;
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "scene-1")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Scene;
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "scene-2")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Scene;
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "section-1")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Section;
    assert!(
        plan.preview(&inventory)
            .unwrap()
            .unresolved_source_ids
            .is_empty()
    );

    let (run, scenes) = app
        .import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
        .unwrap();
    assert_eq!(scenes.len(), 2);
    let imported_scene_text = app.load_scene_text(scenes[0]).unwrap().0;
    assert!(imported_scene_text.contains("Élodie\u{200b} entered."));
    assert!(imported_scene_text.contains(r"\# Not a heading"));
    assert!(imported_scene_text.contains(r"\- Not a list item"));
    assert!(imported_scene_text.contains(r"\> Not a quotation"));
    assert!(imported_scene_text.contains(r"\`Not code\`"));
    assert!(imported_scene_text.contains(r"1\. Not a numbered list"));
    assert!(imported_scene_text.contains("[source](https://example.org/source)"));
    let image_hash = format!("{:x}", Sha256::digest(b"\x89PNG\r\n\x1a\n"));
    let image_path = dir
        .path()
        .join(format!("Imported/attachments/scrivener-{image_hash}.png"));
    assert_eq!(fs::read(image_path).unwrap(), b"\x89PNG\r\n\x1a\n");
    assert!(imported_scene_text.contains(&format!(
        "![Illustration](attachments/scrivener-{image_hash}.png)"
    )));
    let content_units = app.list_content_units(false).unwrap();
    let section_body = content_units
        .iter()
        .find(|unit| unit.title == "Part One")
        .unwrap();
    let chapter_body = content_units
        .iter()
        .find(|unit| unit.title == "Chapter One")
        .unwrap();
    assert_eq!(
        app.load_content_unit_text(section_body.id).unwrap().0,
        "Part introduction."
    );
    assert_eq!(
        app.load_content_unit_text(chapter_body.id).unwrap().0,
        "Chapter introduction."
    );
    assert!(!chapter_body.included);
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8(compiled.bytes).unwrap();
    assert!(!compiled.contains("Chapter introduction."));
    assert!(compiled.contains("Élodie\u{200b} entered."));
    let scene = app.get_scene(scenes[0]).unwrap();
    assert_eq!(scene.scene.status, SceneStatus::Imported);
    assert_eq!(scene.scene.synopsis, "The door opens");
    assert_eq!(
        app.get_scene(scenes[1]).unwrap().scene.status,
        SceneStatus::Complete
    );
    assert_eq!(app.list_structural_nodes().unwrap().len(), 2);
    assert_eq!(app.list_reading_documents().unwrap().len(), 1);
    if std::process::Command::new("pandoc")
        .arg("--version")
        .output()
        .is_ok()
    {
        let artifact = app
            .compile_artifact(story_document::CompileFormat::Html, false)
            .unwrap();
        let html = String::from_utf8(artifact.bytes).unwrap();
        assert!(html.contains("# Not a heading"));
        assert!(html.contains("- Not a list item"));
        assert!(!html.contains("<h1># Not a heading"));
        assert!(!html.contains("<li>- Not a list item"));
    }
    assert_eq!(
        story_import::inspect_scrivener_project(&source)
            .unwrap()
            .source_fingerprint,
        source_fingerprint
    );
    let snapshot_root = app.project_root().join("research/imported_sources");
    let snapshots = fs::read_dir(snapshot_root).unwrap().count();
    assert_eq!(snapshots, 1);
    let summary = app.get_import_run_summary(run).unwrap();
    assert_eq!(summary.source_items, 5);
    assert_eq!(summary.provenance_records, 7);
    assert_eq!(summary.status, "incomplete");
    assert!(summary.warnings.contains("Unicode review:"));
    assert!(
        summary
            .source_identifier
            .starts_with("research/imported_sources/")
    );
}

#[test]
fn scrivener_ambiguous_planning_material_is_preserved_but_never_enters_compile_ir() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Safe Import.scriv");
    for id in ["scene-1", "excluded-scene", "private-notes"] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::write(
            source.join("Safe Import.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft-root" Type="DraftFolder"><Title>Working Draft</Title><Children>
                <BinderItem UUID="chapter-1" Type="Folder"><Title>Opening</Title><Children>
                  <BinderItem UUID="scene-1" Type="Text"><Title>First Scene</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
                  <BinderItem UUID="excluded-scene" Type="Text"><Title>Excluded Draft</Title><IncludeInCompile>No</IncludeInCompile><Children/></BinderItem>
                </Children></BinderItem>
              </Children></BinderItem>
              <BinderItem UUID="planning-folder" Type="Folder"><Title>Character Profiles</Title><Children>
                <BinderItem UUID="private-notes" Type="Text"><Title>Private Character Notes</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
              </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
    fs::write(
        source.join("Files/Data/scene-1/content.rtf"),
        r#"{\rtf1\ansi PUBLICMANUSCRIPTSENTINEL}"#,
    )
    .unwrap();
    fs::write(
        source.join("Files/Data/private-notes/content.rtf"),
        r#"{\rtf1\ansi PRIVATEPLANNINGSENTINEL}"#,
    )
    .unwrap();
    fs::write(
        source.join("Files/Data/excluded-scene/content.rtf"),
        r#"{\rtf1\ansi RETAINEDBUTEXCLUDEDSENTINEL}"#,
    )
    .unwrap();

    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    for (id, kind) in [
        (
            "draft-root",
            story_import::ScrivenerDestinationKind::Section,
        ),
        ("chapter-1", story_import::ScrivenerDestinationKind::Chapter),
    ] {
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == id)
            .unwrap()
            .destination_kind = kind;
    }
    assert_eq!(
        plan.decisions
            .iter()
            .find(|decision| decision.source_document_id == "private-notes")
            .unwrap()
            .destination_kind,
        story_import::ScrivenerDestinationKind::Research
    );

    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    let (_, scenes) = app
        .import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
        .unwrap();
    assert_eq!(scenes.len(), 2);
    assert!(
        app.load_scene_text(scenes[0])
            .unwrap()
            .0
            .contains("PUBLICMANUSCRIPTSENTINEL")
    );
    assert!(
        app.list_reading_documents()
            .unwrap()
            .iter()
            .any(|document| { document.extracted_text.contains("PRIVATEPLANNINGSENTINEL") })
    );

    let excluded = app
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|row| row.scene.title == "Excluded Draft")
        .unwrap()
        .scene
        .id;
    assert!(!app.scene_is_included(excluded).unwrap());
    assert!(
        app.load_scene_text(excluded)
            .unwrap()
            .0
            .contains("RETAINEDBUTEXCLUDEDSENTINEL")
    );
    let default_compile = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let default_compile = String::from_utf8(default_compile.bytes).unwrap();
    assert!(default_compile.contains("PUBLICMANUSCRIPTSENTINEL"));
    assert!(!default_compile.contains("RETAINEDBUTEXCLUDEDSENTINEL"));

    let assembly = app.create_assembly("Publication").unwrap();
    app.add_assembly_scene(assembly, scenes[0], 0).unwrap();
    let ir = app.compile_assembly_ir(assembly).unwrap();
    let compiled = ir.render_markdown().0;
    assert!(compiled.contains("PUBLICMANUSCRIPTSENTINEL"));
    assert!(!compiled.contains("PRIVATEPLANNINGSENTINEL"));
}

#[test]
fn scrivener_selected_matter_is_imported_as_editable_private_by_default_content() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Matter.scriv");
    for id in ["front-id", "back-id"] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::create_dir_all(source.join("Settings/Compile Formats")).unwrap();
    fs::write(
            source.join("Matter.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                <BinderItem UUID="front-id" Type="Text"><Title>Opening Matter</Title><IncludeInCompile>No</IncludeInCompile><SectionType>matter-type</SectionType><Children/></BinderItem>
                <BinderItem UUID="back-id" Type="Text"><Title>Retailer Back Matter</Title><IncludeInCompile>No</IncludeInCompile><SectionType>matter-type</SectionType><Children/></BinderItem>
              </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
    fs::write(
            source.join("Settings/compile.xml"),
            r#"<CompileSettings><ProjectSettings><Content Scope="Included"/></ProjectSettings><FormatSettings>
              <Format ID="ebook"><SectionLayouts><Type ID="matter-type">ebook-matter-layout</Type></SectionLayouts><FrontAndBackMatter><DefaultFrontMatter Add="Yes">front-id</DefaultFrontMatter><DefaultBackMatter Add="Yes">back-id</DefaultBackMatter></FrontAndBackMatter></Format>
              <Format ID="kobo"><SectionLayouts><Type ID="matter-type">kobo-matter-layout</Type></SectionLayouts><FrontAndBackMatter><DefaultFrontMatter Add="No">front-id</DefaultFrontMatter><DefaultBackMatter Add="Yes">back-id</DefaultBackMatter></FrontAndBackMatter></Format>
            </FormatSettings></CompileSettings>"#,
        )
        .unwrap();
    fs::write(
            source.join("Settings/Compile Formats/ebook.scrformat"),
            r#"<CompileFormat ID="ebook"><Layouts><Layout ID="ebook-matter-layout" Name="Matter heading only"><Include Titles="Yes" Text="No"/></Layout></Layouts><Statistics><ExcludeFrontMatter>Yes</ExcludeFrontMatter><ExcludeBackMatter>Yes</ExcludeBackMatter></Statistics></CompileFormat>"#,
        )
        .unwrap();
    fs::write(
            source.join("Settings/Compile Formats/kobo.scrformat"),
            r#"<CompileFormat ID="kobo"><Layouts><Layout ID="kobo-matter-layout" Name="Matter body only"><Include Titles="No" Text="Yes"/></Layout></Layouts></CompileFormat>"#,
        )
        .unwrap();
    fs::write(
        source.join("Files/Data/front-id/content.rtf"),
        r"{\rtf1\ansi FRONTMATTERPRIVATETEST}",
    )
    .unwrap();
    fs::write(
        source.join("Files/Data/back-id/content.rtf"),
        r"{\rtf1\ansi BACKMATTERPRIVATETEST}",
    )
    .unwrap();

    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "draft")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Section;
    assert_eq!(
        plan.decisions
            .iter()
            .find(|decision| decision.source_document_id == "front-id")
            .unwrap()
            .destination_kind,
        story_import::ScrivenerDestinationKind::FrontMatter
    );
    assert_eq!(
        plan.decisions
            .iter()
            .find(|decision| decision.source_document_id == "back-id")
            .unwrap()
            .destination_kind,
        story_import::ScrivenerDestinationKind::BackMatter
    );
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Matter").unwrap();
    app.import_scrivener_inventory(
        &inventory,
        &plan,
        story_import::ScrivenerImportMode::Editable,
    )
    .unwrap();
    let profiles = app.list_scrivener_edition_profiles().unwrap();
    let profile = profiles
        .iter()
        .find(|profile| profile.source_format_id == "ebook")
        .unwrap();
    assert_eq!(profile.display_name, "Ebook");
    let assembly = story_core::AssemblyId(uuid::Uuid::parse_str(&profile.assembly_id).unwrap());
    let mut profile_ir = app.compile_assembly_ir(assembly).unwrap();
    profile_ir.presentation = profile.presentation.clone();
    let profile_text = profile_ir.render_markdown().0;
    assert!(profile_text.contains("Opening Matter"));
    assert!(profile_text.contains("Retailer Back Matter"));
    assert!(!profile_text.contains("FRONTMATTERPRIVATETEST"));
    assert!(!profile_text.contains("BACKMATTERPRIVATETEST"));
    let kobo_profile = profiles
        .iter()
        .find(|profile| profile.source_format_id == "kobo")
        .unwrap();
    let kobo_assembly =
        story_core::AssemblyId(uuid::Uuid::parse_str(&kobo_profile.assembly_id).unwrap());
    let mut kobo_ir = app.compile_assembly_ir(kobo_assembly).unwrap();
    kobo_ir.presentation = kobo_profile.presentation.clone();
    let kobo_text = kobo_ir.render_markdown().0;
    assert!(!kobo_text.contains("Opening Matter"));
    assert!(!kobo_text.contains("FRONTMATTERPRIVATETEST"));
    assert!(!kobo_text.contains("Retailer Back Matter"));
    assert!(kobo_text.contains("BACKMATTERPRIVATETEST"));
    let units = app.list_content_units(false).unwrap();
    assert_eq!(units.len(), 2);
    for (title, expected) in [
        ("Opening Matter", "FRONTMATTERPRIVATETEST"),
        ("Retailer Back Matter", "BACKMATTERPRIVATETEST"),
    ] {
        let unit = units.iter().find(|unit| unit.title == title).unwrap();
        assert!(
            !unit.included,
            "alternative matter must not leak by default"
        );
        let actual = app.load_content_unit_text(unit.id).unwrap().0;
        assert!(actual.contains(expected), "imported body was: {actual:?}");
    }
    let compiled = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8(compiled.bytes).unwrap();
    assert!(!compiled.contains("FRONTMATTERPRIVATETEST"));
    assert!(!compiled.contains("BACKMATTERPRIVATETEST"));
    let output = app
        .compile_scrivener_edition_profile(
            profile,
            story_document::CompileFormat::Markdown,
            "exports/retailer-edition.md",
            false,
        )
        .unwrap();
    let published_path = output
        .iter()
        .find(|path| path.extension().is_some_and(|extension| extension == "md"))
        .unwrap();
    let published = fs::read_to_string(published_path).unwrap();
    assert!(published.contains("Opening Matter"));
    assert!(published.contains("Retailer Back Matter"));
    assert!(!published.contains("FRONTMATTERPRIVATETEST"));
    assert!(!published.contains("BACKMATTERPRIVATETEST"));
    let artifact = app
        .compile_scrivener_edition_profile_artifact(
            profile,
            story_document::CompileFormat::Markdown,
        )
        .unwrap();
    let artifact = String::from_utf8(artifact.bytes).unwrap();
    assert!(artifact.contains("Opening Matter"));
    assert!(artifact.contains("Retailer Back Matter"));
    assert!(!artifact.contains("FRONTMATTERPRIVATETEST"));
    assert!(!artifact.contains("BACKMATTERPRIVATETEST"));
}

#[test]
fn scrivener_import_respects_excluded_items_without_mutating_source() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Source.scriv");
    for id in ["included", "excluded"] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::write(
        source.join("Source.scrivx"),
        r#"<ScrivenerProject Version="2.0"><Binder>
                <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                    <BinderItem UUID="chapter" Type="Folder"><Title>Chapter</Title><Children>
                        <BinderItem UUID="included" Type="Text"><Title>Included</Title></BinderItem>
                        <BinderItem UUID="excluded" Type="Text"><Title>Excluded</Title></BinderItem>
                    </Children></BinderItem>
                </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
    )
    .unwrap();
    for (id, text) in [
        ("included", "INCLUDED PROSE"),
        ("excluded", "EXCLUDED PROSE"),
    ] {
        fs::write(
            source.join("Files/Data").join(id).join("content.rtf"),
            format!(r"{{\rtf1\ansi {text}}}"),
        )
        .unwrap();
    }
    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "excluded")
        .unwrap()
        .include_in_import = false;
    plan.validate_for_import(&inventory).unwrap();

    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    let (_, imported) = app
        .import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
        .unwrap();
    assert_eq!(imported.len(), 1);
    assert_eq!(
        app.load_scene_text(imported[0]).unwrap().0,
        "INCLUDED PROSE"
    );
    assert_eq!(app.list_scenes(false).unwrap().len(), 1);
    let output = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let text = String::from_utf8(output.bytes).unwrap();
    assert!(text.contains("INCLUDED PROSE"));
    assert!(!text.contains("EXCLUDED PROSE"));
    assert_eq!(
        story_import::inspect_scrivener_project(&source)
            .unwrap()
            .source_fingerprint,
        inventory.source_fingerprint
    );
    drop(app);
    let reopened = WriterApp::open_project(dir.path().join("Imported")).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 1);
    assert_eq!(
        reopened.load_scene_text(imported[0]).unwrap().0,
        "INCLUDED PROSE"
    );
}

#[test]
fn scrivener_proposed_mapping_preserves_nested_text_containers_and_prose() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Nested.scriv");
    for id in ["part", "chapter", "nested-section", "scene", "sibling"] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::write(
            source.join("Nested.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
                <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                    <BinderItem UUID="part" Type="Text"><Title>Part</Title><Children>
                        <BinderItem UUID="chapter" Type="Text"><Title>Chapter</Title><Children>
                            <BinderItem UUID="nested-section" Type="Folder"><Title>Interlude</Title><Children>
                                <BinderItem UUID="scene" Type="Text"><Title>Scene</Title></BinderItem>
                            </Children></BinderItem>
                        </Children></BinderItem>
                        <BinderItem UUID="sibling" Type="Text"><Title>Sibling</Title></BinderItem>
                    </Children></BinderItem>
                </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
    for (id, text) in [
        ("part", "PART INTRO"),
        ("chapter", "CHAPTER INTRO"),
        ("nested-section", "SECTION INTRO"),
        ("scene", "SCENE PROSE"),
        ("sibling", "SIBLING PROSE"),
    ] {
        fs::write(
            source.join("Files/Data").join(id).join("content.rtf"),
            format!(r"{{\rtf1\ansi {text}}}"),
        )
        .unwrap();
    }
    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "chapter")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Chapter;
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "nested-section")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Section;
    plan.decisions
        .iter_mut()
        .find(|decision| decision.source_document_id == "scene")
        .unwrap()
        .destination_kind = story_import::ScrivenerDestinationKind::Scene;
    plan.validate_for_import(&inventory).unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Imported").unwrap();
    app.import_scrivener_inventory(&inventory, &plan, story_import::ScrivenerImportMode::Both)
        .unwrap();
    app.validate_project().unwrap();
    let output = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let text = String::from_utf8(output.bytes).unwrap();
    let positions = [
        "PART INTRO",
        "CHAPTER INTRO",
        "SECTION INTRO",
        "SCENE PROSE",
        "SIBLING PROSE",
    ]
    .map(|needle| {
        text.find(needle)
            .expect("all source prose must be compiled")
    });
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(
        story_import::inspect_scrivener_project(&source)
            .unwrap()
            .source_fingerprint,
        inventory.source_fingerprint
    );
    drop(app);
    let reopened = WriterApp::open_project(dir.path().join("Imported")).unwrap();
    reopened.validate_project().unwrap();
    let nested_section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Interlude")
        .unwrap();
    assert_eq!(
        reopened.list_scenes(false).unwrap()[0].chapter_id,
        Some(nested_section.id)
    );
}

#[test]
fn scrivener_import_preserves_mixed_hierarchy_through_scene_parents() {
    use story_import::{
        ScrivenerBinderItem, ScrivenerDestinationKind as Destination, ScrivenerImportMode,
        ScrivenerImportPlan, ScrivenerProjectInventory,
    };

    let item = |id: &str, parent: Option<&str>, kind: &str, text: &str| ScrivenerBinderItem {
        source_document_id: id.into(),
        parent_source_id: parent.map(str::to_owned),
        position: 0,
        title: id.into(),
        type_code: Some(kind.into()),
        area: "manuscript".into(),
        include_in_compile: Some(true),
        section_type_id: None,
        synopsis: None,
        notes_markdown: None,
        content_markdown: Some(text.into()),
        embedded_assets: Vec::new(),
        fields: std::collections::BTreeMap::new(),
        unsupported: Vec::new(),
    };
    let inventory = ScrivenerProjectInventory {
        source_path: "synthetic nested hierarchy.scriv".into(),
        source_fingerprint: "synthetic-fingerprint".into(),
        title: "Nested import".into(),
        format_version: Some("2.0".into()),
        creator: None,
        project_metadata: std::collections::BTreeMap::new(),
        compile_settings: None,
        section_types: std::collections::BTreeMap::new(),
        level_types: std::collections::BTreeMap::new(),
        status_labels: std::collections::BTreeMap::new(),
        items: vec![
            item("root-scene", None, "Text", "ROOT SCENE PROSE"),
            item(
                "nested-section",
                Some("root-scene"),
                "Folder",
                "NESTED SECTION PROSE",
            ),
            item(
                "nested-chapter",
                Some("nested-section"),
                "Folder",
                "NESTED CHAPTER PROSE",
            ),
            item(
                "nested-scene",
                Some("nested-chapter"),
                "Text",
                "NESTED SCENE PROSE",
            ),
            item(
                "scene-child",
                Some("root-scene"),
                "Text",
                "SCENE CHILD PROSE",
            ),
        ],
        warnings: Vec::new(),
        unsupported: Vec::new(),
    };
    let mut plan = ScrivenerImportPlan::proposed(&inventory);
    for (id, kind) in [
        ("root-scene", Destination::Scene),
        ("nested-section", Destination::Section),
        ("nested-chapter", Destination::Chapter),
        ("nested-scene", Destination::Scene),
        ("scene-child", Destination::Scene),
    ] {
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == id)
            .unwrap()
            .destination_kind = kind;
    }
    plan.validate_for_import(&inventory).unwrap();

    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Imported Nested Hierarchy");
    let mut app = WriterApp::create_project(&project, "Imported Nested Hierarchy").unwrap();
    let (_, imported_scenes) = app
        .import_scrivener_inventory(&inventory, &plan, ScrivenerImportMode::Editable)
        .unwrap();
    assert_eq!(imported_scenes.len(), 3);
    let scene_by_source: std::collections::BTreeMap<_, _> =
        ["root-scene", "nested-scene", "scene-child"]
            .into_iter()
            .zip(imported_scenes.iter().copied())
            .collect();
    let structural = app.list_structural_nodes().unwrap();
    let nested_section = structural
        .iter()
        .find(|node| node.title == "nested-section")
        .unwrap();
    let nested_chapter = structural
        .iter()
        .find(|node| node.title == "nested-chapter")
        .unwrap();
    assert_eq!(
        nested_section.parent_scene_id,
        Some(scene_by_source["root-scene"])
    );
    assert_eq!(nested_chapter.parent_id, Some(nested_section.id));
    assert_eq!(
        app.get_scene(scene_by_source["nested-scene"])
            .unwrap()
            .chapter_id,
        Some(nested_chapter.id)
    );
    assert_eq!(
        app.get_scene(scene_by_source["scene-child"])
            .unwrap()
            .parent_scene_id,
        Some(scene_by_source["root-scene"])
    );
    let compiled = String::from_utf8(
        app.compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    let order = [
        "ROOT SCENE PROSE",
        "NESTED SECTION PROSE",
        "NESTED CHAPTER PROSE",
        "NESTED SCENE PROSE",
        "SCENE CHILD PROSE",
    ]
    .map(|text| compiled.find(text).expect("all imported prose compiles"));
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]));
    drop(app);

    let reopened = WriterApp::open_project(&project).unwrap();
    reopened.validate_project().unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 3);
    assert_eq!(
        reopened
            .get_scene(scene_by_source["scene-child"])
            .unwrap()
            .parent_scene_id,
        Some(scene_by_source["root-scene"])
    );
    let reopened_output = String::from_utf8(
        reopened
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    assert!(reopened_output.contains("SCENE CHILD PROSE"));
}

#[test]
fn scrivener_profile_renders_sequential_chapter_numbers_from_layout_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Numbered Chapters.scriv");
    for id in [
        "chapter-one",
        "scene-one",
        "chapter-two",
        "scene-two",
        "scene-three",
    ] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::create_dir_all(source.join("Settings/Compile Formats")).unwrap();
    fs::write(
            source.join("Numbered Chapters.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                <BinderItem UUID="chapter-one" Type="Folder"><Title>...</Title><SectionType>chapter-type</SectionType><Children>
                  <BinderItem UUID="scene-one" Type="Text"><Title>Event 1</Title><SectionType>scene-type</SectionType><Children/></BinderItem>
                </Children></BinderItem>
                <BinderItem UUID="chapter-two" Type="Folder"><Title>...</Title><SectionType>chapter-type</SectionType><Children>
                  <BinderItem UUID="scene-two" Type="Text"><Title>Event 2</Title><SectionType>scene-type</SectionType><Children/></BinderItem>
                  <BinderItem UUID="scene-three" Type="Text"><Title>Event 3</Title><SectionType>scene-type</SectionType><Children/></BinderItem>
                </Children></BinderItem>
              </Children></BinderItem>
            </Binder></ScrivenerProject>"#,
        )
        .unwrap();
    fs::write(
        source.join("Settings/compile.xml"),
        r#"<CompileSettings><FormatSettings><Format ID="ebook"><SectionLayouts>
              <Type ID="chapter-type">chapter-layout</Type><Type ID="scene-type">scene-layout</Type>
            </SectionLayouts></Format></FormatSettings></CompileSettings>"#,
    )
    .unwrap();
    fs::write(
            source.join("Settings/Compile Formats/ebook.scrformat"),
            r#"<CompileFormat ID="ebook"><Layouts>
              <Layout ID="chapter-layout" Name="Numbered chapter"><Include Titles="Yes" Text="Yes"/><Titles><Prefix>Chapter &lt;$t&gt;</Prefix></Titles></Layout>
              <Layout ID="scene-layout" Name="Scene boundary"><Include Titles="No" Text="Yes"/></Layout>
            </Layouts><SeparatorSettings><TextSeparators><Between Type="Custom">* * *</Between></TextSeparators></SeparatorSettings></CompileFormat>"#,
        )
        .unwrap();
    for (id, text) in [
        ("scene-one", "The blacksmith opens the forge."),
        ("scene-two", "The apprentice lifts the hammer."),
        ("scene-three", "The bell rings above the forge."),
    ] {
        fs::write(
            source.join("Files/Data").join(id).join("content.rtf"),
            format!(r"{{\rtf1\ansi {text}}}"),
        )
        .unwrap();
    }

    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    for (id, kind) in [
        ("draft", story_import::ScrivenerDestinationKind::Section),
        (
            "chapter-one",
            story_import::ScrivenerDestinationKind::Chapter,
        ),
        (
            "chapter-two",
            story_import::ScrivenerDestinationKind::Chapter,
        ),
        ("scene-one", story_import::ScrivenerDestinationKind::Scene),
        ("scene-two", story_import::ScrivenerDestinationKind::Scene),
        ("scene-three", story_import::ScrivenerDestinationKind::Scene),
    ] {
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == id)
            .unwrap()
            .destination_kind = kind;
    }

    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Numbered").unwrap();
    app.import_scrivener_inventory(
        &inventory,
        &plan,
        story_import::ScrivenerImportMode::Editable,
    )
    .unwrap();
    let profile = app
        .list_scrivener_edition_profiles()
        .unwrap()
        .into_iter()
        .find(|profile| profile.source_format_id == "ebook")
        .unwrap();
    assert_eq!(
        profile.presentation.chapter_title_template.as_deref(),
        Some("Chapter {number}")
    );
    assert_eq!(
        profile.presentation.scene_separator.as_deref(),
        Some("* * *")
    );
    assert!(!profile.warnings.iter().any(|warning| {
        warning.contains("title prefix/suffix") || warning.contains("chapter title prefixes")
    }));

    let artifact = app
        .compile_scrivener_edition_profile_artifact(
            &profile,
            story_document::CompileFormat::Markdown,
        )
        .unwrap();
    let text = String::from_utf8(artifact.bytes).unwrap();
    assert!(text.contains("## Chapter 1"));
    assert!(text.contains("## Chapter 2"));
    assert!(!text.contains("## ..."));
    assert!(!text.contains("Event 1"));
    assert!(!text.contains("Event 2"));
    assert!(!text.contains("Event 3"));
    assert!(!text.contains("<$t>"));
    assert!(text.contains("The blacksmith opens the forge."));
    assert!(text.contains("The apprentice lifts the hammer."));
    assert!(text.contains("The bell rings above the forge."));
    assert!(text.contains("* * *"));
    assert!(
        app.load_scene_text(app.list_scenes(false).unwrap()[0].scene.id)
            .unwrap()
            .0
            .contains("The blacksmith opens the forge.")
    );

    let mut profile_with_gap = profile.clone();
    let source_layout_id = uuid::Uuid::new_v4().to_string();
    profile_with_gap.warnings.push(format!(
        "selected source item using layout '{source_layout_id}' has no assignment in format '{}'",
        profile_with_gap.source_format_id,
    ));
    app.compile_scrivener_edition_profile(
        &profile_with_gap,
        story_document::CompileFormat::Markdown,
        "exports/warnings.md",
        false,
    )
    .unwrap();
    let compile_result = app.list_compile_results().unwrap().remove(0);
    assert!(
        compile_result
            .warnings
            .iter()
            .any(|warning| { warning.contains("SCR001") && warning.contains("Ebook") })
    );
    assert!(compile_result.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == "SCR001"
            && diagnostic.severity == story_document::DiagnosticSeverity::Warning
            && diagnostic.message.contains("Imported layout 'Ebook'")
            && !diagnostic.message.contains(&profile.source_format_id)
            && !diagnostic.message.contains(&source_layout_id)
            && diagnostic.message.contains("source identifier")
    }));
}

#[test]
fn scrivener_profile_applies_source_exclusions_and_suppresses_only_layout_body() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Profile Layout.scriv");
    for id in ["shown-scene", "excluded-scene"] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::create_dir_all(source.join("Settings/Compile Formats")).unwrap();
    fs::write(
            source.join("Profile Layout.scrivx"),
            r#"<ScrivenerProject Version="2.0"><Binder>
              <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
                <BinderItem UUID="shown-scene" Type="Text"><Title>Opening</Title><IncludeInCompile>Yes</IncludeInCompile><Children/></BinderItem>
                <BinderItem UUID="excluded-scene" Type="Text"><Title>Removed Scene</Title><IncludeInCompile>No</IncludeInCompile><Children/></BinderItem>
              </Children></BinderItem>
            </Binder><LevelTypes><Files><Type>scene-layout-type</Type></Files></LevelTypes></ScrivenerProject>"#,
        )
        .unwrap();
    fs::write(
        source.join("Settings/compile.xml"),
        r#"<CompileSettings><FormatSettings><Format ID="ebook"><SectionLayouts>
              <Type ID="scene-layout-type">scene-layout</Type>
            </SectionLayouts></Format></FormatSettings></CompileSettings>"#,
    )
    .unwrap();
    fs::write(
            source.join("Settings/Compile Formats/ebook.scrformat"),
            r#"<CompileFormat ID="ebook"><Layouts><Layout ID="scene-layout" Name="Heading only"><Include Titles="Yes" Text="No"/></Layout></Layouts></CompileFormat>"#,
        )
        .unwrap();
    fs::write(
        source.join("Files/Data/shown-scene/content.rtf"),
        r"{\rtf1\ansi PROFILEBODYMUSTBEHIDDEN}",
    )
    .unwrap();
    fs::write(
        source.join("Files/Data/excluded-scene/content.rtf"),
        r"{\rtf1\ansi SOURCEEXCLUDEDPROSE}",
    )
    .unwrap();

    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    assert_eq!(
        inventory
            .items
            .iter()
            .find(|item| item.source_document_id == "shown-scene")
            .unwrap()
            .section_type_id
            .as_deref(),
        None
    );
    assert_eq!(
        inventory.effective_section_type_id(
            inventory
                .items
                .iter()
                .find(|item| item.source_document_id == "shown-scene")
                .unwrap()
        ),
        Some("scene-layout-type")
    );
    assert_eq!(
        inventory.compile_settings.as_ref().unwrap().formats[0]
            .section_layouts
            .get("scene-layout-type")
            .map(String::as_str),
        Some("scene-layout")
    );
    assert_eq!(
        inventory.compile_settings.as_ref().unwrap().formats[0]
            .layouts
            .get("scene-layout")
            .and_then(|layout| layout.include_text),
        Some(false)
    );
    let mut plan = story_import::ScrivenerImportPlan::proposed(&inventory);
    for (id, kind) in [
        ("draft", story_import::ScrivenerDestinationKind::Chapter),
        ("shown-scene", story_import::ScrivenerDestinationKind::Scene),
        (
            "excluded-scene",
            story_import::ScrivenerDestinationKind::Scene,
        ),
    ] {
        plan.decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == id)
            .unwrap()
            .destination_kind = kind;
    }
    let mut app = WriterApp::create_project(dir.path().join("Imported"), "Profile test").unwrap();
    app.import_scrivener_inventory(
        &inventory,
        &plan,
        story_import::ScrivenerImportMode::Editable,
    )
    .unwrap();

    let scenes = app.list_scenes(false).unwrap();
    let shown = scenes
        .iter()
        .find(|scene| scene.scene.title == "Opening")
        .unwrap()
        .scene
        .id;
    let excluded = scenes
        .iter()
        .find(|scene| scene.scene.title == "Removed Scene")
        .unwrap()
        .scene
        .id;
    assert!(app.scene_is_included(shown).unwrap());
    assert!(!app.scene_is_included(excluded).unwrap());
    assert!(
        app.load_scene_text(shown)
            .unwrap()
            .0
            .contains("PROFILEBODYMUSTBEHIDDEN")
    );
    assert!(
        app.load_scene_text(excluded)
            .unwrap()
            .0
            .contains("SOURCEEXCLUDEDPROSE")
    );

    let profile = app
        .list_scrivener_edition_profiles()
        .unwrap()
        .into_iter()
        .find(|profile| profile.source_format_id == "ebook")
        .unwrap();
    let ir = app
        .compile_assembly_ir(story_core::AssemblyId(
            uuid::Uuid::parse_str(&profile.assembly_id).unwrap(),
        ))
        .unwrap();
    let mut ir = ir;
    ir.presentation = profile.presentation.clone();
    assert_eq!(
        ir.units.len(),
        1,
        "source-excluded document stays out of the assembly"
    );
    assert!(ir.presentation.include_scene_titles);
    assert_eq!(ir.presentation.suppress_body_unit_ids.len(), 1);
    let (compiled, source_map) = ir.render_markdown();
    assert!(
        compiled.contains("Opening"),
        "configured heading remains visible"
    );
    assert!(!compiled.contains("PROFILEBODYMUSTBEHIDDEN"));
    assert!(!compiled.contains("SOURCEEXCLUDEDPROSE"));
    assert!(
        source_map.is_empty(),
        "suppressed prose has no output source range"
    );
    let artifact = app
        .compile_scrivener_edition_profile_artifact(
            &profile,
            story_document::CompileFormat::Markdown,
        )
        .unwrap();
    let artifact_text = String::from_utf8(artifact.bytes).unwrap();
    assert!(artifact_text.contains("Opening"));
    assert!(!artifact_text.contains("PROFILEBODYMUSTBEHIDDEN"));
    assert!(!artifact_text.contains("SOURCEEXCLUDEDPROSE"));

    let ordinary = app
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let ordinary = String::from_utf8(ordinary.bytes).unwrap();
    assert!(ordinary.contains("PROFILEBODYMUSTBEHIDDEN"));
    assert!(!ordinary.contains("SOURCEEXCLUDEDPROSE"));
}

#[test]
fn scrivener_profile_cli_output_resolves_from_a_relative_project_path() {
    let working_directory = std::env::current_dir().unwrap();
    let dir = tempfile::tempdir_in(&working_directory).unwrap();
    let relative_temp = dir.path().strip_prefix(&working_directory).unwrap();
    let project_path = relative_temp.join("Relative Profile Project");
    assert!(!project_path.is_absolute());
    let mut app = WriterApp::create_project(&project_path, "Relative Profile").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, expected_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&expected_hash),
        "Relative project paths compile safely.",
    )
    .unwrap();
    let assembly = app.create_assembly("Relative path edition").unwrap();
    app.add_assembly_scene(assembly, scene, 0).unwrap();
    let profile = ScrivenerEditionProfile {
        version: 1,
        source_format_id: "synthetic-format".into(),
        display_name: "Synthetic format".into(),
        assembly_id: assembly.to_string(),
        presentation: story_document::CompilePresentation::default(),
        warnings: Vec::new(),
    };

    let outputs = app
        .compile_scrivener_edition_profile(
            &profile,
            story_document::CompileFormat::Markdown,
            "exports/profile-test.md",
            false,
        )
        .unwrap();
    let compiled_path = outputs
        .iter()
        .find(|path| path.extension().is_some_and(|extension| extension == "md"))
        .unwrap();
    assert!(compiled_path.is_absolute());
    assert_eq!(
        compiled_path,
        &project_path
            .canonicalize()
            .unwrap()
            .join("exports/profile-test.md")
    );
    let compiled = fs::read_to_string(compiled_path).unwrap();
    assert!(compiled.contains("Relative project paths compile safely."));
}

#[test]
fn scrivener_scene_status_respects_source_and_does_not_call_written_prose_an_idea() {
    let inventory = story_import::ScrivenerProjectInventory {
        source_path: "source.scriv".into(),
        source_fingerprint: "fingerprint".into(),
        title: "Book".into(),
        format_version: Some("2.0".into()),
        creator: None,
        project_metadata: std::collections::BTreeMap::new(),
        compile_settings: None,
        section_types: std::collections::BTreeMap::new(),
        level_types: std::collections::BTreeMap::new(),
        status_labels: std::collections::BTreeMap::from([("1".into(), "First Draft".into())]),
        items: Vec::new(),
        warnings: Vec::new(),
        unsupported: Vec::new(),
    };
    let item = |fields, synopsis, content| story_import::ScrivenerBinderItem {
        source_document_id: "source-scene".into(),
        parent_source_id: Some("chapter".into()),
        position: 0,
        title: "Imported scene".into(),
        type_code: None,
        area: "manuscript".into(),
        include_in_compile: Some(true),
        section_type_id: None,
        synopsis,
        notes_markdown: None,
        content_markdown: content,
        embedded_assets: Vec::new(),
        fields,
        unsupported: Vec::new(),
    };

    let written = item(
        std::collections::BTreeMap::new(),
        None,
        Some("A draft.".into()),
    );
    assert_eq!(
        scrivener_scene_status(&inventory, &written),
        SceneStatus::Imported
    );

    let explicitly_complete = item(
        std::collections::BTreeMap::from([("Status".into(), "Complete".into())]),
        None,
        Some("A draft.".into()),
    );
    assert_eq!(
        scrivener_scene_status(&inventory, &explicitly_complete),
        SceneStatus::Complete
    );

    let source_id_status = item(
        std::collections::BTreeMap::from([("Status".into(), "1".into())]),
        None,
        Some("A draft.".into()),
    );
    assert_eq!(
        scrivener_scene_status(&inventory, &source_id_status),
        SceneStatus::DraftComplete
    );

    let outlined = item(
        std::collections::BTreeMap::new(),
        Some("A beat".into()),
        None,
    );
    assert_eq!(
        scrivener_scene_status(&inventory, &outlined),
        SceneStatus::Outlined
    );

    let empty = item(std::collections::BTreeMap::new(), None, None);
    assert_eq!(
        scrivener_scene_status(&inventory, &empty),
        SceneStatus::Idea
    );
}

#[test]
fn scrivener_project_metadata_populates_only_available_book_fields() {
    let dir = tempfile::tempdir().unwrap();
    let inventory = story_import::ScrivenerProjectInventory {
        source_path: "source.scriv".into(),
        source_fingerprint: "fingerprint".into(),
        title: "Source folder".into(),
        format_version: Some("2.0".into()),
        creator: None,
        project_metadata: std::collections::BTreeMap::from([
            ("ProjectTitle".into(), "Metadata title".into()),
            ("Author".into(), "Ada Example".into()),
            ("EbookLanguage".into(), "fr-CA".into()),
        ]),
        compile_settings: None,
        section_types: std::collections::BTreeMap::new(),
        level_types: std::collections::BTreeMap::new(),
        status_labels: std::collections::BTreeMap::new(),
        items: Vec::new(),
        warnings: Vec::new(),
        unsupported: Vec::new(),
    };
    assert_eq!(inventory.project_title(), Some("Metadata title"));
    let project = dir.path().join("Imported");
    let app = WriterApp::create_project_from_scrivener_inventory(
        &project,
        "Chosen title",
        BookType::Fiction,
        &inventory,
    )
    .unwrap();
    let metadata = app.get_project().unwrap();
    assert_eq!(metadata.title, "Chosen title");
    assert_eq!(metadata.author, "Ada Example");
    assert_eq!(metadata.language_code, "fr-CA");
    drop(app);
    let reopened = WriterApp::open_project(project).unwrap();
    assert_eq!(reopened.get_project().unwrap().author, "Ada Example");

    let inventory_without_author = story_import::ScrivenerProjectInventory {
        project_metadata: std::collections::BTreeMap::new(),
        ..inventory
    };
    let app = WriterApp::create_project_from_scrivener_inventory(
        dir.path().join("No Author"),
        "Untitled source",
        BookType::Fiction,
        &inventory_without_author,
    )
    .unwrap();
    assert!(app.get_project().unwrap().author.is_empty());
}
