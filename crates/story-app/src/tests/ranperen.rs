use super::*;

#[test]
fn ranperen_character_mentions_match_multiple_whole_names_without_creating_combined_names() {
    let first = CharacterId::new();
    let second = CharacterId::new();
    let known = BTreeMap::from([
        (ranperen_entity_key("Ada Lovelace"), first),
        (ranperen_entity_key("Grace Hopper"), second),
    ]);
    assert_eq!(
        ranperen_character_mentions("Ada Lovelace Grace Hopper", &known),
        vec![first, second]
    );
    assert!(ranperen_character_mentions("Ada Lovelace-Smith", &known).is_empty());
}

#[test]
fn ranperen_import_maps_synthetic_planning_rows_and_keeps_source_read_only() {
    use std::io::Write;
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("fixture.ods");
    let xml = r#"<document-content xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><table:table table:name="Arc"><table:table-row><table:table-cell office:value-type="string"><text:p>Scene Description</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Act</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Chapter</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Major</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>POV</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Purpose</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell office:value-type="string"><text:p>Crossing the bridge</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Act One</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Chapter One</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Ada Lovelace; Grace Hopper; Mary Jackson</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Ada Lovelace</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Introduce the alliance</text:p></table:table-cell></table:table-row></table:table><table:table table:name="General"><table:table-row><table:table-cell office:value-type="string"><text:p>Full Name</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Nickname</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell office:value-type="string"><text:p>Ada Lovelace</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Ada</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell office:value-type="string"><text:p>Grace Hopper</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>Grace</text:p></table:table-cell></table:table-row></table:table><table:table table:name="Notes on Format"><table:table-row><table:table-cell office:value-type="string"><text:p>Keep the notes</text:p></table:table-cell></table:table-row></table:table></document-content>"#;
    let xml = xml.replace(
        "<table:table table:name=\"Arc\"><table:table-row>",
        "<table:table table:name=\"Arc\"><table:table-row><table:table-cell office:value-type=\"string\"><text:p>Timeline</text:p></table:table-cell></table:table-row><table:table-row>",
    );
    let xml = xml
        .replace(
            "<text:p>Purpose</text:p></table:table-cell></table:table-row><table:table-row>",
            "<text:p>Purpose</text:p></table:table-cell><table:table-cell office:value-type=\"string\"><text:p>Conflict / Conflict Type</text:p></table:table-cell></table:table-row><table:table-row>",
        )
        .replace(
            "<text:p>Introduce the alliance</text:p></table:table-cell></table:table-row>",
            "<text:p>Introduce the alliance</text:p></table:table-cell><table:table-cell office:value-type=\"string\"><text:p>External: river flood</text:p></table:table-cell></table:table-row>",
        );
    {
        let file = fs::File::create(&source).unwrap();
        let mut archive = zip::ZipWriter::new(file);
        let options = zip::write::FileOptions::default();
        archive.start_file("content.xml", options).unwrap();
        archive.write_all(xml.as_bytes()).unwrap();
        archive.finish().unwrap();
    }
    let original = fs::read(&source).unwrap();
    let workbook = story_import::inspect_ranperen_workbook(&source).unwrap();
    let project = root.path().join("project");
    let mut app = WriterApp::create_project(&project, "Synthetic planning import").unwrap();
    let result = app.import_ranperen_workbook(&workbook).unwrap();
    assert_eq!(result.status, "incomplete");
    assert!(result.warnings.iter().any(|warning| {
        warning.contains("Mary Jackson")
            && warning.contains("Major")
            && warning.contains("name-only dossier was created")
    }));
    assert_eq!(result.scenes.len(), 1);
    assert_eq!(result.characters, 3);
    assert_eq!(result.source_rows, 5);
    let source_reference = app
        .list_reading_documents()
        .unwrap()
        .into_iter()
        .find(|document| document.title.starts_with("Ranperen source workbook"))
        .unwrap();
    assert_eq!(source_reference.media_type, "text/plain");
    assert_eq!(
        source_reference.original_source_media_type.as_deref(),
        Some("application/vnd.oasis.opendocument.spreadsheet")
    );
    assert_eq!(
        fs::read(
            project.join(
                source_reference
                    .original_source_relative_path
                    .as_ref()
                    .unwrap()
            )
        )
        .unwrap(),
        fs::read(&source).unwrap()
    );
    assert!(
        source_reference
            .extracted_text
            .contains("Column 1: Timeline")
    );
    let reopened_reference = app.get_reading_document(source_reference.id).unwrap();
    assert_eq!(
        fs::read(
            project.join(
                reopened_reference
                    .original_source_relative_path
                    .as_ref()
                    .unwrap()
            )
        )
        .unwrap(),
        fs::read(&source).unwrap()
    );
    assert!(
        reopened_reference
            .extracted_text
            .contains("Column 1: Timeline")
    );
    let scene = app.get_scene_metadata(result.scenes[0]).unwrap();
    assert_eq!(scene.title, "Crossing the bridge");
    assert_eq!(scene.purpose, "Introduce the alliance");
    assert!(
        app.scene_custom_field_values(result.scenes[0])
            .unwrap()
            .iter()
            .any(|(definition, value)| {
                definition.name == "Source Conflict Type"
                    && value == &Some(story_core::FieldValue::Text("External: river flood".into()))
            })
    );
    assert_eq!(app.list_structural_nodes().unwrap().len(), 2);
    assert_eq!(fs::read(&source).unwrap(), original);
    app.validate_project().unwrap();
    drop(app);
    let restored = WriterApp::open_project(&project).unwrap();
    restored.validate_project().unwrap();
    assert_eq!(restored.list_scenes(false).unwrap().len(), 1);
    let imported_characters = restored.list_characters().unwrap();
    assert_eq!(imported_characters.len(), 3);
    let mary = imported_characters
        .iter()
        .find(|character| character.name == "Mary Jackson")
        .expect("scene-only character is retained as a name-only dossier");
    let mut actual = restored
        .scene_character_participation(result.scenes[0])
        .unwrap();
    actual.sort_by_key(|(id, _)| id.to_string());
    let mut expected = vec![
        (
            imported_characters[0].id,
            story_core::ParticipationRole::Pov,
        ),
        (
            imported_characters[1].id,
            story_core::ParticipationRole::Major,
        ),
        (mary.id, story_core::ParticipationRole::Major),
    ];
    expected.sort_by_key(|(id, _)| id.to_string());
    assert_eq!(actual, expected);
    assert_eq!(
        restored
            .get_scene_metadata(result.scenes[0])
            .unwrap()
            .purpose,
        "Introduce the alliance"
    );
    assert!(
        restored
            .scene_custom_field_values(result.scenes[0])
            .unwrap()
            .iter()
            .any(|(definition, value)| {
                definition.name == "Source Conflict Type"
                    && value == &Some(story_core::FieldValue::Text("External: river flood".into()))
            })
    );
}
