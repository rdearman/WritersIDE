const MAX_PARALLEL_PTY_TESTS: usize = 4;
static ACTIVE_PTY_TESTS: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
static PTY_TEST_AVAILABLE: std::sync::Condvar = std::sync::Condvar::new();

#[cfg(target_os = "linux")]
#[test]
fn production_pty_inspects_docx_review_from_the_review_menu() {
    let _guard = lock_pty_test();
    use std::fs;
    use std::io::Write;
    use std::process::Command;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    fs::create_dir_all(&home).unwrap();
    let project = root.path().join("DOCX Review Project");
    story_app::WriterApp::create_project(&project, "DOCX Review Project").unwrap();
    let docx = fs::File::create(home.join("review.docx")).unwrap();
    let mut archive = zip::ZipWriter::new(docx);
    archive
        .start_file("word/document.xml", zip::write::FileOptions::default())
        .unwrap();
    archive
        .write_all(
            b"<w:document><w:body><w:p><w:r><w:t>The </w:t></w:r><w:del><w:r><w:delText>old</w:delText></w:r></w:del><w:ins><w:r><w:t>new</w:t></w:r></w:ins><w:r><w:t> door.</w:t></w:r></w:p></w:body></w:document>",
        )
        .unwrap();
    archive
        .start_file("word/comments.xml", zip::write::FileOptions::default())
        .unwrap();
    archive
        .write_all(
            b"<w:comments><w:comment w:id=\"4\" w:author=\"Editor\"><w:p><w:r><w:t>A curious note</w:t></w:r></w:p></w:comment></w:comments>",
        )
        .unwrap();
    archive.finish().unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("docx-review-inspect")
        .output()
        .expect("inspect a synthetic DOCX through the production terminal PTY");
    assert!(
        result.status.success(),
        "DOCX review inspection PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_runs_external_plugin_and_restores_authoring_terminal() {
    let _guard = lock_pty_test();
    use std::collections::BTreeSet;
    use std::fs;
    use std::process::Command;
    use story_plugin_host::{PermissionRequest, PluginHost};

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let project = root.path().join("Plugin PTY Project");
    let mut app = story_app::WriterApp::create_project(&project, "Plugin PTY Project").unwrap();
    let plotline_id = app.create_plotline("Synthetic Crown Plot").unwrap();
    let scene_id = app
        .create_scenes_batch_at_outline_parent(
            Some((story_storage::OutlineParent::Book, 0)),
            &["Arrival".to_owned()],
        )
        .unwrap()[0];
    app.update_scene_synopses(&[scene_id], "A guest reaches the station.")
        .unwrap();
    drop(app);
    fs::create_dir_all(&home).unwrap();
    let plugin_root = project.join(".writers-ide/plugins/example-pty");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.pty"
name = "Example PTY Plugin"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "main.py"

[[commands]]
id = "write-marker"
label = "Write a marker"
menu = "outline"
terminal_access = true
requires = ["plotline.read", "outline.read"]

[[permissions]]
capability = "plotline.read"
scope = "current_project"
reason = "Resolve a Character's existing primary plotline"

[[permissions]]
capability = "outline.read"
scope = "current_project"
reason = "Summarise the author's active project outline"
"#,
    )
    .unwrap();
    fs::write(
        plugin_root.join("main.py"),
        "import json, os, pathlib, sys\nfrom wide_plugin_api import parse_request, project_outline, project_plotlines, response\nrequest = parse_request(sys.stdin.readline())\ndata = pathlib.Path(os.environ['WIDE_PLUGIN_DATA_DIR'])\n(data / 'ran.txt').write_text(request['command_id'], encoding='utf-8')\n(data / 'plotlines.json').write_text(json.dumps(project_plotlines(request)), encoding='utf-8')\n(data / 'outline.json').write_text(json.dumps(project_outline(request)), encoding='utf-8')\nwith open('/dev/tty', 'w', encoding='utf-8') as terminal:\n    terminal.write('PLUGIN-INTERACTIVE-TTY\\n')\n    terminal.flush()\nprint(json.dumps(response(message='PLUGIN-PTY-COMPLETED')))\n",
    )
    .unwrap();
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../plugins/sdk/python/wide_plugin_api.py"),
        plugin_root.join("wide_plugin_api.py"),
    )
    .unwrap();
    let plugin_config = home.join("config/writers-ide/plugins.toml");
    let plugin_data = home.join("data/writers-ide/plugin-data");
    let mut host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        plugin_config.clone(),
        plugin_data.clone(),
    )
    .unwrap();
    host.review_permissions(
        "example.pty",
        &[
            PermissionRequest {
                capability: "plotline.read".into(),
                scope: "current_project".into(),
                reason: "Resolve a Character's existing primary plotline".into(),
            },
            PermissionRequest {
                capability: "outline.read".into(),
                scope: "current_project".into(),
                reason: "Summarise the author's active project outline".into(),
            },
        ]
        .into_iter()
        .collect::<BTreeSet<_>>(),
        true,
    )
    .unwrap();
    host.set_command_shortcut("example.pty", "write-marker", Some("Alt+G".into()))
        .unwrap();
    drop(host);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("plugin-run-context-menu")
        .output()
        .expect("run external plugin through the production terminal PTY");
    assert!(
        result.status.success(),
        "plugin PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(plugin_data.join("example.pty/ran.txt")).unwrap(),
        "write-marker",
        "the trusted plugin executed through the documented IPC boundary"
    );
    let plotline_context: serde_json::Value =
        serde_json::from_slice(&fs::read(plugin_data.join("example.pty/plotlines.json")).unwrap())
            .unwrap();
    assert_eq!(plotline_context.as_array().unwrap().len(), 1);
    assert_eq!(plotline_context[0]["id"], plotline_id.to_string());
    assert_eq!(plotline_context[0]["name"], "Synthetic Crown Plot");
    assert_eq!(plotline_context[0]["scene_count"], 0);
    let outline_context: serde_json::Value =
        serde_json::from_slice(&fs::read(plugin_data.join("example.pty/outline.json")).unwrap())
            .unwrap();
    assert_eq!(outline_context.as_array().unwrap().len(), 1);
    assert_eq!(outline_context[0]["id"], scene_id.to_string());
    assert_eq!(outline_context[0]["title"], "Arrival");
    assert_eq!(
        outline_context[0]["synopsis"],
        "A guest reaches the station."
    );
    assert_eq!(outline_context[0]["parent"]["type"], "book");
    assert_eq!(outline_context[0]["position"], 0);
    let host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        plugin_config,
        plugin_data.clone(),
    )
    .unwrap();
    assert_eq!(host.local_ai_model(), Some("qwen2.5:14b"));
    assert!(host.is_uninstalled("example.pty"));
    let settings = host.settings("example.pty").unwrap();
    assert!(!settings.enabled);
    assert!(settings.grants.is_empty());
    assert!(plugin_root.join("main.py").is_file());
    assert_eq!(
        fs::read_to_string(plugin_data.join("example.pty/ran.txt")).unwrap(),
        "write-marker",
        "removing a plugin from WIDE preserves its plugin-owned data"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_plugin_ai_requires_consent_and_can_be_cancelled() {
    let _guard = lock_pty_test();
    use std::collections::BTreeSet;
    use std::fs;
    use std::process::Command;
    use story_plugin_host::{PermissionRequest, PluginHost};

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let project = root.path().join("Plugin AI Consent Project");
    let mut app =
        story_app::WriterApp::create_project(&project, "Plugin AI Consent Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Synthetic provider source.")
        .unwrap();
    drop(app);
    fs::create_dir_all(&home).unwrap();
    let plugin_root = project.join(".writers-ide/plugins/local-ai-selection-summary");
    fs::create_dir_all(&plugin_root).unwrap();
    let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../plugins/examples/local-ai-selection-summary");
    for file in ["plugin.toml", "main.py"] {
        fs::copy(example.join(file), plugin_root.join(file)).unwrap();
    }
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../plugins/sdk/python/wide_plugin_api.py"),
        plugin_root.join("wide_plugin_api.py"),
    )
    .unwrap();
    let mut host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        home.join("config/writers-ide/plugins.toml"),
        home.join("data/writers-ide/plugin-data"),
    )
    .unwrap();
    host.review_permissions(
        "wide.example.local-ai-selection-summary",
        &BTreeSet::from([
            PermissionRequest {
                capability: "selection.read".into(),
                scope: "selection".into(),
                reason: "Prepare a summary of the passage explicitly selected by the author".into(),
            },
            PermissionRequest {
                capability: "ai.generate".into(),
                scope: "local_provider".into(),
                reason:
                    "Ask WIDE to broker an optional local-model summary after a second confirmation"
                        .into(),
            },
        ]),
        true,
    )
    .unwrap();
    drop(host);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("plugin-ai-preview")
        .output()
        .expect("exercise local AI consent in the production terminal");
    assert!(
        result.status.success(),
        "plugin AI consent PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let app = story_app::WriterApp::open_project(&project).unwrap();
    let (text, _) = app.load_scene_text(scene).unwrap();
    assert_eq!(text, "Synthetic provider source.");
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_previews_and_applies_undoable_plugin_buffer_insertion() {
    let _guard = lock_pty_test();
    use std::collections::BTreeSet;
    use std::fs;
    use std::process::Command;
    use story_core::CharacterRelationship;
    use story_core::{
        CustomFieldDefinition, CustomFieldOwner, CustomFieldOwnerKind, FieldId, FieldType,
        FieldValue,
    };
    use story_plugin_host::{PermissionRequest, PluginHost};

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let project = root.path().join("Plugin Insert Project");
    let mut app = story_app::WriterApp::create_project(&project, "Plugin Insert Project").unwrap();
    let mara = app.create_character("Mara Venn").unwrap();
    let orin = app.create_character("Orin Hale").unwrap();
    app.set_character_relationship(&CharacterRelationship {
        source_character_id: mara,
        target_character_id: orin,
        public_relationship: "former colleagues".into(),
        private_attitude: "Mara distrusts Orin".into(),
        hidden_agenda: "Protect the atlas".into(),
        leverage: "Knows his old route".into(),
        trust: Some(25),
        notes: "Synthetic directional test record".into(),
    })
    .unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let field = CustomFieldDefinition {
        id: FieldId::new(),
        name: "Scene plan note".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&field, &[CustomFieldOwnerKind::Scene])
        .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Scene(scene),
        field.id,
        &FieldValue::Text("Protect the atlas".into()),
    )
    .unwrap();
    let character_field = CustomFieldDefinition {
        id: FieldId::new(),
        name: "Faction".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&character_field, &[CustomFieldOwnerKind::Character])
        .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Character(mara),
        character_field.id,
        &FieldValue::Text("Harbour Office".into()),
    )
    .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate was open.")
        .unwrap();
    app.update_scene_synopses(&[scene], "Mara discovers the hidden map.")
        .unwrap();
    drop(app);
    fs::create_dir_all(&home).unwrap();
    let plugin_root = project.join(".writers-ide/plugins/example-insert");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::write(
        plugin_root.join("wide_plugin_api.py"),
        include_str!("../../../plugins/sdk/python/wide_plugin_api.py"),
    )
    .unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.insert"
name = "Example Insert"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "main.py"

[[commands]]
id = "insert-text"
label = "Insert Text"
contexts = ["manuscript"]
requires = ["manuscript.insert"]

[[commands]]
id = "read-selection"
label = "Read Selection"
contexts = ["manuscript"]
requires = ["selection.read"]

[[commands]]
id = "read-cast"
label = "Read Cast"
requires = ["character.read"]

[[commands]]
id = "read-cast-metadata"
label = "Read Character Metadata"
requires = ["character.read"]

[[commands]]
id = "read-relationships"
label = "Read Relationships"
requires = ["character.relationship.read"]

[[commands]]
id = "read-scene"
label = "Read Current Scene"
contexts = ["manuscript"]
requires = ["scene.read"]

[[commands]]
id = "read-outline"
label = "Read Outline"
requires = ["outline.read"]

[[commands]]
id = "create-character"
label = "Create Character"
requires = ["character.create"]

[[commands]]
id = "import-cast"
label = "Import Cast"
requires = ["character.create"]

[[commands]]
id = "update-character"
label = "Update Character"
contexts = ["characters"]
requires = ["character.update"]

[[commands]]
id = "update-custom-metadata"
label = "Update Character Metadata"
contexts = ["characters"]
requires = ["metadata.read", "metadata.write"]

[[commands]]
id = "associate-character"
label = "Associate Character"
requires = ["character.read", "association.create"]

[[commands]]
id = "associate-cast"
label = "Associate Cast with Scene"
contexts = ["manuscript"]
requires = ["character.read", "association.create"]

[[commands]]
id = "create-section"
label = "Create Outline"
contexts = ["outline"]
requires = ["outline.create"]

[[commands]]
id = "move-outline-later"
label = "Move Outline Later"
contexts = ["outline"]
requires = ["outline.move"]

[[commands]]
id = "update-relationship"
label = "Update Relationship"
contexts = ["manuscript"]
requires = ["character.read", "character.relationship.write"]

[[commands]]
id = "import-relationships"
label = "Import Relationships"
contexts = ["characters"]
requires = ["character.read", "character.relationship.write"]

[[commands]]
id = "replace-selection"
label = "Replace Selection"
contexts = ["manuscript"]
requires = ["selection.read", "manuscript.replace"]

[[permissions]]
capability = "manuscript.insert"
scope = "active_buffer"
reason = "Insert text at the current manuscript cursor"

[[permissions]]
capability = "selection.read"
scope = "selection"
reason = "Read the author's selected passage"

[[permissions]]
capability = "character.read"
scope = "current_project"
reason = "Read character dossiers for duplicate detection"

[[permissions]]
capability = "character.relationship.read"
scope = "current_project"
reason = "Read sparse directed relationships for this project"

[[permissions]]
capability = "scene.read"
scope = "active_scene"
reason = "Read current Scene planning metadata without manuscript prose"

[[permissions]]
capability = "outline.read"
scope = "current_project"
reason = "Read structural outline metadata without manuscript prose"

[[permissions]]
capability = "character.create"
scope = "current_project"
reason = "Import a generated cast through WIDE's validated transaction"

[[permissions]]
capability = "character.update"
scope = "current_project"
reason = "Update selected Character dossier fields through WIDE"

[[permissions]]
capability = "metadata.read"
scope = "active_entity"
reason = "Read typed custom metadata for the selected Character"

[[permissions]]
capability = "metadata.write"
scope = "active_entity"
reason = "Update typed custom metadata for the selected Character through WIDE"

[[permissions]]
capability = "association.create"
scope = "active_scene"
reason = "Associate an existing Character with the focused Scene after review"

[[permissions]]
capability = "outline.create"
scope = "selected_outline_parent"
reason = "Propose one structural item beneath the selected Outline parent"

[[permissions]]
capability = "outline.move"
scope = "selected_outline_item"
reason = "Propose moving the selected Outline item one position later"

[[permissions]]
capability = "character.relationship.write"
scope = "current_project"
reason = "Propose one directional Character relationship update through WIDE"

[[permissions]]
capability = "manuscript.replace"
scope = "active_selection"
reason = "Replace only the selected text after author review"
"#,
    )
    .unwrap();
    fs::write(
        plugin_root.join("main.py"),
        r#"from wide_plugin_api import associate_characters_with_scene, create_character_batch, create_outline_items, move_outline_item, set_character_relationship_batch, serve

def handle(request):
    context = request["context"]
    command_id = request["command_id"]
    if command_id == "read-selection":
        return {"message": "SELECTION:" + context["values"]["selected_text"]}
    if command_id == "read-cast":
        names = ",".join(character["full_name"] for character in context["values"]["characters"])
        buffer_id = str(context.get("buffer_id") or "none")
        return {"message": "CAST:" + names + ":BUFFER:" + buffer_id}
    if command_id == "read-cast-metadata":
        character = next(
            item for item in context["values"]["characters"] if item["full_name"] == "Mara Venn"
        )
        field = next(
            item for item in character["custom_metadata"] if item[0]["name"] == "Faction"
        )
        return {"message": "CASTMETA:" + field[1]["Text"]}
    if command_id == "read-relationships":
        relationships = context["values"]["relationships"]
        labels = ",".join(
            relationship["public_relationship"] for relationship in relationships
        )
        return {"message": "RELATIONSHIPS:" + labels}
    if command_id == "read-scene":
        buffer_id = str(context.get("buffer_id") or "none")
        custom_value = next(
            metadata[1]["Text"]
            for metadata in context["values"]["scene"]["custom_metadata"]
            if metadata[0]["name"] == "Scene plan note"
        )
        return {"message": "SCENE:CUSTOM:" + custom_value + ":BUFFER:" + buffer_id}
    if command_id == "read-outline":
        items = context["values"]["outline"]["items"]
        titles = ",".join(item["title"] for item in items)
        buffer_id = str(context.get("buffer_id") or "none")
        return {"message": "OUTLINE:" + titles + ":BUFFER:" + buffer_id}
    if command_id == "create-character":
        return {
            "message": "Ready to create Nadia Vale",
            "proposals": [{
                "type": "create_character",
                "project_id": context["project_id"],
                "expected_project_revision": context["project_revision"],
                "name": "Nadia Vale",
                "fields": {
                    "preferred_name": "Nadia",
                    "aliases": ["The Keeper"],
                    "description": "Synthetic plugin acceptance character",
                    "goals": "Find the hidden ledger",
                    "role": "supporting",
                },
            }],
        }
    if command_id == "import-cast":
        proposals = create_character_batch(
            project_id=context["project_id"],
            expected_project_revision=context["project_revision"],
            characters=[
                {
                    "name": "Petra Vale",
                    "fields": {
                        "preferred_name": "Petra",
                        "aliases": ["The Cartographer"],
                        "description": "Synthetic batch-import character",
                        "goals": "Map the flooded archive",
                        "role": "supporting",
                    },
                },
                {
                    "name": "Jalen Orr",
                    "fields": {
                        "preferred_name": "Jalen",
                        "description": "Synthetic second cast member",
                        "goals": "Protect the survey",
                        "role": "major",
                    },
                },
            ],
        )
        return {"message": "Ready to import the generated cast", "proposals": proposals}
    if command_id == "update-character":
        return {
            "message": "Ready to update the selected Character dossier",
            "proposals": [{
                "type": "update_character",
                "project_id": context["project_id"],
                "expected_project_revision": context["project_revision"],
                "character_id": context["values"]["character_id"],
                "fields": {
                    "goals": "Find the hidden ledger",
                    "primary_plotline_id": None,
                },
            }],
        }
    if command_id == "update-custom-metadata":
        field = next(
            item[0] for item in context["values"]["custom_metadata"]
            if item[0]["name"] == "Faction"
        )
        return {
            "message": "Ready to update selected Character metadata",
            "proposals": [{
                "type": "set_custom_metadata",
                "project_id": context["project_id"],
                "expected_project_revision": context["project_revision"],
                "owner_kind": context["values"]["metadata_owner_kind"],
                "owner_id": context["values"]["metadata_owner_id"],
                "field_id": field["id"],
                "value": {"Text": "Tower Guard"},
            }],
        }
    if command_id == "associate-character":
        character = next(
            item for item in context["values"]["characters"] if item["full_name"] == "Mara Venn"
        )
        return {
            "message": "Ready to associate Mara with this Scene",
            "proposals": [{
                "type": "associate_character",
                "project_id": context["project_id"],
                "expected_project_revision": context["project_revision"],
                "scene_id": context["scene_id"],
                "character_id": character["id"],
            }],
        }
    if command_id == "associate-cast":
        names = {"Petra Vale", "Jalen Orr"}
        character_ids = [
            item["id"] for item in context["values"]["characters"]
            if item["full_name"] in names
        ]
        proposal = associate_characters_with_scene(
            project_id=context["project_id"],
            expected_project_revision=context["project_revision"],
            scene_id=context["scene_id"],
            character_ids=character_ids,
        )
        return {"message": "Ready to associate the imported cast", "proposals": [proposal]}
    if command_id == "create-section":
        return {
            "message": "Ready to create a mixed outline batch",
            "proposals": create_outline_items(
                project_id=context["project_id"],
                expected_project_revision=context["project_revision"],
                parent_id=context["values"]["outline_parent_id"],
                items=[
                    {"kind": "section", "title": "Plugin Arc", "synopsis": "Created through the external plugin."},
                    {"kind": "chapter", "title": "Plugin Aftermath", "synopsis": "A second item in the atomic proposal."},
                ],
            ),
        }
    if command_id == "move-outline-later":
        return {
            "message": "Ready to move the captured Outline item",
            "proposals": [move_outline_item(
                project_id=context["project_id"],
                expected_project_revision=context["project_revision"],
                selected_item_id=context["values"]["outline_selected_item_id"],
                direction="later",
            )],
        }
    if command_id == "update-relationship":
        source = next(item for item in context["values"]["characters"] if item["full_name"] == "Mara Venn")
        target = next(item for item in context["values"]["characters"] if item["full_name"] == "Orin Hale")
        return {
            "message": "Ready to update Mara's view of Orin",
            "proposals": [{
                "type": "set_character_relationship",
                "project_id": context["project_id"],
                "expected_project_revision": context["project_revision"],
                "source_character_id": source["id"],
                "target_character_id": target["id"],
                "public_relationship": "former allies",
                "private_attitude": "Mara distrusts Orin's offer",
                "hidden_agenda": "Protect the atlas",
                "leverage": "The old harbour route",
                "trust": -25,
                "notes": "Updated through the external plugin.",
            }],
        }
    if command_id == "import-relationships":
        by_name = {item["full_name"]: item["id"] for item in context["values"]["characters"]}
        return {
            "message": "Ready to import directed relationships",
            "proposals": set_character_relationship_batch(
                project_id=context["project_id"],
                expected_project_revision=context["project_revision"],
                relationships=[
                    {
                        "source_character_id": by_name["Mara Venn"],
                        "target_character_id": by_name["Nadia Vale"],
                        "public_relationship": "protective",
                        "private_attitude": "Mara guards Nadia",
                        "trust": 55,
                    },
                    {
                        "source_character_id": by_name["Orin Hale"],
                        "target_character_id": by_name["Jalen Orr"],
                        "public_relationship": "owes debt",
                        "private_attitude": "Orin avoids the debt",
                        "trust": -20,
                    },
                ],
            ),
        }
    if command_id == "replace-selection":
        proposal = {
            "type": "replace_text",
            "project_id": context["project_id"],
            "expected_project_revision": context["project_revision"],
            "buffer_id": context["buffer_id"],
            "expected_revision": context["document_revision"],
            "start_byte": context["values"]["selection_start_byte"],
            "end_byte": context["values"]["selection_end_byte"],
            "text": "Quietly The gate was closed.",
        }
        return {"message": "Ready to replace selected text", "proposals": [proposal]}
    proposal = {
        "type": "insert_text",
        "project_id": context["project_id"],
        "expected_project_revision": context["project_revision"],
        "buffer_id": context["buffer_id"],
        "expected_revision": context["document_revision"],
        "byte_offset": context["values"]["cursor_byte"],
        "text": "Quietly ",
    }
    return {"message": "Ready to insert", "proposals": [proposal]}

if __name__ == "__main__":
    raise SystemExit(serve(handle))
"#,
    )
    .unwrap();
    let mut host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        home.join("config/writers-ide/plugins.toml"),
        home.join("data/writers-ide/plugin-data"),
    )
    .unwrap();
    let permission = PermissionRequest {
        capability: "manuscript.insert".into(),
        scope: "active_buffer".into(),
        reason: "Insert text at the current manuscript cursor".into(),
    };
    let selection_permission = PermissionRequest {
        capability: "selection.read".into(),
        scope: "selection".into(),
        reason: "Read the author's selected passage".into(),
    };
    let character_permission = PermissionRequest {
        capability: "character.read".into(),
        scope: "current_project".into(),
        reason: "Read character dossiers for duplicate detection".into(),
    };
    let relationship_permission = PermissionRequest {
        capability: "character.relationship.read".into(),
        scope: "current_project".into(),
        reason: "Read sparse directed relationships for this project".into(),
    };
    let replace_permission = PermissionRequest {
        capability: "manuscript.replace".into(),
        scope: "active_selection".into(),
        reason: "Replace only the selected text after author review".into(),
    };
    let scene_permission = PermissionRequest {
        capability: "scene.read".into(),
        scope: "active_scene".into(),
        reason: "Read current Scene planning metadata without manuscript prose".into(),
    };
    let outline_permission = PermissionRequest {
        capability: "outline.read".into(),
        scope: "current_project".into(),
        reason: "Read structural outline metadata without manuscript prose".into(),
    };
    let create_character_permission = PermissionRequest {
        capability: "character.create".into(),
        scope: "current_project".into(),
        reason: "Import a generated cast through WIDE's validated transaction".into(),
    };
    let update_character_permission = PermissionRequest {
        capability: "character.update".into(),
        scope: "current_project".into(),
        reason: "Update selected Character dossier fields through WIDE".into(),
    };
    let metadata_read_permission = PermissionRequest {
        capability: "metadata.read".into(),
        scope: "active_entity".into(),
        reason: "Read typed custom metadata for the selected Character".into(),
    };
    let metadata_write_permission = PermissionRequest {
        capability: "metadata.write".into(),
        scope: "active_entity".into(),
        reason: "Update typed custom metadata for the selected Character through WIDE".into(),
    };
    let association_permission = PermissionRequest {
        capability: "association.create".into(),
        scope: "active_scene".into(),
        reason: "Associate an existing Character with the focused Scene after review".into(),
    };
    let outline_create_permission = PermissionRequest {
        capability: "outline.create".into(),
        scope: "selected_outline_parent".into(),
        reason: "Propose one structural item beneath the selected Outline parent".into(),
    };
    let outline_move_permission = PermissionRequest {
        capability: "outline.move".into(),
        scope: "selected_outline_item".into(),
        reason: "Propose moving the selected Outline item one position later".into(),
    };
    let relationship_write_permission = PermissionRequest {
        capability: "character.relationship.write".into(),
        scope: "current_project".into(),
        reason: "Propose one directional Character relationship update through WIDE".into(),
    };
    host.review_permissions(
        "example.insert",
        &BTreeSet::from([
            permission,
            selection_permission,
            character_permission,
            relationship_permission,
            replace_permission,
            scene_permission,
            outline_permission,
            create_character_permission,
            update_character_permission,
            metadata_read_permission,
            metadata_write_permission,
            association_permission,
            outline_create_permission,
            outline_move_permission,
            relationship_write_permission,
        ]),
        true,
    )
    .unwrap();
    drop(host);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("plugin-insert")
        .output()
        .expect("run external insertion plugin through the production terminal PTY");
    assert!(
        result.status.success(),
        "plugin insertion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = story_app::WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Quietly The gate was closed.",
        "the approved insert and exact-selection replacement proposals should persist"
    );
    assert!(
        reopened
            .list_characters()
            .unwrap()
            .iter()
            .any(|character| character.name == "Nadia")
    );
    let cast_names = reopened
        .list_characters()
        .unwrap()
        .into_iter()
        .map(|character| character.name)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(cast_names.contains("Nadia"));
    assert!(cast_names.contains("Petra"));
    assert!(cast_names.contains("Jalen"));
    let associations = reopened.scene_character_participation(scene).unwrap();
    assert_eq!(associations.len(), 3);
    assert!(
        associations
            .iter()
            .all(|(_, role)| *role == story_core::ParticipationRole::Mentioned)
    );
    let associated_names = associations
        .iter()
        .map(|(id, _)| reopened.get_character(*id).unwrap().full_name)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        associated_names,
        std::collections::BTreeSet::from([
            "Jalen Orr".to_string(),
            "Mara Venn".to_string(),
            "Petra Vale".to_string(),
        ]),
        "the accepted and redone plugin association batch persists on the captured Scene"
    );
    let relationship = reopened
        .character_relationships(mara)
        .unwrap()
        .into_iter()
        .find(|relationship| relationship.target_character_id == orin)
        .expect("accepted plugin relationship persists");
    assert_eq!(relationship.private_attitude, "Mara distrusts Orin's offer");
    assert_eq!(relationship.trust, Some(-25));
    assert_eq!(
        reopened.get_character(mara).unwrap().goals,
        "Find the hidden ledger",
        "the approved plugin dossier update survives undo/redo and project reopening"
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(mara))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.name == "Faction")
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Text("Tower Guard".into())),
        "the plugin's typed metadata proposal survives save/reopen"
    );
    let plugin_items = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| matches!(node.title.as_str(), "Plugin Arc" | "Plugin Aftermath"))
        .collect::<Vec<_>>();
    assert_eq!(plugin_items.len(), 2, "both approved outline items persist");
    assert_eq!(plugin_items[0].title, "Plugin Aftermath");
    assert_eq!(plugin_items[0].kind, "chapter");
    assert_eq!(plugin_items[0].parent_id, Some(section));
    assert_eq!(
        plugin_items[0].synopsis,
        "A second item in the atomic proposal."
    );
    assert_eq!(plugin_items[1].title, "Plugin Arc");
    assert_eq!(plugin_items[1].kind, "section");
    assert_eq!(plugin_items[1].parent_id, Some(section));
    assert!(plugin_items[0].position < plugin_items[1].position);
    assert_eq!(
        plugin_items[1].synopsis,
        "Created through the external plugin."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_previews_and_applies_selected_plugin_outline_movement() {
    let _guard = lock_pty_test();
    use std::collections::BTreeSet;
    use std::fs;
    use std::process::Command;
    use story_plugin_host::{PermissionRequest, PluginHost};

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let project = root.path().join("Plugin Outline Move");
    let mut app = story_app::WriterApp::create_project(&project, "Plugin Outline Move").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let first = app.create_chapter(Some(section), "Move One", 0).unwrap();
    let second = app.create_chapter(Some(section), "Move Two", 1).unwrap();
    drop(app);

    fs::create_dir_all(&home).unwrap();
    let plugin_root = project.join(".writers-ide/plugins/example-outline-move");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../plugins/sdk/python/wide_plugin_api.py"),
        plugin_root.join("wide_plugin_api.py"),
    )
    .unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.outline-move"
name = "Outline Move Example"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "main.py"

[[commands]]
id = "move-later"
label = "Move Outline Later"
contexts = ["outline"]
requires = ["outline.move"]

[[commands]]
id = "duplicate-subtree"
label = "Duplicate Subtree"
contexts = ["outline"]
requires = ["outline.duplicate"]

[[commands]]
id = "convert-to-section"
label = "Convert to Section"
contexts = ["outline"]
requires = ["outline.convert"]

[[permissions]]
capability = "outline.move"
scope = "selected_outline_item"
reason = "Move the selected outline item one position later"

[[permissions]]
capability = "outline.duplicate"
scope = "selected_outline_item"
reason = "Duplicate the selected Section or Chapter subtree"

[[permissions]]
capability = "outline.convert"
scope = "selected_outline_item"
reason = "Convert the selected Section or Chapter subtree"
"#,
    )
    .unwrap();
    fs::write(
        plugin_root.join("main.py"),
        r#"from wide_plugin_api import convert_outline_subtree, duplicate_outline_subtree, move_outline_item, serve

def handle(request):
    context = request["context"]
    if request["command_id"] == "duplicate-subtree":
        return {"proposals": [duplicate_outline_subtree(
            project_id=context["project_id"],
            expected_project_revision=context["project_revision"],
            selected_item_id=context["values"]["outline_selected_item_id"],
        )]}
    if request["command_id"] == "convert-to-section":
        return {"proposals": [convert_outline_subtree(
            project_id=context["project_id"],
            expected_project_revision=context["project_revision"],
            selected_item_id=context["values"]["outline_selected_item_id"],
            target_kind="section",
        )]}
    return {"proposals": [move_outline_item(
        project_id=context["project_id"],
        expected_project_revision=context["project_revision"],
        selected_item_id=context["values"]["outline_selected_item_id"],
        direction="later",
    )]}

if __name__ == "__main__":
    raise SystemExit(serve(handle))
"#,
    )
    .unwrap();

    let mut host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        home.join("config/writers-ide/plugins.toml"),
        home.join("data/writers-ide/plugin-data"),
    )
    .unwrap();
    host.review_permissions(
        "example.outline-move",
        &BTreeSet::from([
            PermissionRequest {
                capability: "outline.move".into(),
                scope: "selected_outline_item".into(),
                reason: "Move the selected outline item one position later".into(),
            },
            PermissionRequest {
                capability: "outline.duplicate".into(),
                scope: "selected_outline_item".into(),
                reason: "Duplicate the selected Section or Chapter subtree".into(),
            },
            PermissionRequest {
                capability: "outline.convert".into(),
                scope: "selected_outline_item".into(),
                reason: "Convert the selected Section or Chapter subtree".into(),
            },
        ]),
        true,
    )
    .unwrap();
    drop(host);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("plugin-outline-move")
        .output()
        .expect("run a selected Outline movement plugin through the production terminal PTY");
    assert!(
        result.status.success(),
        "plugin Outline movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = story_app::WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    let moved_first = nodes.iter().find(|node| node.id == first).unwrap();
    let second = nodes.iter().find(|node| node.id == second).unwrap();
    assert!(moved_first.position > second.position);
    let copied_chapter = nodes
        .iter()
        .find(|node| node.title == "Move One (copy)")
        .expect("the accepted plugin proposal persisted a copied Chapter");
    assert_ne!(copied_chapter.id, first);
    assert_eq!(copied_chapter.kind, "section");
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_restores_editing_after_external_plugin_failures() {
    let _guard = lock_pty_test();
    use std::collections::BTreeSet;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_plugin_host::{PermissionRequest, PluginHost};

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let project = root.path().join("Plugin Failure Project");
    let mut app = story_app::WriterApp::create_project(&project, "Plugin Failure Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate was open.")
        .unwrap();
    drop(app);
    fs::create_dir_all(&home).unwrap();
    let plugin_root = project.join(".writers-ide/plugins/example-crash");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.crash"
name = "Example Crash"
version = "1.0.0"
api_version = 1
runtime = "python3"
entrypoint = "main.py"

[[commands]]
id = "crash"
label = "Crash Plugin"
contexts = ["manuscript"]

[[commands]]
id = "malformed"
label = "Malformed Output"
contexts = ["manuscript"]

[[commands]]
id = "timeout"
label = "Timed Out"
contexts = ["manuscript"]

[[commands]]
id = "cancel"
label = "Cancellable"
contexts = ["manuscript"]

[[commands]]
id = "stale"
label = "Delayed Edit"
contexts = ["manuscript"]
requires = ["manuscript.insert"]

[[commands]]
id = "terminal-crash"
label = "Interactive Plugin Crash"
contexts = ["manuscript"]
terminal_access = true

[[permissions]]
capability = "manuscript.insert"
scope = "active_buffer"
reason = "Propose a revision-bound synthetic insertion for review"
"#,
    )
    .unwrap();
    fs::write(
        plugin_root.join("main.py"),
        "import json, os, sys, time\nrequest = json.loads(sys.stdin.readline())\nif request['command_id'] == 'crash':\n    raise SystemExit(23)\nif request['command_id'] == 'terminal-crash':\n    with open('/dev/tty', 'w', encoding='utf-8') as terminal:\n        terminal.write('PLUGIN-TERMINAL-ABOUT-TO-CRASH\\n')\n        terminal.flush()\n    raise SystemExit(29)\nif request['command_id'] in ('timeout', 'cancel'):\n    time.sleep(30)\nif request['command_id'] == 'stale':\n    time.sleep(0.7)\n    context = request['context']\n    response = {'api_version': 1, 'status': 'ok', 'proposals': [{'type': 'insert_text', 'project_id': context['project_id'], 'expected_project_revision': context['project_revision'], 'buffer_id': context['buffer_id'], 'expected_revision': context['document_revision'], 'byte_offset': 0, 'text': 'STALE'}]}\n    print(json.dumps(response))\n    raise SystemExit(0)\nsys.stdout.write('not protocol json\\n')\n",
    )
    .unwrap();
    let executable_root = project.join(".writers-ide/plugins/example-executable");
    fs::create_dir_all(&executable_root).unwrap();
    fs::write(
        executable_root.join("plugin.toml"),
        r#"[plugin]
id = "example.executable"
name = "Exec Plugin"
version = "1.0.0"
api_version = 1
runtime = "executable"
entrypoint = "run-plugin"

[[commands]]
id = "protocol"
label = "Exec Protocol"
contexts = ["manuscript"]
"#,
    )
    .unwrap();
    let executable_entrypoint = executable_root.join("run-plugin");
    fs::write(
        &executable_entrypoint,
        "#!/bin/sh\nIFS= read -r request\nprintf '%s\\n' '{\"api_version\":1,\"status\":\"ok\",\"message\":\"Executable plugin protocol reached WIDE\"}'\n",
    )
    .unwrap();
    fs::set_permissions(&executable_entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
    let mut host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        home.join("config/writers-ide/plugins.toml"),
        home.join("data/writers-ide/plugin-data"),
    )
    .unwrap();
    host.review_permissions(
        "example.crash",
        &BTreeSet::from([PermissionRequest {
            capability: "manuscript.insert".into(),
            scope: "active_buffer".into(),
            reason: "Propose a revision-bound synthetic insertion for review".into(),
        }]),
        true,
    )
    .unwrap();
    host.review_permissions(
        "example.executable",
        &BTreeSet::<PermissionRequest>::new(),
        true,
    )
    .unwrap();
    drop(host);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("plugin-failure")
        .output()
        .expect("run plugin failure through the production terminal PTY");
    assert!(
        result.status.success(),
        "plugin failure PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = story_app::WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "IXYTZCWThe gate was open.",
        "the original manuscript must remain editable and saveable after the plugin exits abnormally"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_missing_plugin_runtime_returns_to_editor() {
    let _guard = lock_pty_test();
    use std::collections::BTreeSet;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_plugin_host::{PermissionRequest, PluginHost};

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let project = root.path().join("Missing Plugin Runtime Project");
    let mut app = story_app::WriterApp::create_project(&project, "Missing Plugin Runtime").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The gate was open.")
        .unwrap();
    drop(app);
    fs::create_dir_all(&home).unwrap();

    let plugin_root = project.join(".writers-ide/plugins/example-unavailable");
    fs::create_dir_all(&plugin_root).unwrap();
    fs::write(
        plugin_root.join("plugin.toml"),
        r#"[plugin]
id = "example.unavailable"
name = "Unavailable Runtime Example"
version = "1.0.0"
api_version = 1
runtime = "executable"
entrypoint = "run-plugin"

[[commands]]
id = "unavailable"
label = "Unavailable Runtime"
contexts = ["manuscript"]
"#,
    )
    .unwrap();
    let entrypoint = plugin_root.join("run-plugin");
    fs::write(
        &entrypoint,
        "#!/wide-test-runtime-that-does-not-exist\nexit 0\n",
    )
    .unwrap();
    fs::set_permissions(&entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
    let mut host = PluginHost::open(
        vec![project.join(".writers-ide/plugins")],
        home.join("config/writers-ide/plugins.toml"),
        home.join("data/writers-ide/plugin-data"),
    )
    .unwrap();
    host.review_permissions(
        "example.unavailable",
        &BTreeSet::<PermissionRequest>::new(),
        true,
    )
    .unwrap();
    drop(host);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("plugin-missing-runtime")
        .output()
        .expect("run missing plugin runtime through the production terminal PTY");
    assert!(
        result.status.success(),
        "missing plugin runtime PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = story_app::WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "MThe gate was open.",
        "editing after a missing plugin runtime must persist normally"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_character_authoring_workflow_is_discoverable_and_persistent() {
    let _guard = lock_pty_test();
    use std::process::Command;
    let root = tempfile::tempdir().unwrap();
    let project_path = root.path().join("Character Workspace Novel");
    let app =
        story_app::WriterApp::create_project(&project_path, "Character Workspace Novel").unwrap();
    drop(app);

    let harness =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/character_workspace_pty.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project_path)
        .arg(root.path().join("isolated-home"))
        .output()
        .expect("run character workspace through the production Linux PTY");
    assert!(
        result.status.success(),
        "character workspace PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = story_app::WriterApp::open_project(&project_path).unwrap();
    let characters = reopened.list_characters().unwrap();
    assert_eq!(
        characters.len(),
        3,
        "Insert created one persisted cast member"
    );
    let mara = characters
        .iter()
        .find(|character| character.name == "Mara")
        .expect("the preferred name is the cast-list display name");
    assert_eq!(
        mara.role, "supporting",
        "Insert inherits its selected role group"
    );
    let mara_record = reopened.get_character(mara.id).unwrap();
    assert_eq!(mara_record.full_name, "Mara Vale (canonical)");
    assert_eq!(mara_record.preferred_name, "Mara");
    assert_eq!(mara_record.aliases, vec!["The Mapmaker"]);
    assert_eq!(mara_record.description, "Grey eyes and a sea-worn coat");
    assert_eq!(mara_record.background, "Raised in the tidal gardens");
    let ilyra = characters
        .iter()
        .find(|character| character.name == "Ilyra Sen")
        .expect("the original selected profile remains intact");
    let expected_goal = "Find the lost atlas across the moonlit harbour across the moonlit harbour across the moonlit haMARKERrbour ";
    assert_eq!(
        reopened.get_character(ilyra.id).unwrap().goals,
        expected_goal
    );
    let orin = characters
        .iter()
        .find(|character| character.name == "Orin Hale")
        .expect("the edited multiline dossier character is persisted");
    assert_eq!(
        reopened.get_character(orin.id).unwrap().notes,
        "Rewritten harbour notes",
        "field-local copy/cut/undo/redo must save the exact final dossier value"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn character_custom_category_grouping_is_discoverable_and_collapsible_through_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{CustomFieldDefinition, FieldId, FieldType, FieldValue};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Character Category Groups");
    let mut app = WriterApp::create_project(&project, "Character Category Groups").unwrap();
    let mara = app.create_character("Mara Vale").unwrap();
    let eli = app.create_character("Eli Orin").unwrap();
    let noa = app.create_character("Noa Pell").unwrap();
    let house = CustomFieldDefinition {
        id: FieldId::new(),
        name: "House".into(),
        field_type: FieldType::Enum,
        required: false,
        default_value: None,
        enum_values: vec!["Vale".into(), "Orin".into()],
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&house, &[story_core::CustomFieldOwnerKind::Character])
        .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(mara),
        house.id,
        &FieldValue::Enum("Vale".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(eli),
        house.id,
        &FieldValue::Enum("Orin".into()),
    )
    .unwrap();
    let company = CustomFieldDefinition {
        id: FieldId::new(),
        name: "Company".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&company, &[story_core::CustomFieldOwnerKind::Character])
        .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(mara),
        company.id,
        &FieldValue::Text("Vale Shipping".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(eli),
        company.id,
        &FieldValue::Text("Harbor Office".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Character(noa),
        company.id,
        &FieldValue::Text("  ".into()),
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("character-custom-group")
        .output()
        .expect("exercise custom character grouping through the production terminal");
    assert!(
        result.status.success(),
        "character category grouping PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_characters().unwrap().len(), 3);
    for (character, expected) in [(mara, "Vale"), (eli, "Orin")] {
        let values = reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character))
            .unwrap();
        assert!(values.into_iter().any(|(definition, value)| {
            definition.id == house.id && value == Some(FieldValue::Enum(expected.into()))
        }));
    }
    let noa_values = reopened
        .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(noa))
        .unwrap();
    assert!(noa_values.into_iter().any(|(definition, value)| {
        definition.id == company.id && value == Some(FieldValue::Text("  ".into()))
    }));
}

#[cfg(target_os = "linux")]
#[test]
fn character_reference_follows_scene_and_shows_directional_relationships_through_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{CharacterRelationship, ParticipationRole};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Character Reference Workflow");
    let mut app = WriterApp::create_project(&project, "Character Reference Workflow").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let mara = app.create_character("Mara Vale").unwrap();
    let ilyra = app.create_character("Ilyra Sen").unwrap();
    let oren = app.create_character("Oren Pell").unwrap();
    app.set_character_field(mara, "goals", "Recover the atlas")
        .unwrap();
    app.set_character_field(ilyra, "motivations", "Protect the harbour")
        .unwrap();
    app.set_character_field(oren, "goals", "Keep the lighthouse")
        .unwrap();
    app.set_scene_characters(
        first,
        &[
            (mara, ParticipationRole::Pov),
            (ilyra, ParticipationRole::Major),
        ],
    )
    .unwrap();
    app.set_scene_characters(second, &[(oren, ParticipationRole::Pov)])
        .unwrap();
    for (source, target, public, private, trust) in [
        (mara, ilyra, "Uneasy allies", "Ilyra is useful", 4),
        (ilyra, mara, "Business partners", "Mara is dangerous", 1),
    ] {
        app.set_character_relationship(&CharacterRelationship {
            source_character_id: source,
            target_character_id: target,
            public_relationship: public.into(),
            private_attitude: private.into(),
            hidden_agenda: String::new(),
            leverage: String::new(),
            trust: Some(trust),
            notes: String::new(),
        })
        .unwrap();
    }
    for (scene, text) in [(first, "FIRST-SCENE-PROSE"), (second, "SECOND-SCENE-PROSE")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("character-reference-follow")
        .output()
        .expect("exercise linked Character Reference through production terminal UI");
    assert!(
        result.status.success(),
        "character reference PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "FIRST-SCENE-PROSEFOCUS-REMAINS"
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "SECOND-SCENE-PROSEFOCUS-REMAINS"
    );
    let forward = reopened.character_relationships(mara).unwrap();
    assert_eq!(
        forward
            .iter()
            .find(|item| item.target_character_id == ilyra)
            .unwrap()
            .trust,
        Some(4)
    );
    let reciprocal = reopened.character_relationships(ilyra).unwrap();
    assert_eq!(
        reciprocal
            .iter()
            .find(|item| item.target_character_id == mara)
            .unwrap()
            .trust,
        Some(1)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_picture_insert_imports_and_compiles_managed_image() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_document::CompileFormat;

    const PNG: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00, 0x00, 0xb5,
        0x1c, 0x0c, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc,
        0xff, 0x1f, 0x00, 0x03, 0x03, 0x02, 0x00, 0xef, 0xa3, 0x35, 0x2b, 0x00, 0x00, 0x00, 0x00,
        0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Illustrated Nonfiction");
    let mut app = story_app::WriterApp::create_project(&project, "Illustrated Nonfiction").unwrap();
    let chapter = app.create_chapter(None, "Field Guide", 0).unwrap();
    let scene = app.create_scene(chapter, "Tidal Gardens", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "The tide turns.")
        .unwrap();
    drop(app);

    let home = root.path().join("image-picker-home");
    std::fs::create_dir_all(&home).unwrap();
    let pictures = home.join("pictures");
    std::fs::create_dir_all(&pictures).unwrap();
    std::fs::write(pictures.join("red-sail.png"), PNG).unwrap();
    let config = root.path().join("isolated-config");
    let harness =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/insert_picture_pty.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg(config)
        .output()
        .expect("run Insert Picture in the production terminal PTY");
    assert!(
        result.status.success(),
        "Insert Picture PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = story_app::WriterApp::open_project(&project).unwrap();
    let source = reopened.load_scene_text(scene).unwrap().0;
    assert!(source.contains("![A red sail under storm clouds](attachments/illustration-"));
    assert_eq!(
        std::fs::read_dir(project.join("attachments"))
            .unwrap()
            .count(),
        2,
        "replacement keeps the previous managed file intact for recovery"
    );
    let attachment = std::fs::read_dir(project.join("attachments"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|extension| extension == "png"))
        .expect("inserted illustration is a managed project attachment");
    assert_eq!(std::fs::read(attachment).unwrap(), PNG);

    for format in [CompileFormat::Epub, CompileFormat::Docx] {
        let artifact = reopened.compile_artifact(format, false).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(artifact.bytes)).unwrap();
        let media = archive
            .file_names()
            .find(|name| name.ends_with(".png"))
            .map(str::to_owned)
            .expect("compiled publication contains the inserted illustration");
        let mut image = Vec::new();
        use std::io::Read;
        archive
            .by_name(&media)
            .unwrap()
            .read_to_end(&mut image)
            .unwrap();
        assert_eq!(
            image,
            PNG,
            "compiled {} preserves exact image bytes",
            format.extension()
        );
    }
}

struct PtyTestPermit;

impl Drop for PtyTestPermit {
    fn drop(&mut self) {
        let mut active = ACTIVE_PTY_TESTS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *active -= 1;
        PTY_TEST_AVAILABLE.notify_one();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_input_diagnostic_reports_approved_pane_prefix_sequences() {
    let _guard = lock_pty_test();
    use std::process::Command;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("diagnostic-project");
    drop(story_app::WriterApp::create_project(&project, "Diagnostic fixture").unwrap());
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(project)
        .arg(root.path().join("isolated-home"))
        .arg("input-diagnostic")
        .output()
        .expect("run the diagnostic compatibility alias through the production event loop");
    assert!(
        result.status.success(),
        "terminal input diagnostic PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_latency_probe_measures_visible_edits_and_navigation() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Synthetic latency manuscript");
    let mut app = WriterApp::create_project(&project, "Synthetic latency manuscript").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app
        .create_scene(chapter, "Performance baseline", 0)
        .unwrap();
    let target_document_bytes = 64 * 1024;
    let mut performance_text = String::from("PERFBASELINE\n");
    while performance_text.len() < target_document_bytes {
        performance_text.push_str(
            "A representative manuscript sentence exercises scrolling, wrapping, and editing.\n",
        );
    }
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), &performance_text)
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("latency-probe")
        .env(
            "WIDE_PTY_LATENCY_TEXT_BYTES",
            performance_text.len().to_string(),
        )
        .output()
        .expect("run the production terminal latency probe in an isolated Linux PTY");
    assert!(
        result.status.success(),
        "production PTY latency probe failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let output = String::from_utf8_lossy(&result.stdout);
    let report = output
        .lines()
        .find(|line| line.starts_with('{'))
        .expect("latency probe emits a JSON measurement record");
    let metrics: serde_json::Value = serde_json::from_str(report).unwrap();
    assert_eq!(metrics["editing_input_to_visible_output"]["count"], 60);
    assert!(metrics["editing_input_to_visible_output"]["p95_us"].is_number());
    assert_eq!(metrics["navigation_event_to_render"]["count"], 60);
    assert!(metrics["navigation_handler"]["p95_us"].is_number());
    assert!(metrics["navigation_draw"]["p95_us"].is_number());
    assert!(!metrics["persistence"].as_array().unwrap().is_empty());
    eprintln!("production PTY latency measurements: {report}");
}

#[cfg(target_os = "linux")]
#[test]
fn delete_sentence_removes_only_the_current_unpunctuated_line_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Sentence Deletion Project");
    let mut app = WriterApp::create_project(&project, "Sentence Deletion").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "First thought\nSecond thought\nThird thought\nFourth thought",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("delete-sentence")
        .output()
        .expect("run sentence deletion through the production Linux PTY");
    assert!(
        result.status.success(),
        "sentence deletion PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "First thought\nSecond thought\nFourth thought"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_item_conversion_preserves_identity_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Conversion Project");
    let mut app = WriterApp::create_project(&project, "Outline Conversion").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("convert-outline-item")
        .output()
        .expect("convert a structural item through the production Linux PTY");
    assert!(
        result.status.success(),
        "outline conversion PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let converted = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == section)
        .expect("the converted outline node retains its original identity");
    assert_eq!(converted.kind, "chapter");
    assert_eq!(converted.title, "Part One");
    assert_eq!(converted.position, 0);
}

#[cfg(target_os = "linux")]
#[test]
fn scene_chapter_conversion_round_trip_is_discoverable_and_persists_in_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Conversion Project");
    let mut app = WriterApp::create_project(&project, "Scene Conversion").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let scene = app.create_scene(section, "Scene to Convert", 0).unwrap();
    let source = "Identity and prose survive both conversions.\n";
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("convert-outline-scene-round-trip")
        .output()
        .expect("run Scene type conversions through the production Linux PTY");
    assert!(
        result.status.success(),
        "Scene conversion PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, source);
    assert!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == scene)
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .all(|node| node.id != story_core::NodeId(scene.0))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn populated_subtree_conversion_round_trips_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{
        ContentUnitKind, CustomFieldDefinition, CustomFieldOwner, CustomFieldOwnerKind, FieldType,
        FieldValue, NodeKind, ParticipationRole, ScenePlotline, WordAttributionPolicy,
    };

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Populated Conversion Project");
    let mut app = WriterApp::create_project(&project, "Populated Conversion").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let outer_body = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Part One prose",
            Some(section),
            0,
            Some(20_000),
        )
        .unwrap();
    let first = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let first_body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter One prose",
            Some(first),
            0,
            Some(8_000),
        )
        .unwrap();
    let nested = app
        .create_structural_nodes_batch(
            Some(section),
            NodeKind::Section,
            &["Nested Section".into()],
            1,
        )
        .unwrap()[0];
    let nested_chapter = app
        .create_chapter(Some(nested), "Nested Chapter", 0)
        .unwrap();
    let nested_body = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Nested Chapter prose",
            Some(nested_chapter),
            0,
            Some(4_000),
        )
        .unwrap();
    let synopsis = [
        (section, "Outer synopsis"),
        (first, "First synopsis"),
        (nested, "Nested synopsis"),
        (nested_chapter, "Nested chapter synopsis"),
    ];
    for (id, text) in synopsis {
        app.update_structural_node_synopsis(id, text).unwrap();
    }
    let field = CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "conversion-note".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    app.define_custom_field_for_owners(
        &field,
        &[
            CustomFieldOwnerKind::Section,
            CustomFieldOwnerKind::Chapter,
            CustomFieldOwnerKind::Scene,
        ],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Section(section),
        field.id,
        &FieldValue::Text("outer value".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Chapter(first),
        field.id,
        &FieldValue::Text("first value".into()),
    )
    .unwrap();
    let plotline = app.create_plotline("Main plot").unwrap();
    let character = app.create_character("Mara").unwrap();
    let references_field = CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "conversion-characters".into(),
        field_type: FieldType::EntityRefs,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: Some("character".into()),
    };
    app.define_custom_field_for_owners(&references_field, &[CustomFieldOwnerKind::Chapter])
        .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Chapter(first),
        references_field.id,
        &FieldValue::EntityRefs(vec![character.to_string()]),
    )
    .unwrap();
    assert_eq!(
        app.custom_field_values_for_owner(CustomFieldOwner::Chapter(first))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field.id)
            .unwrap()
            .1,
        Some(FieldValue::Text("first value".into()))
    );
    let project_id = app.get_project().unwrap().id;
    app.set_word_budget_target(story_core::WordBudgetOwner::Section(section), Some(24_000))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Chapter(first), Some(8_000))
        .unwrap();
    for (unit, text) in [
        (outer_body, "SECTION-OWNED-PROSE"),
        (first_body, "FIRST-CHAPTER-PROSE"),
        (nested_body, "NESTED-CHAPTER-PROSE"),
    ] {
        let (_, hash) = app.load_content_unit_text(unit).unwrap();
        app.save_content_unit_text(unit, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let run_conversion = |mode: &str| {
        let output = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("run populated hierarchy conversion through the production PTY");
        assert!(
            output.status.success(),
            "{mode} conversion PTY failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    };

    run_conversion("convert-outline-undo-redo");
    let mut intermediate = WriterApp::open_project(&project).unwrap();
    let nodes = intermediate.list_structural_nodes().unwrap();
    assert!(
        nodes
            .iter()
            .any(|node| node.id == section && node.kind == "chapter")
    );
    assert!(
        nodes
            .iter()
            .any(|node| node.id == nested && node.kind == "section")
    );
    assert!(
        nodes
            .iter()
            .any(|node| node.id == nested_chapter && node.kind == "chapter")
    );
    assert_eq!(
        intermediate.load_content_unit_text(outer_body).unwrap().0,
        "SECTION-OWNED-PROSE"
    );
    assert_eq!(
        intermediate.load_content_unit_text(nested_body).unwrap().0,
        "NESTED-CHAPTER-PROSE"
    );
    let first_scene = story_core::SceneId(first.0);
    assert_eq!(
        intermediate.load_scene_text(first_scene).unwrap().0,
        "FIRST-CHAPTER-PROSE"
    );
    assert_eq!(
        intermediate.get_scene(first_scene).unwrap().scene.synopsis,
        "First synopsis"
    );
    assert_eq!(
        intermediate
            .custom_field_values_for_owner(CustomFieldOwner::Scene(first_scene))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field.id)
            .unwrap()
            .1,
        Some(FieldValue::Text("first value".into()))
    );
    assert_eq!(
        intermediate
            .custom_field_values_for_owner(CustomFieldOwner::Scene(first_scene))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == references_field.id)
            .unwrap()
            .1,
        Some(FieldValue::EntityRefs(vec![character.to_string()]))
    );
    let scene_only_field = CustomFieldDefinition {
        id: story_core::FieldId::new(),
        name: "scene-only-note".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    intermediate
        .define_custom_field_for_owners(&scene_only_field, &[CustomFieldOwnerKind::Scene])
        .unwrap();
    intermediate
        .set_custom_field_for_owner(
            CustomFieldOwner::Scene(first_scene),
            scene_only_field.id,
            &FieldValue::Text("created while a Scene".into()),
        )
        .unwrap();
    intermediate
        .set_scene_characters(first_scene, &[(character, ParticipationRole::Pov)])
        .unwrap();
    intermediate
        .set_scene_plotlines(
            first_scene,
            &[ScenePlotline {
                plotline_id: plotline,
                role: "main".into(),
                share_basis_points: None,
            }],
            WordAttributionPolicy::Overlap,
        )
        .unwrap();
    drop(intermediate);

    run_conversion("convert-outline-item-reverse");
    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    assert!(
        nodes
            .iter()
            .any(|node| node.id == section && node.kind == "section")
    );
    let restored_first = nodes
        .iter()
        .find(|node| node.id == first && node.kind == "chapter")
        .expect("the converted Chapter identity is restored");
    assert_eq!(restored_first.target_words, Some(8_000));
    assert_eq!(restored_first.synopsis, "First synopsis");
    let restored_section = nodes
        .iter()
        .find(|node| node.id == section && node.kind == "section")
        .unwrap();
    assert_eq!(restored_section.target_words, Some(24_000));
    assert_eq!(restored_section.synopsis, "Outer synopsis");
    assert!(
        nodes
            .iter()
            .any(|node| node.id == nested && node.kind == "section")
    );
    assert!(
        nodes
            .iter()
            .any(|node| node.id == nested_chapter && node.kind == "chapter")
    );
    assert_eq!(
        reopened.load_content_unit_text(outer_body).unwrap().0,
        "SECTION-OWNED-PROSE"
    );
    let restored_first_body = reopened
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.parent_id == Some(first) && unit.kind == ContentUnitKind::ChapterBody)
        .expect("converted child identity again owns its Chapter prose");
    assert_eq!(
        reopened
            .load_content_unit_text(restored_first_body.id)
            .unwrap()
            .0,
        "FIRST-CHAPTER-PROSE"
    );
    assert_eq!(
        reopened.load_content_unit_text(nested_body).unwrap().0,
        "NESTED-CHAPTER-PROSE"
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(CustomFieldOwner::Section(section))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field.id)
            .unwrap()
            .1,
        Some(FieldValue::Text("outer value".into()))
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(CustomFieldOwner::Chapter(first))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field.id)
            .unwrap()
            .1,
        Some(FieldValue::Text("first value".into()))
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(CustomFieldOwner::Chapter(first))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == references_field.id)
            .unwrap()
            .1,
        Some(FieldValue::EntityRefs(vec![character.to_string()]))
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(CustomFieldOwner::Chapter(first))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == scene_only_field.id)
            .unwrap()
            .1,
        Some(FieldValue::Text("created while a Scene".into()))
    );
    assert_eq!(
        reopened.scene_character_participation(first_scene).unwrap(),
        vec![(character, ParticipationRole::Pov)]
    );
    assert_eq!(reopened.scene_plotline_links(first_scene).unwrap().len(), 1);
    assert_eq!(project_id, reopened.get_project().unwrap().id);
    assert!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .all(|scene| scene.scene.id != first_scene)
    );
    assert!(
        reopened
            .list_scenes(true)
            .unwrap()
            .iter()
            .any(|scene| scene.scene.id == first_scene)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_cards_can_change_a_chapter_type_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Cards Conversion Project");
    WriterApp::create_project(&project, "Scene Cards Conversion").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("convert-card-outline-item")
        .output()
        .expect("change a chapter type from Scene Cards through the production Linux PTY");
    assert!(
        result.status.success(),
        "Scene Cards conversion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let converted = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Chapter Alpha")
        .expect("converted outline node keeps its title");
    assert_eq!(converted.kind, "section");
    assert_eq!(converted.position, 0);
}

#[cfg(target_os = "linux")]
#[test]
fn generic_delete_opens_structural_removal_for_a_scene_cards_chapter() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Cards Delete Project");
    WriterApp::create_project(&project, "Scene Cards Delete").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("delete-card-chapter")
        .output()
        .expect("delete a selected Scene Cards chapter through the production Linux PTY");
    assert!(
        result.status.success(),
        "Scene Cards Delete PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.title == "Chapter To Remove"),
        "Escape from the generic Delete dialogue leaves the chapter intact"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_cards_shift_arrows_change_chapter_depth_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Cards Depth Project");
    let mut app = WriterApp::create_project(&project, "Scene Cards Depth").unwrap();
    app.create_section("Part One", 0).unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("card-outline-depth")
        .output()
        .expect("promote and demote a Scene Cards chapter through the production Linux PTY");
    assert!(
        result.status.success(),
        "Scene Cards outline-depth PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let chapter = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Opening")
        .expect("chapter created through Scene Cards remains in the project");
    assert_eq!(chapter.kind, "chapter");
    assert_eq!(chapter.parent_id, None);
}

#[cfg(target_os = "linux")]
#[test]
fn multiline_selection_delete_and_undo_round_trip_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Selection Undo Project");
    let mut app = WriterApp::create_project(&project, "Selection Undo").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Selection", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "Opening selected\nMiddle passage\nClosing text",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("delete-selection-undo")
        .output()
        .expect("delete and undo a multiline manuscript selection through the production PTY");
    assert!(
        result.status.success(),
        "selection delete/undo PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Opening selected\nMiddle passage\nClosing text"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_duplicate_preserves_scene_content_metadata_and_exclusion_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Duplicate Project");
    let mut app = WriterApp::create_project(&project, "Outline Duplicate").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let source = app.create_scene(chapter, "The First Page", 1).unwrap();
    let last = app.create_scene(chapter, "Last", 2).unwrap();
    let (_, hash) = app.load_scene_text(source).unwrap();
    app.save_scene_text(
        source,
        Some(&hash),
        "Mara opened the letter.\nThe ink was still wet.",
    )
    .unwrap();
    app.set_scene_included(source, false).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("duplicate-outline-scene")
        .output()
        .expect("duplicate a manuscript scene through the production Linux PTY");
    assert!(
        result.status.success(),
        "scene duplication PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    let copied = scenes
        .iter()
        .find(|record| record.scene.title == "The First Page (copy)")
        .expect("duplicate scene is persisted after application exit");
    assert_ne!(copied.scene.id, source);
    assert_eq!(copied.chapter_id, Some(chapter));
    assert_eq!(
        scenes
            .iter()
            .map(|record| record.scene.id)
            .collect::<Vec<_>>(),
        [first, source, copied.scene.id, last]
    );
    assert_eq!(
        reopened.load_scene_text(copied.scene.id).unwrap().0,
        "Mara opened the letter.\nThe ink was still wet."
    );
    assert!(!reopened.scene_is_included(copied.scene.id).unwrap());
}

#[cfg(target_os = "linux")]
#[test]
fn outline_duplicate_retains_recursive_scene_parent_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Nested Scene Duplicate Project");
    let mut app = WriterApp::create_project(&project, "Nested Scene Duplicate").unwrap();
    let parent = app.create_book_scene("Parent Scene", 0).unwrap();
    let source = app
        .create_scene_under_scene(parent, "Nested source", 0)
        .unwrap();
    let child_scene = app
        .create_scene_under_scene(source, "Child Scene", 0)
        .unwrap();
    let child_section = app
        .create_structural_node_under_scene(
            source,
            story_core::NodeKind::Section,
            "Child Section",
            1,
        )
        .unwrap();
    let deep_scene = app
        .create_scene_under_scene(child_scene, "Deep Scene", 0)
        .unwrap();
    let deep_section = app
        .create_structural_node_under_scene(
            deep_scene,
            story_core::NodeKind::Section,
            "Deep Section",
            0,
        )
        .unwrap();
    let final_scene = app.create_scene(deep_section, "Final Scene", 0).unwrap();
    let following = app
        .create_scene_under_scene(parent, "Following Scene", 1)
        .unwrap();
    for (scene, prose) in [
        (source, "Nested manuscript text."),
        (child_scene, "Child manuscript text."),
        (deep_scene, "Deep manuscript text."),
        (final_scene, "Final manuscript text."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("duplicate-outline-scene-recursive")
        .output()
        .expect("duplicate a Scene beneath a Scene using the production terminal PTY");
    assert!(
        result.status.success(),
        "nested Scene duplicate PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    let copy = scenes
        .iter()
        .find(|scene| scene.scene.title == "Nested source (copy)")
        .expect("the nested duplicate persists after close and reopen");
    assert_eq!(copy.parent_scene_id, Some(parent));
    assert!(!copy.is_unplaced());
    assert_eq!(
        reopened.load_scene_text(copy.scene.id).unwrap().0,
        "Nested manuscript text."
    );
    let copied_child = scenes
        .iter()
        .find(|scene| {
            scene.scene.title == "Child Scene" && scene.parent_scene_id == Some(copy.scene.id)
        })
        .expect("duplicate contains its Scene child");
    let copied_section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Child Section" && node.parent_scene_id == Some(copy.scene.id))
        .expect("duplicate contains its structural child");
    let copied_deep = scenes
        .iter()
        .find(|scene| {
            scene.scene.title == "Deep Scene"
                && scene.parent_scene_id == Some(copied_child.scene.id)
        })
        .expect("duplicate contains nested Scene descendants");
    let copied_deep_section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| {
            node.title == "Deep Section" && node.parent_scene_id == Some(copied_deep.scene.id)
        })
        .expect("duplicate contains nested structural descendants");
    let copied_final = scenes
        .iter()
        .find(|scene| {
            scene.scene.title == "Final Scene" && scene.chapter_id == Some(copied_deep_section.id)
        })
        .expect("duplicate contains the deep structural Scene descendant");
    assert_ne!(copied_child.scene.id, child_scene);
    assert_ne!(copied_section.id, child_section);
    assert_ne!(copied_deep.scene.id, deep_scene);
    assert_ne!(copied_final.scene.id, final_scene);
    assert_eq!(
        reopened.load_scene_text(copied_final.scene.id).unwrap().0,
        "Final manuscript text."
    );
    let child_order = reopened
        .list_scene_placement_summaries(false)
        .unwrap()
        .into_iter()
        .filter(|placement| placement.parent_scene_id == Some(parent))
        .map(|placement| placement.scene_id)
        .collect::<Vec<_>>();
    assert_eq!(child_order, [source, copy.scene.id, following]);
}

#[cfg(target_os = "linux")]
#[test]
fn outline_duplicate_copies_a_prose_document_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Prose Duplicate Project");
    let mut app = WriterApp::create_project(&project, "Outline Prose Duplicate").unwrap();
    let source = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Author's Note",
            None,
            0,
            Some(700),
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(source).unwrap();
    app.save_content_unit_text(source, Some(&hash), "The prose remains in both documents.")
        .unwrap();
    app.set_content_unit_included(source, false).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("duplicate-outline-prose")
        .output()
        .expect("duplicate a chapter prose document through the production Linux PTY");
    assert!(
        result.status.success(),
        "prose duplication PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let units = reopened.list_content_units(false).unwrap();
    let source_after = reopened.get_content_unit(source).unwrap();
    let duplicate = units
        .iter()
        .find(|unit| unit.title == "Author's Note (copy)")
        .expect("duplicate is persisted after close and reopen");
    assert_ne!(duplicate.id, source);
    assert_eq!(duplicate.parent_id, None);
    assert_eq!(duplicate.target_words, Some(700));
    assert!(!duplicate.included);
    assert_eq!(
        reopened.load_content_unit_text(duplicate.id).unwrap().0,
        "The prose remains in both documents."
    );
    assert!(!source_after.included);
    assert_eq!(
        reopened.load_content_unit_text(source).unwrap().0,
        "The prose remains in both documents."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_duplicate_copies_a_structural_branch_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Branch Duplicate Project");
    let mut app = WriterApp::create_project(&project, "Outline Branch Duplicate").unwrap();
    let source = app
        .create_structural_node(None, story_core::NodeKind::Section, "Part One", 0)
        .unwrap();
    let obsolete = app
        .create_structural_node(None, story_core::NodeKind::Section, "Removed Part", 1)
        .unwrap();
    app.archive_empty_structural_node(obsolete).unwrap();
    let section_scene = app.create_scene(source, "Section opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(section_scene).unwrap();
    app.save_scene_text(
        section_scene,
        Some(&hash),
        "A scene directly beneath the section.",
    )
    .unwrap();
    let chapter = app
        .create_structural_node(
            Some(source),
            story_core::NodeKind::Chapter,
            "The Crossing",
            0,
        )
        .unwrap();
    let scene = app.create_scene(chapter, "At the quay", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Mara watched the tide turn.")
        .unwrap();
    app.set_scene_included(scene, false).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter text",
            Some(chapter),
            0,
            Some(500),
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "The chapter begins in prose.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("duplicate-outline-branch-undo")
        .output()
        .expect("duplicate a structural branch through the production Linux PTY");
    assert!(
        result.status.success(),
        "structural branch duplication PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let copy = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Part One (copy)")
        .expect("the branch copy is persisted after close and reopen");
    assert_ne!(copy.id, source);
    let copied_section_scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| {
            record.chapter_id == Some(copy.id) && record.scene.title == "Section opening"
        })
        .expect("the directly attached section scene is duplicated");
    assert_ne!(copied_section_scene.scene.id, section_scene);
    assert_eq!(
        reopened
            .load_scene_text(copied_section_scene.scene.id)
            .unwrap()
            .0,
        "A scene directly beneath the section."
    );
    let copied_chapter = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.parent_id == Some(copy.id))
        .expect("the copied chapter remains under the copied section");
    assert_ne!(copied_chapter.id, chapter);
    let copied_scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.chapter_id == Some(copied_chapter.id))
        .expect("the copied scene remains in the copied chapter");
    assert_ne!(copied_scene.scene.id, scene);
    assert!(!reopened.scene_is_included(copied_scene.scene.id).unwrap());
    assert_eq!(
        reopened.load_scene_text(copied_scene.scene.id).unwrap().0,
        "Mara watched the tide turn."
    );
    let copied_body = reopened
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.parent_id == Some(copied_chapter.id))
        .expect("chapter prose is duplicated with the branch");
    assert_ne!(copied_body.id, body);
    assert_eq!(
        reopened.load_content_unit_text(copied_body.id).unwrap().0,
        "The chapter begins in prose."
    );
    let compiled = reopened
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8(compiled.bytes).unwrap();
    assert_eq!(compiled.matches("Mara watched the tide turn.").count(), 0);
    assert_eq!(
        compiled
            .matches("A scene directly beneath the section.")
            .count(),
        2
    );
    assert!(compiled.matches("The chapter begins in prose.").count() == 2);
}

#[cfg(target_os = "linux")]
#[test]
fn outline_duplicate_preserves_structural_parent_scene_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root
        .path()
        .join("Outline Scene-Parent Branch Duplicate Project");
    let mut app = WriterApp::create_project(&project, "Scene-Parent Branch Duplicate").unwrap();
    let parent = app.create_book_scene("Parent Scene", 0).unwrap();
    let source = app
        .create_structural_node_under_scene(
            parent,
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let following = app
        .create_scene_under_scene(parent, "Following Scene", 1)
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("duplicate-outline-branch-scene-parent")
        .output()
        .expect("duplicate a Section beneath a Scene through the production Linux PTY");
    assert!(
        result.status.success(),
        "Scene-parent structural duplicate PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let duplicate = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Nested Section (copy)")
        .expect("duplicated Section is persisted after close and reopen");
    assert_eq!(duplicate.parent_scene_id, Some(parent));
    let placements = reopened.list_scene_placement_summaries(false).unwrap();
    let mut mixed_order = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_scene_id == Some(parent))
        .map(|node| (node.position, node.id.to_string()))
        .chain(
            placements
                .into_iter()
                .filter(|placement| placement.parent_scene_id == Some(parent))
                .map(|placement| (placement.position, placement.scene_id.to_string())),
        )
        .collect::<Vec<_>>();
    mixed_order.sort_by_key(|(position, _)| *position);
    assert_eq!(
        mixed_order
            .into_iter()
            .map(|(_, id)| id)
            .collect::<Vec<_>>(),
        [
            source.to_string(),
            duplicate.id.to_string(),
            following.to_string()
        ]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_duplicate_copies_mixed_descendants_through_scene_parents_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Recursive Outline Duplicate Project");
    let mut app = WriterApp::create_project(&project, "Recursive Outline Duplicate").unwrap();
    let source = app
        .create_structural_node(None, story_core::NodeKind::Section, "Source Section", 0)
        .unwrap();
    let first = app.create_scene(source, "First Scene", 0).unwrap();
    let nested = app
        .create_scene_under_scene(first, "Nested Scene", 0)
        .unwrap();
    let nested_section = app
        .create_structural_node_under_scene(
            nested,
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let final_scene = app.create_scene(nested_section, "Final Scene", 0).unwrap();
    for (scene, prose) in [
        (first, "Text in the first scene."),
        (nested, "Text in the nested scene."),
        (final_scene, "Text in the final scene."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("duplicate-outline-branch-recursive")
        .output()
        .expect("duplicate a mixed structural branch through the production Linux PTY");
    assert!(
        result.status.success(),
        "recursive outline duplicate PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let duplicate_root = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Source Section (copy)")
        .expect("duplicated Section is present after close and reopen");
    let scenes = reopened.list_scenes(false).unwrap();
    let copied_first = scenes
        .iter()
        .find(|record| {
            record.scene.title == "First Scene" && record.chapter_id == Some(duplicate_root.id)
        })
        .expect("direct Scene child was copied");
    let copied_nested = scenes
        .iter()
        .find(|record| {
            record.scene.title == "Nested Scene"
                && record.parent_scene_id == Some(copied_first.scene.id)
        })
        .expect("nested Scene child was copied");
    let copied_section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| {
            node.title == "Nested Section" && node.parent_scene_id == Some(copied_nested.scene.id)
        })
        .expect("structural child beneath nested Scene was copied");
    let copied_final = scenes
        .iter()
        .find(|record| {
            record.scene.title == "Final Scene" && record.chapter_id == Some(copied_section.id)
        })
        .expect("deep Scene child was copied");
    assert_ne!(copied_first.scene.id, first);
    assert_ne!(copied_nested.scene.id, nested);
    assert_ne!(copied_final.scene.id, final_scene);
    assert_eq!(
        reopened.load_scene_text(copied_final.scene.id).unwrap().0,
        "Text in the final scene."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn inspect_unicode_normalises_only_the_explicit_occurrence_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unicode Inspection Project");
    let mut app = WriterApp::create_project(&project, "Unicode Inspection").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "An\u{00A0}odd\u{200B}space.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("inspect-unicode")
        .output()
        .expect("inspect and normalise Unicode through the production Linux PTY");
    assert!(
        result.status.success(),
        "Unicode inspection PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "An odd\u{200B}space."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn escape_dismisses_unicode_activity_and_returns_to_author_pane_through_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unicode Activity Escape");
    let mut app = WriterApp::create_project(&project, "Unicode Activity Escape").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "An\u{00A0}odd\u{200B}space.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("activity-escape")
        .output()
        .expect("dismiss Unicode activity through the production Linux PTY");
    assert!(
        result.status.success(),
        "Unicode activity Escape PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "An\u{00A0}odd\u{200B}space."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn unicode_review_inspects_external_text_without_adopting_it_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("External Unicode Review Project");
    let mut app = WriterApp::create_project(&project, "External Unicode Review").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original manuscript version.")
        .unwrap();
    drop(app);

    let manuscript = project.join(format!("manuscript/{scene}.md"));
    let external = "External revision with an invisible\u{200b} character.";
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let run_pty = |mode: &str| {
        Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript)
            .output()
            .expect("run external Unicode workflow through the production Linux PTY")
    };
    let seeded = run_pty("seed-session");
    assert!(
        seeded.status.success(),
        "session seed PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&seeded.stdout),
        String::from_utf8_lossy(&seeded.stderr)
    );
    let session = std::fs::read_to_string(project.join(".writers-ide/session.json")).unwrap();
    assert!(
        session.contains(&scene.to_string()),
        "saved session omitted the scene: {session}"
    );
    std::fs::write(&manuscript, external).unwrap();
    let result = run_pty("external-unicode-review");
    assert!(
        result.status.success(),
        "external Unicode review PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(std::fs::read_to_string(&manuscript).unwrap(), external);

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened.load_scene_text(scene).is_err(),
        "read-only inspection must leave the external modification conflict unresolved"
    );
    assert_eq!(std::fs::read_to_string(&manuscript).unwrap(), external);
}

#[cfg(target_os = "linux")]
#[test]
fn explicit_external_version_adoption_uses_unicode_policy_before_save_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::fs;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("External Unicode Adoption Project");
    let mut app = WriterApp::create_project(&project, "External Unicode Adoption").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original manuscript version.")
        .unwrap();
    drop(app);

    let manuscript = project.join(format!("manuscript/{scene}.md"));
    let external = "External revision with an invisible\u{200b} character.";
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let run_pty = |mode: &str| {
        Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript)
            .env("WIDE_PTY_EXTERNAL_TEXT", external)
            .output()
            .expect("run external Unicode adoption through the production Linux PTY")
    };
    let seeded = run_pty("seed-session");
    assert!(
        seeded.status.success(),
        "session seed PTY failed: {}",
        String::from_utf8_lossy(&seeded.stderr)
    );
    fs::write(
        project.join(".writers-ide/unicode-hygiene.toml"),
        "version = 1\n\n[policy]\ndefault = \"normalise\"\nlanguage_overrides = {}\n",
    )
    .unwrap();
    let result = run_pty("external-unicode-adopt");
    assert!(
        result.status.success(),
        "external Unicode adoption PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        fs::read_to_string(&manuscript).unwrap(),
        "External revision with an invisible character."
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "External revision with an invisible character."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn keep_my_changes_recovers_external_version_before_replacing_it_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::fs;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("External Conflict Keep Project");
    let mut app = WriterApp::create_project(&project, "External Conflict Keep").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original manuscript version.")
        .unwrap();
    drop(app);

    let manuscript = project.join(format!("manuscript/{scene}.md"));
    let external = "External revision with an invisible\u{200b} character.";
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let run_pty = |mode: &str| {
        Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript)
            .env("WIDE_PTY_EXTERNAL_TEXT", external)
            .env("WIDE_PTY_CONFLICT_ACTION", "keep")
            .output()
            .expect("exercise Keep My Changes through the production Linux PTY")
    };
    let seeded = run_pty("seed-session");
    assert!(
        seeded.status.success(),
        "session seed PTY failed: {}",
        String::from_utf8_lossy(&seeded.stderr)
    );
    fs::write(
        project.join(".writers-ide/unicode-hygiene.toml"),
        "version = 1\n\n[policy]\ndefault = \"normalise\"\nlanguage_overrides = {}\n",
    )
    .unwrap();
    let result = run_pty("external-unicode-adopt");
    assert!(
        result.status.success(),
        "Keep My Changes PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let current = fs::read_to_string(&manuscript).unwrap();
    assert!(current.starts_with('!'));
    let recovery = project.join(".writers-ide/recovery");
    let external_copy_retained = fs::read_dir(&recovery)
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .any(|text| text == external);
    assert!(
        external_copy_retained,
        "external manuscript version was not retained in recovery before replacement"
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, current);
}

#[cfg(target_os = "linux")]
#[test]
fn unicode_policy_is_configured_and_applied_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unicode Policy Project");
    let mut app = WriterApp::create_project(&project, "Unicode Policy").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "X\u{00a0}Y")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("unicode-policy")
        .output()
        .expect("configure and use Unicode policy through the production Linux PTY");
    assert!(
        result.status.success(),
        "Unicode policy PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "X Y");
    assert_eq!(
        reopened.unicode_hygiene_policy().unwrap().default,
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise
    );
}

#[cfg(target_os = "linux")]
#[test]
fn editor_preferences_are_changed_through_the_named_tools_dialogue() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Editor Preferences Project");
    let mut app = WriterApp::create_project(&project, "Editor Preferences").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "First Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A short manuscript passage.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("editor-preferences-dialog")
        .output()
        .expect("operate editor preferences through the production Linux PTY");
    assert!(
        result.status.success(),
        "editor preferences PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let preferences =
        std::fs::read_to_string(project.join(".writers-ide/editor-preferences.toml")).unwrap();
    assert!(preferences.contains("show_formatting_marks = true"));
}

#[cfg(target_os = "linux")]
#[test]
fn whole_manuscript_unicode_findings_navigate_to_the_correct_document_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unicode Manuscript Scope");
    let mut app = WriterApp::create_project(&project, "Unicode Manuscript Scope").unwrap();
    let first_chapter = app.create_chapter(None, "First Chapter", 0).unwrap();
    let first_scene = app.create_scene(first_chapter, "Opening Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(first_scene).unwrap();
    app.save_scene_text(first_scene, Some(&hash), "Ordinary prose.")
        .unwrap();
    let second_chapter = app.create_chapter(None, "Second Chapter", 1).unwrap();
    let second_scene = app.create_scene(second_chapter, "Later Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(second_scene).unwrap();
    app.save_scene_text(second_scene, Some(&hash), "A hidden\u{200B}character.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("inspect-unicode-all")
        .output()
        .expect("inspect the whole manuscript through the production Linux PTY");
    assert!(
        result.status.success(),
        "whole-manuscript Unicode PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(second_scene).unwrap().0,
        "A hidden\u{200B}character."
    );
    assert_eq!(
        reopened.load_scene_text(first_scene).unwrap().0,
        "Ordinary prose."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn choosing_a_scenes_current_chapter_does_not_fail_or_change_order_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Same Chapter Move Project");
    let mut app = WriterApp::create_project(&project, "Same Chapter Move").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, text) in [
        (first, "First prose stays."),
        (second, "Second prose stays."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("same-chapter-move")
        .output()
        .expect("check same-chapter destination in the production Linux PTY");
    assert!(
        result.status.success(),
        "same-chapter movement PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(
        scenes
            .iter()
            .map(|record| record.scene.id)
            .collect::<Vec<_>>(),
        [first, second]
    );
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "First prose stays."
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "Second prose stays."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn structural_move_to_reparents_a_chapter_branch_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Structural Move Project");
    let mut app = WriterApp::create_project(&project, "Structural Move").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let nested_destination = app
        .create_structural_node(
            Some(second_section),
            story_core::NodeKind::Section,
            "Section Destination",
            0,
        )
        .unwrap();
    let chapter = app
        .create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The train arrived in the rain.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("structural-move")
        .output()
        .expect("move an outline branch through the production Linux PTY");
    assert!(
        result.status.success(),
        "structural Move To PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let moved_chapter = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(moved_chapter.parent_id, Some(nested_destination));
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The train arrived in the rain."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn moving_a_scene_into_a_collapsed_outline_branch_keeps_it_visible_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Collapsed Outline Move Project");
    let mut app = WriterApp::create_project(&project, "Collapsed Outline Move").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let first_chapter = app
        .create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let _second_chapter = app
        .create_chapter(Some(second_section), "Chapter Two", 0)
        .unwrap();
    let moving = app.create_scene(first_chapter, "Moving scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(moving).unwrap();
    app.save_scene_text(moving, Some(&hash), "The moved prose remains here.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("collapsed-outline-scene-move")
        .output()
        .expect("move a scene into a collapsed branch through the production Linux PTY");
    assert!(
        result.status.success(),
        "collapsed-branch scene movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.get_scene(moving).unwrap().chapter_id,
        Some(second_section),
        "Shift+Down moves to the next valid adjacent container, which here is the Section"
    );
    assert_eq!(
        reopened.load_scene_text(moving).unwrap().0,
        "The moved prose remains here."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_moves_between_chapter_and_section_parents_in_both_directions_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Mixed Scene Parent Project");
    let mut app = WriterApp::create_project(&project, "Mixed Scene Parent").unwrap();
    let part = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(part), "Chapter One", 0).unwrap();
    let section = app
        .create_structural_node(
            Some(chapter),
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let scene = app.create_scene(chapter, "Moving scene", 0).unwrap();
    let section_anchor = app.create_scene(section, "Section anchor", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Scene content survives parent changes.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("cross-parent-scene-container-move")
        .output()
        .expect("move a scene between Chapter and Section parents through production PTY input");
    assert!(
        result.status.success(),
        "cross-parent scene movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert_eq!(
        reopened.get_scene(section_anchor).unwrap().chapter_id,
        Some(section)
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Scene content survives parent changes."
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == section)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_scene_moves_between_chapter_parents_and_persists_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Cross Chapter Scene Move Project");
    let mut app = WriterApp::create_project(&project, "Cross Chapter Scene Move").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let first_chapter = app
        .create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let second_chapter = app
        .create_chapter(Some(second_section), "Chapter Two", 0)
        .unwrap();
    let moving = app.create_scene(first_chapter, "Moving Scene", 0).unwrap();
    let anchor = app
        .create_scene(second_chapter, "Destination Scene", 0)
        .unwrap();
    let (_, hash) = app.load_scene_text(moving).unwrap();
    app.save_scene_text(moving, Some(&hash), "Cross-chapter prose remains intact.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("cross-chapter-scene-move")
        .output()
        .expect("move a Scene between Chapter parents through the production Linux PTY");
    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        result.status.success(),
        "cross-Chapter Scene movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        reopened.get_scene(moving).unwrap().chapter_id,
        Some(first_chapter)
    );
    assert_eq!(
        reopened.get_scene(anchor).unwrap().chapter_id,
        Some(second_chapter)
    );
    assert_eq!(
        reopened.load_scene_text(moving).unwrap().0,
        "Cross-chapter prose remains intact."
    );
    let first_order = reopened
        .list_scene_placement_summaries(false)
        .unwrap()
        .into_iter()
        .filter(|placement| placement.parent_id == Some(first_chapter))
        .map(|placement| placement.scene_id)
        .collect::<Vec<_>>();
    let second_order = reopened
        .list_scene_placement_summaries(false)
        .unwrap()
        .into_iter()
        .filter(|placement| placement.parent_id == Some(second_chapter))
        .map(|placement| placement.scene_id)
        .collect::<Vec<_>>();
    assert!(first_order.contains(&moving));
    assert_eq!(second_order, [anchor]);
}

#[cfg(target_os = "linux")]
#[test]
fn outline_scene_reorders_mixed_children_of_a_scene_parent_without_reparenting() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Parent Mixed Move Project");
    let mut app = WriterApp::create_project(&project, "Scene Parent Mixed Move").unwrap();
    let container = app.create_book_scene("Container Scene", 0).unwrap();
    let moving = app
        .create_scene_under_scene(container, "Moving Child", 0)
        .unwrap();
    let section = app
        .create_structural_node_under_scene(
            container,
            story_core::NodeKind::Section,
            "Child Section",
            1,
        )
        .unwrap();
    let anchor = app
        .create_scene_under_scene(container, "Following Child", 2)
        .unwrap();
    let (_, hash) = app.load_scene_text(moving).unwrap();
    app.save_scene_text(moving, Some(&hash), "This Scene must stay nested.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("scene-parent-mixed-sibling-move")
        .output()
        .expect("reorder mixed Scene children through the production Linux PTY");
    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        result.status.success(),
        "Scene-parent mixed-sibling movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let moved = reopened.get_scene(moving).unwrap();
    let section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == section)
        .unwrap();
    let anchor = reopened.get_scene(anchor).unwrap();
    assert_eq!(moved.parent_scene_id, Some(container));
    assert_eq!(moved.position, Some(1));
    assert_eq!(section.parent_scene_id, Some(container));
    assert_eq!(section.position, 0);
    assert_eq!(anchor.parent_scene_id, Some(container));
    assert_eq!(anchor.position, Some(2));
    assert_eq!(
        reopened.load_scene_text(moving).unwrap().0,
        "This Scene must stay nested."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_scene_moves_across_adjacent_scene_parents_and_returns() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Adjacent Scene Parent Move Project");
    let mut app = WriterApp::create_project(&project, "Adjacent Scene Parent Move").unwrap();
    let first_container = app.create_book_scene("First Container", 0).unwrap();
    let second_container = app.create_book_scene("Second Container", 1).unwrap();
    let moving = app
        .create_scene_under_scene(first_container, "Moving Scene", 0)
        .unwrap();
    let destination_scene = app
        .create_scene_under_scene(second_container, "Destination Scene", 0)
        .unwrap();
    let (_, hash) = app.load_scene_text(moving).unwrap();
    app.save_scene_text(moving, Some(&hash), "Scene-parent boundary prose remains.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("scene-parent-boundary-move")
        .output()
        .expect("move a Scene between adjacent Scene parents through the production Linux PTY");
    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        result.status.success(),
        "Scene-parent boundary movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        reopened.get_scene(moving).unwrap().parent_scene_id,
        Some(first_container)
    );
    assert_eq!(
        reopened
            .get_scene(destination_scene)
            .unwrap()
            .parent_scene_id,
        Some(second_container)
    );
    assert_eq!(
        reopened.load_scene_text(moving).unwrap().0,
        "Scene-parent boundary prose remains."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_move_earlier_later_crosses_sections_and_persists_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Cross Parent Outline Move Project");
    let mut app = WriterApp::create_project(&project, "Cross Parent Outline Move").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let third_section = app.create_section("Part Three", 2).unwrap();
    app.create_chapter(Some(first_section), "Chapter Twelve", 0)
        .unwrap();
    let moving = app
        .create_chapter(Some(first_section), "Chapter Thirteen", 1)
        .unwrap();
    let destination = app
        .create_chapter(Some(second_section), "Chapter Fourteen", 0)
        .unwrap();
    let scene = app.create_scene(moving, "Scene Thirteen", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Text stays with Chapter Thirteen.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("cross-parent-outline-move")
        .output()
        .expect("move a populated chapter across Sections through the production Linux PTY");
    assert!(
        result.status.success(),
        "cross-parent Outline movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let chapters = reopened.list_structural_nodes().unwrap();
    assert_eq!(
        chapters
            .iter()
            .find(|node| node.id == moving)
            .unwrap()
            .parent_id,
        Some(first_section)
    );
    assert_eq!(
        chapters
            .iter()
            .find(|node| node.id == destination)
            .unwrap()
            .parent_id,
        Some(second_section)
    );
    assert_eq!(
        chapters
            .iter()
            .find(|node| node.id == third_section)
            .unwrap()
            .parent_id,
        None
    );
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(moving));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Text stays with Chapter Thirteen."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn uat108_chapter_moves_between_populated_parts_and_reveals_destination() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Populated Cross Parent Movement");
    let mut app = WriterApp::create_project(&project, "Populated Cross Parent Movement").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let first_chapter = app
        .create_chapter(Some(first_section), "Chapter Twelve", 0)
        .unwrap();
    let moving = app
        .create_chapter(Some(first_section), "Chapter Thirteen", 1)
        .unwrap();
    let mut destination_chapters = Vec::new();
    for number in 14..=20 {
        destination_chapters.push(
            app.create_chapter(
                Some(second_section),
                &format!("Chapter {number}"),
                number - 14,
            )
            .unwrap(),
        );
    }
    let moving_scene = app.create_scene(moving, "Scene Thirteen", 0).unwrap();
    let (_, hash) = app.load_scene_text(moving_scene).unwrap();
    app.save_scene_text(
        moving_scene,
        Some(&hash),
        "The chapter subtree remains intact.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("uat108-populated-cross-parent-move")
        .output()
        .expect("exercise populated cross-Section movement through the production Linux PTY");
    assert!(
        result.status.success(),
        "populated cross-parent Outline movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == moving)
            .unwrap()
            .parent_id,
        Some(first_section),
        "the reverse Move Earlier must return the selected Chapter to Part One"
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == moving)
            .unwrap()
            .position,
        1
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == first_chapter)
            .unwrap()
            .parent_id,
        Some(first_section)
    );
    for (offset, chapter) in destination_chapters.iter().enumerate() {
        let persisted = nodes.iter().find(|node| node.id == *chapter).unwrap();
        assert_eq!(persisted.parent_id, Some(second_section));
        assert_eq!(persisted.position, offset as u32);
    }
    assert_eq!(
        reopened.get_scene(moving_scene).unwrap().chapter_id,
        Some(moving)
    );
    assert_eq!(
        reopened.load_scene_text(moving_scene).unwrap().0,
        "The chapter subtree remains intact."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_move_earlier_later_reorders_mixed_structural_types_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Mixed Structural Outline Move Project");
    let mut app = WriterApp::create_project(&project, "Mixed Structural Outline Move").unwrap();
    let chapter = app.create_chapter(None, "Opening Chapter", 0).unwrap();
    let section = app.create_section("Part One", 1).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("mixed-structural-outline-move")
        .output()
        .expect("move a Chapter across a Section through production terminal input");
    assert!(
        result.status.success(),
        "mixed-type Outline movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    let moved_chapter = nodes.iter().find(|node| node.id == chapter).unwrap();
    let moved_section = nodes.iter().find(|node| node.id == section).unwrap();
    assert_eq!(moved_chapter.parent_id, None);
    assert_eq!(moved_chapter.position, 0);
    assert_eq!(moved_section.parent_id, None);
    assert_eq!(moved_section.position, 1);
}

#[cfg(target_os = "linux")]
#[test]
fn selectable_book_root_builds_a_mixed_hierarchy_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Book Root PTY Project");
    drop(WriterApp::create_project(&project, "Book Root PTY Project").unwrap());
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("book-root-hierarchy")
        .output()
        .expect("create Book-level and nested manuscript items in the production Linux PTY");
    assert!(
        result.status.success(),
        "Book-root author workflow PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    let section = nodes
        .iter()
        .find(|node| node.kind == "section" && node.title == "Part One")
        .expect("the Book-level Section survives explicit save and reopen");
    let chapter = nodes
        .iter()
        .find(|node| node.kind == "chapter" && node.title == "Chapter One")
        .expect("the Section-owned Chapter survives explicit save and reopen");
    assert_eq!(section.parent_id, None);
    assert_eq!(section.position, 1);
    assert_eq!(chapter.parent_id, Some(section.id));
    let scenes = reopened.list_scenes(false).unwrap();
    let book_scene = scenes
        .iter()
        .find(|scene| scene.scene.title == "Book Opening")
        .expect("a Scene can be created directly under the Book");
    let chapter_scene = scenes
        .iter()
        .find(|scene| scene.scene.title == "Chapter Opening")
        .expect("a Scene can be created under the nested Chapter");
    assert_eq!(book_scene.chapter_id, None);
    assert_eq!(book_scene.position, Some(0));
    assert_eq!(chapter_scene.chapter_id, Some(chapter.id));
    let (_, book_hash) = reopened.load_scene_text(book_scene.scene.id).unwrap();
    reopened
        .save_scene_text(book_scene.scene.id, Some(&book_hash), "BOOK-ROOT-PROSE")
        .unwrap();
    let (_, chapter_hash) = reopened.load_scene_text(chapter_scene.scene.id).unwrap();
    reopened
        .save_scene_text(
            chapter_scene.scene.id,
            Some(&chapter_hash),
            "CHAPTER-CHILD-PROSE",
        )
        .unwrap();
    let markdown = reopened
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let manuscript = String::from_utf8(markdown.bytes).unwrap();
    assert!(
        manuscript.find("BOOK-ROOT-PROSE").unwrap()
            < manuscript.find("CHAPTER-CHILD-PROSE").unwrap(),
        "compilation must preserve Book-level content before descendant content"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn book_root_outline_workflow_inserts_moves_and_collapses_containers_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Book Root Journey");
    let mut app = WriterApp::create_project(&project, "Book Root Journey").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter_one = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let chapter_two = app.create_chapter(Some(section), "Chapter Two", 1).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("book-root-workflow")
        .output()
        .expect("run Book-root operations through the production terminal");
    assert!(
        result.status.success(),
        "Book-root outline author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    let section_node = nodes.iter().find(|node| node.id == section).unwrap();
    let second_section = nodes
        .iter()
        .find(|node| node.kind == "section" && node.title == "Part Two")
        .expect("Section inserted after a Book-level Scene remains a Book child");
    let chapter_one_node = nodes.iter().find(|node| node.id == chapter_one).unwrap();
    let chapter_two_node = nodes.iter().find(|node| node.id == chapter_two).unwrap();
    assert_eq!(section_node.parent_id, None);
    assert_eq!(second_section.parent_id, None);
    assert_eq!(chapter_one_node.parent_id, None);
    assert_eq!(chapter_two_node.parent_id, Some(section));
    let prologue = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|scene| scene.scene.title == "Prologue")
        .unwrap();
    assert_eq!(section_node.position, 0);
    assert_eq!(prologue.position, Some(1));
    assert_eq!(second_section.position, 2);
    assert_eq!(chapter_one_node.position, 3);
    let book_prologues = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .filter(|scene| scene.scene.title == "Prologue" && scene.chapter_id.is_none())
        .collect::<Vec<_>>();
    assert_eq!(
        book_prologues.len(),
        1,
        "direct insertion creates exactly one Book scene"
    );
    assert!(
        book_prologues[0].position.unwrap() > section_node.position,
        "the direct Book Scene retains its stored mixed sibling order"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn nested_scene_outline_is_visible_and_collapsible_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Nested Scene Outline Journey");
    let mut app = WriterApp::create_project(&project, "Nested Scene Outline Journey").unwrap();
    let opening = app.create_book_scene("Opening", 0).unwrap();
    let subscene = app
        .create_scene_under_scene(opening, "Subscene", 0)
        .unwrap();
    let section = app
        .create_structural_node_under_scene(
            opening,
            story_core::NodeKind::Section,
            "Nested Section",
            1,
        )
        .unwrap();
    let chapter = app
        .create_chapter(Some(section), "Nested Chapter", 0)
        .unwrap();
    let final_scene = app.create_scene(chapter, "Final Scene", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("nested-scene-outline")
        .output()
        .expect("exercise recursive Scene outlines through the production terminal PTY");
    assert!(
        result.status.success(),
        "nested Scene Outline PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let opening_record = reopened.get_scene(opening).unwrap();
    assert_eq!(opening_record.parent_scene_id, None);
    assert_eq!(
        reopened.get_scene(subscene).unwrap().parent_scene_id,
        Some(opening)
    );
    let inserted = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.scene.title == "Inserted subscene")
        .expect("the production Insert menu created a persisted nested Scene");
    assert_eq!(inserted.parent_scene_id, Some(subscene));
    assert_eq!(inserted.position, Some(0));
    let final_record = reopened.get_scene(final_scene).unwrap();
    assert_eq!(final_record.chapter_id, None);
    assert_eq!(final_record.parent_scene_id, Some(opening));
    let section_record = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == section)
        .unwrap();
    assert_eq!(section_record.parent_scene_id, Some(inserted.scene.id));
    let structural_nodes = reopened.list_structural_nodes().unwrap();
    for (title, kind) in [
        ("Scene Child Chapter", "chapter"),
        ("Scene Child Section", "section"),
    ] {
        let created = structural_nodes
            .iter()
            .find(|node| node.title == title)
            .unwrap_or_else(|| panic!("production Outliner did not persist {title}"));
        assert_eq!(created.kind, kind);
        assert_eq!(created.parent_scene_id, Some(inserted.scene.id));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn outline_section_move_earlier_later_crosses_section_parents_and_persists_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::ContentUnitKind;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Cross Parent Section Project");
    let mut app = WriterApp::create_project(&project, "Cross Parent Section").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let first_nested_section = app
        .create_structural_node(
            Some(first_section),
            story_core::NodeKind::Section,
            "Part One A",
            0,
        )
        .unwrap();
    let moving = app
        .create_structural_node(
            Some(first_section),
            story_core::NodeKind::Section,
            "Part One B",
            1,
        )
        .unwrap();
    let nested_chapter = app
        .create_chapter(Some(moving), "Nested Chapter", 0)
        .unwrap();
    let scene = app.create_scene(nested_chapter, "Nested Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "This prose follows the moved Section.")
        .unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Section Introduction",
            Some(moving),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "The Section's own prose is retained.")
        .unwrap();
    let chapter_parent = app.create_chapter(None, "Chapter Bridge", 1).unwrap();
    let destination = app.create_section("Part Two", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let run = |mode: &str| {
        Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("move a populated Section subtree through the production Linux PTY")
    };
    let into_chapter = run("cross-parent-section-into-chapter");
    assert!(
        into_chapter.status.success(),
        "Section-to-Chapter PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&into_chapter.stdout),
        String::from_utf8_lossy(&into_chapter.stderr)
    );

    let after_into_chapter = WriterApp::open_project(&project).unwrap();
    let nodes = after_into_chapter.list_structural_nodes().unwrap();
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == moving)
            .unwrap()
            .parent_id,
        Some(chapter_parent),
        "the destination Chapter identity must persist"
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == moving)
            .unwrap()
            .position,
        0
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == first_nested_section)
            .unwrap()
            .position,
        0
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == first_nested_section)
            .unwrap()
            .parent_id,
        Some(first_section)
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == nested_chapter)
            .unwrap()
            .parent_id,
        Some(moving)
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == destination)
            .unwrap()
            .parent_id,
        None
    );
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == chapter_parent)
            .unwrap()
            .parent_id,
        None
    );
    assert_eq!(
        after_into_chapter.get_scene(scene).unwrap().chapter_id,
        Some(nested_chapter)
    );
    assert_eq!(
        after_into_chapter.load_scene_text(scene).unwrap().0,
        "This prose follows the moved Section."
    );
    assert_eq!(
        after_into_chapter
            .get_content_unit(prose)
            .unwrap()
            .parent_id,
        Some(moving)
    );
    assert_eq!(
        after_into_chapter.load_content_unit_text(prose).unwrap().0,
        "The Section's own prose is retained."
    );
    drop(after_into_chapter);

    let out_of_chapter = run("cross-parent-section-out-of-chapter");
    assert!(
        out_of_chapter.status.success(),
        "Chapter-to-Section reverse movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&out_of_chapter.stdout),
        String::from_utf8_lossy(&out_of_chapter.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == moving)
            .unwrap()
            .parent_id,
        Some(first_section)
    );
    assert_eq!(
        reopened.get_scene(scene).unwrap().chapter_id,
        Some(nested_chapter)
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "This prose follows the moved Section."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn section_move_to_preserves_its_owned_prose_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::ContentUnitKind;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Prose Move Project");
    let mut app = WriterApp::create_project(&project, "Prose Move").unwrap();
    let first = app.create_section("Part One", 0).unwrap();
    let second = app.create_section("Part Two", 1).unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Opening prose",
            Some(first),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(
        prose,
        Some(&hash),
        "This prose remains attached after its move.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("section-owned-prose-move")
        .output()
        .expect("move a prose document through the production Linux PTY");
    assert!(
        result.status.success(),
        "prose Move To PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let moved = reopened.get_content_unit(prose).unwrap();
    assert_eq!(moved.parent_id, Some(first));
    let moved_section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == first)
        .unwrap();
    assert_eq!(moved_section.parent_id, Some(second));
    assert_eq!(moved_section.position, 0);
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "This prose remains attached after its move."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn section_move_to_chapter_is_offered_and_persists_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::ContentUnitKind;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Move Section To Chapter Project");
    let mut app = WriterApp::create_project(&project, "Move Section To Chapter").unwrap();
    let part = app.create_section("Part One", 0).unwrap();
    let moving = app
        .create_structural_node(
            Some(part),
            story_core::NodeKind::Section,
            "Moving Section",
            0,
        )
        .unwrap();
    let chapter = app.create_chapter(None, "Chapter Bridge", 1).unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Section Introduction",
            Some(moving),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "Move To keeps this prose attached.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("section-move-to-chapter")
        .output()
        .expect("move a Section beneath a Chapter through the production Linux PTY");
    assert!(
        result.status.success(),
        "Section Move To Chapter PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let moved = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == moving)
        .unwrap();
    assert_eq!(moved.parent_id, Some(chapter));
    assert_eq!(moved.position, 0);
    assert_eq!(
        reopened.get_content_unit(prose).unwrap().parent_id,
        Some(moving)
    );
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Move To keeps this prose attached."
    );
}

#[cfg(target_os = "linux")]
fn lock_pty_test() -> PtyTestPermit {
    let mut active = ACTIVE_PTY_TESTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    while *active >= MAX_PARALLEL_PTY_TESTS {
        active = PTY_TEST_AVAILABLE
            .wait(active)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
    *active += 1;
    PtyTestPermit
}

#[cfg(target_os = "linux")]
#[test]
fn first_run_startup_chooser_can_be_persistently_disabled_and_auto_resume_last_project() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Last Author Project");
    let app = WriterApp::create_project(&project, "Last Author Project").unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["startup-chooser", "startup-auto-resume"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg("-")
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_RECENT_PROJECT", &project)
            .output()
            .expect("run the startup chooser lifecycle through the production PTY");
        assert!(
            result.status.success(),
            "startup workflow {mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let restored = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("startup-chooser-restored")
        .output()
        .expect("verify the startup tutorial offer when a project is supplied directly");
    assert!(
        restored.status.success(),
        "restored-project startup chooser failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&restored.stdout),
        String::from_utf8_lossy(&restored.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn recent_projects_confirmation_routes_the_first_response_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in [
        "recent-confirmation-save",
        "recent-confirmation-discard",
        "recent-confirmation-save-as",
    ] {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("Current");
        let target_path = root.path().join("Target");
        let mut current = WriterApp::create_project(&project, "Current").unwrap();
        let chapter = current.create_chapter(None, "Current chapter", 0).unwrap();
        let scene = current.create_scene(chapter, "Current scene", 0).unwrap();
        let (_, hash) = current.load_scene_text(scene).unwrap();
        current
            .save_scene_text(scene, Some(&hash), "Original")
            .unwrap();
        current.save_project_state().unwrap();
        drop(current);
        if mode == "recent-confirmation-save-as" {
            std::fs::write(
                project.join(".writers-ide/staging.json"),
                r#"{"version":1,"created_at":0}"#,
            )
            .unwrap();
        }
        let mut target = WriterApp::create_project(&target_path, "Target").unwrap();
        let chapter = target.create_chapter(None, "Target chapter", 0).unwrap();
        let target_scene = target.create_scene(chapter, "Target scene", 0).unwrap();
        let (_, hash) = target.load_scene_text(target_scene).unwrap();
        target
            .save_scene_text(target_scene, Some(&hash), "Untouched target")
            .unwrap();
        target.save_project_state().unwrap();
        drop(target);
        let project_identity = project.canonicalize().unwrap();
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("home"))
            .arg(mode)
            .env("WIDE_PTY_RECENT_PROJECT", &target_path)
            .output()
            .expect("exercise Recent Projects confirmation in the production event loop");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        if mode == "recent-confirmation-save-as" {
            assert!(
                !project.exists(),
                "discarded temporary project was not retired"
            );
            let recent_path = root
                .path()
                .join("home/config/writers-ide/recent-projects.json");
            let recent: serde_json::Value =
                serde_json::from_slice(&std::fs::read(recent_path).unwrap()).unwrap();
            let recent_paths = recent["paths"].as_array().unwrap();
            assert!(
                !recent_paths.iter().any(|path| {
                    path.as_str() == Some(project_identity.to_string_lossy().as_ref())
                }),
                "discarded temporary project remained in Recent Projects: {recent_paths:?}"
            );
        } else {
            let current = WriterApp::open_project(&project).unwrap();
            assert_eq!(
                current.load_scene_text(scene).unwrap().0,
                if mode == "recent-confirmation-save" {
                    "XOriginal"
                } else {
                    "Original"
                }
            );
        }
        let target = WriterApp::open_project(&target_path).unwrap();
        assert_eq!(
            target.load_scene_text(target_scene).unwrap().0,
            "Untouched target"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn clean_startup_open_activates_the_selected_manuscript_without_redundant_confirmation() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let project = home.join("Target Manuscript");
    let mut target = WriterApp::create_project(&project, "Target Manuscript").unwrap();
    let chapter = target
        .create_chapter(None, "The Opening Chapter", 0)
        .unwrap();
    let scene = target.create_scene(chapter, "The First Scene", 0).unwrap();
    let (_, hash) = target.load_scene_text(scene).unwrap();
    target
        .save_scene_text(
            scene,
            Some(&hash),
            "Persisted opening prose remains available.",
        )
        .unwrap();
    let scene_id = target.get_scene(scene).unwrap().scene.id;
    drop(target);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg("-")
        .arg(&home)
        .arg("startup-project-open")
        .env("WIDE_PTY_OPEN_TARGET", &project)
        .output()
        .expect("open a populated project from a temporary workspace through the production PTY");
    assert!(
        result.status.success(),
        "temporary project open PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 1);
    assert_eq!(
        reopened.load_scene_text(scene_id).unwrap().0,
        "Persisted opening prose remains available."
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapter && node.title == "The Opening Chapter")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_external_text_in_first_registered_pane_remains_read_only() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("External Text in Pane One");
    let mut app = WriterApp::create_project(&project, "External Text in Pane One").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original manuscript passage.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("external-in-pane-one")
        .output()
        .expect("exercise external text in Pane 1 through the production Linux PTY");
    assert!(
        result.status.success(),
        "Pane 1 external-text PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Original manuscript passage.",
        "read-only external text in Pane 1 must not alter the manuscript"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_prefix_release_regression_preserves_panes_across_restore_and_close() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Prefix Regression");
    let mut app = WriterApp::create_project(&project, "Prefix Regression").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "RELEASE-MANUSCRIPT")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["prefix-release-create", "prefix-release-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("isolated-home"))
            .arg(mode)
            .output()
            .expect("run the pane keyboard regression through the production PTY");
        assert!(
            result.status.success(),
            "pane keyboard regression failed in {mode}\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_independent_pane_buffers_external_reference_and_focus_workflow() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Independent Pane Workflow");
    let mut app = WriterApp::create_project(&project, "Independent Pane Workflow").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let arrival = app.create_scene(chapter, "Arrival", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let (_, hash) = app.load_scene_text(arrival).unwrap();
    app.save_scene_text(arrival, Some(&hash), "Original manuscript passage.")
        .unwrap();
    let (_, later_hash) = app.load_scene_text(later).unwrap();
    app.save_scene_text(
        later,
        Some(&later_hash),
        "Later scene remains its own buffer.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("pane-buffer-workflow")
        .output()
        .expect("run the complete pane/buffer author journey through the production PTY");
    assert!(
        result.status.success(),
        "pane-buffer author journey failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let text = reopened.load_scene_text(arrival).unwrap().0;
    assert!(text.contains("Original manuscript passage."));
    assert!(text.contains("#+TITLE: Reference notes"));
    assert!(text.contains("Copied from the external reference."));
    assert_eq!(
        reopened.load_scene_text(later).unwrap().0,
        "Later scene remains its own buffer.",
        "opening the selected Outline item must not redirect edits into another scene"
    );
    assert_eq!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .filter(|node| node.title == "Chapter One")
            .count(),
        1,
        "pane-local navigation must not mutate the manuscript outline"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_structural_insert_preserves_unfocused_outline_selection() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unfocused Outline Selection");
    let mut app = WriterApp::create_project(&project, "Unfocused Outline Selection").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let arrival = app.create_scene(chapter, "Arrival", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    for (scene, text) in [(arrival, "Arrival prose."), (later, "Later prose.")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("home"))
        .arg("outline-unfocused-selection")
        .output()
        .expect("run the unfocused Outline production workflow");
    assert!(
        result.status.success(),
        "unfocused Outline PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|record| record.scene.title.as_str())
            .collect::<Vec<_>>(),
        ["Interlude", "Arrival", "Later"],
        "Move Item Earlier should move Interlude ahead of Arrival; placements: {:?}",
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|record| (&record.scene.title, record.chapter_id, record.position))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        reopened.load_scene_text(arrival).unwrap().0,
        "Arrival prose."
    );
    assert_eq!(reopened.load_scene_text(later).unwrap().0, "Later prose.");
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_inserts_chapter_after_selected_sibling_and_reopens_hierarchy() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Nested Chapter Outline");
    let mut app = WriterApp::create_project(&project, "Nested Chapter Outline").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let parent = app
        .create_chapter(Some(section), "Parent Chapter", 0)
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("home"))
        .arg("chapter-sibling-insertion")
        .output()
        .expect("run chapter insertion from a selected Chapter through the production workflow");
    assert!(
        result.status.success(),
        "chapter sibling insertion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let child = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Nested Chapter")
        .expect("inserted Chapter persisted");
    assert_eq!(child.parent_id, Some(section));
    let nodes = reopened.list_structural_nodes().unwrap();
    let parent_node = nodes.iter().find(|node| node.id == parent).unwrap();
    assert_eq!(child.position, parent_node.position + 1);
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_plot_coverage_from_the_author_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Plot Coverage Analysis");
    let mut app = WriterApp::create_project(&project, "Plot Coverage Analysis").unwrap();
    let project_id = app.get_project().unwrap().id;
    let chapter = app.create_chapter(None, "Part One", 0).unwrap();
    let section = app.create_section("Part Two", 1).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let unassigned = app.create_scene(section, "Unassigned", 0).unwrap();
    app.set_scene_included(unassigned, false).unwrap();
    app.set_scene_language(second, Some("sv-SE")).unwrap();
    app.set_scene_language(unassigned, Some("fr-FR")).unwrap();
    app.update_scene_statuses(&[first], story_core::SceneStatus::Drafting)
        .unwrap();
    app.update_scene_statuses(&[second], story_core::SceneStatus::Complete)
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Book(project_id), Some(100))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Chapter(chapter), Some(50))
        .unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Scene(first), Some(10))
        .unwrap();
    for (scene, text) in [
        (first, "one two"),
        (second, "Vi går hem nu."),
        (unassigned, "Bonjour."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let main = app.create_plotline("Main Plot").unwrap();
    let subplot = app.create_plotline("Subplot").unwrap();
    app.create_plotline("Unstarted Plot").unwrap();
    let harbor = app.create_location("Harbor").unwrap();
    let archive = app.create_location("Archive").unwrap();
    app.create_location("Unused Location").unwrap();
    app.update_scene_start_locations(&[first], Some(harbor))
        .unwrap();
    app.update_scene_end_locations(&[first], Some(harbor))
        .unwrap();
    app.update_scene_start_locations(&[second], Some(harbor))
        .unwrap();
    app.update_scene_end_locations(&[second], Some(archive))
        .unwrap();
    let mara = app.create_character("Mara Vale").unwrap();
    app.create_character("Absent Character").unwrap();
    let orin = app.create_character("Orin Vale").unwrap();
    app.set_scene_characters(second, &[(mara, story_core::ParticipationRole::Major)])
        .unwrap();
    app.set_scene_characters(
        unassigned,
        &[(orin, story_core::ParticipationRole::OffCamera)],
    )
    .unwrap();
    app.set_scene_characters(
        first,
        &[
            (mara, story_core::ParticipationRole::Pov),
            (orin, story_core::ParticipationRole::Minor),
        ],
    )
    .unwrap();
    app.set_scene_plotlines(
        first,
        &[
            story_core::ScenePlotline {
                plotline_id: main,
                role: "main".into(),
                share_basis_points: None,
            },
            story_core::ScenePlotline {
                plotline_id: subplot,
                role: "subplot".into(),
                share_basis_points: None,
            },
        ],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    app.set_scene_plotlines(
        second,
        &[
            story_core::ScenePlotline {
                plotline_id: main,
                role: "main".into(),
                share_basis_points: None,
            },
            story_core::ScenePlotline {
                plotline_id: subplot,
                role: "subplot".into(),
                share_basis_points: None,
            },
        ],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let narrative_function = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: narrative_function,
            name: "Narrative Function".into(),
            field_type: story_core::FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Chapter],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Chapter(chapter),
        narrative_function,
        &story_core::FieldValue::Text("Opening".into()),
    )
    .unwrap();
    let evidence_status = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: evidence_status,
            name: "Evidence status".into(),
            field_type: story_core::FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        evidence_status,
        &story_core::FieldValue::Text("Verified".into()),
    )
    .unwrap();
    let content_type = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: content_type,
            name: "Content type".into(),
            field_type: story_core::FieldType::Enum,
            required: false,
            default_value: None,
            enum_values: vec!["Narrative".into(), "Reference".into()],
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        content_type,
        &story_core::FieldValue::Enum("Narrative".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(second),
        content_type,
        &story_core::FieldValue::Enum("Reference".into()),
    )
    .unwrap();
    let theme = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: theme,
            name: "Primary Theme".into(),
            field_type: story_core::FieldType::Enum,
            required: false,
            default_value: None,
            enum_values: vec!["Identity".into(), "Power".into()],
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        theme,
        &story_core::FieldValue::Enum("Identity".into()),
    )
    .unwrap();
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(second),
        theme,
        &story_core::FieldValue::Enum("Power".into()),
    )
    .unwrap();
    drop(app);
    let coverage_directory = project.join(".writers-ide");
    std::fs::create_dir_all(&coverage_directory).unwrap();
    std::fs::write(
        coverage_directory.join("coverage.toml"),
        format!(
            "version = 1\n\n[[requirements]]\nid = \"mara-scenes\"\nlabel = \"Mara coverage\"\nentity_id = \"{mara}\"\ndimension = \"character\"\nminimum_scenes = 2\n"
        ),
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-plot-coverage")
        .output()
        .expect("open narrative coverage through the production author menu");
    assert!(
        result.status.success(),
        "narrative coverage author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_groups_recursive_scene_parents() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Recursive Plot Progression");
    let mut app = WriterApp::create_project(&project, "Recursive Plot Progression").unwrap();
    let project_id = app.get_project().unwrap().id;
    let parent = app.create_book_scene("Scene Parent", 0).unwrap();
    let child = app
        .create_scene_under_scene(parent, "Child Scene", 0)
        .unwrap();
    let section = app
        .create_structural_node_under_scene(parent, story_core::NodeKind::Section, "Section Act", 1)
        .unwrap();
    let section_scene = app.create_scene(section, "Section Scene", 0).unwrap();
    app.set_word_budget_target(story_core::WordBudgetOwner::Book(project_id), Some(100))
        .unwrap();
    for (scene, text) in [
        (parent, "one two three four"),
        (child, "one two three"),
        (section_scene, "one"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    let main = app.create_plotline("Main Plot").unwrap();
    let subplot = app.create_plotline("Subplot").unwrap();
    for (scene, plotline) in [(parent, main), (child, main), (section_scene, subplot)] {
        app.set_scene_plotlines(
            scene,
            &[story_core::ScenePlotline {
                plotline_id: plotline,
                role: "main".into(),
                share_basis_points: None,
            }],
            story_core::WordAttributionPolicy::Overlap,
        )
        .unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-recursive-hierarchy")
        .output()
        .expect("run recursive hierarchy Analysis through the production terminal PTY");
    assert!(
        result.status.success(),
        "recursive hierarchy Analysis PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_drills_from_prose_inclusion_to_the_exact_document() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Prose Inclusion Analysis");
    let mut app = WriterApp::create_project(&project, "Prose Inclusion Analysis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let included_scene = app.create_scene(chapter, "Included Scene", 0).unwrap();
    let excluded_scene = app.create_scene(chapter, "Excluded Scene", 1).unwrap();
    app.set_scene_included(excluded_scene, false).unwrap();
    for (id, text) in [
        (included_scene, "Included scene words."),
        (excluded_scene, "Excluded scene words."),
    ] {
        let (_, hash) = app.load_scene_text(id).unwrap();
        app.save_scene_text(id, Some(&hash), text).unwrap();
    }
    let preface = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Author Preface",
            None,
            0,
            None,
        )
        .unwrap();
    let endnotes = app
        .create_content_unit(
            story_core::ContentUnitKind::BackMatter,
            "Endnotes",
            None,
            0,
            None,
        )
        .unwrap();
    for (id, text) in [
        (preface, "PREFACE-COPY-SOURCE has several words."),
        (endnotes, "ENDNOTES-COPY-SOURCE has different words."),
    ] {
        let (_, hash) = app.load_content_unit_text(id).unwrap();
        app.save_content_unit_text(id, Some(&hash), text).unwrap();
    }
    app.set_content_unit_included(endnotes, false).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-publication-inclusion")
        .output()
        .expect("open and drill into publication inclusion from the production Analysis menu");
    assert!(
        result.status.success(),
        "publication inclusion author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(!reopened.scene_is_included(excluded_scene).unwrap());
    assert!(!reopened.content_unit_is_included(endnotes).unwrap());
    assert_eq!(
        reopened.load_content_unit_text(endnotes).unwrap().0,
        "ENDNOTES-COPY-SOURCE has different words."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_reports_semantic_images_and_tables() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Media Inventory");
    let mut app = WriterApp::create_project(&project, "Media Inventory").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Illustrated scene", 0).unwrap();
    app.create_scene(chapter, "Text-only scene", 1).unwrap();
    app.create_scene(chapter, "Empty scene", 2).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "Text.\n\n![Harbor map](harbor.svg)\n\n![](diagram.svg)\n\n| Name | Value |\n| --- | --- |\n| A | 1 |",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-media-inventory")
        .output()
        .expect("open figure and table analysis through the production author menu");
    assert!(
        result.status.success(),
        "figure and table analysis author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_reports_heading_hierarchy_and_opens_prose_document() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Heading Analysis");
    let mut app = WriterApp::create_project(&project, "Heading Analysis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let opening = app.create_scene(chapter, "Opening", 0).unwrap();
    let plain = app.create_scene(chapter, "Plain scene", 1).unwrap();
    let third = app.create_scene(chapter, "Another scene", 2).unwrap();
    let preface = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Preface",
            None,
            0,
            None,
        )
        .unwrap();
    for (id, source) in [
        (opening, "# Welcome\n\n### Safety\n\nOpening prose."),
        (plain, "Unstructured scene prose."),
        (third, "Another unstructured scene."),
    ] {
        let (_, hash) = app.load_scene_text(id).unwrap();
        app.save_scene_text(id, Some(&hash), source).unwrap();
    }
    let (_, hash) = app.load_content_unit_text(preface).unwrap();
    app.save_content_unit_text(
        preface,
        Some(&hash),
        "## Reader guide\n\nPreface prose target.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-heading-hierarchy")
        .output()
        .expect("open heading hierarchy analysis through the production menu");
    assert!(
        result.status.success(),
        "heading hierarchy author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_compares_document_readability_and_drills_down() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Document Readability");
    let mut app = WriterApp::create_project(&project, "Document Readability").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let opening = app.create_scene(chapter, "Opening", 0).unwrap();
    let french = app.create_scene(chapter, "French note", 1).unwrap();
    let spanish = app.create_scene(chapter, "Spanish note", 2).unwrap();
    app.create_scene(chapter, "Other scene", 3).unwrap();
    app.set_scene_language(french, Some("fr-FR")).unwrap();
    app.set_scene_language(spanish, Some("es-ES")).unwrap();
    for (scene, text) in [
        (
            opening,
            "The river bends beneath the distant hill. Mara walks toward the quiet station. The morning signal remains unseen. Opening document source for analysis.",
        ),
        (french, "Le narrateur arrive dans la ville."),
        (spanish, "El gato come. La niña lee."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-document-readability")
        .output()
        .expect("open per-document readability through the production Analysis menu");
    assert!(
        result.status.success(),
        "document readability workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_measures_a_selected_manuscript_passage() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Selected Passage Readability");
    let mut app = WriterApp::create_project(&project, "Selected Passage Readability").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let opening = app.create_scene(chapter, "Opening", 0).unwrap();
    app.create_scene(chapter, "Second scene", 1).unwrap();
    app.create_scene(chapter, "Third scene", 2).unwrap();
    let source = "The river bends beneath the distant hill. Mara walks toward the quiet station. The morning signal remains unseen.";
    let (_, hash) = app.load_scene_text(opening).unwrap();
    app.save_scene_text(opening, Some(&hash), source).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-selection-readability")
        .output()
        .expect("open selection readability through the production Analysis menu");
    assert!(
        result.status.success(),
        "selected-passage readability workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_issue_status_and_linked_scenes() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Issue Analysis");
    let mut app = WriterApp::create_project(&project, "Issue Analysis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let linked = app.create_scene(chapter, "Evidence missing", 0).unwrap();
    app.create_scene(chapter, "Another scene", 1).unwrap();
    app.create_scene(chapter, "Third scene", 2).unwrap();
    let issue = app.create_issue("Verify source").unwrap();
    app.link_issue(linked, issue).unwrap();
    let (_, hash) = app.load_scene_text(linked).unwrap();
    app.save_scene_text(
        linked,
        Some(&hash),
        "This passage needs source verification.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-issue-coverage")
        .output()
        .expect("open issue analysis through the production Analysis menu");
    assert!(
        result.status.success(),
        "issue analysis author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_research_evidence_coverage_and_drilldown() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Research Coverage");
    let mut app = WriterApp::create_project(&project, "Research Coverage").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    app.create_scene(chapter, "Second", 1).unwrap();
    app.create_scene(chapter, "Third", 2).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Primary evidence in this scene.")
        .unwrap();
    let map = app
        .create_research_item("Survey map", "map notes", "text", None, None)
        .unwrap();
    let census = app
        .create_research_item("Census", "population notes", "text", None, None)
        .unwrap();
    app.create_research_item("Unused source", "unused", "text", None, None)
        .unwrap();
    for (research, label) in [(map, "map citation"), (census, "census citation")] {
        app.create_story_link(&story_core::StoryLink {
            id: story_core::LinkId::new(),
            source: story_core::EntityRef::Scene(first),
            source_anchor: None,
            target: story_core::EntityRef::Research(research),
            target_anchor: None,
            kind: story_core::LinkKind::Cites,
            label: label.into(),
        })
        .unwrap();
    }
    let second = app.list_scenes(false).unwrap()[1].scene.id;
    app.create_story_link(&story_core::StoryLink {
        id: story_core::LinkId::new(),
        source: story_core::EntityRef::Scene(second),
        source_anchor: None,
        target: story_core::EntityRef::Research(map),
        target_anchor: None,
        kind: story_core::LinkKind::Cites,
        label: "second citation".into(),
    })
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-research-coverage")
        .output()
        .expect("open Research Coverage through the production Analysis menu");
    assert!(
        result.status.success(),
        "Research Coverage author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_required_metadata_completeness() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Metadata Completeness");
    let mut app = WriterApp::create_project(&project, "Metadata Completeness").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    app.create_scene(chapter, "First scene", 0).unwrap();
    app.create_scene(chapter, "Second scene", 1).unwrap();
    app.create_scene(chapter, "Third scene", 2).unwrap();
    let field = story_core::FieldId::new();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: field,
            name: "Source reviewed".into(),
            field_type: story_core::FieldType::Text,
            required: true,
            default_value: Some(story_core::FieldValue::Text(String::new())),
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Scene],
    )
    .unwrap();
    let first = app.list_scenes(false).unwrap()[0].scene.id;
    app.set_custom_field_for_owner(
        story_core::CustomFieldOwner::Scene(first),
        field,
        &story_core::FieldValue::Text("Verified".into()),
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-metadata-completeness")
        .output()
        .expect("open required metadata analysis through the production Analysis menu");
    assert!(
        result.status.success(),
        "metadata completeness author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_custom_metadata_report_opens_structural_owner_by_identity() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Metadata Report Drilldown");
    let mut app = WriterApp::create_project(&project, "Metadata Report Drilldown").unwrap();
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
            story_core::CustomFieldOwnerKind::Section,
            story_core::CustomFieldOwnerKind::Chapter,
            story_core::CustomFieldOwnerKind::Scene,
        ],
    )
    .unwrap();
    for owner in [
        story_core::CustomFieldOwner::Section(section),
        story_core::CustomFieldOwner::Chapter(chapter),
        story_core::CustomFieldOwner::Scene(scene),
    ] {
        app.set_custom_field_for_owner(
            owner,
            field,
            &story_core::FieldValue::Text("Turning point".into()),
        )
        .unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-custom-metadata-owner")
        .arg(chapter.to_string())
        .output()
        .expect("open structural metadata report in the production terminal");
    assert!(
        result.status.success(),
        "custom metadata owner drill-down failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_drills_down_from_chronological_plotline_lanes() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::{ChronologyPreferences, WriterApp};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Plotline Timeline Lanes");
    let mut app = WriterApp::create_project(&project, "Plotline Timeline Lanes").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let earlier = app.create_scene(chapter, "Earlier", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let undated = app.create_scene(chapter, "Undated", 2).unwrap();
    for (scene, prose) in [
        (earlier, "EARLIER-SCENE-PROSE"),
        (later, "LATER-SCENE-PROSE"),
        (undated, "UNDATED-SCENE-PROSE"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    let main = app.create_plotline("Main").unwrap();
    for scene in [earlier, later] {
        app.set_scene_plotlines(
            scene,
            &[story_core::ScenePlotline {
                plotline_id: main,
                role: "advances".into(),
                share_basis_points: None,
            }],
            story_core::WordAttributionPolicy::Overlap,
        )
        .unwrap();
    }
    let origin = story_core::StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap();
    app.set_chronology_preferences(ChronologyPreferences {
        enabled: true,
        ..ChronologyPreferences::default()
    })
    .unwrap();
    app.set_story_calendar_origin(origin).unwrap();
    for (scene_id, date) in [(earlier, "1960-07-12 10:00"), (later, "1960-07-13 18:00")] {
        let mut scene = app.get_scene(scene_id).unwrap().scene;
        scene.start_time = origin.parse_time(date).unwrap();
        app.update_scene_metadata(&scene).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-plotline-timeline")
        .output()
        .expect("open plotline timeline lanes and navigate to a manuscript Scene");
    assert!(
        result.status.success(),
        "plotline timeline lane author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_exposes_and_drills_into_continuity_failures() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::{ChronologyPreferences, WriterApp};
    use story_core::{StoryEvent, StoryEventDependency, StoryTime};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Continuity Analysis");
    let mut app = WriterApp::create_project(&project, "Continuity Analysis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The train waits at the station.")
        .unwrap();
    app.set_chronology_preferences(ChronologyPreferences {
        enabled: true,
        ..ChronologyPreferences::default()
    })
    .unwrap();
    let departure = StoryEvent {
        id: story_core::EventId::new(),
        title: "Departure".into(),
        description: String::new(),
        start: StoryTime::exact(30),
        end: StoryTime::exact(50),
        source_time_text: "morning".into(),
    };
    let arrival = StoryEvent {
        id: story_core::EventId::new(),
        title: "Arrival".into(),
        description: String::new(),
        start: StoryTime::exact(10),
        end: StoryTime::exact(20),
        source_time_text: "before dawn".into(),
    };
    app.add_story_event(&departure).unwrap();
    app.add_story_event(&arrival).unwrap();
    app.add_event_dependency(&StoryEventDependency {
        predecessor: departure.id,
        successor: arrival.id,
        kind: "precedes".into(),
        notes: "Departure is recorded after Arrival".into(),
    })
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-continuity")
        .output()
        .expect("show continuity failures and navigate to the recorded event in production WIDE");
    assert!(
        result.status.success(),
        "continuity Analysis production workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_parallel_character_events_and_drilldown() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{EventCharacterParticipation, EventParticipationRole, StoryEvent, StoryTime};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Parallel Character Events");
    let mut app = WriterApp::create_project(&project, "Parallel Character Events").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let linked_scene = app.create_scene(chapter, "The council", 0).unwrap();
    let duplicate_title_scene = app.create_scene(chapter, "The council", 1).unwrap();
    app.create_scene(chapter, "A third scene", 2).unwrap();
    let mara = app.create_character("Mara").unwrap();
    let signal = StoryEvent {
        id: story_core::EventId::new(),
        title: "The signal".into(),
        description: String::new(),
        start: StoryTime::exact(10),
        end: StoryTime::exact(20),
        source_time_text: "before dawn".into(),
    };
    let council = StoryEvent {
        id: story_core::EventId::new(),
        title: "The council".into(),
        description: String::new(),
        start: StoryTime::exact(30),
        end: StoryTime::exact(50),
        source_time_text: "morning".into(),
    };
    app.add_story_event(&signal).unwrap();
    app.add_story_event(&council).unwrap();
    app.set_event_characters(
        signal.id,
        &[EventCharacterParticipation {
            character_id: mara,
            role: EventParticipationRole::Witness,
        }],
    )
    .unwrap();
    app.set_event_characters(
        council.id,
        &[EventCharacterParticipation {
            character_id: mara,
            role: EventParticipationRole::Participant,
        }],
    )
    .unwrap();
    app.link_event(linked_scene, council.id, "depicts").unwrap();
    app.link_event(duplicate_title_scene, council.id, "depicts")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-character-events")
        .arg(linked_scene.to_string())
        .arg(signal.id.to_string())
        .arg(council.id.to_string())
        .output()
        .expect("open parallel character events through the production Analysis menu");
    assert!(
        result.status.success(),
        "parallel character event Analysis workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_scene_purpose_coverage_and_drilldown() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Purpose");
    let mut app = WriterApp::create_project(&project, "Scene Purpose").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Setup One", 0).unwrap();
    let second = app.create_scene(chapter, "Setup Two", 1).unwrap();
    app.create_scene(chapter, "Unassigned", 2).unwrap();
    for (scene, purpose, prose) in [
        (first, "Setup", "Purpose analysis first."),
        (second, "Setup", "gamma delta epsilon"),
    ] {
        let mut metadata = app.get_scene(scene).unwrap().scene;
        metadata.purpose = purpose.into();
        app.update_scene_metadata(&metadata).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-scene-purpose")
        .arg("9")
        .output()
        .expect("open scene purpose report through the production Analysis menu");
    assert!(
        result.status.success(),
        "scene purpose Analysis workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let export_result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-scene-purpose-svg")
        .output()
        .expect("export Scene Purpose chart through the production Analysis menu");
    assert!(
        export_result.status.success(),
        "scene purpose SVG author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&export_result.stdout),
        String::from_utf8_lossy(&export_result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_analysis_shows_recorded_character_conflicts_and_drilldown() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Conflict Analysis");
    let mut app = WriterApp::create_project(&project, "Conflict Analysis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let linked = app.create_scene(chapter, "The argument", 0).unwrap();
    app.create_scene(chapter, "Another scene", 1).unwrap();
    app.create_scene(chapter, "A third scene", 2).unwrap();
    let mara = app.create_character("Mara").unwrap();
    app.create_character("Lee").unwrap();
    app.set_character_field(mara, "internal_conflict", "Torn between duty and safety.")
        .unwrap();
    app.set_character_field(
        mara,
        "external_conflict",
        "The council insists she reveal the source.",
    )
    .unwrap();
    app.set_scene_characters(linked, &[(mara, story_core::ParticipationRole::Major)])
        .unwrap();
    let (_, hash) = app.load_scene_text(linked).unwrap();
    app.save_scene_text(
        linked,
        Some(&hash),
        "Conflict profile evidence in this scene.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-conflict-profile")
        .output()
        .expect("open character Conflict Analysis through the production menu");
    assert!(
        result.status.success(),
        "Conflict Analysis author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_hierarchical_word_budget_editing_persists_author_allocations() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Budget Novel");
    let mut app = WriterApp::create_project(&project, "Budget Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter_titles = (1..=13)
        .map(|index| format!("Chapter {index}"))
        .collect::<Vec<_>>();
    let chapters = app
        .create_structural_nodes_batch(
            Some(section),
            story_core::NodeKind::Chapter,
            &chapter_titles,
            0,
        )
        .unwrap();
    let opening = app.create_scene(chapters[0], "Opening", 0).unwrap();
    let arrival = app.create_scene_under_scene(opening, "Arrival", 0).unwrap();
    let interlude = app.create_scene(chapters[0], "Interlude", 1).unwrap();
    let project_id = app.get_project().unwrap().id;
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("word-budget-workflow")
        .output()
        .expect("run the production word-budget author workflow");
    assert!(
        result.status.success(),
        "word-budget PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(project).unwrap();
    assert_eq!(
        reopened
            .word_budget_allocation(story_core::WordBudgetOwner::Book(project_id))
            .unwrap()
            .target_words,
        Some(52_000)
    );
    assert_eq!(
        reopened
            .word_budget_allocation(story_core::WordBudgetOwner::Section(section))
            .unwrap()
            .target_words,
        Some(52_000)
    );
    let targets = chapters
        .iter()
        .map(|chapter| {
            reopened
                .word_budget_allocation(story_core::WordBudgetOwner::Chapter(*chapter))
                .unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(targets[0].target_words, Some(8_000));
    assert_eq!(targets[0].mode, story_core::WordBudgetMode::Manual);
    assert_eq!(
        targets[1..]
            .iter()
            .filter(|target| target.target_words == Some(3_667))
            .count(),
        8
    );
    assert_eq!(
        targets[1..]
            .iter()
            .filter(|target| target.target_words == Some(3_666))
            .count(),
        4
    );
    assert_eq!(
        targets
            .iter()
            .map(|target| target.target_words.unwrap())
            .sum::<u64>(),
        52_000,
        "manual and calculated Chapter targets must reconcile exactly to the Section target"
    );
    assert!(
        targets[1..]
            .iter()
            .all(|target| target.mode == story_core::WordBudgetMode::Calculated)
    );
    assert_eq!(
        reopened
            .word_budget_allocation(story_core::WordBudgetOwner::Scene(opening))
            .unwrap(),
        story_core::WordBudgetAllocation {
            owner: story_core::WordBudgetOwner::Scene(opening),
            target_words: Some(2_000),
            mode: story_core::WordBudgetMode::Manual,
        }
    );
    assert_eq!(
        reopened
            .word_budget_allocation(story_core::WordBudgetOwner::Scene(interlude))
            .unwrap(),
        story_core::WordBudgetAllocation {
            owner: story_core::WordBudgetOwner::Scene(interlude),
            target_words: Some(6_000),
            mode: story_core::WordBudgetMode::Calculated,
        }
    );
    assert_eq!(
        reopened
            .word_budget_allocation(story_core::WordBudgetOwner::Scene(arrival))
            .unwrap(),
        story_core::WordBudgetAllocation {
            owner: story_core::WordBudgetOwner::Scene(arrival),
            target_words: Some(2_000),
            mode: story_core::WordBudgetMode::Calculated,
        }
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_publication_heading_and_toc_controls_compile_as_configured() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Publication Presentation Novel");
    let mut app = WriterApp::create_project(&project, "Publication Presentation").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let first_chapter = app
        .create_chapter(Some(first_section), "First Chapter", 0)
        .unwrap();
    let first_scene = app.create_scene(first_chapter, "First Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(first_scene).unwrap();
    app.save_scene_text(first_scene, Some(&hash), "First section prose.")
        .unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    let second_chapter = app
        .create_chapter(Some(second_section), "Second Chapter", 0)
        .unwrap();
    let second_scene = app.create_scene(second_chapter, "Second Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(second_scene).unwrap();
    app.save_scene_text(second_scene, Some(&hash), "Second section prose.")
        .unwrap();
    app.create_builtin_compile_configuration("review", "markdown")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("publication-heading-toc")
        .output()
        .expect("configure publication heading and TOC controls through production menus");
    assert!(
        result.status.success(),
        "publication heading/TOC PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let recipe = reopened.get_compile_configuration("review").unwrap();
    let second_identity = format!("group:{second_section}");
    assert!(!recipe.presentation.include_section_titles);
    assert!(!recipe.presentation.include_chapter_titles);
    assert!(!recipe.presentation.include_scene_titles);
    assert!(recipe.presentation.include_table_of_contents);
    assert!(!recipe.presentation.include_group_titles);
    assert!(!recipe.presentation.include_matter_titles);
    assert_eq!(
        recipe.presentation.heading_overrides.get(&second_identity),
        Some(&story_document::HeadingVisibility::Show)
    );
    assert_eq!(
        recipe
            .presentation
            .heading_overrides
            .get(&format!("group:{second_chapter}")),
        Some(&story_document::HeadingVisibility::Show)
    );
    assert_eq!(
        recipe
            .presentation
            .heading_overrides
            .get(&format!("unit:{second_scene}")),
        Some(&story_document::HeadingVisibility::Show)
    );
    assert_eq!(
        recipe.presentation.toc_overrides.get(&second_identity),
        Some(&false)
    );
    assert_eq!(
        recipe
            .presentation
            .item_inclusion_overrides
            .get(&format!("unit:{second_scene}")),
        Some(&false)
    );
    assert_eq!(recipe.presentation.replacement_rules.len(), 1);
    assert_eq!(recipe.presentation.replacement_rules[0].pattern, "Part One");
    assert_eq!(
        recipe.presentation.replacement_rules[0].replacement,
        "Volume One"
    );
    assert!(recipe.presentation.replacement_rules[0].regular_expression);
    assert!(!recipe.presentation.replacement_rules[0].case_sensitive);
    assert!(recipe.presentation.replacement_rules[0].whole_word);
    let build = reopened.compile_configuration("review", false).unwrap();
    assert_eq!(build.status, "success");
    let compiled = std::fs::read_to_string(project.join(&recipe.output)).unwrap();
    assert!(compiled.contains("# Contents"), "{compiled}");
    assert!(compiled.contains("[Volume One](#"), "{compiled}");
    assert!(!compiled.contains("[Part One](#"), "{compiled}");
    assert!(!compiled.contains("[Part Two](#"), "{compiled}");
    let headings = compiled
        .lines()
        .filter(|line| line.starts_with('#'))
        .collect::<Vec<_>>();
    for hidden in ["Part One", "Chapter One", "First Scene"] {
        assert!(
            !headings.iter().any(|heading| heading.contains(hidden)),
            "hidden heading {hidden:?} leaked into Markdown headings: {headings:?}"
        );
    }
    assert!(!compiled.contains("# Part Two {"), "{compiled}");
    assert!(
        !headings
            .iter()
            .any(|heading| heading.contains("Second Chapter")),
        "excluded section retained a child heading: {headings:?}"
    );
    assert!(
        !headings
            .iter()
            .any(|heading| heading.contains("Second Scene")),
        "excluded scene heading leaked into Markdown: {headings:?}"
    );
    assert!(compiled.contains("First section prose."), "{compiled}");
    assert!(
        !compiled.contains("Second section prose."),
        "profile-specific exclusion leaked into Markdown output: {compiled}"
    );

    // Exercise the same author-configured presentation through the actual
    // EPUB backend. Markdown-only checks do not catch format-specific heading
    // regressions in publication output.
    reopened
        .create_builtin_compile_configuration("ebook", "ebook")
        .unwrap();
    let mut ebook = reopened.get_compile_configuration("ebook").unwrap();
    ebook.presentation = recipe.presentation.clone();
    reopened
        .update_compile_configuration("ebook", &ebook)
        .unwrap();
    let epub_build = reopened.compile_configuration("ebook", false).unwrap();
    assert_eq!(epub_build.status, "success", "{epub_build:?}");
    let epub_path = project.join(&ebook.output);
    let epub_file = std::fs::File::open(&epub_path).unwrap();
    let mut archive = zip::ZipArchive::new(epub_file).unwrap();
    let mut chapter_xhtml = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).unwrap();
        let name = entry.name().to_owned();
        if (name.ends_with(".xhtml") || name.ends_with(".html"))
            && !name.to_ascii_lowercase().contains("nav")
        {
            let mut contents = String::new();
            std::io::Read::read_to_string(&mut entry, &mut contents).unwrap();
            chapter_xhtml.push(contents);
        }
    }
    let first_epub_chapter = chapter_xhtml
        .iter()
        .find(|contents| contents.contains("First section prose."))
        .expect("first scene prose must be present in EPUB XHTML");
    assert!(
        chapter_xhtml
            .iter()
            .all(|contents| !contents.contains("Second section prose.")),
        "profile-excluded prose leaked into EPUB XHTML: {chapter_xhtml:?}"
    );
    assert!(
        !first_epub_chapter.contains("<h1>Part One")
            && !first_epub_chapter.contains("<h2>Part One")
            && !first_epub_chapter.contains("<h3>Part One")
            && !first_epub_chapter.contains("<h1>Chapter One")
            && !first_epub_chapter.contains("<h2>Chapter One")
            && !first_epub_chapter.contains("<h3>Chapter One")
            && !first_epub_chapter.contains("<h1>First Scene")
            && !first_epub_chapter.contains("<h2>First Scene")
            && !first_epub_chapter.contains("<h3>First Scene"),
        "hidden Section/Chapter/Scene title leaked into EPUB headings: {first_epub_chapter}"
    );
    assert!(
        chapter_xhtml.iter().all(|contents| {
            !contents.contains("Second Chapter") && !contents.contains("Second Scene")
        }),
        "profile-excluded Scene or its now-empty headings leaked into EPUB XHTML: {chapter_xhtml:?}"
    );
    assert_eq!(
        reopened.load_scene_text(first_scene).unwrap().0,
        "First section prose."
    );
    assert_eq!(
        reopened.load_scene_text(second_scene).unwrap().0,
        "Second section prose."
    );
    assert_eq!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .find(|node| node.id == second_chapter)
            .unwrap()
            .parent_id,
        Some(second_section)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_creates_and_edits_section_and_chapter_custom_metadata() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::CustomFieldOwner;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Structural Metadata Novel");
    let mut app = WriterApp::create_project(&project, "Structural Metadata Novel").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    app.update_structural_node_synopsis(
        section,
        "A betrayal changes the plan.\n\nThe consequences reach the whole Part.",
    )
    .unwrap();
    app.update_structural_node_synopsis(
        chapter,
        "The letter arrives before dawn.\n\nIts seal is already broken.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("structural-custom-metadata")
        .output()
        .expect("create structural metadata through the production terminal inspector");
    assert!(
        result.status.success(),
        "structural custom-metadata PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let section_field = reopened
        .custom_field_values_for_owner(CustomFieldOwner::Section(section))
        .unwrap()
        .into_iter()
        .find(|(field, _)| field.name == "Section Focus")
        .expect("the renamed and restored Section field definition and value survive reopening");
    assert_eq!(
        section_field.1,
        Some(story_core::FieldValue::Text("Betrayal".into()))
    );
    let chapter_field = reopened
        .custom_field_values_for_owner(CustomFieldOwner::Chapter(chapter))
        .unwrap()
        .into_iter()
        .find(|(field, _)| field.name == "Chapter Focus")
        .expect("the Chapter-scoped field definition and value survive reopening");
    assert_eq!(
        chapter_field.1,
        Some(story_core::FieldValue::Text("Revelation".into()))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_filters_outline_by_structural_custom_metadata() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{
        CustomFieldDefinition, CustomFieldOwner, CustomFieldOwnerKind, FieldId, FieldType,
        FieldValue,
    };

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Structural Metadata Filter Novel");
    let mut app = WriterApp::create_project(&project, "Structural Metadata Filter Novel").unwrap();
    let section_one = app.create_section("Part One", 0).unwrap();
    let section_two = app.create_section("Part Two", 1).unwrap();
    let chapter_one = app
        .create_chapter(Some(section_one), "Chapter One", 0)
        .unwrap();
    let chapter_two = app
        .create_chapter(Some(section_two), "Chapter Two", 0)
        .unwrap();
    let section_scene = app.create_scene(section_one, "Section clue", 0).unwrap();
    let chapter_scene = app.create_scene(chapter_one, "Chapter clue", 0).unwrap();
    let scene_container = app.create_scene(chapter_one, "Scene parent", 1).unwrap();
    let nested_section = app
        .create_structural_node_under_scene(
            scene_container,
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let nested_chapter = app
        .create_chapter(Some(nested_section), "Nested Chapter", 0)
        .unwrap();
    let nested_scene = app
        .create_scene(nested_chapter, "Nested betrayal clue", 0)
        .unwrap();
    let unrelated_scene = app.create_scene(chapter_two, "Nonmatching", 0).unwrap();
    let field = FieldId::new();
    app.define_custom_field_for_owners(
        &CustomFieldDefinition {
            id: field,
            name: "Section Theme".into(),
            field_type: FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        },
        &[CustomFieldOwnerKind::Section],
    )
    .unwrap();
    app.set_custom_field_for_owner(
        CustomFieldOwner::Section(section_one),
        field,
        &FieldValue::Text("Betrayal".into()),
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("structural-metadata-filter")
        .output()
        .expect("save and apply an owner-scoped metadata query through the production terminal");
    assert!(
        result.status.success(),
        "structural metadata filter PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let query = reopened
        .list_saved_queries()
        .unwrap()
        .into_iter()
        .find(|query| query.name == "Betrayal Descendants")
        .expect("the author-created metadata query is saved in the project");
    let matches = reopened.run_scene_query(query.id).unwrap();
    assert!(matches.contains(&section_scene));
    assert!(matches.contains(&chapter_scene));
    assert!(
        matches.contains(&nested_scene),
        "Section-owned metadata must be inherited through a Scene → Section → Chapter chain"
    );
    assert!(!matches.contains(&unrelated_scene));
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_keybinding_manager_shows_direct_and_menu_routes() {
    let _guard = lock_pty_test();
    use std::process::Command;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Keyboard Route Manager");
    drop(story_app::WriterApp::create_project(&project, "Keyboard Route Manager").unwrap());

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("keybinding-menu-route")
        .output()
        .expect("inspect menu access routes through the production Keybinding Manager");
    assert!(
        result.status.success(),
        "Keybinding Manager PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_grammar_activity_preserves_unfocused_outline_selection() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Grammar And Outline Isolation");
    let mut app = WriterApp::create_project(&project, "Grammar And Outline Isolation").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let arrival = app.create_scene(chapter, "Arrival", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    for (scene, text) in [
        (arrival, "They is ready."),
        (later, "Later remains unchanged."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("grammar-unfocused-outline")
        .output()
        .expect("exercise Editor, Grammar and Outline panes through the production PTY");
    assert!(
        result.status.success(),
        "Grammar/Outline PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(arrival).unwrap().0,
        "They are ready."
    );
    assert_eq!(
        reopened.load_scene_text(later).unwrap().0,
        "Later remains unchanged."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_grammar_uses_originating_pane_when_author_panes_share_a_buffer() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Shared Grammar Origin Project");
    let mut app = WriterApp::create_project(&project, "Shared Grammar Origin Project").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "They is ready.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("grammar-shared-origin")
        .output()
        .expect("exercise Grammar source routing with two panes sharing a manuscript buffer");
    assert!(
        result.status.success(),
        "shared-origin Grammar PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "They are ready."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_grammar_uses_nested_top_to_bottom_origin_pane() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Nested Grammar Origin Project");
    let mut app = WriterApp::create_project(&project, "Nested Grammar Origin Project").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "They is ready.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("grammar-nested-origin")
        .output()
        .expect("exercise Grammar source routing from a nested top-to-bottom manuscript pane");
    assert!(
        result.status.success(),
        "nested-origin Grammar PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "They are ready."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_grammar_reanchors_after_deleting_line_above_finding() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Grammar Reanchor After Edit");
    let mut app = WriterApp::create_project(&project, "Grammar Reanchor After Edit").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let arrival = app.create_scene(chapter, "Arrival", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    for (scene, text) in [
        (arrival, "Preamble.\nThey is ready."),
        (later, "Later remains unchanged."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("grammar-delete-line-above")
        .output()
        .expect("exercise Grammar after deleting and saving text above its pending finding");
    assert!(
        result.status.success(),
        "Grammar reanchor PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(arrival).unwrap().0,
        "They are ready."
    );
    assert_eq!(
        reopened.load_scene_text(later).unwrap().0,
        "Later remains unchanged."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_legacy_scenes_sidebar_is_a_numbered_focusable_outline_pane() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scenes Pane Focus Project");
    let mut app = WriterApp::create_project(&project, "Scenes Pane Focus").unwrap();
    let chapter = app.create_chapter(None, "The Arrival", 0).unwrap();
    let scene = app.create_scene(chapter, "At the Station", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The train arrived before dawn.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("editor-scenes-pane-focus")
        .output()
        .expect("run the reported Scenes/editor screen through the production Linux PTY");
    assert!(
        result.status.success(),
        "production PTY Scenes pane focus failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn literal_tab_indentation_is_visible_in_rendered_terminal_with_formatting_marks_off_and_on() {
    let _guard = lock_pty_test();
    use std::fs;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Tabbed Manuscript");
    let mut app = WriterApp::create_project(&project, "Tabbed Manuscript").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Indented Passage", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "\tINDENTED-PROSE remains indented.")
        .unwrap();
    drop(app);
    let settings = project.join(".writers-ide/editor-preferences.toml");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");

    fs::write(
        &settings,
        "[editor]\nindentation = \"tabs\"\nindent_width = 4\nshow_formatting_marks = false\n",
    )
    .unwrap();
    for mode in ["rendered-tabs-off", "rendered-tabs-on"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("inspect tab indentation in the actual terminal rendering");
        assert!(
            result.status.success(),
            "rendered tab workflow {mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        "\tINDENTED-PROSE remains indented."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn formatting_only_clipboard_is_available_in_the_format_menu_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Format Clipboard PTY");
    let mut app = WriterApp::create_project(&project, "Format Clipboard PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "**_source_** and destination")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("format-clipboard")
        .output()
        .expect("exercise Copy/Paste Formatting from the production Format menu");
    assert!(
        result.status.success(),
        "format-only clipboard PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "**_source_** and ***destination***",
        "the combined source style should be applied to the selected destination"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn footnote_is_inserted_through_the_real_insert_menu_and_persists() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Footnote PTY");
    let mut app = WriterApp::create_project(&project, "Footnote PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A factual sentence.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("footnote-insert")
        .output()
        .expect("exercise Insert > Footnote in the production terminal application");
    assert!(
        result.status.success(),
        "footnote insertion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "A factual sentence.[^wide-note-1]\n\n[^wide-note-1]: The provenance for this statement."
    );

    for format in [
        story_document::CompileFormat::Epub,
        story_document::CompileFormat::Docx,
    ] {
        let artifact = reopened
            .compile_artifact(format, false)
            .unwrap_or_else(|error| panic!("compile note to {}: {error}", format.extension()));
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(artifact.bytes))
            .unwrap_or_else(|error| {
                panic!("{} output is not a package: {error}", format.extension())
            });
        let note_text_found = (0..archive.len()).any(|index| {
            let Ok(mut entry) = archive.by_index(index) else {
                return false;
            };
            let name = entry.name().to_owned();
            let is_note_part = match format {
                story_document::CompileFormat::Epub => {
                    (name.ends_with(".xhtml") || name.ends_with(".html"))
                        && !name.to_ascii_lowercase().contains("nav")
                }
                story_document::CompileFormat::Docx => name == "word/footnotes.xml",
                _ => false,
            };
            if !is_note_part {
                return false;
            }
            let mut contents = String::new();
            std::io::Read::read_to_string(&mut entry, &mut contents).is_ok()
                && contents.contains("The provenance for this statement.")
        });
        assert!(
            note_text_found,
            "{} output did not preserve note text",
            format.extension()
        );
    }

    drop(reopened);
    let mut app = WriterApp::open_project(&project).unwrap();
    let (text, hash) = app.load_scene_text(scene).unwrap();
    assert_eq!(
        text,
        "A factual sentence.[^wide-note-1]\n\n[^wide-note-1]: The provenance for this statement."
    );
    app.save_scene_text(
        scene,
        Some(&hash),
        "A factual sentence.[^wide-note-1]\n\n[^wide-note-1]: The provenance for this statement.\n    A supporting source detail.\n\n    A second note paragraph.",
    )
    .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("footnote-manage-remove")
        .output()
        .expect(
            "exercise Insert → Manage Notes for a multiline footnote in the production terminal",
        );
    assert!(
        result.status.success(),
        "multiline footnote removal PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "A factual sentence.",
        "removing the final reference must remove its whole multiline note definition"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn table_is_inserted_and_edited_through_the_real_insert_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Table PTY");
    let mut app = WriterApp::create_project(&project, "Table PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A factual sentence.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("table-insert")
        .output()
        .expect("exercise Insert > Insert Table in the production terminal application");
    assert!(
        result.status.success(),
        "table insertion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let persisted = reopened.load_scene_text(scene).unwrap().0;
    assert!(persisted.starts_with("A factual sentence.\n\n"));
    assert!(persisted.contains("| Name | Region | Heading 3 |"));
    assert!(persisted.contains("| Cell 1.1 | Cell 1.2 | Cell 1.3 |"));
    assert!(persisted.contains("| Cell 2.1 | Cell 2.2 | Cell 2.3 |"));
    let alignment = persisted
        .lines()
        .find(|line| line.contains("---"))
        .expect("the persisted table retains its alignment row");
    assert!(
        alignment.contains("---:"),
        "right alignment did not persist: {alignment}"
    );
    let semantic = story_document::SemanticDocument::parse(persisted);
    assert!(
        semantic
            .nodes
            .iter()
            .any(|node| matches!(node.kind, story_document::SemanticKind::Table))
    );
    let html = reopened
        .compile_artifact(story_document::CompileFormat::Html, false)
        .unwrap();
    let html = String::from_utf8(html.bytes).unwrap();
    assert!(
        html.contains("text-align: right"),
        "HTML lost table alignment: {html}"
    );
    for format in [
        story_document::CompileFormat::Epub,
        story_document::CompileFormat::Docx,
    ] {
        let artifact = reopened
            .compile_artifact(format, false)
            .unwrap_or_else(|error| panic!("compile table to {}: {error}", format.extension()));
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(artifact.bytes))
            .unwrap_or_else(|error| {
                panic!("{} output is not a package: {error}", format.extension())
            });
        let table_content_found = (0..archive.len()).any(|index| {
            let Ok(mut entry) = archive.by_index(index) else {
                return false;
            };
            let name = entry.name().to_owned();
            let is_document = match format {
                story_document::CompileFormat::Epub => {
                    (name.ends_with(".xhtml") || name.ends_with(".html"))
                        && !name.to_ascii_lowercase().contains("nav")
                }
                story_document::CompileFormat::Docx => name == "word/document.xml",
                _ => false,
            };
            if !is_document {
                return false;
            }
            let mut contents = String::new();
            std::io::Read::read_to_string(&mut entry, &mut contents).is_ok()
                && contents.contains("Cell 2.3")
        });
        assert!(
            table_content_found,
            "{} output did not preserve the final table cell",
            format.extension()
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn outline_grouping_is_available_in_the_menu_and_one_undo_restores_the_siblings() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Group PTY");
    let mut app = WriterApp::create_project(&project, "Outline Group PTY").unwrap();
    let first = app
        .create_structural_node(None, story_core::NodeKind::Section, "First section", 0)
        .unwrap();
    let second = app
        .create_structural_node(None, story_core::NodeKind::Section, "Second section", 1)
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("outline-grouping")
        .output()
        .expect("exercise Group and Ungroup through the production terminal UI");
    assert!(
        result.status.success(),
        "Outline grouping PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let active = reopened.list_structural_nodes().unwrap();
    assert!(
        active
            .iter()
            .any(|node| node.id == first && node.parent_id.is_none())
    );
    assert!(
        active
            .iter()
            .any(|node| node.id == second && node.parent_id.is_none())
    );
    assert!(!active.iter().any(|node| node.title == "Opening material"));
    reopened.validate_project().unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn rendered_empty_lines_and_caret_survive_production_edit_and_reopen() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Rendered Newlines");
    let mut app = WriterApp::create_project(&project, "Rendered Newlines").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let source = "ALPHA **bold**\n\n\n\nOMEGA\n\n";
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    assert_eq!(
        app.load_scene_text(scene).unwrap().0.as_bytes(),
        source.as_bytes()
    );
    drop(app);
    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("home"))
        .arg("rendered-newlines")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "PTY failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        format!("{source}X")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_splits_a_scene_through_the_edit_menu_and_persists_both_documents() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Split Scene Workflow");
    let mut app = WriterApp::create_project(&project, "Split Scene Workflow").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let source = app.create_scene(chapter, "Opening", 0).unwrap();
    let hash = app.load_scene_text(source).unwrap().1;
    app.save_scene_text(source, Some(&hash), "The opening passage remains intact.")
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("split-document")
        .output()
        .expect("run the Scene split workflow through the production terminal PTY");
    assert!(
        result.status.success(),
        "Scene split PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .filter(|row| row.chapter_id == Some(chapter))
        .collect::<Vec<_>>();
    assert_eq!(scenes.len(), 3);
    assert_eq!(scenes[0].scene.id, source);
    assert_eq!(scenes[0].scene.title, "Opening");
    assert_eq!(reopened.load_scene_text(source).unwrap().0, "");
    assert_eq!(scenes[1].scene.title, "Opening (continued)");
    assert_eq!(
        reopened.load_scene_text(scenes[1].scene.id).unwrap().0,
        "The "
    );
    assert_eq!(scenes[2].scene.title, "opening");
    assert_eq!(
        reopened.load_scene_text(scenes[2].scene.id).unwrap().0,
        " passage remains intact."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_merges_selected_adjacent_scenes_and_persists_the_result() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{ParticipationRole, ScenePlotline, WordAttributionPolicy};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Merge Scene Workflow");
    let mut app = WriterApp::create_project(&project, "Merge Scene Workflow").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let trailing = app.create_scene(chapter, "Aftermath", 2).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "The **gate** opens.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Mara enters.")
        .unwrap();
    for (scene, synopsis, target) in [
        (first, "The gate opens", 600),
        (second, "Mara arrives", 400),
    ] {
        let mut metadata = app.get_scene_metadata(scene).unwrap();
        metadata.synopsis = synopsis.into();
        metadata.target_words = Some(target);
        app.update_scene_metadata(&metadata).unwrap();
    }
    let mara = app.create_character("Mara Vale").unwrap();
    let len = app.create_character("Len Orin").unwrap();
    app.set_scene_characters(first, &[(mara, ParticipationRole::Pov)])
        .unwrap();
    app.set_scene_characters(second, &[(len, ParticipationRole::Major)])
        .unwrap();
    let plot = app.create_plotline("Harbour conspiracy").unwrap();
    app.set_scene_plotlines(
        first,
        &[ScenePlotline {
            plotline_id: plot,
            role: "setup".into(),
            share_basis_points: None,
        }],
        WordAttributionPolicy::EqualShare,
    )
    .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("merge-scenes")
        .output()
        .expect("run the Scene merge workflow through the production terminal PTY");
    assert!(
        result.status.success(),
        "Scene merge PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "The **gate** opens.\n\nMara enters."
    );
    let first_metadata = reopened.get_scene_metadata(first).unwrap();
    assert_eq!(first_metadata.title, "Opening");
    assert_eq!(first_metadata.synopsis, "The gate opens");
    assert_eq!(first_metadata.target_words, Some(1000));
    assert_eq!(
        reopened.scene_character_participation(first).unwrap().len(),
        2
    );
    assert_eq!(reopened.scene_plotline_links(first).unwrap().len(), 1);
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 2);
    assert!(
        reopened
            .list_scenes(true)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == second && record.scene.archived)
    );
    assert_eq!(reopened.load_scene_text(trailing).unwrap().0, "");
    assert!(!reopened.list_snapshots(first).unwrap().is_empty());
    assert!(!reopened.list_snapshots(second).unwrap().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn new_manuscripts_open_in_the_semantically_rendered_word_processor_view() {
    let _guard = lock_pty_test();
    use std::fs;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Rendered Editor Project");
    let mut app = WriterApp::create_project(&project, "Rendered Editor").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let source = "Pasted &amp; Org text with **bold** and *italic* formatting.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    drop(app);
    fs::create_dir_all(project.join(".writers-ide")).unwrap();
    fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nline_ending = 'lf'\nindentation = 'tabs'\nindent_width = 4\ncontextual_help = true\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("rendered-markdown-default")
        .output()
        .expect("verify the default semantic manuscript view in a real Linux PTY");
    assert!(
        result.status.success(),
        "semantic-rendering PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        source,
        "rendering the prose must not rewrite canonical Markdown"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn inline_format_commands_toggle_off_through_the_format_menu_in_a_real_pty() {
    use std::fs;
    use std::process::Command;
    use story_app::WriterApp;

    fn exercise_pasted_format(command: &str, word: &str) {
        let _guard = lock_pty_test();
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("Pasted Formatting Project");
        let mut app = WriterApp::create_project(&project, "Pasted Formatting").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Pasted text", 0).unwrap();
        let source =
            format!("{word} remains plain.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |");
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), &source).unwrap();
        drop(app);
        fs::create_dir_all(project.join(".writers-ide")).unwrap();
        fs::write(
            project.join(".writers-ide/editor-preferences.toml"),
            "[editor]\nline_ending = 'lf'\nindentation = 'tabs'\nindent_width = 4\ncontextual_help = true\n",
        )
        .unwrap();

        let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(format!("rendered-fallback-{command}"))
            .output()
            .expect("exercise formatting in the production PTY");
        assert!(
            result.status.success(),
            "rendered fallback {command} PTY failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            WriterApp::open_project(&project)
                .unwrap()
                .load_scene_text(scene)
                .unwrap()
                .0,
            source,
            "toggling formatting off must restore the original prose and preserve unsupported table source"
        );
    }

    exercise_pasted_format("bold", "BOLD");
    exercise_pasted_format("italic", "ITALIC");
    exercise_pasted_format("underline", "UNDERLINE");
    exercise_pasted_format("strikethrough", "STRIKE");
}

#[cfg(target_os = "linux")]
#[test]
fn existing_inline_formatting_can_be_removed_from_rendered_selection_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::fs;
    use std::process::Command;
    use story_app::WriterApp;

    for (mode, word, formatted) in [
        ("bold", "BOLD", "**BOLD**"),
        ("italic", "ITALIC", "*ITALIC*"),
        ("underline", "UNDERLINE", "[UNDERLINE]{.underline}"),
        ("strikethrough", "STRIKE", "~~STRIKE~~"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("Existing Formatting Project");
        let mut app = WriterApp::create_project(&project, "Existing Formatting").unwrap();
        let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
        let scene = app.create_scene(chapter, "Existing style", 0).unwrap();
        let source =
            format!("{formatted} remains plain.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |");
        let expected =
            format!("{word} remains plain.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |");
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), &source).unwrap();
        drop(app);
        fs::create_dir_all(project.join(".writers-ide")).unwrap();
        fs::write(
            project.join(".writers-ide/editor-preferences.toml"),
            "[editor]\nline_ending = 'lf'\nindentation = 'tabs'\nindent_width = 4\ncontextual_help = true\n",
        )
        .unwrap();

        let result = Command::new("python3")
            .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(format!("rendered-remove-existing-{mode}"))
            .output()
            .expect("remove existing semantic formatting through the production terminal");
        assert!(
            result.status.success(),
            "removing existing {mode} formatting failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            WriterApp::open_project(&project)
                .unwrap()
                .load_scene_text(scene)
                .unwrap()
                .0,
            expected,
            "removing {mode} must preserve adjacent manuscript prose and unsupported table source"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn active_insertion_formatting_combines_toggles_off_and_persists_in_a_real_pty() {
    use std::process::Command;
    use story_app::WriterApp;

    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Active Insertion Formatting");
    let mut app = WriterApp::create_project(&project, "Active Insertion Formatting").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "plain text")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("active-insertion-format")
        .output()
        .expect("exercise active formatting through the production editor PTY");
    assert!(
        result.status.success(),
        "active insertion-format PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let app = WriterApp::open_project(&project).unwrap();
    let saved = app.load_scene_text(scene).unwrap().0;
    let projection = story_document::SemanticDocument::parse(saved.clone()).rendered_projection();
    assert!(
        projection
            .text
            .starts_with("ALPHABOLDCOMBOITALICCHARLIEITALICPLAINAFTERFORMATplain"),
        "{saved:?}"
    );
    let style_for = |word: &str| {
        let offset = projection.text.find(word).unwrap();
        projection
            .graphemes
            .iter()
            .find(|grapheme| grapheme.display.start == offset)
            .unwrap()
            .style
    };
    assert!(style_for("ALPHABOLD").bold, "{saved:?}");
    assert!(
        style_for("COMBOITALIC").bold && style_for("COMBOITALIC").italic,
        "{saved:?}"
    );
    assert!(
        !style_for("CHARLIEITALIC").bold && style_for("CHARLIEITALIC").italic,
        "{saved:?}"
    );
    assert!(
        !style_for("PLAINAFTERFORMAT").bold && !style_for("PLAINAFTERFORMAT").italic,
        "{saved:?}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn delayed_and_missing_cursor_reports_do_not_terminate_on_workspace_resize() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Cursor Report Project");
    let app = WriterApp::create_project(&project, "Cursor Report Project").unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["cursor-timeout-delayed", "cursor-timeout-missing"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("simulate delayed or missing cursor-position reports through a Linux PTY");
        assert!(
            result.status.success(),
            "cursor-report workflow {mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn sgr_mouse_reports_do_not_contaminate_manuscript_text_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Mouse Input Project");
    let mut app = WriterApp::create_project(&project, "Mouse Input Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Preserve this prose.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("mouse-input-isolation")
        .output()
        .expect("inject a terminal SGR mouse report through a production PTY");
    assert!(
        result.status.success(),
        "mouse input isolation PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Preserve this prose.",
        "mouse-report control bytes must not enter the saved manuscript"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn mouse_click_selects_an_outline_item_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Mouse Project");
    let mut app = WriterApp::create_project(&project, "Outline Mouse Project").unwrap();
    let first = app.create_chapter(None, "First Chapter", 0).unwrap();
    app.create_scene(first, "First Scene", 0).unwrap();
    let second = app.create_chapter(None, "Second Chapter", 1).unwrap();
    app.create_scene(second, "Second Scene", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("outline-mouse-selection")
        .output()
        .expect("select a manuscript heading with mouse input through a Linux PTY");
    assert!(
        result.status.success(),
        "outline mouse-selection PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn mouse_drag_selects_manuscript_text_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Editor Mouse Selection Project");
    let mut app = WriterApp::create_project(&project, "Editor Mouse Selection").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The green door opened slowly.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("editor-mouse-selection")
        .output()
        .expect("select manuscript text with mouse input through a Linux PTY");
    assert!(
        result.status.success(),
        "editor mouse-selection PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The green door opened slowly.\ngreen",
        "mouse-selected text must reach the WIDE clipboard and paste at the editor cursor"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn named_snapshot_captures_unsaved_text_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Unsaved Revision Project");
    let mut app = WriterApp::create_project(&project, "Unsaved Revision").unwrap();
    let chapter = app.create_chapter(None, "The Arrival", 0).unwrap();
    let scene = app.create_scene(chapter, "A Discovery", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The original passage stays.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("revision-unsaved")
        .output()
        .expect("run unsaved snapshot workflow through the Linux PTY");
    assert!(
        result.status.success(),
        "unsaved snapshot PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let snapshot = reopened
        .list_snapshots(scene)
        .unwrap()
        .into_iter()
        .find(|snapshot| snapshot.label == "Before revision test")
        .unwrap();
    assert_eq!(
        reopened.load_snapshot(snapshot.id).unwrap().1,
        "Draft The original passage stays."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn named_snapshot_compare_and_selective_restore_work_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Revision Workflow Project");
    let mut app = WriterApp::create_project(&project, "Revision Workflow").unwrap();
    let chapter = app.create_chapter(None, "The Arrival", 0).unwrap();
    let scene = app.create_scene(chapter, "A Discovery", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The original passage stays.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("revision-snapshot")
        .output()
        .expect("run named snapshot, comparison and selective restore through the Linux PTY");
    assert!(
        result.status.success(),
        "revision snapshot PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The original passage stays."
    );
    let snapshots = reopened.list_snapshots(scene).unwrap();
    assert!(
        snapshots
            .iter()
            .any(|snapshot| snapshot.label == "Before revision test")
    );
    assert!(
        snapshots.len() >= 2,
        "restore must snapshot the pre-restore text"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn bulk_outline_insertion_uses_the_production_menu_and_persists_through_reopen() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Outline Project");
    let mut app = WriterApp::create_project(&project, "Bulk Outline").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-outline-insert")
        .output()
        .expect("run bulk chapter insertion through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk outline insertion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let chapters = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.parent_id == Some(section) && node.kind == "chapter")
        .collect::<Vec<_>>();
    assert_eq!(
        chapters.len(),
        5,
        "expected 5 chapters below section {section}, got {:?}",
        reopened.list_structural_nodes().unwrap()
    );
    assert_eq!(
        chapters
            .iter()
            .map(|chapter| chapter.title.as_str())
            .collect::<Vec<_>>(),
        [
            "Chapter 1",
            "Chapter 2",
            "Chapter 3",
            "Chapter 4",
            "Chapter 5"
        ]
    );
    assert!(chapters.iter().all(|chapter| chapter.kind == "chapter"));
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 5);
    assert!(
        scenes
            .iter()
            .all(|scene| scene.chapter_id == Some(chapters[0].id))
    );
    assert_eq!(
        scenes
            .iter()
            .map(|scene| scene.scene.title.as_str())
            .collect::<Vec<_>>(),
        ["Scene 1", "Scene 2", "Scene 3", "Scene 4", "Scene 5"]
    );
    assert_eq!(reopened.get_project().unwrap().title, "Bulk Outline");
}

#[cfg(target_os = "linux")]
#[test]
fn bulk_hierarchical_outline_generation_creates_twenty_five_chapters_and_seventy_five_scenes() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Novel");
    let mut app = WriterApp::create_project(&project, "Bulk Novel").unwrap();
    let obsolete = app
        .create_structural_node(None, story_core::NodeKind::Section, "Archived Part", 0)
        .unwrap();
    app.archive_empty_structural_node(obsolete).unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-hierarchical-outline")
        .output()
        .expect("run hierarchical bulk creation through the production Linux PTY");
    assert!(
        result.status.success(),
        "hierarchical bulk creation PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    assert_eq!(nodes.len(), 25);
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 75);
    for (number, chapter) in nodes.iter().enumerate() {
        assert_eq!(chapter.title, format!("Chapter {}", number + 1));
        let chapter_scenes = scenes
            .iter()
            .filter(|scene| scene.chapter_id == Some(chapter.id))
            .collect::<Vec<_>>();
        assert_eq!(chapter_scenes.len(), 3);
        assert_eq!(
            chapter_scenes
                .iter()
                .map(|scene| scene.scene.title.as_str())
                .collect::<Vec<_>>(),
            ["Scene 1", "Scene 2", "Scene 3"]
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn outline_shift_down_moves_selected_scenes_as_one_group_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Collective Outline Move");
    let mut app = WriterApp::create_project(&project, "Collective Outline Move").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let third = app.create_scene(chapter, "Scene Three", 2).unwrap();
    for (scene, text) in [
        (first, "First scene text."),
        (second, "Second scene text."),
        (third, "Third scene text."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("outline-scene-multi-move")
        .output()
        .expect("move a selected Scene group through the production terminal UI");
    assert!(
        result.status.success(),
        "collective Scene movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(
        scenes
            .iter()
            .map(|scene| scene.scene.id)
            .collect::<Vec<_>>(),
        [third, first, second]
    );
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "First scene text."
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "Second scene text."
    );
    assert_eq!(
        reopened.load_scene_text(third).unwrap().0,
        "Third scene text."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_chapter_block_moves_across_section_boundary_with_undo_redo_through_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Collective Chapter Boundary Move");
    let mut app = WriterApp::create_project(&project, "Collective Chapter Boundary Move").unwrap();
    let first_section = app.create_section("Part One", 0).unwrap();
    let second_section = app.create_section("Part Two", 1).unwrap();
    app.create_chapter(Some(first_section), "Chapter One", 0)
        .unwrap();
    let first = app
        .create_chapter(Some(first_section), "Chapter Two", 1)
        .unwrap();
    let second = app
        .create_chapter(Some(first_section), "Chapter Three", 2)
        .unwrap();
    let destination = app
        .create_chapter(Some(second_section), "Chapter Four", 0)
        .unwrap();
    let scene = app.create_scene(first, "Child Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Child prose stays attached.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("outline-chapter-cross-parent-block")
        .output()
        .expect("move selected Chapters across a Part boundary through the production terminal UI");
    assert!(
        result.status.success(),
        "collective cross-parent Chapter movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    for moved in [first, second] {
        assert_eq!(
            nodes
                .iter()
                .find(|node| node.id == moved)
                .unwrap()
                .parent_id,
            Some(second_section),
            "both selected Chapters must cross together into the adjacent Part"
        );
    }
    assert_eq!(
        nodes
            .iter()
            .find(|node| node.id == destination)
            .unwrap()
            .parent_id,
        Some(second_section),
        "pre-existing destination content must remain in its original parent"
    );
    assert_eq!(
        reopened.get_scene(scene).unwrap().chapter_id,
        Some(first),
        "the moved Chapter's descendant identity and parentage must remain intact"
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Child prose stays attached."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_single_scene_movement_undo_redo_uses_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Single Outline Move");
    let mut app = WriterApp::create_project(&project, "Single Outline Move").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let third = app.create_scene(chapter, "Scene Three", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("outline-scene-single-move")
        .output()
        .expect("move one ungrouped Scene through the production terminal UI");
    assert!(
        result.status.success(),
        "single Scene movement PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(
        scenes
            .iter()
            .map(|scene| scene.scene.id)
            .collect::<Vec<_>>(),
        [second, first, third]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_ctrl_c_ctrl_v_copies_multiple_selected_scenes_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Scene Clipboard Project");
    let mut app = WriterApp::create_project(&project, "Outline Scene Clipboard").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    for (scene, text) in [
        (first, "First selected scene prose."),
        (second, "Second selected scene prose."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("outline-scene-multi-copy-paste")
        .output()
        .expect("copy and paste selected Scenes through the production terminal UI");
    assert!(
        result.status.success(),
        "multi-Scene clipboard PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(
        scenes.len(),
        6,
        "Ctrl+V and Duplicate each copy both selected Scenes"
    );
    let copied = scenes
        .iter()
        .filter(|scene| scene.scene.id != first && scene.scene.id != second)
        .map(|scene| reopened.load_scene_text(scene.scene.id).unwrap().0)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        copied,
        std::collections::BTreeSet::from([
            "First selected scene prose.".to_owned(),
            "Second selected scene prose.".to_owned(),
        ])
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_ctrl_c_ctrl_v_copies_a_structural_subtree_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Clipboard Project");
    let mut app = WriterApp::create_project(&project, "Outline Clipboard").unwrap();
    let part = app.create_section("Part Three", 0).unwrap();
    let chapter = app.create_chapter(Some(part), "Chapter 7", 0).unwrap();
    app.update_structural_node_synopsis(chapter, "A preserved chapter synopsis.")
        .unwrap();
    let scene = app.create_scene(chapter, "Scene 1", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Prose in the copied subtree.")
        .unwrap();
    let second_part = app.create_section("Part Four", 1).unwrap();
    let second_chapter = app
        .create_chapter(Some(second_part), "Chapter 8", 0)
        .unwrap();
    let second_scene = app.create_scene(second_chapter, "Scene 1", 0).unwrap();
    let (_, second_hash) = app.load_scene_text(second_scene).unwrap();
    app.save_scene_text(
        second_scene,
        Some(&second_hash),
        "Second selected branch prose.",
    )
    .unwrap();
    let book_chapter = app.create_chapter(None, "Book-Level Chapter", 2).unwrap();
    let book_scene = app
        .create_scene(book_chapter, "Direct Book Scene", 0)
        .unwrap();
    let (_, book_scene_hash) = app.load_scene_text(book_scene).unwrap();
    app.save_scene_text(
        book_scene,
        Some(&book_scene_hash),
        "Direct Book chapter prose.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("outline-subtree-copy-paste")
        .output()
        .expect("copy and paste a subtree through the production terminal UI");
    assert!(
        result.status.success(),
        "outline copy/paste PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    assert_eq!(
        nodes.iter().filter(|node| node.parent_id.is_none()).count(),
        9,
        "Ctrl+V and Duplicate each copy two Sections and one direct Book Chapter"
    );
    let duplicate = nodes
        .iter()
        .find(|node| node.title == "Part Three (copy)")
        .expect("pasted subtree is persisted after reopen");
    assert_ne!(duplicate.id, part);
    let second_duplicate = nodes
        .iter()
        .find(|node| node.title == "Part Four (copy)")
        .expect("the second selected subtree is copied too");
    assert_ne!(second_duplicate.id, second_part);
    let copied_book_chapter = nodes
        .iter()
        .find(|node| node.title == "Book-Level Chapter (copy)")
        .expect("the selected direct Book Chapter is copied");
    assert_ne!(copied_book_chapter.id, book_chapter);
    let copied_book_scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.chapter_id == Some(copied_book_chapter.id))
        .expect("the copied Book Chapter retains its child Scene");
    assert_eq!(
        reopened
            .load_scene_text(copied_book_scene.scene.id)
            .unwrap()
            .0,
        "Direct Book chapter prose."
    );
    let copied_chapter = nodes
        .iter()
        .find(|node| node.parent_id == Some(duplicate.id))
        .expect("chapter parentage is preserved");
    assert_ne!(copied_chapter.id, chapter);
    assert_eq!(copied_chapter.synopsis, "A preserved chapter synopsis.");
    let copied_scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.chapter_id == Some(copied_chapter.id))
        .expect("scene descendant is copied");
    assert_ne!(copied_scene.scene.id, scene);
    assert_eq!(
        reopened.load_scene_text(copied_scene.scene.id).unwrap().0,
        "Prose in the copied subtree."
    );
    let second_copied_chapter = nodes
        .iter()
        .find(|node| node.parent_id == Some(second_duplicate.id))
        .expect("second copied Chapter has its new parent");
    let second_copied_scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|candidate| candidate.chapter_id == Some(second_copied_chapter.id))
        .expect("second selected subtree keeps its Scene");
    assert_ne!(second_copied_scene.scene.id, second_scene);
    assert_eq!(
        reopened
            .load_scene_text(second_copied_scene.scene.id)
            .unwrap()
            .0,
        "Second selected branch prose."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn bulk_outline_generation_creates_mixed_children_under_selected_scene() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Recursive Bulk Novel");
    let mut app = WriterApp::create_project(&project, "Recursive Bulk Novel").unwrap();
    let parent = app.create_book_scene("Container Scene", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("bulk-recursive-outline")
        .output()
        .expect("run recursive bulk outline generation through the production terminal PTY");
    assert!(
        result.status.success(),
        "recursive bulk creation PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    let nested_chapters = nodes
        .iter()
        .filter(|node| node.parent_scene_id == Some(parent))
        .collect::<Vec<_>>();
    assert_eq!(nested_chapters.len(), 2);
    assert_eq!(
        nested_chapters
            .iter()
            .map(|node| node.title.as_str())
            .collect::<Vec<_>>(),
        ["Chapter 1", "Chapter 2"]
    );
    let placements = reopened.list_scene_placement_summaries(false).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    for chapter in nested_chapters {
        let chapter_scenes = scenes
            .iter()
            .filter(|scene| scene.chapter_id == Some(chapter.id))
            .collect::<Vec<_>>();
        assert_eq!(chapter_scenes.len(), 2);
        assert_eq!(
            chapter_scenes
                .iter()
                .map(|scene| scene.scene.title.as_str())
                .collect::<Vec<_>>(),
            ["Scene 1", "Scene 2"]
        );
        assert!(
            chapter_scenes
                .iter()
                .all(|scene| placements.iter().any(|placement| {
                    placement.scene_id == scene.scene.id && placement.parent_id == Some(chapter.id)
                }))
        );
    }
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 5);
}

#[cfg(target_os = "linux")]
#[test]
fn outliner_planning_columns_are_selectable_rendered_and_restored_in_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outliner Planning Columns");
    let mut app = WriterApp::create_project(&project, "Outliner Planning Columns").unwrap();
    let part = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(part), "The Arrival", 0).unwrap();
    app.update_structural_node_synopsis(chapter, "The signal draws the keeper outside.")
        .unwrap();
    app.update_structural_node_target_words(chapter, Some(1200))
        .unwrap();
    let scene = app.create_scene(chapter, "At the Harbour", 0).unwrap();
    let mut metadata = app.get_scene(scene).unwrap().scene;
    metadata.synopsis = "Mara discovers the missing chart.".into();
    metadata.status = story_core::SceneStatus::Drafting;
    app.update_scene_metadata(&metadata).unwrap();
    let pov = app.create_character("Mara Vale").unwrap();
    metadata.pov_character = Some(pov);
    app.update_scene_metadata(&metadata).unwrap();
    app.update_scene_target_words(&[scene], Some(850)).unwrap();
    let other_scene = app.create_scene(chapter, "The Empty Quay", 1).unwrap();
    let mut other_metadata = app.get_scene(other_scene).unwrap().scene;
    other_metadata.status = story_core::SceneStatus::Complete;
    app.update_scene_metadata(&other_metadata).unwrap();
    app.save_scene_query(&story_core::SavedSceneQuery {
        id: story_core::QueryId::new(),
        name: "Drafting scenes".into(),
        description: "Named Outliner view filter regression".into(),
        filters: vec![story_core::SceneQueryFilter::Status(
            story_core::SceneStatus::Drafting,
        )],
    })
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in [
        "outliner-columns",
        "outliner-columns-restore",
        "outliner-saved-view",
        "outliner-saved-view-restore",
    ] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("isolated-home"))
            .arg(mode)
            .output()
            .expect("exercise planning columns through the production Linux PTY");
        assert!(
            result.status.success(),
            "Outliner columns PTY mode {mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    let structural = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(structural.synopsis, "The signal draws the keeper outside.");
    assert_eq!(structural.target_words, Some(1200));
    let scene_metadata = reopened.get_scene(scene).unwrap().scene;
    assert_eq!(scene_metadata.synopsis, "Mara discovers the missing chart.");
    assert_eq!(scene_metadata.target_words, Some(850));
}

#[cfg(target_os = "linux")]
#[test]
fn outliner_saved_metadata_filter_preserves_hierarchy_and_restores_in_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outliner Saved Filter");
    let mut app = WriterApp::create_project(&project, "Outliner Saved Filter").unwrap();
    let part = app.create_section("Part One", 0).unwrap();
    let chapter_one = app.create_chapter(Some(part), "Chapter One", 0).unwrap();
    let scene_a = app.create_scene(chapter_one, "Scene A", 0).unwrap();
    let mut drafting = app.get_scene(scene_a).unwrap().scene;
    drafting.status = story_core::SceneStatus::Drafting;
    app.update_scene_metadata(&drafting).unwrap();
    let chapter_two = app.create_chapter(Some(part), "Chapter Two", 1).unwrap();
    let scene_b = app.create_scene(chapter_two, "Scene B", 0).unwrap();
    let mut complete = app.get_scene(scene_b).unwrap().scene;
    complete.status = story_core::SceneStatus::Complete;
    app.update_scene_metadata(&complete).unwrap();
    app.save_scene_query(&story_core::SavedSceneQuery {
        id: story_core::QueryId::new(),
        name: "Drafting scenes".into(),
        description: "Outline filter regression".into(),
        filters: vec![story_core::SceneQueryFilter::Status(
            story_core::SceneStatus::Drafting,
        )],
    })
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["outline-filter", "outline-filter-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("isolated-home"))
            .arg(mode)
            .output()
            .expect("exercise saved metadata filtering through the production Linux PTY");
        assert!(
            result.status.success(),
            "saved Outline filter PTY mode {mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 2);
    assert_eq!(
        reopened.get_scene(scene_a).unwrap().chapter_id,
        Some(chapter_one)
    );
    assert_eq!(
        reopened.get_scene(scene_b).unwrap().chapter_id,
        Some(chapter_two)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_project_save_indicator_tracks_structural_changes_and_autosaved_prose() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Project Save Indicator");
    WriterApp::create_project(&project, "Project Save Indicator").unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("project-save-indicator")
        .output()
        .expect("verify project status through the production Linux PTY");
    assert!(
        result.status.success(),
        "project save-indicator PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let chapters = reopened.list_structural_nodes().unwrap();
    let chapter = chapters
        .iter()
        .find(|node| node.title == "Working Chapter")
        .expect("the chapter created through the PTY should persist");
    let scenes = reopened.list_scenes(false).unwrap();
    let scene = scenes
        .iter()
        .find(|row| row.scene.title == "Opening")
        .expect("the scene created through the PTY should persist");
    assert_eq!(scene.chapter_id, Some(chapter.id));
    let (text, _) = reopened.load_scene_text(scene.scene.id).unwrap();
    assert_eq!(text, "The author can keep writing after autosave.");
}

#[cfg(target_os = "linux")]
#[test]
fn saved_scene_status_query_is_created_and_applied_through_production_menus() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Saved Scene Query");
    let mut app = WriterApp::create_project(&project, "Saved Scene Query").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let drafting = app.create_scene(chapter, "Arrival", 0).unwrap();
    let mut drafting_metadata = app.get_scene(drafting).unwrap().scene;
    drafting_metadata.status = story_core::SceneStatus::Drafting;
    app.update_scene_metadata(&drafting_metadata).unwrap();
    let finished = app.create_scene(chapter, "Finished", 1).unwrap();
    let mut finished_metadata = app.get_scene(finished).unwrap().scene;
    finished_metadata.status = story_core::SceneStatus::Complete;
    app.update_scene_metadata(&finished_metadata).unwrap();
    let character = app.create_character("Mara Vale").unwrap();
    app.set_scene_characters(
        drafting,
        &[(character, story_core::ParticipationRole::Major)],
    )
    .unwrap();
    let location = app.create_location("North Harbour").unwrap();
    let mut drafting_metadata = app.get_scene(drafting).unwrap().scene;
    drafting_metadata.start_location = Some(location);
    app.update_scene_metadata(&drafting_metadata).unwrap();
    let plotline = app.create_plotline("The Investigation").unwrap();
    app.set_scene_plotlines(
        drafting,
        &[story_core::ScenePlotline {
            plotline_id: plotline,
            role: "subplot".into(),
            share_basis_points: None,
        }],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let character_only = app.create_scene(chapter, "Character only", 2).unwrap();
    app.set_scene_characters(
        character_only,
        &[(character, story_core::ParticipationRole::Major)],
    )
    .unwrap();
    let plot_only = app.create_scene(chapter, "Plot only", 3).unwrap();
    app.set_scene_plotlines(
        plot_only,
        &[story_core::ScenePlotline {
            plotline_id: plotline,
            role: "subplot".into(),
            share_basis_points: None,
        }],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let tone = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: tone,
        name: "Emotional tone".into(),
        field_type: story_core::FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        drafting,
        tone,
        &story_core::FieldValue::Text("uneasy anticipation".into()),
    )
    .unwrap();
    for (name, field_type, value) in [
        (
            "Needs revision",
            story_core::FieldType::Boolean,
            story_core::FieldValue::Boolean(true),
        ),
        (
            "Target count",
            story_core::FieldType::Integer,
            story_core::FieldValue::Integer(42),
        ),
    ] {
        let field = story_core::FieldId::new();
        app.define_custom_field(&story_core::CustomFieldDefinition {
            id: field,
            name: name.into(),
            field_type,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
        app.set_custom_field(drafting, field, &value).unwrap();
    }
    let mood = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: mood,
        name: "Mood".into(),
        field_type: story_core::FieldType::Enum,
        required: false,
        default_value: None,
        enum_values: vec!["Uneasy anticipation".into(), "Calm".into()],
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        drafting,
        mood,
        &story_core::FieldValue::Enum("Uneasy anticipation".into()),
    )
    .unwrap();
    app.set_custom_field(finished, mood, &story_core::FieldValue::Enum("Calm".into()))
        .unwrap();
    let (_, initial_hash) = app.load_scene_text(drafting).unwrap();
    app.save_scene_text(
        drafting,
        Some(&initial_hash),
        "Mara discovers the glass compass.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("save-scene-query-dialogue")
        .output()
        .expect("create and apply a saved query through the production Linux PTY");
    assert!(
        result.status.success(),
        "scene-query dialogue PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let queries = reopened.list_saved_queries().unwrap();
    assert_eq!(queries.len(), 10);
    let drafting_query = queries
        .iter()
        .find(|query| query.name == "Drafting scenes")
        .unwrap();
    let character_query = queries
        .iter()
        .find(|query| query.name == "Mara scenes")
        .unwrap();
    let plotline_query = queries
        .iter()
        .find(|query| query.name == "Investigation scenes")
        .unwrap();
    let location_query = queries
        .iter()
        .find(|query| query.name == "Harbour scenes")
        .unwrap();
    let text_query = queries
        .iter()
        .find(|query| query.name == "Compass scenes")
        .unwrap();
    let custom_metadata_query = queries
        .iter()
        .find(|query| query.name == "Uneasy scenes")
        .unwrap();
    let boolean_metadata_query = queries
        .iter()
        .find(|query| query.name == "Revision scenes")
        .unwrap();
    let integer_metadata_query = queries
        .iter()
        .find(|query| query.name == "Target scenes")
        .unwrap();
    let enum_metadata_query = queries
        .iter()
        .find(|query| query.name == "Mood scenes")
        .unwrap();
    let combined_query = queries
        .iter()
        .find(|query| query.name == "Planning matches")
        .unwrap();
    assert_eq!(
        reopened.run_scene_query(drafting_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(
        reopened.run_scene_query(character_query.id).unwrap(),
        [drafting, character_only]
    );
    assert_eq!(
        reopened.run_scene_query(plotline_query.id).unwrap(),
        [drafting, plot_only]
    );
    assert_eq!(
        reopened.run_scene_query(location_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(reopened.run_scene_query(text_query.id).unwrap(), [drafting]);
    assert_eq!(
        reopened.run_scene_query(custom_metadata_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(
        reopened.run_scene_query(boolean_metadata_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(
        reopened.run_scene_query(integer_metadata_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(
        reopened.run_scene_query(enum_metadata_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(
        reopened.run_scene_query(combined_query.id).unwrap(),
        [drafting]
    );
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 4);
}

#[cfg(target_os = "linux")]
#[test]
fn focused_multiline_synopsis_supports_copy_paste_in_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Synopsis Clipboard Project");
    let mut app = WriterApp::create_project(&project, "Synopsis Clipboard").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("synopsis-clipboard")
        .output()
        .expect("run the synopsis clipboard workflow in a production terminal");
    assert!(
        result.status.success(),
        "synopsis clipboard PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.get_scene(scene).unwrap().scene.synopsis,
        "First paragraph.\nSecond paragraph.First paragraph.\nSecond paragraph."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_custom_metadata_is_visible_in_the_production_outline_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Planning Field Project");
    let mut app = WriterApp::create_project(&project, "Planning Field").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let field = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: field,
        name: "Emotional beat".into(),
        field_type: story_core::FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        scene,
        field,
        &story_core::FieldValue::Text("Keep the reunion joyful".into()),
    )
    .unwrap();
    let choice_field = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: choice_field,
        name: "A Choice".into(),
        field_type: story_core::FieldType::Enum,
        required: false,
        default_value: None,
        enum_values: vec!["Setup".into(), "Resolution".into()],
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        scene,
        choice_field,
        &story_core::FieldValue::Enum("Setup".into()),
    )
    .unwrap();
    let main_plotline = app.create_plotline("Main plot").unwrap();
    let subplot = app.create_plotline("Mara's subplot").unwrap();
    app.create_character("Mara").unwrap();
    app.create_character("Mira").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("scene-planning-fields")
        .output()
        .expect("inspect custom scene metadata through the Linux PTY");
    assert!(
        result.status.success(),
        "custom scene metadata PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let chapter_synopsis = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Opening")
        .unwrap()
        .synopsis;
    assert_eq!(
        chapter_synopsis,
        "A signal draws the keeper outside.\nThe old promise comes due."
    );
    let record = reopened.get_scene(scene).unwrap();
    assert_eq!(
        record.scene.goal,
        "Mara must decode the signal.The reunion must be earned."
    );
    assert_eq!(
        record.scene.outcome,
        "She finds the missing chart.The reunion changes their plans."
    );
    assert_eq!(
        record.scene.synopsis,
        "Arrival at the northern harbour.\nMara recognizes the signal."
    );
    let linked_plotlines = reopened.scene_plotline_links(scene).unwrap();
    assert_eq!(linked_plotlines.len(), 2);
    assert!(
        linked_plotlines
            .iter()
            .any(|link| link.plotline_id == main_plotline)
    );
    assert!(
        linked_plotlines
            .iter()
            .any(|link| link.plotline_id == subplot)
    );
    let participants = reopened.scene_character_analytics(scene).unwrap();
    assert_eq!(participants.len(), 2);
    assert!(
        participants
            .iter()
            .any(|(_, name, role)| name == "Mara" && role == "major")
    );
    assert!(
        participants
            .iter()
            .any(|(_, name, role)| name == "Mira" && role == "minor")
    );
    assert!(record.scene.purpose.is_empty());
    let renamed_field = reopened
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.id == field)
        .expect("the renamed field retains its stable identity");
    assert_eq!(renamed_field.name, "Reunion beat");
    assert_eq!(
        reopened
            .scene_custom_field_values(scene)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field)
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Text(
            "Keep the reunion joyful".into()
        ))
    );
    let author_field = reopened
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "Author Mood")
        .expect("the author-created custom field persists");
    assert_eq!(author_field.field_type, story_core::FieldType::Text);
    assert!(!author_field.required);
    let choice_field = reopened
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "Narrative Beat")
        .expect("the author-created choice field persists");
    assert_eq!(choice_field.field_type, story_core::FieldType::Enum);
    assert_eq!(choice_field.enum_values, ["Setup", "Resolution"]);
    let choice_field = reopened
        .list_custom_field_definitions()
        .unwrap()
        .into_iter()
        .find(|definition| definition.name == "A Choice")
        .expect("the edited choice field retains its stable identity");
    assert_eq!(
        choice_field.enum_values,
        ["Setup", "Resolution", "Revision"]
    );
    assert!(choice_field.required);
    assert_eq!(
        choice_field.default_value,
        Some(story_core::FieldValue::Enum("Resolution".into()))
    );
    assert_eq!(
        reopened
            .scene_custom_field_values(scene)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == choice_field.id)
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Enum("Setup".into()))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn empty_fiction_outline_can_create_and_associate_planning_entities_in_place() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Empty Association Project");
    WriterApp::create_project(&project, "Empty Association Project").unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("empty-scene-associations")
        .output()
        .expect("exercise empty-project outline associations through the production PTY");
    assert!(
        result.status.success(),
        "empty-project association workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|record| record.scene.title == "Arrival")
        .expect("the scene created from the initially empty Outline should persist")
        .scene
        .id;
    let record = reopened.get_scene(scene).unwrap().scene;
    let pov = record.pov_character.expect("new POV is associated");
    assert_eq!(
        reopened.get_character(pov).unwrap().preferred_name,
        "Mara Vale"
    );
    let start = record
        .start_location
        .expect("new start location is associated");
    let end = record.end_location.expect("new end location is associated");
    assert_eq!(reopened.get_location(start).unwrap().name, "North Station");
    assert_eq!(reopened.get_location(end).unwrap().name, "Old Harbour");
    let participants = reopened.scene_character_analytics(scene).unwrap();
    assert_eq!(participants.len(), 1);
    assert_eq!(participants[0].1, "Mara's Companion");
    assert_eq!(
        reopened.scene_plotline_links(scene).unwrap().len(),
        1,
        "new plotline must be associated immediately"
    );
    assert_eq!(
        reopened.list_plotlines().unwrap()[0].name,
        "The Investigation"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_status_is_selected_from_the_project_choices_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::SceneStatus;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Status Workflow Project");
    let mut app = WriterApp::create_project(&project, "Status Workflow").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("scene-status-picker")
        .output()
        .expect("select a manuscript status through the Linux PTY");
    assert!(
        result.status.success(),
        "scene status PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.get_scene(scene).unwrap().scene.status,
        SceneStatus::Drafting
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_receive_one_transactional_status_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::SceneStatus;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Status Workflow Project");
    let mut app = WriterApp::create_project(&project, "Bulk Status Workflow").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-status")
        .output()
        .expect("bulk assign scene status through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk scene status PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [first, second] {
        assert_eq!(
            reopened.get_scene(scene).unwrap().scene.status,
            SceneStatus::Drafting
        );
        assert!(
            !reopened.scene_is_included(scene).unwrap(),
            "bulk inclusion state must persist for selected scene {scene}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn selected_outline_containers_toggle_all_descendant_content_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::ContentUnitKind;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Outline Inclusion Project");
    let mut app = WriterApp::create_project(&project, "Bulk Outline Inclusion").unwrap();
    let mut sections = Vec::new();
    let mut chapters = Vec::new();
    let mut scenes = Vec::new();
    let mut prose = Vec::new();
    for (section_index, section_title) in ["Part One", "Part Two"].into_iter().enumerate() {
        let section = app
            .create_section(section_title, section_index as u32)
            .unwrap();
        let chapter = app
            .create_chapter(Some(section), &format!("Chapter {}", section_index + 1), 0)
            .unwrap();
        chapters.push(chapter);
        let scene = app
            .create_scene(chapter, &format!("Scene {}", section_index + 1), 0)
            .unwrap();
        let scene_text = format!("Scene {} prose must remain unchanged.", section_index + 1);
        let (_, scene_hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&scene_hash), &scene_text)
            .unwrap();
        scenes.push((scene, scene_text));
        let unit_kind = if section_index == 0 {
            ContentUnitKind::SectionBody
        } else {
            ContentUnitKind::ChapterBody
        };
        let unit_parent = if section_index == 0 { section } else { chapter };
        let unit = app
            .create_content_unit(
                unit_kind,
                &format!("{section_title} prose"),
                Some(unit_parent),
                0,
                None,
            )
            .unwrap();
        let unit_text = format!("{section_title} prose must remain unchanged.");
        let (_, unit_hash) = app.load_content_unit_text(unit).unwrap();
        app.save_content_unit_text(unit, Some(&unit_hash), &unit_text)
            .unwrap();
        prose.push((unit, unit_text));
        sections.push(section);
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-outline-inclusion")
        .output()
        .expect("bulk toggle selected outline subtrees through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk outline inclusion PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    for (scene, expected_text) in scenes {
        assert!(!reopened.scene_is_included(scene).unwrap());
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, expected_text);
    }
    for (unit, expected_text) in prose {
        assert!(!reopened.content_unit_is_included(unit).unwrap());
        assert_eq!(
            reopened.load_content_unit_text(unit).unwrap().0,
            expected_text
        );
    }
    assert_eq!(reopened.list_structural_nodes().unwrap().len(), 4);
    for section in sections {
        assert!(
            reopened
                .list_structural_nodes()
                .unwrap()
                .iter()
                .any(|node| node.id == section)
        );
    }
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapters[1])
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_receive_a_shared_planned_word_target_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Planned Words Project");
    let mut app = WriterApp::create_project(&project, "Bulk Planned Words").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-planned-words")
        .output()
        .expect("bulk-edit selected scene targets through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk planned-word PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.get_scene(first).unwrap().scene.target_words,
        Some(750)
    );
    assert_eq!(
        reopened.get_scene(second).unwrap().scene.target_words,
        Some(750)
    );
    assert_eq!(
        reopened.get_scene(unchanged).unwrap().scene.target_words,
        None
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_receive_a_shared_pov_character_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk POV Project");
    let mut app = WriterApp::create_project(&project, "Bulk POV").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    let character = app.create_character("Mara Vale").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-pov")
        .output()
        .expect("bulk assign scene POV through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk POV PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.get_scene(first).unwrap().scene.pov_character,
        Some(character)
    );
    assert_eq!(
        reopened.get_scene(second).unwrap().scene.pov_character,
        Some(character)
    );
    assert_eq!(
        reopened.get_scene(unchanged).unwrap().scene.pov_character,
        None
    );
}

#[cfg(target_os = "linux")]
#[test]
fn character_participation_picker_spells_out_pov_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("POV Label Project");
    let mut app = WriterApp::create_project(&project, "POV Label").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    app.create_character("John Good").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("character-role-label")
        .output()
        .expect("edit and save a POV role through the production Linux PTY");
    assert!(
        result.status.success(),
        "POV label PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let roles = reopened.scene_character_analytics(scene).unwrap();
    assert!(
        roles
            .iter()
            .any(|(_, name, role)| name == "John Good" && role == "pov")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_receive_start_and_end_locations_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Locations Project");
    let mut app = WriterApp::create_project(&project, "Bulk Locations").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    let location = app.create_location("Harbour").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-locations")
        .output()
        .expect("bulk assign scene locations through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk location PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [first, second] {
        let metadata = reopened.get_scene(scene).unwrap().scene;
        assert_eq!(metadata.start_location, Some(location));
        assert_eq!(metadata.end_location, Some(location));
    }
    let metadata = reopened.get_scene(unchanged).unwrap().scene;
    assert_eq!(metadata.start_location, None);
    assert_eq!(metadata.end_location, None);
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_receive_character_participation_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::ParticipationRole;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Character Project");
    let mut app = WriterApp::create_project(&project, "Bulk Characters").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    let character = app.create_character("Mara Vale").unwrap();
    app.set_scene_characters(first, &[(character, ParticipationRole::Major)])
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-characters")
        .output()
        .expect("edit selected scene participation through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk character PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [first, second] {
        assert_eq!(
            reopened.scene_character_analytics(scene).unwrap(),
            vec![(character.to_string(), "Mara Vale".into(), "major".into())]
        );
    }
    assert!(
        reopened
            .scene_character_analytics(unchanged)
            .unwrap()
            .is_empty()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn new_character_can_be_created_and_associated_with_selected_scenes_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk New Character Project");
    let mut app = WriterApp::create_project(&project, "Bulk New Characters").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-character-create")
        .output()
        .expect("create and associate a character through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk character creation PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [first, second] {
        assert_eq!(
            reopened.scene_character_analytics(scene).unwrap(),
            vec![(
                reopened
                    .list_characters()
                    .unwrap()
                    .into_iter()
                    .find(|character| character.name == "Tess Vale")
                    .unwrap()
                    .id
                    .to_string(),
                "Tess Vale".into(),
                "major".into()
            )]
        );
    }
    assert!(
        reopened
            .scene_character_analytics(unchanged)
            .unwrap()
            .is_empty()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn inline_plotline_creation_preserves_pending_membership_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Inline Plotline Pending Project");
    let mut app = WriterApp::create_project(&project, "Inline Plotline Pending").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    app.create_plotline("Main Plot").unwrap();
    app.create_plotline("Subplot").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("inline-plotline-pending")
        .output()
        .expect("exercise nested plotline creation in the production Outline PTY");
    assert!(
        result.status.success(),
        "inline plotline PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let links = reopened.scene_plotline_links(scene).unwrap();
    let names = reopened
        .list_plotlines()
        .unwrap()
        .into_iter()
        .filter(|plotline| links.iter().any(|link| link.plotline_id == plotline.id))
        .map(|plotline| plotline.name)
        .collect::<Vec<_>>();
    assert_eq!(names, ["Main Plot", "New Plot"]);
}

#[cfg(target_os = "linux")]
#[test]
fn inline_character_creation_preserves_pending_roles_and_cancel_semantics() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Inline Character Pending Project");
    let mut app = WriterApp::create_project(&project, "Inline Character Pending").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    app.create_character("John Good").unwrap();
    app.create_character("Sue Vale").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("inline-character-pending")
        .output()
        .expect("exercise nested character creation in the production Outline PTY");
    assert!(
        result.status.success(),
        "inline character PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let participation = reopened.scene_character_analytics(scene).unwrap();
    let role = |name: &str| {
        participation
            .iter()
            .find(|(_, participant, _)| participant == name)
            .map(|(_, _, role)| role.as_str())
    };
    assert_eq!(role("John Good"), Some("major"));
    assert_eq!(role("Sue Vale"), Some("minor"));
    assert_eq!(role("Tess Vale"), Some("major"));
    assert_eq!(role("Cancel Case Sidekick"), None);
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_share_a_multiline_synopsis_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Synopsis Project");
    let mut app = WriterApp::create_project(&project, "Bulk Synopsis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-synopsis")
        .output()
        .expect("edit selected scene synopses through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk synopsis PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let expected = "The signal is found.\n\nMara follows it.";
    assert_eq!(reopened.get_scene(first).unwrap().scene.synopsis, expected);
    assert_eq!(reopened.get_scene(second).unwrap().scene.synopsis, expected);
    assert!(
        reopened
            .get_scene(unchanged)
            .unwrap()
            .scene
            .synopsis
            .is_empty()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_share_purpose_goal_and_outcome_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Planning Text Project");
    let mut app = WriterApp::create_project(&project, "Bulk Planning Text").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    let custom_field = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: custom_field,
        name: "Research note".into(),
        field_type: story_core::FieldType::LongText,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-planning-text")
        .output()
        .expect("edit selected scene planning fields through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk planning-text PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [first, second] {
        let planning = reopened.get_scene(scene).unwrap().scene;
        assert_eq!(planning.purpose, "Reveal the coded message");
        assert_eq!(planning.goal, "Decode the signal");
        assert_eq!(planning.outcome, "Mara finds the chart");
        assert_eq!(
            reopened
                .scene_custom_field_values(scene)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == custom_field)
                .unwrap()
                .1,
            Some(story_core::FieldValue::Text(
                "A source to verify.\nSecond paragraph.".into()
            ))
        );
    }
    let planning = reopened.get_scene(unchanged).unwrap().scene;
    assert!(planning.purpose.is_empty());
    assert!(planning.goal.is_empty());
    assert!(planning.outcome.is_empty());
    assert_eq!(
        reopened
            .scene_custom_field_values(unchanged)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == custom_field)
            .unwrap()
            .1,
        None
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_clear_custom_metadata_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Custom Clear Project");
    let mut app = WriterApp::create_project(&project, "Bulk Custom Clear").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    let field = story_core::FieldId::new();
    app.define_custom_field(&story_core::CustomFieldDefinition {
        id: field,
        name: "Research note".into(),
        field_type: story_core::FieldType::LongText,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    for scene in [first, second, unchanged] {
        app.set_custom_field(
            scene,
            field,
            &story_core::FieldValue::Text("Existing note".into()),
        )
        .unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-custom-clear")
        .output()
        .expect("clear selected custom metadata through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk custom-field clear PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [first, second] {
        assert_eq!(
            reopened
                .scene_custom_field_values(scene)
                .unwrap()
                .into_iter()
                .find(|(definition, _)| definition.id == field)
                .unwrap()
                .1,
            None
        );
    }
    assert_eq!(
        reopened
            .scene_custom_field_values(unchanged)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == field)
            .unwrap()
            .1,
        Some(story_core::FieldValue::Text("Existing note".into()))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_share_plotline_membership_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{ScenePlotline, WordAttributionPolicy};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk Plotline Project");
    let mut app = WriterApp::create_project(&project, "Bulk Plotlines").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    let plotline = app.create_plotline("Main Plot").unwrap();
    app.set_scene_plotlines(
        first,
        &[ScenePlotline {
            plotline_id: plotline,
            role: "turning_point".into(),
            share_basis_points: Some(6000),
        }],
        WordAttributionPolicy::Overlap,
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-plotlines")
        .output()
        .expect("edit scene plotline membership through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk plotline PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let first_link = reopened.scene_plotline_links(first).unwrap();
    assert_eq!(first_link.len(), 1);
    assert_eq!(first_link[0].plotline_id, plotline);
    assert_eq!(first_link[0].role, "turning_point");
    assert_eq!(first_link[0].share_basis_points, Some(6000));
    let second_link = reopened.scene_plotline_links(second).unwrap();
    assert_eq!(second_link.len(), 1);
    assert_eq!(second_link[0].plotline_id, plotline);
    assert_eq!(second_link[0].role, "advances");
    assert_eq!(second_link[0].share_basis_points, None);
    assert!(reopened.scene_plotline_links(unchanged).unwrap().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn new_plotline_can_be_created_for_selected_scenes_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Bulk New Plotline Project");
    let mut app = WriterApp::create_project(&project, "Bulk New Plotlines").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let unchanged = app.create_scene(chapter, "Departure", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("bulk-scene-plotline-create")
        .output()
        .expect("create and associate a plotline through the production Linux PTY");
    assert!(
        result.status.success(),
        "bulk plotline creation PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let plotline = reopened
        .list_plotlines()
        .unwrap()
        .into_iter()
        .find(|plotline| plotline.name == "Main Plot")
        .unwrap();
    for scene in [first, second] {
        let links = reopened.scene_plotline_links(scene).unwrap();
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].plotline_id, plotline.id);
        assert_eq!(links[0].role, "advances");
    }
    assert!(reopened.scene_plotline_links(unchanged).unwrap().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn individual_custom_scene_metadata_columns_render_and_restore_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{CustomFieldDefinition, FieldId, FieldType, FieldValue};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Custom Outliner Column Project");
    let mut app = WriterApp::create_project(&project, "Custom Outliner Column").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let field = FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: field,
        name: "Story priority".into(),
        field_type: FieldType::Integer,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(scene, field, &FieldValue::Integer(30))
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["outliner-custom-column", "outliner-custom-column-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("configure custom Outliner columns through the production Linux PTY");
        assert!(
            result.status.success(),
            "custom Outliner column PTY workflow ({mode}) failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.scene_custom_field_values(scene).unwrap()[0].1,
        Some(FieldValue::Integer(30))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_row_sort_is_shared_by_outline_and_cards_without_reordering_the_manuscript() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Presentation Sort Project");
    let mut app = WriterApp::create_project(&project, "Presentation Sort").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let zebra = app.create_scene(chapter, "Zebra", 0).unwrap();
    let alpha = app.create_scene(chapter, "Alpha", 1).unwrap();
    let middle = app.create_scene(chapter, "Middle", 2).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["outline-sort", "outline-sort-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("sort and inspect scene rows through the production Linux PTY");
        assert!(
            result.status.success(),
            "scene sort PTY workflow ({mode}) failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    for (scene, expected_position) in [(zebra, 0), (alpha, 1), (middle, 2)] {
        let persisted = reopened.get_scene(scene).unwrap();
        assert_eq!(persisted.position, Some(expected_position));
        assert_eq!(persisted.chapter_id, Some(chapter));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn scene_rows_can_be_sorted_by_planned_words_and_restore_without_reordering() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Planned Word Sort Project");
    let mut app = WriterApp::create_project(&project, "Planned Word Sort").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let zebra = app.create_scene(chapter, "Zebra", 0).unwrap();
    let alpha = app.create_scene(chapter, "Alpha", 1).unwrap();
    let middle = app.create_scene(chapter, "Middle", 2).unwrap();
    for (scene_id, target) in [(zebra, 100), (alpha, 300), (middle, 200)] {
        let mut scene = app.get_scene_metadata(scene_id).unwrap();
        scene.target_words = Some(target);
        app.update_scene_metadata(&scene).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["outline-sort-planned", "outline-sort-planned-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("sort planned-word rows through the production Linux PTY");
        assert!(
            result.status.success(),
            "planned-word sort PTY workflow ({mode}) failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    for (scene, expected_position) in [(zebra, 0), (alpha, 1), (middle, 2)] {
        let persisted = reopened.get_scene(scene).unwrap();
        assert_eq!(persisted.position, Some(expected_position));
        assert_eq!(persisted.chapter_id, Some(chapter));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn scene_rows_can_be_sorted_by_custom_numeric_metadata_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{CustomFieldDefinition, FieldId, FieldType, FieldValue};

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Custom Metadata Sort Project");
    let mut app = WriterApp::create_project(&project, "Custom Metadata Sort").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let zebra = app.create_scene(chapter, "Zebra", 0).unwrap();
    let alpha = app.create_scene(chapter, "Alpha", 1).unwrap();
    let middle = app.create_scene(chapter, "Middle", 2).unwrap();
    let priority = FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: priority,
        name: "Story priority".into(),
        field_type: FieldType::Integer,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    for (scene, value) in [(zebra, 10), (alpha, 30), (middle, 20)] {
        app.set_custom_field(scene, priority, &FieldValue::Integer(value))
            .unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["outline-sort-custom", "outline-sort-custom-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("sort custom-metadata scene rows through the production Linux PTY");
        assert!(
            result.status.success(),
            "custom-metadata sort PTY workflow ({mode}) failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    for (scene, expected_position) in [(zebra, 0), (alpha, 1), (middle, 2)] {
        let persisted = reopened.get_scene(scene).unwrap();
        assert_eq!(persisted.position, Some(expected_position));
        assert_eq!(persisted.chapter_id, Some(chapter));
    }
    assert_eq!(
        reopened.scene_custom_field_values(zebra).unwrap()[0].1,
        Some(FieldValue::Integer(10))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn manuscript_status_choices_are_configurable_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::SceneStatus;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Status Settings Project");
    let mut app = WriterApp::create_project(&project, "Status Settings").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("manuscript-status-settings")
        .output()
        .expect("configure project manuscript statuses through the Linux PTY");
    assert!(
        result.status.success(),
        "manuscript status settings PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let statuses = reopened.list_manuscript_statuses().unwrap();
    let planned = statuses
        .iter()
        .find(|item| item.status == SceneStatus::Idea)
        .unwrap();
    assert_eq!(planned.label, "Planning");
    assert!(!planned.enabled);
    assert_eq!(
        statuses
            .iter()
            .find(|item| item.status == SceneStatus::Custom(1))
            .unwrap()
            .label,
        "Third Draft"
    );
    assert_eq!(
        reopened.get_scene(scene).unwrap().scene.status,
        SceneStatus::Custom(1)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn whole_document_snapshot_restore_requires_confirmation_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Revision Workflow Project");
    let mut app = WriterApp::create_project(&project, "Revision Workflow").unwrap();
    let chapter = app.create_chapter(None, "The Arrival", 0).unwrap();
    let scene = app.create_scene(chapter, "A Discovery", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The original passage stays.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("revision-document")
        .output()
        .expect("run whole-document restore through the Linux PTY");
    assert!(
        result.status.success(),
        "whole-document restore PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The original passage stays."
    );
    assert!(
        reopened
            .list_snapshots(scene)
            .unwrap()
            .iter()
            .any(|snapshot| snapshot.label == "Before restore: Before revision test"),
        "the pre-restore manuscript must remain recoverable"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn whole_project_backup_is_available_from_the_file_menu_and_restores_after_reopen() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_document::CompileFormat;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Backup Workflow Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Backup Workflow").unwrap();
    let chapter = app.create_chapter(None, "The Long Road", 0).unwrap();
    let scene = app.create_scene(chapter, "A Safe Camp", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The camp held through the storm.")
        .unwrap();
    std::fs::create_dir_all(project.join("attachments")).unwrap();
    std::fs::write(
        project.join("attachments/cover-note.txt"),
        b"asset survives",
    )
    .unwrap();
    std::fs::write(project.join("manifest.json"), b"author manifest").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-archive")
        .output()
        .expect("run whole-project backup through the Linux PTY");
    assert!(
        result.status.success(),
        "project backup PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let archive = std::fs::read_dir(&home)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "zip"))
        .expect("File menu backup created an archive in the selected location");
    let restored_path = root.path().join("Restored Backup Project");
    WriterApp::restore_project_archive(&archive, &restored_path).unwrap();
    let restored = WriterApp::open_project(&restored_path).unwrap();
    restored.validate_project().unwrap();
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "The camp held through the storm."
    );
    assert_eq!(
        std::fs::read(restored_path.join("attachments/cover-note.txt")).unwrap(),
        b"asset survives"
    );
    assert_eq!(
        std::fs::read(restored_path.join("manifest.json")).unwrap(),
        b"author manifest"
    );
    assert_eq!(
        std::fs::read(project.join("attachments/cover-note.txt")).unwrap(),
        b"asset survives",
        "creating a backup must not alter the source project"
    );
    assert!(
        restored
            .compile_artifact(CompileFormat::Markdown, false)
            .is_ok()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_edits_and_persists_automatic_backup_preferences() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Backup Preferences Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let app = WriterApp::create_project(&project, "Backup Preferences Project").unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-preferences")
        .output()
        .expect("run backup preferences through the Linux PTY");
    assert!(
        result.status.success(),
        "backup preferences PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let preferences: toml::Value = toml::from_str(
        &std::fs::read_to_string(project.join(".writers-ide/editor-preferences.toml")).unwrap(),
    )
    .unwrap();
    let editor = &preferences["editor"];
    assert_eq!(editor["automatic_backups"].as_bool(), Some(false));
    assert_eq!(editor["backup_interval_minutes"].as_integer(), Some(30));
    assert_eq!(editor["backup_retention"].as_integer(), Some(24));
    assert_eq!(editor["backup_on_exit"].as_bool(), Some(false));
    assert_eq!(editor["backup_on_close"].as_bool(), Some(false));
    assert_eq!(editor["backup_changed_only"].as_bool(), Some(false));
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_shows_last_verified_whole_project_backup_status() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Backup Status Project");
    let home = root.path().join("isolated-home");
    let backup_destination = root.path().join("backups");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::create_dir_all(&backup_destination).unwrap();
    let mut app = WriterApp::create_project(&project, "Backup Status Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Current Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The verified archive is available.")
        .unwrap();
    let project_id = app.get_project().unwrap().id.to_string();
    let archive = backup_destination.join(format!(
        "wide-auto-{project_id}-000000000000000000000000000000000000001.wide.zip"
    ));
    app.backup_project_archive(&archive).unwrap();
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let state = serde_json::json!({
        "last_fingerprint": "test-fingerprint",
        "last_archive": archive,
        "last_success_unix": timestamp,
    });
    std::fs::write(
        backup_destination.join(format!(".wide-auto-{project_id}-state.json")),
        state.to_string(),
    )
    .unwrap();
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            backup_destination.to_string_lossy()
        ),
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-status")
        .output()
        .expect("show last verified backup status through the Linux PTY");
    assert!(
        result.status.success(),
        "backup status PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(archive.is_file());
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_creates_periodic_backup_during_an_open_authoring_session() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Periodic Backup Project");
    let home = root.path().join("isolated-home");
    let destination = root.path().join("periodic-backups");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Periodic Backup Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "The scheduled archive preserves this manuscript.",
    )
    .unwrap();
    let project_id = app.get_project().unwrap().id.to_string();
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nautomatic_backups = true\nbackup_interval_minutes = 5\nbackup_destination = {:?}\nbackup_changed_only = false\nbackup_on_exit = false\nbackup_on_close = false\n",
            destination.to_string_lossy()
        ),
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-periodic")
        .output()
        .expect("observe the periodic backup through the production Linux PTY");
    assert!(
        result.status.success(),
        "periodic backup PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let archive = std::fs::read_dir(&destination)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name().is_some_and(|name| {
                name.to_string_lossy()
                    .starts_with(&format!("wide-auto-{project_id}-"))
                    && path.extension().is_some_and(|extension| extension == "zip")
            })
        })
        .expect("periodic timer creates a managed whole-project archive");
    let restored_path = root.path().join("Restored Periodic Backup");
    story_storage::ProjectStore::restore_archive_to(&archive, &restored_path).unwrap();
    let restored = WriterApp::open_project(&restored_path).unwrap();
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "The scheduled archive preserves this manuscript."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_verifies_a_whole_project_backup_before_normal_exit() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Exit Backup Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Exit Backup Project").unwrap();
    let project_id = app.get_project().unwrap().id.to_string();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A project protected at normal exit.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-exit")
        .output()
        .expect("run normal exit through the Linux PTY");
    assert!(
        result.status.success(),
        "normal-exit backup PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let backup_directory = home.join("data/writers-ide/backups").join(project_id);
    let archive = std::fs::read_dir(&backup_directory)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "zip"))
        .expect("normal exit creates a verified backup archive");
    let restored_path = root.path().join("Restored Exit Backup");
    story_storage::ProjectStore::restore_archive_to(&archive, &restored_path).unwrap();
    let restored = WriterApp::open_project(&restored_path).unwrap();
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "A project protected at normal exit."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_verifies_a_whole_project_backup_before_project_close() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Project Close Backup");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Project Close Backup").unwrap();
    let project_id = app.get_project().unwrap().id.to_string();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A project protected before close.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-close")
        .output()
        .expect("run project close through the Linux PTY");
    assert!(
        result.status.success(),
        "project-close backup PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let backup_directory = home.join("data/writers-ide/backups").join(project_id);
    let archive = std::fs::read_dir(&backup_directory)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "zip"))
        .expect("project close creates a verified backup archive");
    let restored_path = root.path().join("Restored Close Backup");
    story_storage::ProjectStore::restore_archive_to(&archive, &restored_path).unwrap();
    let restored = WriterApp::open_project(&restored_path).unwrap();
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "A project protected before close."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_handles_failed_project_close_backup_with_cancel_or_explicit_override() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Close Backup Failure Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Close Backup Failure Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Current Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The project remains recoverable.")
        .unwrap();
    drop(app);

    let unsafe_destination = project.join("forbidden-backups");
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            unsafe_destination.to_string_lossy()
        ),
    )
    .unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-close-failure")
        .output()
        .expect("run failed project-close backup choices through the Linux PTY");
    assert!(
        result.status.success(),
        "project-close backup failure PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let backup_key_trace = std::fs::read_to_string(home.join("backup-choice-keys.log"))
        .expect("the PTY records only backup-choice key receipt and modal state");
    eprintln!("backup close transition trace: {backup_key_trace}");
    assert_eq!(
        backup_key_trace
            .matches("project-close-preflight-finished")
            .count(),
        2,
        "the cancelled and retried close checks must both finish safely: {backup_key_trace}"
    );
    assert!(backup_key_trace.contains("close-transition-start"));
    assert!(backup_key_trace.contains("close-transition-finished"));
    assert!(backup_key_trace.contains("close-start-project-create-finished"));
    assert!(backup_key_trace.contains("received code=Char('x')"));
    assert!(backup_key_trace.contains(
        "handled code=Char('x') modifiers=KeyModifiers(0x0) mode=None close_prompt=false"
    ));
    let backup_menu_trace = std::fs::read_to_string(home.join("backup-menu-dispatch.log"))
        .expect("the PTY records the command selected when Enter is dispatched");
    assert_eq!(
        backup_menu_trace
            .matches("command=file.close-project")
            .count(),
        3,
        "all visible Close Project menu selections must dispatch that command: {backup_menu_trace}"
    );
    assert!(!unsafe_destination.exists());
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The project remains recoverable."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_can_exit_explicitly_while_project_close_preflight_is_delayed() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Delayed Close Preflight Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Delayed Close Preflight Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Current Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved content remains unchanged.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-preflight-exit")
        .output()
        .expect("run delayed close-preflight exit workflow through the production PTY");
    assert!(
        result.status.success(),
        "delayed close-preflight exit PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Saved content remains unchanged."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_can_cancel_close_while_start_screen_creation_is_slow() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Slow Close Project");
    let mut app = WriterApp::create_project(&project, "Slow Close Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Current Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript remains intact.")
        .unwrap();
    drop(app);

    let unsafe_destination = project.join("forbidden-backups");
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_on_close = true\nbackup_on_exit = false\nbackup_destination = {:?}\n",
            unsafe_destination.to_string_lossy()
        ),
    )
    .unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("backup-close-cancel-pending")
        .output()
        .expect("exercise Escape while project-close preparation is delayed");
    assert!(
        result.status.success(),
        "pending project-close cancellation PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The manuscript remains intact."
    );
    assert!(!unsafe_destination.exists());
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_requires_an_explicit_choice_when_exit_backup_fails() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Exit Backup Failure Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Exit Backup Failure Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "The failed backup must not damage this draft.",
    )
    .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/git-snapshot.toml"),
        "snapshot_on_exit = true\n",
    )
    .unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            project
                .join("forbidden-backup-inside-project")
                .to_string_lossy()
        ),
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-exit-failure")
        .output()
        .expect("run failed backup exit choices through the Linux PTY");
    assert!(
        result.status.success(),
        "backup failure-choice PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        !project.join(".git").exists(),
        "explicit Exit Anyway must not start an optional project Git snapshot"
    );
    let backup_key_trace = std::fs::read_to_string(home.join("backup-choice-keys.log"))
        .expect("the PTY records Ctrl+Q receipt and the resulting backup-choice state");
    assert!(
        backup_key_trace.contains("received code=Char('q')")
            && backup_key_trace.contains("modifiers=KeyModifiers(CONTROL)"),
        "the actual Ctrl+Q request must reach the production event loop: {backup_key_trace}"
    );
    assert!(!project.join("forbidden-backup-inside-project").exists());
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The failed backup must not damage this draft."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_can_explicitly_exit_while_backup_worker_is_stalled() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Stalled Backup Exit Project");
    let home = root.path().join("isolated-home");
    let backup_destination = root.path().join("backups");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Stalled Backup Exit Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The saved draft remains intact.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            backup_destination.to_string_lossy()
        ),
    )
    .unwrap();
    std::fs::write(
        project.join(".writers-ide/git-snapshot.toml"),
        "snapshot_on_exit = true\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("backup-exit-stalled")
        .output()
        .expect("run stalled backup exit through the Linux PTY");
    assert!(
        result.status.success(),
        "stalled backup exit PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        !project.join(".git").exists(),
        "the explicit no-backup exit must not start an optional Git snapshot"
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The saved draft remains intact."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_restores_verified_backup_without_replacing_open_project() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Original Writing Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Original Writing Project").unwrap();
    let chapter = app.create_chapter(None, "The Long Road", 0).unwrap();
    let scene = app.create_scene(chapter, "A Safe Camp", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The camp held through the storm.")
        .unwrap();
    std::fs::create_dir_all(project.join("attachments")).unwrap();
    std::fs::write(project.join("attachments/cover-note.txt"), b"backup asset").unwrap();
    let archive = home.join("writer-backup.wide.zip");
    app.backup_project_archive(&archive).unwrap();
    drop(app);
    let occupied = home.join("Restored Project");
    std::fs::create_dir(&occupied).unwrap();
    std::fs::write(occupied.join("keep.txt"), b"never overwrite").unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("restore-backup")
        .output()
        .expect("run backup restoration through the production Linux PTY");
    assert!(
        result.status.success(),
        "backup restoration PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let restored_path = home.join("Restored Copy");
    let restored = WriterApp::open_project(&restored_path).unwrap();
    restored.validate_project().unwrap();
    assert_eq!(
        restored.load_scene_text(scene).unwrap().0,
        "The camp held through the storm."
    );
    assert_eq!(
        std::fs::read(restored_path.join("attachments/cover-note.txt")).unwrap(),
        b"backup asset"
    );
    assert_eq!(
        std::fs::read(project.join("attachments/cover-note.txt")).unwrap(),
        b"backup asset",
        "restoration must not change the active source project"
    );
    assert!(
        archive.is_file(),
        "restoration must retain the source archive"
    );
    assert_eq!(
        std::fs::read(occupied.join("keep.txt")).unwrap(),
        b"never overwrite",
        "restore must refuse an existing destination without modifying it"
    );
    let original = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        original.load_scene_text(scene).unwrap().0,
        "The camp held through the storm.",
        "the open project's manuscript remains intact"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn full_screen_terminal_opens_menu_resizes_and_exits_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Pty Project");
    let mut app = WriterApp::create_project(&project, "Pty Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (prose, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        &format!(
            "{prose}The opening paragraph remains readable.\nMaqrara opened the old bok and found a note inside.\nÉlodie waved beside 한글 🧭."
        ),
    )
    .unwrap();
    let reference_path = root.path().join("reference notes.txt");
    std::fs::write(&reference_path, "Reference only stays clear.").unwrap();
    let reference = story_reading::import_reference(&reference_path).unwrap();
    app.import_reading_document(&reference, reference_path.to_str().unwrap())
        .unwrap();
    drop(app);

    let python = Command::new("python3").arg("--version").output();
    if python.is_err() {
        eprintln!("skipping Linux PTY smoke: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .output()
        .expect("run the Linux PTY smoke harness");
    assert!(
        result.status.success(),
        "PTY smoke failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The opening paragraph remains readable.\nMaqrara opened the old bok and found a note inside.\nÉlodie waved beside 한글 🧭."
    );
    assert_eq!(
        std::fs::read_to_string(reference_path).unwrap(),
        "Reference only stays clear."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn editor_cursor_scrolls_a_long_document_and_tracks_terminal_resizes_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Long Manuscript");
    let mut app = WriterApp::create_project(&project, "Long Manuscript").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "A Long Passage", 0).unwrap();
    let text = (0..64)
        .map(|line| format!("LINE-{line:02} carries the manuscript prose."))
        .collect::<Vec<_>>()
        .join("\n");
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), &text).unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY long-editor viewport test: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["editor-viewport", "editor-viewport-restore"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("run the long-document terminal viewport workflow");
        assert!(
            result.status.success(),
            "{mode} PTY failed\nstdout:\n{}\nstderr:\n{}\nsession snapshot:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr),
            // The project is a temporary fixture; include only its synthetic
            // saved view state in failure diagnostics before TempDir removes it.
            std::fs::read_to_string(project.join(".writers-ide/session.json")).unwrap_or_default()
        );
    }

    let reopened = WriterApp::open_project(&project).unwrap();
    let saved = reopened.load_scene_text(scene).unwrap().0;
    assert!(saved.contains("VISIBLE-INSERTION"));
    assert!(saved.contains("LINE-40 carries the manuscript prose."));
    assert!(saved.contains("CONTINUOUS-TYPING-AUTOSAVE"));
    assert!(saved.contains("LINE-63 carries the manuscript prose."));
}

#[cfg(target_os = "linux")]
#[test]
fn save_as_preserves_populated_project_trees_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("Source Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&source, "Save As Copy").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "The original manuscript remains present.",
    )
    .unwrap();
    let project_id = app.get_project().unwrap().id;
    let fixtures = [
        (
            "attachments/reference.bin",
            b"attachment contents".as_slice(),
        ),
        (
            "templates/story-bible/custom.toml",
            b"template contents".as_slice(),
        ),
        ("exports/previous.epub", b"previous export".as_slice()),
        ("research/notes/source.md", b"research contents".as_slice()),
        ("author-material/notes.txt", b"author notes".as_slice()),
        ("other-notes.txt", b"root notes".as_slice()),
    ];
    for (relative, bytes) in fixtures {
        let path = source.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    std::fs::create_dir_all(source.join("author-material/empty")).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&source)
        .arg(&home)
        .arg("save-as-populated")
        .output()
        .expect("run Save As through the Linux PTY");
    assert!(
        result.status.success(),
        "Save As PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let destination = home.join("Save As Copy");
    let copied = WriterApp::open_project(&destination).expect("open copied project");
    copied.validate_project().unwrap();
    assert_eq!(copied.get_project().unwrap().id, project_id);
    assert_eq!(
        copied.load_scene_text(scene).unwrap().0,
        "The original manuscript remains present."
    );
    for (relative, bytes) in fixtures {
        assert_eq!(std::fs::read(destination.join(relative)).unwrap(), bytes);
        assert_eq!(std::fs::read(source.join(relative)).unwrap(), bytes);
    }
    assert!(destination.join("author-material/empty").is_dir());
    let original = WriterApp::open_project(&source).unwrap();
    original.validate_project().unwrap();
    assert_eq!(original.get_project().unwrap().id, project_id);
    assert_eq!(
        original.load_scene_text(scene).unwrap().0,
        "The original manuscript remains present."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn save_as_new_folder_is_separate_cancellable_and_uses_the_project_title() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("Temporary Source");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&source, "A Serious Test").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "Folder creation preserves the source book.",
    )
    .unwrap();
    let project_id = app.get_project().unwrap().id;
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&source)
        .arg(&home)
        .arg("save-as-new-folder")
        .output()
        .expect("create a named Save As folder through the production Linux PTY");
    assert!(
        result.status.success(),
        "Save As New Folder PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let destination = home.join("UAT").join("A Serious Test");
    let copied = WriterApp::open_project(&destination).unwrap_or_else(|error| {
        let entries = std::fs::read_dir(&home)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        panic!(
            "open the saved project copy at {}: {error}; HOME entries: {entries:#?}; UAT entries: {:#?}; PTY stdout: {}",
            destination.display(),
            std::fs::read_dir(home.join("UAT"))
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect::<Vec<_>>(),
            String::from_utf8_lossy(&result.stdout)
        )
    });
    assert_eq!(copied.get_project().unwrap().id, project_id);
    assert_eq!(
        copied.load_scene_text(scene).unwrap().0,
        "Folder creation preserves the source book."
    );
    let original = WriterApp::open_project(&source).expect("open the source project");
    assert_eq!(original.get_project().unwrap().id, project_id);
}

#[cfg(target_os = "linux")]
#[test]
fn keybinding_manager_assigns_and_dispatches_captured_alt_k_through_the_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Shortcut Assignment Project");
    let app = WriterApp::create_project(&project, "Shortcut Assignment Project").unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("keybinding-manager-shortcut")
        .output()
        .expect("assign and use a chapter shortcut through production terminal input");
    assert!(
        result.status.success(),
        "Keybinding Manager shortcut PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let bindings = std::fs::read_to_string(project.join(".writers-ide/keybindings.toml"))
        .expect("the project keymap was persisted");
    assert!(bindings.contains("Alt+K"), "{bindings}");
    assert!(bindings.contains("structure.chapter"), "{bindings}");
    let reopened = WriterApp::open_project(&project).unwrap();
    let chapters = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.kind == "chapter")
        .map(|node| node.title)
        .collect::<Vec<_>>();
    assert_eq!(chapters, ["Shortcut Chapter"]);
}

#[cfg(target_os = "linux")]
#[test]
fn recent_projects_opens_the_selected_book_from_the_production_menu_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let current_path = root.path().join("Current Project");
    let target_path = root.path().join("Target Project");
    let mut current = WriterApp::create_project(&current_path, "Current Book").unwrap();
    let current_id = current.get_project().unwrap().id.to_string();
    let current_chapter = current.create_chapter(None, "Current Chapter", 0).unwrap();
    let current_scene = current
        .create_scene(current_chapter, "Current Scene", 0)
        .unwrap();
    let (_, current_hash) = current.load_scene_text(current_scene).unwrap();
    current
        .save_scene_text(
            current_scene,
            Some(&current_hash),
            "Saved before opening another project.",
        )
        .unwrap();
    let mut target = WriterApp::create_project(&target_path, "The Different Book").unwrap();
    let chapter = target
        .create_chapter(None, "The Target Chapter", 0)
        .unwrap();
    let scene = target.create_scene(chapter, "The Target Scene", 0).unwrap();
    let (_, hash) = target.load_scene_text(scene).unwrap();
    target
        .save_scene_text(scene, Some(&hash), "Text from the selected recent book.")
        .unwrap();
    let target_id = target.get_project().unwrap().id;
    drop(target);
    drop(current);

    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&current_path)
        .arg(&home)
        .arg("recent-projects")
        .env(
            "WIDE_PTY_RECENT_PROJECT",
            target_path.canonicalize().unwrap(),
        )
        .output()
        .expect("run Recent Projects through the Linux PTY");
    assert!(
        result.status.success(),
        "Recent Projects PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&target_path).unwrap();
    reopened.validate_project().unwrap();
    assert_eq!(reopened.get_project().unwrap().id, target_id);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Text from the selected recent book."
    );
    let backup_directory = home.join("data/writers-ide/backups").join(current_id);
    let archive = std::fs::read_dir(&backup_directory)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|extension| extension == "zip"))
        .expect("opening a different project creates a verified backup of the source");
    let restored_path = root.path().join("Restored Previous Project");
    story_storage::ProjectStore::restore_archive_to(&archive, &restored_path).unwrap();
    let restored = WriterApp::open_project(&restored_path).unwrap();
    assert_eq!(
        restored.load_scene_text(current_scene).unwrap().0,
        "Saved before opening another project."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_recent_project_backup_failure_supports_cancel_and_explicit_open_anyway() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let current_path = root.path().join("Current Project");
    let target_path = root.path().join("Target Project");
    let mut current = WriterApp::create_project(&current_path, "Current Book").unwrap();
    let current_id = current.get_project().unwrap().id.to_string();
    let current_chapter = current.create_chapter(None, "Current Chapter", 0).unwrap();
    let current_scene = current
        .create_scene(current_chapter, "Current Scene", 0)
        .unwrap();
    let (_, current_hash) = current.load_scene_text(current_scene).unwrap();
    current
        .save_scene_text(
            current_scene,
            Some(&current_hash),
            "The current project stays safe.",
        )
        .unwrap();
    let mut target = WriterApp::create_project(&target_path, "The Different Book").unwrap();
    let chapter = target
        .create_chapter(None, "The Target Chapter", 0)
        .unwrap();
    let scene = target.create_scene(chapter, "The Target Scene", 0).unwrap();
    let (_, hash) = target.load_scene_text(scene).unwrap();
    target
        .save_scene_text(scene, Some(&hash), "Text from the selected recent book.")
        .unwrap();
    let target_id = target.get_project().unwrap().id;
    drop(target);
    drop(current);

    let unsafe_destination = current_path.join("forbidden-backups");
    std::fs::create_dir_all(current_path.join(".writers-ide")).unwrap();
    std::fs::write(
        current_path.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            unsafe_destination.to_string_lossy()
        ),
    )
    .unwrap();
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&current_path)
        .arg(&home)
        .arg("backup-switch-failure")
        .env(
            "WIDE_PTY_RECENT_PROJECT",
            target_path.canonicalize().unwrap(),
        )
        .output()
        .expect("run project-switch backup failure choices through the Linux PTY");
    assert!(
        result.status.success(),
        "project-switch backup failure PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!unsafe_destination.exists());

    let reopened = WriterApp::open_project(&target_path).unwrap();
    assert_eq!(reopened.get_project().unwrap().id, target_id);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Text from the selected recent book."
    );
    let source = WriterApp::open_project(&current_path).unwrap();
    assert_eq!(source.get_project().unwrap().id.to_string(), current_id);
    assert_eq!(
        source.load_scene_text(current_scene).unwrap().0,
        "The current project stays safe."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn internal_clipboard_crosses_manuscript_documents_and_external_text_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Clipboard Workflow Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let external = home.join("A-reference.txt");
    let external_text = "REFERENCE-LINE-ONE\nREFERENCE-LINE-TWO";
    std::fs::write(&external, external_text).unwrap();

    let mut app = WriterApp::create_project(&project, "Clipboard Workflow").unwrap();
    let chapter = app.create_chapter(None, "The Harbour", 0).unwrap();
    let source = app.create_scene(chapter, "Source Passage", 0).unwrap();
    let target = app.create_scene(chapter, "Destination Passage", 1).unwrap();
    let (_, source_hash) = app.load_scene_text(source).unwrap();
    app.save_scene_text(
        source,
        Some(&source_hash),
        "MANUSCRIPT-CLIPBOARD-PASSAGE\u{00A0}\u{200B}",
    )
    .unwrap();
    let (_, target_hash) = app.load_scene_text(target).unwrap();
    app.save_scene_text(target, Some(&target_hash), "DESTINATION-START")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("cross-document-clipboard")
        .output()
        .expect("run cross-document clipboard workflow in the production Linux PTY");
    assert!(
        result.status.success(),
        "clipboard PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(source).unwrap().0,
        "MANUSCRIPT-CLIPBOARD-PASSAGE\u{00A0}\u{200B}"
    );
    assert_eq!(
        reopened.load_scene_text(target).unwrap().0,
        "DESTINATION-STARTMANUSCRIPT-CLIPBOARD-PASSAGE REFERENCETWO",
        "PTY trace: {}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert_eq!(
        std::fs::read_to_string(&external).unwrap(),
        external_text,
        "copying from an external reference must never modify the source"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn desktop_bracketed_clipboard_paste_renders_and_persists_multiline_manuscript_text() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Desktop Paste Project");
    let mut app = WriterApp::create_project(&project, "Desktop Paste Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Paste Target", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("desktop-paste")
        .output()
        .expect("exercise desktop bracketed paste through the production Linux PTY");
    assert!(
        result.status.success(),
        "desktop clipboard paste PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Pasted **bold** and *italic*.\n\nAn &amp; entity.\n\n| Name | Value |\n| --- | --- |\n| Ada | 42 |"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_creates_and_saves_a_new_external_text_document() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let project = root.path().join("External Text Authoring");
    let mut app = WriterApp::create_project(&project, "External Text Authoring").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Original Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript stays untouched.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("new-external-text")
        .output()
        .expect("exercise new external text creation through the production Linux PTY");
    assert!(
        result.status.success(),
        "new external text PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(home.join("Untitled.txt")).unwrap(),
        "NOTES-OUTSIDE-PROJECT"
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The manuscript stays untouched."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_exports_the_focused_scene_without_replacing_or_overwriting_it() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let project = root.path().join("Scene Export");
    let mut app = WriterApp::create_project(&project, "Scene Export").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Export Source", 0).unwrap();
    let source = "Exported paragraph.\nSecond paragraph remains in the source.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("export-current-scene")
        .output()
        .expect("exercise current Scene export through the production Linux PTY");
    assert!(
        result.status.success(),
        "current Scene export PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(home.join("Export Source.md")).unwrap(),
        source
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, source);
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_exports_the_complete_book_as_markdown_from_the_file_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let project = root.path().join("Manuscript Export");
    let mut app = WriterApp::create_project(&project, "Manuscript Export").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First Scene", 0).unwrap();
    let second = app.create_scene(chapter, "Second Scene", 1).unwrap();
    for (scene, body) in [
        (first, "FIRST_EXPORT_SENTINEL"),
        (second, "SECOND_EXPORT_SENTINEL"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), body).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("export-manuscript")
        .output()
        .expect("exercise complete-manuscript export through the production Linux PTY");
    assert!(
        result.status.success(),
        "whole-manuscript export PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let exported = std::fs::read_to_string(project.join("Manuscript Export.md")).unwrap();
    assert!(
        exported.contains("FIRST_EXPORT_SENTINEL"),
        "first scene missing from export: {exported}"
    );
    assert!(
        exported.contains("SECOND_EXPORT_SENTINEL"),
        "second scene missing from export: {exported}"
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "FIRST_EXPORT_SENTINEL"
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "SECOND_EXPORT_SENTINEL"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scrivener_current_project_preview_exclusion_is_honoured_in_production() {
    let _guard = lock_pty_test();
    use std::{fs, process::Command};
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    let source = home.join("0 Source.scriv");
    for id in ["included", "excluded"] {
        fs::create_dir_all(source.join("Files/Data").join(id)).unwrap();
    }
    fs::write(
        source.join("Source.scrivx"),
        r#"<ScrivenerProject Version="2.0"><Binder>
            <BinderItem UUID="draft" Type="DraftFolder"><Title>Draft</Title><Children>
              <BinderItem UUID="chapter" Type="Folder"><Title>Chapter</Title><Children>
                <BinderItem UUID="included" Type="Text"><Title>Included Scene</Title></BinderItem>
                <BinderItem UUID="excluded" Type="Text"><Title>Excluded Scene</Title></BinderItem>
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
    let original = story_import::inspect_scrivener_project(&source)
        .unwrap()
        .source_fingerprint;
    let project = root.path().join("Novel");
    drop(WriterApp::create_project(&project, "Novel").unwrap());
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("scrivener-current-exclude")
        .output()
        .expect("run current-project Scrivener import");
    assert!(
        result.status.success(),
        "Scrivener exclusion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 1);
    assert_eq!(scenes[0].scene.title, "Included Scene");
    assert_eq!(
        reopened.load_scene_text(scenes[0].scene.id).unwrap().0,
        "INCLUDED PROSE"
    );
    assert_eq!(
        story_import::inspect_scrivener_project(&source)
            .unwrap()
            .source_fingerprint,
        original
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scrivener_import_to_edit_reopen_and_compile_works_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let source = home.join("0 Import.scriv");
    let files = source.join("Files/Data");
    std::fs::create_dir_all(files.join("scene-id")).unwrap();
    std::fs::create_dir_all(files.join("chapter-id")).unwrap();
    std::fs::create_dir_all(files.join("research-id")).unwrap();
    std::fs::create_dir_all(files.join("direct-title-id")).unwrap();
    std::fs::create_dir_all(files.join("nested-title-id")).unwrap();
    std::fs::create_dir_all(source.join("Settings")).unwrap();
    std::fs::write(
        source.join("0 Import.scrivx"),
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <ScrivenerProject Version="2.0"><Binder>
          <BinderItem UUID="draft-id" Type="DraftFolder"><Title>Manuscript</Title><Children>
            <BinderItem UUID="part-id" Type="Text"><Title>Part One</Title><Children>
              <BinderItem UUID="chapter-id" Type="Text"><Title>Chapter One</Title><Children>
                <BinderItem UUID="scene-id" Type="Text"><Title>Opening Scene</Title><Children/></BinderItem>
              </Children></BinderItem>
            </Children></BinderItem>
            <BinderItem UUID="direct-front-id" Type="Folder"><Title>Front Matter</Title><Children>
              <BinderItem UUID="direct-title-id" Type="Text"><Title>Direct Title Page</Title><Children/></BinderItem>
            </Children></BinderItem>
            <BinderItem UUID="nested-front-id" Type="Folder"><Title>Nested Front Matter</Title><Children>
              <BinderItem UUID="manuscript-format-id" Type="Folder"><Title>Manuscript Format</Title><Children>
                <BinderItem UUID="nested-title-id" Type="Text"><Title>Nested Title Page</Title><Children/></BinderItem>
              </Children></BinderItem>
            </Children></BinderItem>
          </Children></BinderItem>
          <BinderItem UUID="research-folder-id" Type="ResearchFolder"><Title>Research</Title><Children>
            <BinderItem UUID="research-id" Type="Text"><Title>Private Note</Title><Children/></BinderItem>
          </Children></BinderItem>
        </Binder></ScrivenerProject>"#,
    )
    .unwrap();
    std::fs::write(
        source.join("Settings/compile.xml"),
        r#"<CompileSettings><FormatSettings>
          <Format ID="direct"><FrontAndBackMatter><DefaultFrontMatter Add="Yes">direct-title-id</DefaultFrontMatter></FrontAndBackMatter></Format>
          <Format ID="nested"><FrontAndBackMatter><DefaultFrontMatter Add="Yes">manuscript-format-id</DefaultFrontMatter></FrontAndBackMatter></Format>
          <Format ID="DEFAULT"/>
        </FormatSettings></CompileSettings>"#,
    )
    .unwrap();
    std::fs::write(
        files.join("chapter-id/content.rtf"),
        r"{\rtf1\ansi Chapter prose survives direct editing and scene navigation.}",
    )
    .unwrap();
    std::fs::write(
        files.join("scene-id/content.rtf"),
        format!(
            r"{{\rtf1\ansi The patient blacksmith{} studied the arrowhead.}}",
            '\u{200b}'
        ),
    )
    .unwrap();
    std::fs::write(
        files.join("research-id/content.rtf"),
        r"{\rtf1\ansi PRIVATE RESEARCH MUST NOT BE PUBLISHED.}",
    )
    .unwrap();
    std::fs::write(
        files.join("direct-title-id/content.rtf"),
        r"{\rtf1\ansi Direct title content remains available.}",
    )
    .unwrap();
    std::fs::write(
        files.join("nested-title-id/content.rtf"),
        r"{\rtf1\ansi Nested title content remains available.}",
    )
    .unwrap();

    let initial = root.path().join("Initial Project");
    WriterApp::create_project(&initial, "Initial Project").unwrap();
    let source_before = story_import::inspect_scrivener_project(&source).unwrap();
    assert!(
        source_before.items.iter().any(|item| {
            item.source_document_id == "scene-id"
                && item
                    .content_markdown
                    .as_deref()
                    .is_some_and(|text| text.contains("The patient blacksmith"))
        }),
        "the synthetic source fixture must contain readable manuscript text: {:?}",
        source_before.items
    );
    let source_fingerprint = source_before.source_fingerprint;
    fn snapshot_files(root: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
        fn visit(
            root: &std::path::Path,
            dir: &std::path::Path,
            files: &mut Vec<(std::path::PathBuf, Vec<u8>)>,
        ) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    visit(root, &path, files);
                } else if path.is_file() {
                    files.push((
                        path.strip_prefix(root).unwrap().to_owned(),
                        std::fs::read(path).unwrap(),
                    ));
                }
            }
            files.sort_by(|a, b| a.0.cmp(&b.0));
        }
        let mut files = Vec::new();
        visit(root, root, &mut files);
        files
    }
    let source_files_before = snapshot_files(&source);
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Scrivener PTY workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&initial)
        .arg(&home)
        .arg("scrivener-import")
        .env(
            "WIDE_PTY_COMPILE_PROFILE",
            std::env::var("WIDE_PTY_COMPILE_PROFILE").unwrap_or_else(|_| "1".into()),
        )
        .env("WIDE_PTY_TEST_DIRECT_PROSE", "1")
        .output()
        .expect("run Scrivener import through Linux PTY");
    assert!(
        result.status.success(),
        "Scrivener author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let source_files_after = snapshot_files(&source);
    let changed_source_files = source_files_before
        .iter()
        .filter(|entry| !source_files_after.contains(entry))
        .map(|(path, _)| format!("modified or removed: {}", path.display()))
        .chain(
            source_files_after
                .iter()
                .filter(|entry| !source_files_before.contains(entry))
                .map(|(path, _)| format!("added or changed: {}", path.display())),
        )
        .collect::<Vec<_>>();
    assert_eq!(
        inventory.source_fingerprint, source_fingerprint,
        "read-only Scrivener import must leave the synthetic source project unchanged; source={:?}, changed_files={:?}, before_items={:?}, after_items={:?}",
        source, changed_source_files, source_before.items, inventory.items
    );
    let expected_title = inventory.project_title().unwrap_or(&inventory.title);
    let destination = std::fs::read_dir(&home)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.join("project.toml").is_file()
                && WriterApp::open_project(path)
                    .ok()
                    .and_then(|app| app.get_project().ok())
                    .is_some_and(|project| project.title == expected_title)
        })
        .expect("first Save should promote the staged import into the selected permanent location");
    let reopened = WriterApp::open_project(&destination).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    for expected in ["Part One", "Chapter One"] {
        assert!(
            nodes.iter().any(|node| node.title == expected),
            "missing {expected}"
        );
    }
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 2);
    let opening_scene = scenes
        .iter()
        .find(|scene| scene.scene.title == "Opening Scene")
        .expect("original manuscript scene should remain present");
    let prose = reopened.load_scene_text(opening_scene.scene.id).unwrap().0;
    assert!(prose.contains("The patient blacksmith"));
    assert!(
        !prose.contains("Additional UAT sentence."),
        "typing in the visible continuous Chapter view must not be redirected into its child Scene; scene={:?}, prose={:?}",
        scenes[0].scene.title,
        prose
    );
    let chapter_prose = reopened
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| {
            unit.title == "Chapter One" && unit.kind == story_core::ContentUnitKind::ChapterBody
        })
        .expect("chapter-level Scrivener prose should remain an editable content unit");
    assert_eq!(
        reopened.load_content_unit_text(chapter_prose.id).unwrap().0,
        "Additional UAT sentence.Edited Chapter prose survives direct editing and scene navigation."
    );
    let nested_title_scene = scenes
        .iter()
        .find(|scene| scene.scene.title == "Nested Title Page")
        .expect("nested front matter title document should remain a scene");
    assert!(
        reopened
            .load_scene_text(nested_title_scene.scene.id)
            .unwrap()
            .0
            .contains("Nested title content remains available")
    );
    let direct_title = reopened
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.title == "Direct Title Page")
        .expect("direct front-matter document should remain an imported content unit");
    assert!(
        reopened
            .load_content_unit_text(direct_title.id)
            .unwrap()
            .0
            .contains("Direct title content remains available")
    );
    let artifacts = std::fs::read_dir(destination.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("docx"))
        })
        .collect::<Vec<_>>();
    let project_files = snapshot_files(&destination)
        .into_iter()
        .map(|(path, _)| path.display().to_string())
        .collect::<Vec<_>>();
    assert!(
        !artifacts.is_empty(),
        "the visible compile workflow reported success but created no DOCX in the selected output directory; artifacts={artifacts:?}; project files={project_files:?}; PTY notes={}",
        String::from_utf8_lossy(&result.stdout)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn legacy_scrivener_docs_imports_prose_and_synopsis_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let source = home.join("0 Import.scriv");
    let docs = source.join("Files/Docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(
        source.join("0 Import.scrivx"),
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <ScrivenerProject Version="1.0"><Binder>
          <BinderItem UUID="draft-id" ID="1" Type="DraftFolder"><Title>Manuscript</Title><Children>
            <BinderItem UUID="chapter-id" ID="17" Type="Folder"><Title>Chapter One</Title><Children>
              <BinderItem UUID="scene-id" ID="42" Type="Text"><Title>Opening Scene</Title><Children/></BinderItem>
            </Children></BinderItem>
          </Children></BinderItem>
        </Binder></ScrivenerProject>"#,
    )
    .unwrap();
    std::fs::write(
        docs.join("17.rtf"),
        r"{\rtf1\ansi Chapter prose survives direct editing and scene navigation.}",
    )
    .unwrap();
    std::fs::create_dir_all(source.join("Settings")).unwrap();
    std::fs::write(
        source.join("Settings/compile.xml"),
        r#"<CompileSettings><FormatSettings><Format ID="DEFAULT"/></FormatSettings></CompileSettings>"#,
    )
    .unwrap();
    let manuscript_path = docs.join("42.rtf");
    let synopsis_path = docs.join("42_synopsis.txt");
    std::fs::write(
        &manuscript_path,
        r"{\rtf1\ansi LEGACY SCRIVENER PROSE IMPORTED THROUGH PTY\u8203?}",
    )
    .unwrap();
    std::fs::write(&synopsis_path, "Legacy synopsis imported.").unwrap();
    let source_fingerprint = story_import::inspect_scrivener_project(&source)
        .unwrap()
        .source_fingerprint;

    let initial = root.path().join("Initial Project");
    WriterApp::create_project(&initial, "Initial Project").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&initial)
        .arg(&home)
        .arg("scrivener-import")
        .env("WIDE_PTY_IMPORT_TITLES", "Chapter One|Opening Scene")
        .env("WIDE_PTY_IMPORT_TEXT", "LEGACY SCRIVENER PROSE")
        .env("WIDE_PTY_TEST_DIRECT_PROSE", "1")
        .env(
            "WIDE_PTY_DIRECT_PROSE_MARKER",
            "Chapter prose survives direct editing",
        )
        .env("WIDE_PTY_SKIP_COMPILE", "1")
        .output()
        .expect("run legacy Scrivener import through Linux PTY");
    assert!(
        result.status.success(),
        "legacy Scrivener author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        story_import::inspect_scrivener_project(&source)
            .unwrap()
            .source_fingerprint,
        source_fingerprint,
        "production import must leave the legacy source unchanged"
    );
    let destination = std::fs::read_dir(&home)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.join("project.toml").is_file()
                && WriterApp::open_project(path)
                    .ok()
                    .and_then(|app| app.list_scenes(false).ok())
                    .is_some_and(|scenes| {
                        scenes
                            .iter()
                            .any(|scene| scene.scene.title == "Opening Scene")
                    })
        })
        .expect("explicitly saved legacy import should be reopenable");
    let reopened = WriterApp::open_project(destination).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    let scene = scenes
        .iter()
        .find(|scene| scene.scene.title == "Opening Scene")
        .expect("legacy scene should remain in the imported hierarchy");
    assert!(
        reopened
            .load_scene_text(scene.scene.id)
            .unwrap()
            .0
            .contains("LEGACY SCRIVENER PROSE IMPORTED THROUGH PTY"),
        "visible import and save must retain the legacy RTF manuscript body"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn staged_working_project_recovers_after_an_abrupt_pty_exit() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let staged = home.join("data/writers-ide/staging").join("working-novel");
    std::fs::create_dir_all(&staged).unwrap();
    let mut app = WriterApp::create_project(&staged, "Working Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Recovery Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Recovery checkpoint.")
        .unwrap();
    std::fs::create_dir_all(staged.join(".writers-ide")).unwrap();
    std::fs::write(
        staged.join(".writers-ide/staging.json"),
        serde_json::json!({"version": 1, "created_at": 1}).to_string(),
    )
    .unwrap();
    drop(app);

    let harness =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_staging_recovery.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&home)
        .output()
        .expect("run staged-work recovery through Linux PTY");
    assert!(
        result.status.success(),
        "staged recovery PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        !staged.exists(),
        "the explicit discard after recovery should remove only the staged project"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn staged_working_project_recovers_autosaved_text_after_sighup() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    let staged = home.join("data/writers-ide/staging").join("working-novel");
    std::fs::create_dir_all(&staged).unwrap();
    let mut app = WriterApp::create_project(&staged, "Working Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Recovery Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Recovery checkpoint.")
        .unwrap();
    std::fs::create_dir_all(staged.join(".writers-ide")).unwrap();
    std::fs::write(
        staged.join(".writers-ide/staging.json"),
        serde_json::json!({"version": 1, "created_at": 1}).to_string(),
    )
    .unwrap();
    drop(app);

    let harness =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_staging_recovery.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&home)
        .arg("hangup")
        .output()
        .expect("run staged-work SIGHUP recovery through Linux PTY");
    assert!(
        result.status.success(),
        "SIGHUP recovery PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        !staged.exists(),
        "the explicit discard after recovery should remove only the staged project"
    );
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires WIDE_PRIVATE_ARROWMAKING_PROJECT to point at the protected local corpus"]
fn protected_arrowmaking_project_imports_through_the_production_pty_without_source_changes() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let source: std::path::PathBuf = std::env::var_os("WIDE_PRIVATE_ARROWMAKING_PROJECT")
        .expect("set WIDE_PRIVATE_ARROWMAKING_PROJECT to the protected .scriv project")
        .into();
    let inventory = story_import::inspect_scrivener_project(&source).unwrap();
    let fingerprint = inventory.source_fingerprint.clone();
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let selected_source = home.join("0 Import.scriv");
    std::os::unix::fs::symlink(&source, &selected_source).unwrap();
    let initial = root.path().join("Initial Project");
    WriterApp::create_project(&initial, "Initial Project").unwrap();
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping private Scrivener PTY workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&initial)
        .arg(&home)
        .arg("scrivener-import")
        .env("WIDE_PTY_IMPORT_TITLES", "")
        .env("WIDE_PTY_IMPORT_TEXT", "")
        .env("WIDE_PTY_COMPILE_PROFILE", "1")
        .output()
        .expect("run protected Scrivener project through Linux PTY");
    assert!(
        result.status.success(),
        "protected Scrivener PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let expected_title = inventory.project_title().unwrap_or(&inventory.title);
    let destination = std::fs::read_dir(&home)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.join("project.toml").is_file()
                && WriterApp::open_project(path)
                    .ok()
                    .and_then(|app| app.get_project().ok())
                    .is_some_and(|project| project.title == expected_title)
        })
        .expect("protected import should have a promoted permanent project");
    let reopened = WriterApp::open_project(&destination).unwrap();
    assert!(
        !reopened.list_structural_nodes().unwrap().is_empty(),
        "imported project should retain its binder hierarchy"
    );
    let proposed = story_import::ScrivenerImportPlan::proposed(&inventory);
    let expected_scenes = proposed
        .decisions
        .iter()
        .filter(|decision| {
            decision.destination_kind == story_import::ScrivenerDestinationKind::Scene
                && decision.include_in_import
        })
        .count();
    assert_eq!(
        reopened.list_scenes(false).unwrap().len(),
        expected_scenes,
        "all automatically mapped scenes must remain visible after authoring and reopen"
    );
    let content_units = reopened.list_content_units(false).unwrap();
    let edit_survived = content_units.iter().any(|unit| {
        reopened
            .load_content_unit_text(unit.id)
            .is_ok_and(|(text, _)| text.contains("Additional UAT sentence."))
    }) || reopened.list_scenes(false).unwrap().iter().any(|scene| {
        reopened
            .load_scene_text(scene.scene.id)
            .is_ok_and(|(text, _)| text.contains("Additional UAT sentence."))
    });
    assert!(
        edit_survived,
        "the author edit must remain persisted after closing and reopening the imported project"
    );
    let actual = story_import::inspect_scrivener_project(&source)
        .unwrap()
        .source_fingerprint;
    assert_eq!(
        actual, fingerprint,
        "the protected source must remain unchanged"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn first_run_tutorial_navigation_and_resume_work_through_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Author's Book");
    WriterApp::create_project(&project, "Author's Book").unwrap();

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY tutorial workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("tutorial-navigation")
        .output()
        .expect("run the first-run tutorial Linux PTY workflow");
    assert!(
        result.status.success(),
        "tutorial PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let demo_path = root.path().join("data/writers-ide/tutorial/sample-project");
    let demo = WriterApp::open_project(&demo_path).unwrap();
    let scenes = demo.list_scenes(false).unwrap();
    assert_eq!(
        scenes.len(),
        1,
        "tutorial should use its isolated sample scene"
    );
    let saved = demo.load_scene_text(scenes[0].scene.id).unwrap().0;
    assert!(saved.contains("First tutorial sentence."), "{saved}");
    let original = WriterApp::open_project(project).unwrap();
    assert!(original.list_scenes(false).unwrap().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn scene_rename_from_the_context_menu_is_editable_and_persistent_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Rename Book");
    let mut app = WriterApp::create_project(&project, "Rename Book").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app
        .create_scene(chapter, "Original Scene Ending", 0)
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original scene body.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY scene rename workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("scene-rename")
        .output()
        .expect("run the scene rename Linux PTY workflow");
    assert!(
        result.status.success(),
        "scene rename PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(project).unwrap();
    assert_eq!(
        reopened.get_scene(scene).unwrap().scene.title,
        "Original Beacon Ending"
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Original scene body."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_heading_rename_from_the_outline_menu_is_persistent_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Heading Book");
    let mut app = WriterApp::create_project(&project, "Heading Book").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Old Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original scene body.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY heading rename workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("heading-rename")
        .output()
        .expect("run the outline heading rename Linux PTY workflow");
    assert!(
        result.status.success(),
        "heading rename PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let node = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(node.title, "Part One · The Returning Light");
    assert_eq!(node.parent_id, Some(section));
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Original scene body."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn generic_rename_from_scene_cards_applies_to_the_selected_chapter_heading() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Cards Chapter Rename");
    let mut app = WriterApp::create_project(&project, "Cards Chapter Rename").unwrap();
    let chapter = app.create_chapter(None, "Old Chapter", 0).unwrap();
    app.create_scene(chapter, "Opening", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("card-chapter-rename")
        .output()
        .expect("rename the selected chapter header in Scene Cards through the production PTY");
    assert!(
        result.status.success(),
        "Scene Cards chapter rename PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let renamed = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.id == chapter)
        .unwrap();
    assert_eq!(renamed.title, "New Chapter Name");
}

#[cfg(target_os = "linux")]
#[test]
fn date_time_insertion_dispatches_from_the_production_menu_and_persists_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Date Time PTY");
    let mut app = WriterApp::create_project(&project, "Date Time PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The clock struck noon.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("date-time-insertion")
        .output()
        .expect("run date/time insertion through the production Linux PTY");
    assert!(
        result.status.success(),
        "date/time insertion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let text = reopened.load_scene_text(scene).unwrap().0;
    assert!(text.contains("The clock struck noon."));
    assert_ne!(
        text, "The clock struck noon.",
        "menu action must insert text"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn date_time_insertion_without_an_active_document_is_rejected_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Empty Project");
    WriterApp::create_project(&project, "Empty Project").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("date-time-unavailable")
        .output()
        .expect("run unavailable date/time action through the production Linux PTY");
    assert!(
        result.status.success(),
        "unavailable date/time PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        WriterApp::open_project(&project)
            .unwrap()
            .list_scenes(false)
            .unwrap()
            .is_empty()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_discard_restores_saved_baseline_after_autosave_without_backup_trap() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Discard Baseline Project");
    let older_project = root.path().join("Older Recent Project");
    let home = root.path().join("isolated-home");
    std::fs::create_dir_all(&home).unwrap();
    let mut app = WriterApp::create_project(&project, "Discard Baseline Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original saved version.")
        .unwrap();
    drop(app);
    let older = WriterApp::create_project(&older_project, "Older Recent Project").unwrap();
    drop(older);
    let recent_path = home.join("config/writers-ide/recent-projects.json");
    std::fs::create_dir_all(recent_path.parent().unwrap()).unwrap();
    std::fs::write(
        &recent_path,
        serde_json::to_vec(&serde_json::json!({
            "version": 1,
            "paths": [older_project.canonicalize().unwrap(), project.canonicalize().unwrap()]
        }))
        .unwrap(),
    )
    .unwrap();

    let unsafe_destination = project.join("forbidden-backups");
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            unsafe_destination.to_string_lossy()
        ),
    )
    .unwrap();
    let manuscript_path = project.join("manuscript").join(format!("{scene}.md"));
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("quit-discard-baseline")
        .env("WIDE_PTY_WORKING_MANUSCRIPT", &manuscript_path)
        .output()
        .expect("exercise autosave followed by explicit discard through the production PTY");
    assert!(
        result.status.success(),
        "baseline discard PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(!unsafe_destination.exists());
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Original saved version."
    );
    drop(reopened);

    let recent: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&recent_path).unwrap()).unwrap();
    assert_eq!(
        recent["paths"][0].as_str(),
        Some(project.canonicalize().unwrap().to_string_lossy().as_ref()),
        "opening the explicit project must make that exact project the resume target"
    );
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\nbackup_on_close = false\n",
    )
    .unwrap();
    let resumed = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg("-")
        .arg(&home)
        .arg("startup-resume-existing")
        .env(
            "WIDE_PTY_EXPECTED_PROJECT_TITLE",
            "Discard Baseline Project",
        )
        .env(
            "WIDE_PTY_EXPECTED_MANUSCRIPT_TEXT",
            "Original saved version.",
        )
        .output()
        .expect("reopen through Resume Last Project after explicit discard");
    assert!(
        resumed.status.success(),
        "exact-project resume PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&resumed.stdout),
        String::from_utf8_lossy(&resumed.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn external_save_conflict_requires_explicit_resolution_and_preserves_disk_version_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("External Conflict Project");
    let mut app = WriterApp::create_project(&project, "External Conflict Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original saved version.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let manuscript_path = project.join("manuscript").join(format!("{scene}.md"));
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("external-conflict")
        .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript_path)
        .output()
        .expect("run external-edit conflict through the production Linux PTY");
    assert!(
        result.status.success(),
        "external conflict PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    assert_eq!(
        std::fs::read_to_string(manuscript_path).unwrap(),
        "External editor version remains on disk.",
        "quitting without saving must never overwrite the externally edited file"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_quit_without_saving_bypasses_backup_after_external_conflict() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Conflicted Exit Project");
    let mut app = WriterApp::create_project(&project, "Conflicted Exit Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original saved version.")
        .unwrap();
    drop(app);
    let unsafe_backup = project.join("forbidden-backup-inside-project");
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_destination = {:?}\n",
            unsafe_backup.to_string_lossy()
        ),
    )
    .unwrap();
    let manuscript_path = project.join("manuscript").join(format!("{scene}.md"));

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("external-conflict-quit")
        .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript_path)
        .output()
        .expect("run the conflict and quit workflow through the production Linux PTY");
    assert!(
        result.status.success(),
        "conflicted quit PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(manuscript_path).unwrap(),
        "External editor version remains on disk."
    );
    assert!(!unsafe_backup.exists());

    let session = std::fs::read_to_string(project.join(".writers-ide/session.json")).unwrap();
    assert!(
        !session.contains("Local unsaved draft."),
        "Quit Without Saving must not persist the discarded manuscript draft for session recovery"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_conflict_and_scratch_discard_quit_clears_recovery_without_overwriting() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Conflicted Exit with Scratch");
    let mut app = WriterApp::create_project(&project, "Conflicted Exit with Scratch").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original saved version.")
        .unwrap();
    drop(app);
    let manuscript_path = project.join("manuscript").join(format!("{scene}.md"));
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("external-conflict-quit-scratch")
        .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript_path)
        .output()
        .expect("exercise external conflict, Scratch discard and Quit through production PTY");
    assert!(
        result.status.success(),
        "conflict plus Scratch discard PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(&manuscript_path).unwrap(),
        "External editor version remains on disk."
    );
    let session = std::fs::read_to_string(project.join(".writers-ide/session.json")).unwrap();
    assert!(!session.contains("Local unsaved draft."));
    assert!(!session.contains("UNSAVED-CONFLICT-SCRATCH"));
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_close_without_saving_bypasses_backup_after_external_conflict() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Conflicted Close Project");
    let mut app = WriterApp::create_project(&project, "Conflicted Close Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original saved version.")
        .unwrap();
    drop(app);
    let unsafe_backup = project.join("forbidden-backup-inside-project");
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        format!(
            "[editor]\nbackup_on_close = true\nbackup_destination = {:?}\n",
            unsafe_backup.to_string_lossy()
        ),
    )
    .unwrap();
    let manuscript_path = project.join("manuscript").join(format!("{scene}.md"));

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("external-conflict-close")
        .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript_path)
        .output()
        .expect("run conflicted project close through the production Linux PTY");
    assert!(
        result.status.success(),
        "conflicted close PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read_to_string(manuscript_path).unwrap(),
        "External editor version remains on disk."
    );
    assert!(!unsafe_backup.exists());

    let session = std::fs::read_to_string(project.join(".writers-ide/session.json")).unwrap();
    assert!(
        !session.contains("Local unsaved draft."),
        "Close Without Saving must not persist the discarded manuscript draft for session recovery"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_fields_show_focus_caret_and_remain_editable_before_search_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The red fox waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-focus")
        .output()
        .expect("run Find and Replace focus workflow through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace focus PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The red fox waits.",
        "editing the search fields without running a replacement must not alter the manuscript"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_enter_advances_through_matches_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Enter Navigation PTY");
    let mut app = WriterApp::create_project(&project, "Find Enter Navigation PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "cat one cat two cat three")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-enter-navigation")
        .output()
        .expect("exercise repeated Enter Find navigation through the production PTY");
    assert!(
        result.status.success(),
        "Find Enter navigation PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "cat one cat two cat three",
        "Find navigation must not alter manuscript content"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn semantic_format_find_replace_only_changes_matching_formatted_text_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Semantic Format Find PTY");
    let mut app = WriterApp::create_project(&project, "Semantic Format Find PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "plain word and **bold word** and *italic word*",
    )
    .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-format-filter")
        .output()
        .expect("exercise semantic-format Find and Replace in the production terminal");
    assert!(
        result.status.success(),
        "semantic-format Find and Replace PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "plain word and **bold phrase** and *italic word*",
        "format-filtered replacement must preserve other text and semantic formatting"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_zero_matches_keeps_replacement_editable_and_preserves_prose() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Zero Matches PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Zero Matches PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The red fox waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-zero-matches")
        .output()
        .expect("run zero-match recovery through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace zero-match PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The red fox waits.",
        "zero-match recovery must not alter the original manuscript"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_case_and_whole_word_options_apply_only_intended_matches() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Case Whole Word PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Case Whole Word PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Cat cat cater.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-case-whole-word")
        .output()
        .expect("run case and whole-word replacement through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace case/whole-word PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "DOG DOG cater.",
        "case-insensitive whole-word replacement must skip the longer partial match"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_replace_all_can_be_undone_and_the_original_persists() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Replace All Undo PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Replace All Undo PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits. The cat sleeps.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-replace-all-undo")
        .output()
        .expect("run Replace All and Undo through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace Replace All undo PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The cat waits. The cat sleeps.",
        "undo after Replace All must persist the exact original manuscript"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_terms_and_match_options_restore_after_reopening_the_panel() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Session Restore PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Session Restore PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-session-restore")
        .output()
        .expect("run Find and Replace session restore through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace session persistence PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The cat waits.",
        "restoring Find and Replace session state must not mutate manuscript prose"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_review_navigates_highlights_skips_and_applies_individual_matches_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Review PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Review PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "first cat\nsecond cat\nthird cat")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-review")
        .output()
        .expect("run Find and Replace review through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace review PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "first fox\nsecond cat\nthird fox",
        "only the two included matches should be replaced"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_one_shot_restores_manuscript_focus_and_caret_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace One Shot PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace One Shot PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-one-shot")
        .output()
        .expect("run one-shot Find and Replace through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace one-shot PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The fox! waits.",
        "Replace This must close to the manuscript with its caret after the replacement"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_regex_capture_replacement_persists_through_the_production_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Regex PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Regex PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-regex")
        .output()
        .expect("run regex capture replacement through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace regex PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The [cat] waits.",
        "regex capture replacement must persist the exact reviewed manuscript text"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_invalid_regex_keeps_fields_editable_and_manuscript_unchanged() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Invalid Regex PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Invalid Regex PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-invalid-regex")
        .output()
        .expect("run invalid-regex recovery through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace invalid-regex PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The cat waits.",
        "malformed regex input must not mutate manuscript prose"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_wildcard_mode_replaces_a_reviewed_match_and_persists() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Wildcard PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Wildcard PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-wildcard")
        .output()
        .expect("run wildcard replacement through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace wildcard PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The fox waits.",
        "the reviewed wildcard replacement must persist the exact manuscript text"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn find_replace_zero_width_regex_review_applies_without_corrupting_text() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find Replace Zero Width Regex PTY");
    let mut app = WriterApp::create_project(&project, "Find Replace Zero Width Regex PTY").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The cat waits.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("find-replace-zero-width-regex")
        .output()
        .expect("run zero-width regex replacement through the production Linux PTY");
    assert!(
        result.status.success(),
        "Find and Replace zero-width regex PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "|The| |cat| |waits|.",
        "reviewed zero-width word-boundary replacements must persist the exact manuscript text"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn view_menu_switches_between_unified_outline_presentations_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline View PTY");
    let mut app = WriterApp::create_project(&project, "Outline View PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The harbour was quiet at dawn.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY unified-outline workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("outline-view")
        .output()
        .expect("run the unified-outline Linux PTY workflow");
    assert!(
        result.status.success(),
        "unified-outline PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The harbour was quiet at dawn."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_container_owned_prose_has_one_discoverable_outline_item() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Container Prose Outline");
    let mut app = WriterApp::create_project(&project, "Container Prose Outline").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let section_body = app
        .create_content_unit(
            story_core::ContentUnitKind::SectionBody,
            "Part One prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter One", 0).unwrap();
    let chapter_body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter One prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    for (id, marker) in [
        (section_body, "SECTION-OWN-PROSE"),
        (chapter_body, "CHAPTER-OWN-PROSE"),
    ] {
        let (_, hash) = app.load_content_unit_text(id).unwrap();
        app.save_content_unit_text(id, Some(&hash), marker).unwrap();
    }
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "SCENE-CHILD-PROSE")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("container-own-prose")
        .output()
        .expect("run container-owned prose through the production terminal PTY");
    assert!(
        result.status.success(),
        "container-owned prose PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(section_body).unwrap().0,
        "SECTION-OWN-PROSE"
    );
    assert_eq!(
        reopened.load_content_unit_text(chapter_body).unwrap().0,
        "CHAPTER-OWN-PROSE"
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "SCENE-CHILD-PROSE"
    );
    let compiled = reopened
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    let compiled = String::from_utf8_lossy(&compiled.bytes);
    assert!(compiled.contains("SECTION-OWN-PROSE"));
    assert!(compiled.contains("CHAPTER-OWN-PROSE"));
    assert!(compiled.contains("SCENE-CHILD-PROSE"));
}

#[cfg(target_os = "linux")]
#[test]
fn a_split_pane_keeps_the_full_interactive_outline_and_independent_editor_view() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Split Workspace PTY");
    let mut app = WriterApp::create_project(&project, "Split Workspace").unwrap();
    let character = app.create_character("Mira Vale").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let second_scene = app.create_scene(chapter, "Later", 1).unwrap();
    app.link_character(scene, character, story_core::ParticipationRole::Major)
        .unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The harbour was quiet at dawn.")
        .unwrap();
    let (_, hash) = app.load_scene_text(second_scene).unwrap();
    app.save_scene_text(second_scene, Some(&hash), "Mira found the sealed letter.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY split-workspace workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("split-workspace-switch")
        .output()
        .expect("run the split workspace author workflow through the Linux PTY");
    let failure_context = if result.status.success() {
        String::new()
    } else {
        let persisted_scenes = WriterApp::open_project(&project)
            .and_then(|reopened| reopened.list_scenes(false))
            .map(|scenes| {
                scenes
                    .into_iter()
                    .map(|scene| scene.scene.title)
                    .collect::<Vec<_>>()
            })
            .map_or_else(
                |error| format!("unavailable: {error}"),
                |scenes| format!("{scenes:?}"),
            );
        format!("\npersisted Scene rows after failed interaction: {persisted_scenes:?}")
    };
    assert!(
        result.status.success(),
        "split workspace PTY workflow failed{failure_context}\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The harbour was quiet at dawn."
    );
    assert_eq!(
        reopened.load_scene_text(second_scene).unwrap().0,
        " The second pane retained its newly opened scene. Mira found the sealed letter."
    );
    let reopened_scenes = reopened.list_scenes(false).unwrap();
    let interlude_position = reopened_scenes
        .iter()
        .position(|row| row.scene.title == "Interlude")
        .expect("the scene inserted and moved through the primary pane persists");
    let later_position = reopened_scenes
        .iter()
        .position(|row| row.scene.id == second_scene)
        .expect("the independently selected Later scene persists");
    assert!(
        interlude_position < later_position,
        "the inserted sibling Scene should remain before Later after Move Item Earlier; list order: {:?}; placements: {:?}",
        reopened_scenes
            .iter()
            .map(|row| row.scene.title.as_str())
            .collect::<Vec<_>>(),
        reopened.list_scene_placement_summaries(false).unwrap()
    );
    assert!(
        !reopened.scene_is_included(scene).unwrap(),
        "Scene Cards reported excluding Arrival, but the persisted scene remained included; Arrival id: {:?}; scenes: {:?}; excluded ids: {:?}",
        scene,
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|row| (&row.scene.title, row.scene.id))
            .collect::<Vec<_>>(),
        reopened.list_excluded_scene_ids().unwrap()
    );
    let nodes = reopened.list_structural_nodes().unwrap();
    assert!(nodes.iter().any(|node| node.title == "Chapter One"));
    assert!(
        nodes
            .iter()
            .any(|node| node.title == "Pane Workflow Chapter")
    );
    assert_eq!(
        nodes.len(),
        2,
        "the new chapter created through the split Outline must persist"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_three_pane_author_journey_preserves_outline_editors_and_clipboard() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Three Pane Author Journey");
    let mut app = WriterApp::create_project(&project, "Three Pane Author Journey").unwrap();
    let first_chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let _destination_chapter = app.create_chapter(None, "Chapter Six", 1).unwrap();
    let first = app.create_scene(first_chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(first_chapter, "Scene Two", 1).unwrap();
    for (scene, prose) in [
        (first, "Original Scene One passage."),
        (second, "Original Scene Two passage."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("three-pane-author-journey")
        .env(
            "WIDE_PTY_SCENE_ONE_FILE",
            project.join("manuscript").join(format!("{first}.md")),
        )
        .env(
            "WIDE_PTY_SCENE_TWO_FILE",
            project.join("manuscript").join(format!("{second}.md")),
        )
        .output()
        .expect("run the three-pane author journey through the production Linux PTY");
    assert!(
        result.status.success(),
        "three-pane author journey failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened_result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("three-pane-reopen")
        .output()
        .expect("reopen the saved three-pane project through the production Linux PTY");
    assert!(
        reopened_result.status.success(),
        "three-pane reopen failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&reopened_result.stdout),
        String::from_utf8_lossy(&reopened_result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let first_after = reopened.get_scene(first).unwrap();
    let second_after = reopened.get_scene(second).unwrap();
    let chapter_six = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.title == "Chapter Six")
        .expect("destination chapter survives the author workflow");
    assert_eq!(first_after.chapter_id, Some(chapter_six.id));
    assert_eq!(second_after.chapter_id, Some(chapter_six.id));
    let destination_scenes = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .filter(|record| record.chapter_id == Some(chapter_six.id))
        .map(|record| record.scene.title)
        .collect::<Vec<_>>();
    assert_eq!(destination_scenes, ["Scene One", "Scene Two"]);
    assert!(
        reopened
            .load_scene_text(first)
            .unwrap()
            .0
            .contains("PANE-TWO-EDIT")
    );
    assert!(
        !reopened.load_scene_text(first).unwrap().0.contains('¤'),
        "undo issued in the other view must persist to the same manuscript document"
    );
    let second_text = reopened.load_scene_text(second).unwrap().0;
    assert!(second_text.contains("PANE-THREE-EDIT"));
    assert!(second_text.contains("PANE-TWO-EDIT"));
}

#[cfg(target_os = "linux")]
#[test]
fn scene_metadata_uses_the_focused_outline_scene_instead_of_the_first_editor_pane() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Metadata Outline Target");
    let mut app = WriterApp::create_project(&project, "Scene Metadata Outline Target").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    for (index, title, synopsis) in [
        (0, "Scene One", "Scene One synopsis"),
        (1, "Scene Two", "Scene Two synopsis"),
    ] {
        let scene = app.create_scene(chapter, title, index).unwrap();
        let mut metadata = app.get_scene(scene).unwrap().scene;
        metadata.synopsis = synopsis.into();
        app.update_scene_metadata(&metadata).unwrap();
        if title == "Scene One" {
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), "SCENE_ONE_PROSE remains here.")
                .unwrap();
        }
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("scene-metadata-outline-target")
        .output()
        .expect("exercise Scene Metadata target selection through the production terminal UI");
    assert!(
        result.status.success(),
        "Scene Metadata target PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    let first = scenes
        .iter()
        .find(|row| row.scene.title == "Scene One")
        .unwrap();
    let second = scenes
        .iter()
        .find(|row| row.scene.title == "Scene Two")
        .unwrap();
    assert_eq!(
        reopened.load_scene_text(first.scene.id).unwrap().0,
        "SCENE_ONE_PROSE remains here."
    );
    assert_eq!(second.scene.synopsis, "Scene Two synopsis");
}

#[cfg(target_os = "linux")]
#[test]
fn scene_metadata_reference_can_be_pinned_while_characters_workspace_is_active_through_production_pty()
 {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Metadata Pinning");
    let mut app = WriterApp::create_project(&project, "Scene Metadata Pinning").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    for (scene_id, synopsis) in [
        (first, "Scene One synopsis"),
        (second, "Scene Two synopsis"),
    ] {
        let mut metadata = app.get_scene(scene_id).unwrap().scene;
        metadata.synopsis = synopsis.into();
        app.update_scene_metadata(&metadata).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("scene-metadata-pin")
        .output()
        .expect("run the Scene Metadata pin workflow in a production Linux PTY");
    assert!(
        result.status.success(),
        "Scene Metadata pin workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_three_pane_character_and_scene_metadata_workspaces_are_editable_and_persist() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Three Pane Character Authoring");
    let mut app = WriterApp::create_project(&project, "Three Pane Character Authoring").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second_scene = app.create_scene(chapter, "Scene Two", 1).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The archive door stood open.")
        .unwrap();
    let mut first_metadata = app.get_scene(scene).unwrap().scene;
    first_metadata.synopsis = "First scene follows the archive door.".into();
    app.update_scene_metadata(&first_metadata).unwrap();
    let mut second_metadata = app.get_scene(second_scene).unwrap().scene;
    second_metadata.synopsis = "Second scene follows the arriving visitor.".into();
    app.update_scene_metadata(&second_metadata).unwrap();
    app.define_custom_field_for_owners(
        &story_core::CustomFieldDefinition {
            id: story_core::FieldId::new(),
            name: "company".into(),
            field_type: story_core::FieldType::Enum,
            required: false,
            default_value: None,
            enum_values: vec!["House Vale".into(), "House Orin".into()],
            reference_kind: None,
        },
        &[story_core::CustomFieldOwnerKind::Character],
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let home = root.path().join("isolated-home");
    let run_mode = |mode: &str| {
        Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(&home)
            .arg(mode)
            .output()
            .expect("run the three-pane author workflow through the production Linux PTY")
    };
    let result = run_mode("three-pane-character-metadata");
    assert!(
        result.status.success(),
        "three-pane character authoring failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let character = reopened
        .list_characters()
        .unwrap()
        .into_iter()
        .find(|character| character.name == "Neris Vale")
        .expect("character created in Pane 2 is persisted");
    assert_eq!(
        reopened.get_character(character.id).unwrap().goals,
        "Keep the archive safe"
    );
    assert_eq!(
        reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Character(character.id))
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.name == "company")
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Enum("House Orin".into())),
        "the character metadata value is stored through the shared typed metadata service"
    );
    assert!(
        reopened
            .scene_character_analytics(scene)
            .unwrap()
            .iter()
            .any(|(id, name, role)| {
                id == &character.id.to_string() && name == "Neris Vale" && role == "major"
            }),
        "the new character remains associated with the manuscript scene"
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The archive door stood open. PRE-SWITCH-CHECKPOINT- THREE-PANE-RETURN-POINT",
        "unsaved prose, the pane-local selection and its original manuscript buffer survive switching"
    );
    assert_eq!(
        reopened.get_scene(scene).unwrap().scene.synopsis,
        "First scene follows the archive door."
    );
    assert_eq!(
        reopened.get_scene(second_scene).unwrap().scene.synopsis,
        "Second scene follows the arriving visitor."
    );
    drop(reopened);

    let reopen_result = run_mode("three-pane-character-reopen");
    assert!(
        reopen_result.status.success(),
        "three-pane authoring session did not reopen\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&reopen_result.stdout),
        String::from_utf8_lossy(&reopen_result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_contextual_research_menu_creates_a_persistent_note() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Research Context Menu");
    let mut app = WriterApp::create_project(&project, "Research Context Menu").unwrap();
    let reference = root.path().join("Field Notes.txt");
    std::fs::write(&reference, "A reference file for the research workspace.\n").unwrap();
    let reference = story_reading::import_reference(&reference).unwrap();
    app.import_reading_document(&reference, "Field Notes.txt")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("research-context-menu")
        .output()
        .expect("run the Research contextual-menu author workflow in a Linux PTY");
    assert!(
        result.status.success(),
        "Research contextual-menu PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .list_research_items()
            .unwrap()
            .iter()
            .any(|item| item.title == "Harbour Notes"),
        "the note created through the contextual menu should persist after PTY exit"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_secondary_research_workspace_keeps_independent_editor_contexts() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Secondary Research Pane");
    let mut app = WriterApp::create_project(&project, "Secondary Research Pane").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    for (scene, prose) in [
        (first, "PRIMARY-PANE-ANCHOR."),
        (second, "SECONDARY-PANE-ANCHOR."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("split-research-context")
        .output()
        .expect("run the mixed editor/Research workspace journey in a production Linux PTY");
    assert!(
        result.status.success(),
        "mixed workspace pane PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "PRIMARY-PANE-ANCHOR."
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "SECONDARY-PANE-ANCHOR. SECONDARY-EDITOR-EDIT"
    );
    assert!(
        reopened
            .list_research_items()
            .unwrap()
            .iter()
            .any(|item| item.title == "Secondary Pane Research"),
        "the Research command from pane 2 should persist independently of both editor panes"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn switch_view_remains_in_the_named_view_menu_outside_the_editor_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Switch View From Cards PTY");
    let mut app = WriterApp::create_project(&project, "Switch View From Cards").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The harbour was quiet at dawn.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("switch-view-from-cards")
        .output()
        .expect("switch between full-screen views through the production Linux PTY");
    assert!(
        result.status.success(),
        "Switch View PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The harbour was quiet at dawn."
    );
    assert!(!reopened.scene_is_included(scene).unwrap());
}

#[cfg(target_os = "linux")]
#[test]
fn returning_from_search_restores_all_outline_items_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Search Outline PTY");
    let mut app = WriterApp::create_project(&project, "Search Outline PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scenes = (0..12)
        .map(|index| {
            let scene = app
                .create_scene(chapter, &format!("Scene {:02}", index + 1), index)
                .unwrap();
            let text = if index == 4 {
                "The needle appears in this scene."
            } else {
                "This scene contains ordinary manuscript prose."
            };
            let (_, hash) = app.load_scene_text(scene).unwrap();
            app.save_scene_text(scene, Some(&hash), text).unwrap();
            scene
        })
        .collect::<Vec<_>>();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("search-outline-restore")
        .output()
        .expect("run the search-to-outline Linux PTY workflow");
    assert!(
        result.status.success(),
        "search-to-outline PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 12);
    assert_eq!(
        reopened.load_scene_text(scenes[4]).unwrap().0,
        "The needle appears in this scene."
    );
    assert_eq!(
        scenes
            .iter()
            .map(|scene| reopened.get_scene(*scene).unwrap().scene.title)
            .collect::<Vec<_>>(),
        (1..=12)
            .map(|number| format!("Scene {number:02}"))
            .collect::<Vec<_>>()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn removed_scenes_empty_state_returns_to_cards_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Removed Scenes PTY");
    let mut app = WriterApp::create_project(&project, "Removed Scenes PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    app.move_scene(scene, chapter, 0).unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY Removed Scenes workflow: python3 is unavailable");
        return;
    }
    let home = root.path().join("home");
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("removed-scenes")
        .output()
        .expect("run the Removed Scenes Linux PTY workflow");
    assert!(
        result.status.success(),
        "Removed Scenes PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn removed_scenes_remain_pane_local_across_restart_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Removed Pane PTY");
    let mut app = WriterApp::create_project(&project, "Removed Pane PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let arrival = app.create_scene(chapter, "Arrival", 0).unwrap();
    let later = app.create_scene(chapter, "Later", 1).unwrap();
    let removed = app.create_scene(chapter, "Discarded letter", 2).unwrap();
    let excluded_removed = app.create_scene(chapter, "Lost map", 3).unwrap();
    app.set_scene_included(excluded_removed, false).unwrap();
    app.archive_scene(removed).unwrap();
    app.archive_scene(excluded_removed).unwrap();
    drop(app);

    let home = root.path().join("home");
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["removed-scenes-panes", "removed-scenes-panes-restored"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(&home)
            .arg(mode)
            .output()
            .expect("run the removed-scene pane production journey");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|record| record.scene.id)
            .collect::<Vec<_>>(),
        [arrival, later]
    );
    for scene in [removed, excluded_removed] {
        assert!(reopened.get_scene(scene).unwrap().scene.archived);
    }
    assert!(!reopened.scene_is_included(excluded_removed).unwrap());
}

#[cfg(target_os = "linux")]
#[test]
fn live_manuscript_counts_follow_menu_paste_save_and_restart_through_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Live counts");
    let mut app = WriterApp::create_project(&project, "Live counts").unwrap();
    let section = app.create_section("Draft section", 0).unwrap();
    let chapter = app
        .create_chapter(Some(section), "Draft chapter", 0)
        .unwrap();
    let source = app.create_scene(chapter, "Source Passage", 0).unwrap();
    let destination = app.create_scene(chapter, "Draft scene", 1).unwrap();
    let text = "Alpha beta.\n\nGamma delta.\n";
    let (_, hash) = app.load_scene_text(source).unwrap();
    app.save_scene_text(source, Some(&hash), text).unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["live-counts", "live-counts-restored"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("home"))
            .arg(mode)
            .output()
            .expect("run the live-count production journey");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let reopened = WriterApp::open_project(&project).unwrap();
    for scene in [source, destination] {
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, text);
        assert_eq!(reopened.get_scene(scene).unwrap().actual_words, 4);
    }
    assert_eq!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|record| record.scene.id)
            .collect::<Vec<_>>(),
        [source, destination]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_scope_and_scene_search_are_independent_through_a_real_pty_restart() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline scope PTY");
    let mut app = WriterApp::create_project(&project, "Outline scope PTY").unwrap();
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app
        .create_chapter(Some(section), "First chapter", 0)
        .unwrap();
    let opening = app.create_scene(chapter, "Arrival", 0).unwrap();
    let needle = app.create_scene(chapter, "Needle scene", 1).unwrap();
    let outside = app.create_chapter(None, "Outside", 1).unwrap();
    let outside_scene = app.create_scene(outside, "Outside scene", 0).unwrap();
    for (scene, text) in [
        (opening, "Opening prose."),
        (needle, "Needle drafting text.\n\n"),
        (outside_scene, "Outside drafting text."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["outline-scope-panes", "outline-scope-panes-restored"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("home"))
            .arg(mode)
            .output()
            .expect("run the independent Outline scope production journey");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .map(|record| record.scene.id)
            .collect::<Vec<_>>(),
        [opening, needle, outside_scene]
    );
    for (scene, text) in [
        (opening, "Opening prose."),
        (needle, "Needle drafting text.\n\n"),
        (outside_scene, "Outside drafting text."),
    ] {
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, text);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn removed_outline_filters_and_named_restore_actions_survive_a_real_pty_restart() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Removed Outline PTY");
    let mut app = WriterApp::create_project(&project, "Removed Outline PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let removed = app.create_chapter(None, "Discarded chapter", 1).unwrap();
    app.archive_structural_subtree(removed).unwrap();
    let preface = app
        .create_content_unit(
            story_core::ContentUnitKind::FrontMatter,
            "Discarded preface",
            None,
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(preface).unwrap();
    app.save_content_unit_text(preface, Some(&hash), "Retained preface prose.")
        .unwrap();
    app.archive_content_unit(preface).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["removed-outline-panes", "removed-outline-panes-restored"] {
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("home"))
            .arg(mode)
            .output()
            .expect("run the removed Outline production journey");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap()[0].scene.id, scene);
    assert_eq!(
        reopened.list_archived_structural_nodes().unwrap()[0].id,
        removed
    );
    assert!(reopened.get_content_unit(preface).unwrap().archived);
    assert_eq!(
        reopened.load_content_unit_text(preface).unwrap().0,
        "Retained preface prose."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn opening_a_project_locked_by_another_wide_process_shows_recovery_guidance_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Locked Project");
    drop(WriterApp::create_project(&project, "Locked Project").unwrap());
    let _held_writer = WriterApp::open_project(&project).unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("locked-project")
        .output()
        .expect("run the locked-project Linux PTY regression");
    assert!(
        result.status.success(),
        "locked-project PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn full_screen_terminal_creates_a_fiction_project_and_saves_a_scene_in_a_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::BookType;
    use story_document::CompileFormat;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let starting_project = home.join("Starting Project");
    WriterApp::create_project(&starting_project, "Starting Project").unwrap();
    let python = Command::new("python3").arg("--version").output();
    if python.is_err() {
        eprintln!("skipping Linux PTY workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&starting_project)
        .arg(&home)
        .arg("create-fiction")
        .output()
        .expect("run the Linux PTY project-creation workflow");
    assert!(
        result.status.success(),
        "PTY fiction workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let project_path = home.join("My Story Draft");
    let mut app = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(app.get_project().unwrap().book_type, BookType::Fiction);
    let scenes = app.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 1);
    assert_eq!(scenes[0].scene.title, "Opening");
    assert_eq!(
        app.load_scene_text(scenes[0].scene.id).unwrap().0,
        "First passage."
    );
    // The second production process must be able to acquire the exclusive
    // project writer lock; release the verification handle from this test
    // process before starting it.
    drop(app);

    let resumed = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project_path)
        .arg(&home)
        .arg("continue-fiction")
        .output()
        .expect("resume the saved fiction project through a second PTY session");
    assert!(
        resumed.status.success(),
        "PTY reopen/continue workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&resumed.stdout),
        String::from_utf8_lossy(&resumed.stderr)
    );
    app = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(
        app.load_scene_text(scenes[0].scene.id).unwrap().0,
        "First passage. Continued."
    );

    // The PTY created both the chapter and its scene through the author UI.
    // Verify that the persisted structure is used by the production compiler.
    assert!(
        app.list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.title == "Opening Chapter")
    );
    let compiled = app
        .compile_artifact(CompileFormat::Markdown, false)
        .unwrap();
    let manuscript = String::from_utf8(compiled.bytes).unwrap();
    assert!(manuscript.contains("Opening Chapter"));
    assert!(manuscript.contains("First passage."));
}

#[cfg(target_os = "linux")]
#[test]
fn full_screen_terminal_pastes_project_title_and_application_copy_emits_osc52() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::BookType;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let starting_project = home.join("Starting Project");
    drop(WriterApp::create_project(&starting_project, "Starting Project").unwrap());

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&starting_project)
        .arg(&home)
        .arg("create-fiction-paste")
        .output()
        .expect("paste a project title and exercise application clipboard output through the production Linux terminal");
    assert!(
        result.status.success(),
        "bracketed project-title paste or OSC 52 application-copy PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    // New Project first creates an isolated temporary project in WIDE's
    // managed staging directory. The Save As flow above explicitly promotes
    // it to the selected permanent parent (`home`), and removes the staged
    // copy after the promoted project has been verified.
    let project = home.join("Pasted Clipboard Novel");
    let app = WriterApp::open_project(&project).unwrap_or_else(|error| {
        panic!(
            "could not reopen the staged pasted-title project at {}: {error}; PTY output:\n{}\n{}",
            project.display(),
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        )
    });
    assert_eq!(app.get_project().unwrap().title, "Pasted Clipboard Novel");
    assert_eq!(app.get_project().unwrap().book_type, BookType::Fiction);
    let scenes = app.list_scenes(false).unwrap();
    assert_eq!(scenes.len(), 1);
    assert_eq!(scenes[0].scene.title, "Opening");
    assert_eq!(
        app.load_scene_text(scenes[0].scene.id).unwrap().0,
        "First passage."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn application_copy_wraps_osc52_for_tmux_terminal_passthrough() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let starting_project = home.join("Starting Project");
    let mut app = WriterApp::create_project(&starting_project, "Starting Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Clipboard Sample", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "clipboard sample")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&starting_project)
        .arg(&home)
        .arg("clipboard-tmux-only")
        .env("TMUX", "test,123,0")
        .output()
        .expect("exercise terminal clipboard copy through a tmux-enabled production PTY");
    assert!(
        result.status.success(),
        "tmux OSC 52 passthrough PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn full_screen_terminal_creates_and_writes_a_nonfiction_chapter_without_scenes() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::BookType;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let starting_project = home.join("Starting Project");
    WriterApp::create_project(&starting_project, "Starting Project").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&starting_project)
        .arg(&home)
        .arg("create-nonfiction")
        .output()
        .expect("run the Linux PTY non-fiction lifecycle");
    assert!(
        result.status.success(),
        "PTY non-fiction workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let project_path = home.join("My Book");
    let app = WriterApp::open_project(&project_path).unwrap();
    assert_eq!(app.get_project().unwrap().book_type, BookType::Nonfiction);
    assert!(app.list_scenes(false).unwrap().is_empty());
    let chapters = app.list_structural_nodes().unwrap();
    assert!(chapters.iter().any(|node| node.title == "Opening Chapter"));
    assert!(chapters.iter().all(|node| node.kind != "scene"));
    let chapter_id = chapters
        .iter()
        .find(|node| node.title == "Opening Chapter")
        .unwrap()
        .id;
    let content = app.list_content_units(false).unwrap();
    let chapter_text = content
        .iter()
        .find(|unit| {
            unit.kind == story_core::ContentUnitKind::ChapterBody
                && unit.parent_id == Some(chapter_id)
        })
        .map(|unit| app.load_content_unit_text(unit.id).unwrap().0)
        .unwrap();
    assert!(chapter_text.contains("A chapter written without compulsory scenes."));
}

#[cfg(target_os = "linux")]
#[test]
fn publish_menu_creates_and_runs_compile_configuration_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Publish Project");
    let mut app = WriterApp::create_project(&project, "Publish Project").unwrap();
    let project_id = app.get_project().unwrap().id;
    let section = app.create_section("Part One", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let source = "Book: <$project-title>\nSubtitle: <$sub-title>\nYear: <$publication-year>\nAuthor: <$authorname>\nCover artist: <$cover-artist>\nGenre: <$genre>\nThe configuration includes this scene.";
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    drop(app);
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY compile configuration workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("compile-configuration")
        .output()
        .expect("run the Linux PTY compile configuration workflow");
    assert!(
        result.status.success(),
        "PTY compile configuration workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let output = project.join("exports/compile/markdown/manuscript.md");
    let compiled = std::fs::read_to_string(output).unwrap();
    assert!(compiled.contains("Alfred Artist"), "{compiled:?}");
    assert!(compiled.contains("Book: The Finished Book"), "{compiled:?}");
    assert!(
        compiled.contains("Subtitle: The Long Journey"),
        "{compiled:?}"
    );
    assert!(compiled.contains("Year: 2026"), "{compiled:?}");
    assert!(compiled.contains("Author: A\\. Author"), "{compiled:?}");
    assert!(compiled.contains("Genre: Thriller"), "{compiled:?}");
    assert!(
        !compiled.contains("<$cover-artist>"),
        "custom Book metadata token must be resolved at compile time: {compiled:?}"
    );
    assert!(
        !compiled.contains("<$project-title>")
            && !compiled.contains("<$authorname>")
            && !compiled.contains("<$genre>")
            && !compiled.contains("<$sub-title>")
            && !compiled.contains("<$publication-year>"),
        "built-in publication metadata tokens must resolve at compile time: {compiled:?}"
    );
    assert!(
        compiled.contains("# Contents"),
        "contents page missing: {compiled:?}"
    );
    assert!(
        compiled.contains("[Part One]"),
        "suppressed Section heading should remain in the TOC: {compiled:?}"
    );
    assert!(
        compiled.contains("## Opening"),
        "Chapter heading should remain visible: {compiled:?}"
    );
    assert!(
        compiled.contains("### Arrival"),
        "per-item override should show a Scene heading despite the profile setting: {compiled:?}"
    );
    assert!(
        !compiled.contains("[Arrival]"),
        "the independently omitted Scene should not have a TOC entry: {compiled:?}"
    );
    assert!(
        !compiled.lines().any(|line| line == "# Part One"),
        "Section heading should be suppressed: {compiled:?}"
    );
    let reopened = WriterApp::open_project(project).unwrap();
    let reopened_project = reopened.get_project().unwrap();
    assert_eq!(reopened_project.title, "The Finished Book");
    assert_eq!(reopened_project.author, "A. Author");
    assert_eq!(reopened_project.genre, "Thriller");
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, source);
    assert_eq!(
        reopened
            .custom_field_values_for_owner(story_core::CustomFieldOwner::Book(project_id))
            .unwrap()
            .into_iter()
            .find(|(field, _)| field.name == "cover-artist")
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Text("Alfred Artist".into())),
        "Book metadata edited in the terminal UI must survive compile and reopen"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn publish_menu_compiles_a_docx_and_reports_success_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Publish Project");
    let mut app = WriterApp::create_project(&project, "Publish Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The manuscript reaches the reader.")
        .unwrap();
    // Compile / Export must start with the Book's configured format; set
    // DOCX explicitly rather than relying on an obsolete implicit default.
    app.set_project_setting("quick_compile_format", "docx")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY compile workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("compile-docx")
        .output()
        .expect("run the Linux PTY DOCX compile workflow");
    assert!(
        result.status.success(),
        "PTY DOCX compile workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let output = project.join("Publish Project.docx");
    assert!(output.is_file());
    assert!(std::fs::metadata(&output).unwrap().len() > 0);
    let mut archive = zip::ZipArchive::new(std::fs::File::open(output).unwrap()).unwrap();
    let mut document = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("word/document.xml").unwrap(),
        &mut document,
    )
    .unwrap();
    assert!(document.contains("The manuscript reaches the reader."));
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_opens_print_from_the_file_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Print Menu Project");
    let app = WriterApp::create_project(&project, "Print Menu Project").unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY Print menu workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("print-menu")
        .output()
        .expect("run the Linux PTY File > Print workflow");
    assert!(
        result.status.success(),
        "PTY File > Print workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_print_menu_creates_a_pdf_using_the_shared_compiler() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Print Menu PDF Project");
    let mut app = WriterApp::create_project(&project, "Print Menu PDF Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The printed manuscript remains intact.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err()
        || Command::new("pandoc").arg("--version").output().is_err()
        || Command::new("lualatex").arg("--version").output().is_err()
    {
        eprintln!(
            "skipping Linux PTY print-to-PDF workflow: required local compiler is unavailable"
        );
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("print-menu-pdf")
        .output()
        .expect("run the Linux PTY File > Print PDF workflow");
    assert!(
        result.status.success(),
        "PTY File > Print PDF workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let output = project.join("Print Menu PDF Project.pdf");
    let bytes = std::fs::read(output).expect("File > Print generated the requested PDF");
    assert!(bytes.starts_with(b"%PDF-"), "output is not a PDF document");
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_print_menu_sends_scoped_pdf_to_the_system_printer() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Print To Printer Project");
    let mut app = WriterApp::create_project(&project, "Print To Printer Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The system printer receives a PDF.")
        .unwrap();
    drop(app);

    for program in ["python3", "pandoc", "lualatex"] {
        if Command::new(program).arg("--version").output().is_err() {
            eprintln!("skipping Linux PTY system-print workflow: {program} is unavailable");
            return;
        }
    }
    let fake_bin = root.path().join("fake-bin");
    std::fs::create_dir(&fake_bin).unwrap();
    std::fs::write(
        fake_bin.join("pandoc"),
        "#!/bin/sh\nout=\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"--output\" ]; then shift; out=$1; fi\n  shift\ndone\ncat >/dev/null\nprintf '\\\\documentclass{article}\\n' > \"$out\"\n",
    )
    .unwrap();
    std::fs::write(
        fake_bin.join("lualatex"),
        "#!/bin/sh\nout=\nfor arg in \"$@\"; do case \"$arg\" in --output-directory=*) out=${arg#*=};; esac; done\nprintf '%%PDF-1.4\\n%%synthetic printer test\\n' > \"$out/compiled.pdf\"\nprintf 'Output written on compiled.pdf\\n' > \"$out/compiled.log\"\n",
    )
    .unwrap();
    std::fs::write(
        fake_bin.join("pdftotext"),
        "#!/bin/sh\ncat >/dev/null\nprintf 'The system printer receives a PDF.\\n'\n",
    )
    .unwrap();
    let fake_lp = fake_bin.join("lp");
    std::fs::write(
        &fake_lp,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$WIDE_TEST_PRINT_ARGS\"\ncat > \"$WIDE_TEST_PRINT_CAPTURE\"\nprintf 'request id is fake-42\\n'\n",
    )
    .unwrap();
    for executable in [
        fake_bin.join("pandoc"),
        fake_bin.join("lualatex"),
        fake_bin.join("pdftotext"),
        fake_lp,
    ] {
        let mut permissions = std::fs::metadata(&executable).unwrap().permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(executable, permissions).unwrap();
    }

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let old_path = std::env::var_os("PATH").unwrap_or_default();
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("print-menu-system")
        .env(
            "PATH",
            format!("{}:{}", fake_bin.display(), old_path.to_string_lossy()),
        )
        .env("WIDE_TEST_PRINT_CAPTURE", root.path().join("submitted.pdf"))
        .env("WIDE_TEST_PRINT_ARGS", root.path().join("printer-args.txt"))
        .output()
        .expect("run the production File → Print → system printer workflow");
    assert!(
        result.status.success(),
        "PTY system-print workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let submitted = std::fs::read(root.path().join("submitted.pdf"))
        .expect("the fake print service receives the PDF bytes");
    assert!(submitted.starts_with(b"%PDF-"));
    let arguments = std::fs::read_to_string(root.path().join("printer-args.txt")).unwrap();
    assert_eq!(
        arguments.lines().collect::<Vec<_>>(),
        ["-t", "Print To Printer Project", "-"]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_file_print_exposes_captured_document_scope() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scoped Print Project");
    let mut app = WriterApp::create_project(&project, "Scoped Print Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    app.create_scene(chapter, "Scene Two", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Alpha selection passage.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY Print scope workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("print-menu-scope")
        .output()
        .expect("run the Linux PTY Print scope workflow");
    assert!(
        result.status.success(),
        "PTY Print scope workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn publish_menu_exposes_typst_print_pdf_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Typst Print Project");
    let mut app = WriterApp::create_project(&project, "Typst Print Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Print format selection test.")
        .unwrap();
    app.set_project_setting("quick_compile_format", "pdf")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY Typst selection workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("compile-typst-select")
        .output()
        .expect("run the Linux PTY Typst print format selection workflow");
    assert!(
        result.status.success(),
        "PTY Typst print format selection failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn quick_compile_uses_book_format_and_never_overwrites_an_unrecognized_file() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{
        CustomFieldDefinition, CustomFieldOwner, CustomFieldOwnerKind, FieldId, FieldType,
        FieldValue,
    };

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Quick Compile Book");
    let mut app = WriterApp::create_project(&project, "Quick Compile Book").unwrap();
    let book = app.get_project().unwrap().id;
    let cover_artist = FieldId::new();
    app.define_custom_field_for_owners(
        &CustomFieldDefinition {
            id: cover_artist,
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
        cover_artist,
        &FieldValue::Text("Alfred Artist".into()),
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    let source = "Quick compile keeps this manuscript. Cover art: <$cover-artist>";
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let run = |mode: &str| {
        Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("run production Quick Compile journey")
    };
    let first = run("quick-compile");
    assert!(
        first.status.success(),
        "Quick Compile PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&first.stdout),
        String::from_utf8_lossy(&first.stderr)
    );

    let output = project.join("Quick Compile Book.docx");
    assert!(output.is_file());
    let mut archive = zip::ZipArchive::new(std::fs::File::open(&output).unwrap()).unwrap();
    let mut document = String::new();
    std::io::Read::read_to_string(
        &mut archive.by_name("word/document.xml").unwrap(),
        &mut document,
    )
    .unwrap();
    assert!(document.contains("Quick compile keeps this manuscript."));
    assert!(document.contains("Alfred Artist"), "{document}");
    assert!(!document.contains("<$cover-artist>"), "{document}");

    std::fs::write(&output, b"unrelated external file").unwrap();
    let second = run("quick-compile-conflict");
    assert!(
        second.status.success(),
        "Quick Compile overwrite guard PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&second.stdout),
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(std::fs::read(&output).unwrap(), b"unrelated external file");
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened
            .get_project_setting("quick_compile_format")
            .unwrap()
            .as_deref(),
        Some("docx")
    );
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, source);
    assert!(
        reopened
            .custom_field_values_for_owner(CustomFieldOwner::Book(book))
            .unwrap()
            .iter()
            .any(|(definition, value)| definition.id == cover_artist
                && value == &Some(FieldValue::Text("Alfred Artist".into())))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn compile_diagnostic_navigation_keeps_its_cursor_across_editor_focus_changes_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Compile Diagnostic Navigation");
    let mut app = WriterApp::create_project(&project, "Compile Diagnostic Navigation").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    for (scene, prose) in [
        (first, "TODO: First fix remains visible."),
        (second, "[INSERT second clue] Second clue remains visible."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), prose).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("compile-diagnostic-navigation")
        .output()
        .expect("navigate Compile diagnostics through the production Linux PTY");
    assert!(
        result.status.success(),
        "Compile diagnostic PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "TODO: First fix remains visible."
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "[INSERT second clue] Second clue remains visible."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn insert_date_time_and_file_work_through_the_real_insert_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    std::fs::create_dir_all(&home).unwrap();
    let source = home.join("imported.txt");
    let source_text = "Inserted file text remains read-only.";
    std::fs::write(&source, source_text).unwrap();
    let original_source = std::fs::read(&source).unwrap();
    let project = root.path().join("Writing Project");
    let mut app = WriterApp::create_project(&project, "Writing Project").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "Opening paragraph.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\ntime_zone = \"utc\"\n",
    )
    .unwrap();

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY insertion workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&home)
        .arg("insert-edit-actions")
        .output()
        .expect("run the Linux PTY edit insertion workflow");
    assert!(
        result.status.success(),
        "PTY insertion workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let text = reopened.load_scene_text(scene).unwrap().0;
    assert!(
        text.contains("UTC"),
        "date/time not saved in scene: {text:?}"
    );
    assert!(
        text.contains(source_text),
        "file text not saved in scene: {text:?}"
    );
    assert_eq!(std::fs::read(source).unwrap(), original_source);
}

#[cfg(target_os = "linux")]
#[test]
fn special_character_picker_inserts_and_saves_a_unicode_codepoint_through_the_real_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Special Character Project");
    let mut app = WriterApp::create_project(&project, "Special Character Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The opening paragraph.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY special-character workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("special-character")
        .output()
        .expect("run the Linux PTY special-character workflow");
    assert!(
        result.status.success(),
        "PTY special-character workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "—The opening paragraph."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn named_window_layouts_save_and_load_through_the_real_view_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Layout Project");
    let mut app = WriterApp::create_project(&project, "Layout Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The saved view remains intact.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY named-layout workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("named-layouts")
        .output()
        .expect("run the Linux PTY named-layout workflow");
    assert!(
        result.status.success(),
        "PTY named-layout workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let layout_path = project.join(".writers-ide/window-layouts.json");
    let layouts: serde_json::Value =
        serde_json::from_slice(&std::fs::read(layout_path).unwrap()).unwrap();
    assert_eq!(layouts["layouts"][0]["name"], "UAT Layout");
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The saved view remains intact."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn split_panes_keep_independent_scroll_positions_through_the_real_view_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Split Navigation Project");
    let mut app = WriterApp::create_project(&project, "Split Navigation Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Harbour", 0).unwrap();
    let text = (0..64)
        .map(|line| format!("PANE-LINE-{line:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), &text).unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY split-navigation workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("split-navigation")
        .output()
        .expect("run the Linux PTY split-pane navigation workflow");
    assert!(
        result.status.success(),
        "PTY split-pane navigation workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, text);
}

#[cfg(target_os = "linux")]
#[test]
fn closing_a_dirty_pane_keeps_its_document_buffer_available_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Close Dirty Pane");
    let mut app = WriterApp::create_project(&project, "Close Dirty Pane").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    for (scene, text) in [
        (first, "FIRST-PROSE-ANCHOR"),
        (second, "SECOND-PROSE-ANCHOR"),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("pane-close-unsaved")
        .output()
        .expect("run the dirty-pane close workflow through the production PTY");
    assert!(
        result.status.success(),
        "dirty-pane close PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "SECOND-PROSE-ANCHOR CLOSE-PANE-UNSAVED"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn writing_challenge_uses_a_separate_buffer_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Challenge Buffer");
    let mut app = WriterApp::create_project(&project, "Challenge Buffer").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let original = "FIRST-PROSE-ANCHOR";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), original).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("challenge-buffer")
        .output()
        .expect("run the challenge-buffer workflow through the production PTY");
    assert!(
        result.status.success(),
        "challenge-buffer PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, original);
    let challenges = reopened.list_writing_challenges().unwrap();
    assert_eq!(challenges.len(), 1);
    let draft_path = project
        .join(".writers-ide/recovery")
        .join(format!("challenge-{}.json", challenges[0].id));
    let draft: serde_json::Value = serde_json::from_slice(&std::fs::read(draft_path).unwrap())
        .expect("the challenge draft remains a valid recovery record");
    assert_eq!(draft["text"], "CHALLENGE-DRAFT-ONLY");
}

#[cfg(target_os = "linux")]
#[test]
fn write_or_die_setup_is_discoverable_and_starts_from_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Write or Die Setup");
    let mut app = WriterApp::create_project(&project, "Write or Die Setup").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("challenge-setup")
        .output()
        .expect("exercise Write or Die setup through the production PTY");
    assert!(
        result.status.success(),
        "Write or Die setup PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    assert_eq!(reopened.list_writing_challenges().unwrap().len(), 1);
}

#[cfg(target_os = "linux")]
#[test]
fn write_or_die_successful_target_is_recorded_and_draft_remains_recoverable() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Write or Die Success");
    let mut app = WriterApp::create_project(&project, "Write or Die Success").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("challenge-success")
        .output()
        .expect("exercise successful Write or Die completion through the production PTY");
    assert!(
        result.status.success(),
        "successful challenge PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    let challenges = reopened.list_writing_challenges().unwrap();
    assert_eq!(challenges.len(), 1);
    let challenge = &challenges[0];
    assert_eq!(challenge.outcome, "success");
    assert_eq!(challenge.words_written, Some(2));
    assert_eq!(challenge.target_words, 2);
    assert_eq!(challenge.words_deleted, 0);
    assert_eq!(challenge.pauses_consumed, 0);
    let draft_path = project
        .join(".writers-ide/recovery")
        .join(format!("challenge-{}.json", challenge.id));
    let draft: serde_json::Value = serde_json::from_slice(&std::fs::read(draft_path).unwrap())
        .expect("the successful isolated draft remains reviewable");
    assert_eq!(draft["text"], "one two ");
}

#[cfg(target_os = "linux")]
#[test]
fn write_or_die_real_timeout_restores_manuscript_and_preserves_isolated_draft() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Write or Die Timeout");
    let mut app = WriterApp::create_project(&project, "Write or Die Timeout").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("challenge-timeout")
        .output()
        .expect("exercise one-minute Write or Die timeout in production PTY");
    assert!(
        result.status.success(),
        "challenge timeout PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    let challenges = reopened.list_writing_challenges().unwrap();
    assert_eq!(challenges.len(), 1);
    let challenge = &challenges[0];
    assert_eq!(challenge.outcome, "timeout");
    assert_eq!(challenge.status, "completed");
    assert_eq!(challenge.target_words, 100);
    assert_eq!(challenge.deadline_at - challenge.started_at, 60);
    let draft_path = project
        .join(".writers-ide/recovery")
        .join(format!("challenge-{}.json", challenge.id));
    let draft: serde_json::Value = serde_json::from_slice(&std::fs::read(draft_path).unwrap())
        .expect("the timed-out isolated draft remains reviewable");
    assert_eq!(draft["text"], "timeout draft remains isolated");
}

#[cfg(target_os = "linux")]
#[test]
fn write_or_die_early_exit_save_and_discard_are_explicit_and_isolated() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let run_choice = |name: &str, mode: &str| {
        let project = root.path().join(name);
        let mut app = WriterApp::create_project(&project, name).unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
            .unwrap();
        drop(app);

        let result = Command::new("python3")
            .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join(format!("home-{name}")))
            .arg(mode)
            .output()
            .expect("exercise the production challenge early-exit dialogue");
        assert!(
            result.status.success(),
            "challenge {mode} PTY failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        (project, scene)
    };

    let (saved_project, saved_scene) = run_choice("Challenge Save", "challenge-quit-save");
    let saved = WriterApp::open_project(&saved_project).unwrap();
    assert_eq!(
        saved.load_scene_text(saved_scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    let saved_records = saved.list_writing_challenges().unwrap();
    assert_eq!(saved_records.len(), 1);
    assert_eq!(saved_records[0].outcome, "quit");
    let saved_draft = saved_project
        .join(".writers-ide/recovery")
        .join(format!("challenge-{}.json", saved_records[0].id));
    let saved_draft: serde_json::Value =
        serde_json::from_slice(&std::fs::read(saved_draft).unwrap()).unwrap();
    assert_eq!(saved_draft["text"], "QUIT-DRAFT-ONLY");

    let (discarded_project, discarded_scene) =
        run_choice("Challenge Discard", "challenge-quit-discard");
    let discarded = WriterApp::open_project(&discarded_project).unwrap();
    assert_eq!(
        discarded.load_scene_text(discarded_scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    assert!(discarded.list_writing_challenges().unwrap().is_empty());
    assert_eq!(
        std::fs::read_dir(discarded_project.join(".writers-ide/recovery"))
            .unwrap()
            .count(),
        0,
        "explicit discard removes only the isolated challenge recovery draft"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn writing_activity_hall_of_shame_is_visible_from_the_analysis_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Challenge Hall of Shame");
    let mut app = WriterApp::create_project(&project, "Challenge Hall of Shame").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
        .unwrap();
    let id = app.start_writing_challenge(100, 60, "kamikaze").unwrap();
    app.finish_writing_challenge_with_activity(&id, 4, 2, 1, "timeout", Some(scene))
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("analysis-challenge-hall")
        .output()
        .expect("open Hall of Shame from the production Analysis menu");
    assert!(
        result.status.success(),
        "challenge Hall of Shame PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    let challenge = reopened.list_writing_challenges().unwrap();
    assert_eq!(challenge.len(), 1);
    assert_eq!(challenge[0].outcome, "timeout");
    assert_eq!(challenge[0].words_deleted, 2);
}

#[cfg(target_os = "linux")]
#[test]
fn recovered_challenge_append_conflict_preserves_external_prose_and_draft() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Challenge Append Conflict");
    let mut app = WriterApp::create_project(&project, "Challenge Append Conflict").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
        .unwrap();
    let challenge_id = app.start_writing_challenge(100, 600, "pressure").unwrap();
    app.finish_writing_challenge_with_activity(&challenge_id, 3, 0, 0, "quit", Some(scene))
        .unwrap();
    let started_at = app
        .list_writing_challenges()
        .unwrap()
        .into_iter()
        .find(|record| record.id == challenge_id)
        .unwrap()
        .started_at;
    let recovery = project.join(".writers-ide/recovery");
    std::fs::create_dir_all(&recovery).unwrap();
    let draft = serde_json::json!({
        "version": 1,
        "challenge_id": challenge_id,
        "text": "RECOVERABLE DRAFT TEXT",
        "target_words": 100,
        "mode": "pressure",
        "duration_seconds": 600,
        "words_deleted": 0,
        "pauses_consumed": 0,
        "destination_scene": scene.to_string(),
        "started_at": started_at,
        "updated_at": started_at,
    });
    std::fs::write(
        recovery.join(format!("challenge-{challenge_id}.json")),
        serde_json::to_vec_pretty(&draft).unwrap(),
    )
    .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("challenge-append-conflict")
        .output()
        .expect("exercise recovered-draft append after external manuscript modification");
    assert!(
        result.status.success(),
        "challenge append-conflict PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.read_external_scene_text(scene).unwrap().0,
        "EXTERNAL AUTHOR UPDATE"
    );
    assert!(
        reopened.load_scene_text(scene).is_err(),
        "the external revision remains a conflict rather than being silently adopted or overwritten"
    );
    let challenges = reopened.list_writing_challenges().unwrap();
    assert_eq!(challenges.len(), 1);
    let challenge = &challenges[0];
    assert_eq!(challenge.outcome, "quit");
    let draft_path = project
        .join(".writers-ide/recovery")
        .join(format!("challenge-{}.json", challenge.id));
    let draft: serde_json::Value = serde_json::from_slice(&std::fs::read(draft_path).unwrap())
        .expect("recovered draft remains available after the failed append");
    assert_eq!(draft["text"], "RECOVERABLE DRAFT TEXT");
}

#[cfg(target_os = "linux")]
#[test]
fn write_or_die_kamikaze_applies_repeated_real_inactivity_penalties_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Write or Die Kamikaze");
    let isolated_home = root.path().join("isolated-home");
    let render_trace = isolated_home.join("render-latency.json");
    let mut app = WriterApp::create_project(&project, "Write or Die Kamikaze").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
        .unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(&isolated_home)
        .arg("challenge-kamikaze")
        .env("WIDE_RENDER_TRACE", &render_trace)
        // Cargo sets NO_COLOR for its captured output. This journey checks
        // the production warning gradient, so the child must inherit the
        // PTY's normal colour capability.
        .env_remove("NO_COLOR")
        .output()
        .expect("exercise repeated Kamikaze inactivity through the production PTY");
    assert!(
        result.status.success(),
        "Kamikaze PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let trace: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&render_trace).expect("Kamikaze PTY writes its opt-in render trace"),
    )
    .expect("Kamikaze render trace is valid JSON");
    let checkpoint_durations = trace["persistence"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|sample| sample["operation"] == "challenge_draft_checkpoint")
        .filter_map(|sample| sample["duration_us"].as_u64())
        .collect::<Vec<_>>();
    assert!(
        !checkpoint_durations.is_empty(),
        "Kamikaze input writes bounded draft checkpoints; trace: {trace}"
    );
    eprintln!(
        "Kamikaze PTY challenge draft checkpoint durations: count={}, max={}ms",
        checkpoint_durations.len(),
        checkpoint_durations
            .iter()
            .copied()
            .max()
            .unwrap_or_default()
            / 1_000
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "FIRST-PROSE-ANCHOR"
    );
    let challenges = reopened.list_writing_challenges().unwrap();
    assert_eq!(
        challenges.len(),
        2,
        "both consecutive challenges are recorded"
    );
    let mut outcomes = challenges
        .iter()
        .map(|challenge| {
            assert_eq!(challenge.mode, "kamikaze");
            assert_eq!(challenge.pauses_consumed, 1);
            assert_eq!(challenge.outcome, "quit");
            challenge.words_deleted
        })
        .collect::<Vec<_>>();
    outcomes.sort_unstable();
    assert_eq!(
        outcomes,
        [1, 3],
        "the second challenge runs fresh penalties"
    );
}

#[cfg(unix)]
#[test]
fn production_pty_flushes_dirty_manuscript_on_sighup_and_sigterm() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    for (signal_name, mode) in [("SIGHUP", "signal-hangup"), ("SIGTERM", "signal-terminate")] {
        let project = root.path().join(format!("{signal_name} Recovery Project"));
        let trace = root.path().join(format!("{signal_name}-trace.json"));
        let title = format!("{signal_name} Recovery");
        let mut app = WriterApp::create_project(&project, &title).unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), "FIRST-PROSE-ANCHOR")
            .unwrap();
        drop(app);

        let result = Command::new("python3")
            .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join(format!("isolated-home-{signal_name}")))
            .arg(mode)
            .env("WIDE_RENDER_TRACE", &trace)
            .output()
            .expect("run the production terminal and send it a shutdown signal");
        assert!(
            result.status.success(),
            "{signal_name} PTY failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );

        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(
            reopened.load_scene_text(scene).unwrap().0,
            " AFTER-HANGUP-CHECKPOINTFIRST-PROSE-ANCHOR",
            "dirty prose must be durable when the process receives {signal_name}"
        );
        let trace: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&trace).unwrap()).unwrap();
        let signal_checkpoint = trace["persistence"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|sample| sample["operation"] == "signal_shutdown_checkpoint")
            .expect("the shutdown signal path must record its persistence checkpoint");
        assert_eq!(signal_checkpoint["failures"], serde_json::json!([]));
    }
}

#[cfg(unix)]
#[test]
fn production_pty_sustained_typing_autosaves_and_reopens_exact_manuscript_text() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Sustained Typing Project");
    let trace_path = root.path().join("sustained-typing-trace.json");
    let mut app = WriterApp::create_project(&project, "Sustained Typing").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
    drop(app);

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("sustained-typing")
        .env("WIDE_RENDER_TRACE", &trace_path)
        .output()
        .expect("type continuously through the production terminal PTY");
    let trace_diagnostic = std::fs::read(&trace_path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .map(|trace| {
            let samples = trace["samples"].as_array().cloned().unwrap_or_default();
            let last_inputs = samples
                .iter()
                .rev()
                .take(12)
                .map(|sample| {
                    serde_json::json!({
                        "input": sample["input"],
                        "input_to_render_us": sample["input_to_render_us"],
                        "handler_us": sample["handler_us"],
                        "draw_us": sample["draw_us"],
                    })
                })
                .collect::<Vec<_>>();
            format!(
                "{} samples; last inputs: {}; persistence: {}",
                samples.len(),
                serde_json::to_string(&last_inputs).unwrap_or_default(),
                serde_json::to_string(&trace["persistence"]).unwrap_or_default(),
            )
        })
        .unwrap_or_else(|| "render trace unavailable".into());
    let manuscript_diagnostic =
        std::fs::read_to_string(project.join("manuscript").join(format!("{scene}.md")))
            .unwrap_or_else(|error| format!("manuscript file unavailable: {error}"));
    assert!(
        result.status.success(),
        "sustained typing PTY failed\nstdout:\n{}\nstderr:\n{}\ntrace:\n{}\nmanaged manuscript:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr),
        trace_diagnostic,
        manuscript_diagnostic
    );

    let expected = (1..=7)
        .map(|index| {
            format!("Draft paragraph {index:02}: café — the tide turns beneath the harbour lights.")
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        expected,
        "continuous typing and shutdown checkpoint preserve the entire manuscript"
    );

    let trace: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&trace_path).unwrap()).unwrap();
    let samples = trace["samples"].as_array().into_iter().flatten();
    let mut render_latencies = trace["samples"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|sample| sample["input_to_render_us"].as_u64())
        .collect::<Vec<_>>();
    let mut handler_latencies = samples
        .clone()
        .filter_map(|sample| sample["handler_us"].as_u64())
        .collect::<Vec<_>>();
    let mut draw_latencies = samples
        .clone()
        .filter_map(|sample| sample["draw_us"].as_u64())
        .collect::<Vec<_>>();
    assert!(
        render_latencies.len() >= 500,
        "trace should include hundreds of production input-to-render samples"
    );
    render_latencies.sort_unstable();
    let p95 = render_latencies[(render_latencies.len() * 95 / 100).min(render_latencies.len() - 1)];
    let max = render_latencies.last().copied().unwrap_or_default();
    handler_latencies.sort_unstable();
    draw_latencies.sort_unstable();
    let p95_at =
        |values: &[u64]| values[(values.len() * 95 / 100).min(values.len().saturating_sub(1))];
    let autosave_durations = trace["persistence"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|sample| sample["operation"] == "autosave")
        .filter_map(|sample| sample["duration_us"].as_u64())
        .collect::<Vec<_>>();
    let autosaves = autosave_durations.len();
    let autosave_max = autosave_durations.iter().copied().max().unwrap_or_default();
    let autosave_sessions = trace["persistence"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|sample| sample["operation"] == "autosave_session")
        .filter_map(|sample| sample["duration_us"].as_u64())
        .collect::<Vec<_>>();
    let autosave_session_max = autosave_sessions.iter().copied().max().unwrap_or_default();
    assert!(
        autosaves >= 1,
        "the sustained production typing interval must cross the bounded autosave deadline; trace: {trace}"
    );
    eprintln!(
        "sustained production typing: 7 paragraphs, {} characters, {} input/render samples, end-to-end p95={}ms/max={}ms, handler p95={}ms, draw p95={}ms, autosave max={}ms ({} saves), session-save max={}ms ({} saves)",
        expected.chars().count(),
        render_latencies.len(),
        p95 / 1_000,
        max / 1_000,
        p95_at(&handler_latencies) / 1_000,
        p95_at(&draw_latencies) / 1_000,
        autosave_max / 1_000,
        autosaves,
        autosave_session_max / 1_000,
        autosave_sessions.len()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn recovered_write_or_die_draft_can_be_saved_from_the_visible_tools_dialogue() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Challenge Draft Recovery");
    let mut app = WriterApp::create_project(&project, "Challenge Draft Recovery").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let _anchor = app.create_scene(chapter, "Anchor Scene", 0).unwrap();
    drop(app);
    let challenge_id = uuid::Uuid::new_v4().to_string();
    let recovery = project.join(".writers-ide/recovery");
    std::fs::create_dir_all(&recovery).unwrap();
    let draft = serde_json::json!({
        "version": 1,
        "challenge_id": challenge_id,
        "text": "recovered fixture words",
        "target_words": 100,
        "mode": "kamikaze",
        "duration_seconds": 600,
        "words_deleted": 2,
        "pauses_consumed": 1,
        "destination_scene": null,
        "started_at": time::OffsetDateTime::now_utc().unix_timestamp(),
        "updated_at": time::OffsetDateTime::now_utc().unix_timestamp()
    });
    std::fs::write(
        recovery.join(format!("challenge-{challenge_id}.json")),
        serde_json::to_vec_pretty(&draft).unwrap(),
    )
    .unwrap();

    let result = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("challenge-recovery")
        .output()
        .expect("review and save the challenge recovery through the production PTY");
    assert!(
        result.status.success(),
        "challenge recovery PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let scenes = reopened.list_scenes(false).unwrap();
    let saved = scenes
        .iter()
        .find(|row| row.scene.title == "Recovered Challenge")
        .unwrap_or_else(|| {
            panic!(
                "recovered scene not found; scenes: {:?}; PTY: {}",
                scenes
                    .iter()
                    .map(|row| &row.scene.title)
                    .collect::<Vec<_>>(),
                String::from_utf8_lossy(&result.stdout)
            )
        });
    assert_eq!(
        reopened.load_scene_text(saved.scene.id).unwrap().0,
        "recovered fixture words"
    );
    assert!(
        !recovery
            .join(format!("challenge-{challenge_id}.json"))
            .exists()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn split_editor_panes_switch_and_save_independent_scenes_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Independent Editor Panes");
    let mut app = WriterApp::create_project(&project, "Independent Editor Panes").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    for (scene, text) in [
        (first, "FIRST-PROSE-ANCHOR The first scene stays here."),
        (second, "SECOND-PROSE-ANCHOR The second scene stays here."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("split-independent-scenes")
        .output()
        .expect("run the production terminal independent-scene pane workflow");
    assert!(
        result.status.success(),
        "independent editor pane PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "FIRST-PROSE-ANCHOR The first scene stays here. SECOND-PROSE-ANCHOR The second scene stays here. EDITED-IN-PANE-TWO"
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "SECOND-PROSE-ANCHOR The second scene stays here. EDITED-IN-PANE-TWO"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn save_all_preserves_an_external_conflict_and_saves_other_dirty_panes_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Independent Pane Conflict");
    let mut app = WriterApp::create_project(&project, "Independent Pane Conflict").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "Scene One", 0).unwrap();
    let second = app.create_scene(chapter, "Scene Two", 1).unwrap();
    for (scene, text) in [
        (first, "FIRST-PROSE-ANCHOR The first scene stays here."),
        (second, "SECOND-PROSE-ANCHOR The second scene stays here."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    let manuscript_dir = project.join("manuscript");
    let first_path = manuscript_dir.join(format!("{first}.md"));
    let second_path = manuscript_dir.join(format!("{second}.md"));
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("split-independent-scenes-conflict")
        .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &first_path)
        .env("WIDE_PTY_SECOND_MANUSCRIPT", &second_path)
        .output()
        .expect("run the multi-buffer conflict workflow through the production PTY");
    assert!(
        result.status.success(),
        "multi-buffer conflict PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "External pane one version remains on disk.",
        "the conflicted buffer must not overwrite the external version"
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "SECOND-PROSE-ANCHOR The second scene stays here. EDITED-IN-PANE-TWO",
        "Save All must persist independent dirty buffers that have no conflict"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn shared_buffer_peer_can_reposition_caret_and_delete_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    for mode in ["shared-buffer-peer-edit", "shared-buffer-peer-formatted"] {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("Shared Buffer Peer Editing");
        let mut app = WriterApp::create_project(&project, "Shared Buffer Peer Editing").unwrap();
        let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
        let scene = app.create_scene(chapter, "Scene One", 0).unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        let source = if mode == "shared-buffer-peer-formatted" {
            "SHARED-ORIGINAL **passage**."
        } else {
            "SHARED-ORIGINAL passage."
        };
        app.save_scene_text(scene, Some(&hash), source).unwrap();
        drop(app);

        let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path().join("isolated-home"))
            .arg(mode)
            .output()
            .expect("run shared-buffer peer editing through the production Linux PTY");
        assert!(
            result.status.success(),
            "shared-buffer peer-edit PTY failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );

        let reopened = WriterApp::open_project(&project).unwrap();
        let expected = if mode == "shared-buffer-peer-formatted" {
            "PEER-HEADER-SHARED-ORIGINAL **passage**. PEER-EDI P1 P2 P3\nFINAL"
        } else {
            "PEER-HEADER-SHARED-ORIGINAL passage. PEER-EDI P1 P2 P3\nFINAL"
        };
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn last_scene_cards_pane_can_return_to_interactive_outline_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Last Scene Cards Pane");
    let mut app = WriterApp::create_project(&project, "Last Scene Cards Pane").unwrap();
    let chapter = app.create_chapter(None, "Chapter Six", 0).unwrap();
    let scene = app.create_scene(chapter, "Harbour", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "PANE-LINE-00\nThe harbour was quiet.")
        .unwrap();
    let second_chapter = app.create_chapter(None, "Chapter Seven", 1).unwrap();
    let morning = app.create_scene(second_chapter, "Morning", 0).unwrap();
    let mut record = app.get_scene(morning).unwrap().scene;
    record.synopsis = "Daybreak synopsis".into();
    app.update_scene_metadata(&record).unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY pane-recovery workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("last-scene-card-pane")
        .output()
        .expect("run the Linux PTY last-pane recovery workflow");
    assert!(
        result.status.success(),
        "PTY last-pane recovery failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "PANE-LINE-00\nThe harbour was quiet."
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.title == "Chapter Six")
    );
    assert_eq!(reopened.load_scene_text(morning).unwrap().0, "");
    assert_eq!(
        reopened.get_scene(morning).unwrap().scene.synopsis,
        "Daybreak synopsis"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn window_prefix_received_during_startup_does_not_raise_sigquit() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Startup Prefix Project");
    let app = WriterApp::create_project(&project, "Startup Prefix Project").unwrap();
    drop(app);
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY startup-prefix workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("prefix-startup")
        .output()
        .expect("run the Linux PTY startup-prefix workflow");
    assert!(
        result.status.success(),
        "PTY startup-prefix workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    WriterApp::open_project(&project).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn window_prefix_survives_installed_screen_and_tmux_pty_layers() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let binary = env!("CARGO_BIN_EXE_writers-ide-terminal");
    let mut ran = false;
    let mut failures = Vec::new();
    let assert_no_project_processes = |project: &std::path::Path| {
        let process_list = Command::new("ps")
            .args(["-eo", "args"])
            .output()
            .expect("inspect processes after the multiplexer PTY workflow");
        assert!(
            process_list.status.success(),
            "ps failed after PTY workflow"
        );
        let process_list = String::from_utf8_lossy(&process_list.stdout);
        assert!(
            !process_list.contains(&project.to_string_lossy().to_string()),
            "multiplexer PTY processes survived for {}:\n{}",
            project.display(),
            process_list
        );
    };
    let muxes = match std::env::var("WIDE_PTY_MULTIPLEXER_ONLY") {
        Ok(value) if value == "screen" => vec!["screen"],
        Ok(value) if value == "tmux" => vec!["tmux"],
        Ok(value) => panic!("unsupported WIDE_PTY_MULTIPLEXER_ONLY value: {value}"),
        Err(std::env::VarError::NotPresent) => vec!["screen", "tmux"],
        Err(error) => panic!("read WIDE_PTY_MULTIPLEXER_ONLY: {error}"),
    };
    for mux in muxes {
        if Command::new(mux).arg("--version").output().is_err() {
            eprintln!("skipping {mux} pane-prefix check: {mux} is unavailable");
            continue;
        }
        ran = true;
        let project = root.path().join(format!("{mux} Pane Prefix Project"));
        let mut app = WriterApp::create_project(&project, "Pane Prefix Project").unwrap();
        let chapter = app.create_chapter(None, "Opening", 0).unwrap();
        let scene = app.create_scene(chapter, "Harbour", 0).unwrap();
        let text = (0..64)
            .map(|line| format!("PANE-LINE-{line:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), &text).unwrap();
        drop(app);

        let isolated_home = root.path().join(format!("home-{mux}"));
        let result = Command::new("python3")
            .arg(&harness)
            .arg(binary)
            .arg(&project)
            .arg(&isolated_home)
            .arg(format!("split-navigation-{mux}"))
            .output()
            .expect("run the WIDE pane-prefix workflow under the terminal multiplexer");
        assert_no_project_processes(&project);
        if !result.status.success() {
            let stderr = String::from_utf8_lossy(&result.stderr);
            let restricted_mux = match mux {
                // Screen truncates its socket-bind diagnostic to the current
                // PTY width before Python captures it, so match the stable
                // prefix rather than requiring the full word `permission`.
                "screen" => stderr.contains("Operation not per"),
                "tmux" => {
                    stderr.contains("error connecting to /tmp/")
                        || stderr.contains("error connecting to ")
                }
                _ => false,
            };
            if restricted_mux {
                eprintln!(
                    "skipping nested {mux} PTY check: sandbox denies its socket/PTY creation"
                );
                continue;
            }
        }
        if !result.status.success() {
            failures.push(format!(
                "WIDE pane prefix failed through {mux}\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            ));
            continue;
        }
        let reopened = WriterApp::open_project(&project).unwrap();
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, text);
        for probe in ["assertion", "timeout", "interrupt"] {
            let probe_project = root.path().join(format!("{mux} Probe {probe}"));
            let mut probe_app =
                WriterApp::create_project(&probe_project, "Pane Prefix Cleanup Probe").unwrap();
            let chapter = probe_app.create_chapter(None, "Opening", 0).unwrap();
            let scene = probe_app.create_scene(chapter, "Harbour", 0).unwrap();
            let (_, hash) = probe_app.load_scene_text(scene).unwrap();
            probe_app
                .save_scene_text(scene, Some(&hash), &text)
                .unwrap();
            drop(probe_app);

            let probe_home = root.path().join(format!("home-{mux}-{probe}"));
            let interrupt_marker = probe_home.join("interrupt-ready");
            let mut command = Command::new("python3");
            command
                .arg(&harness)
                .arg(binary)
                .arg(&probe_project)
                .arg(&probe_home)
                .arg(format!("split-navigation-{mux}"))
                .env("WIDE_PTY_TEST_CLEANUP_PROBE", probe);
            if probe == "interrupt" {
                command.env("WIDE_PTY_TEST_INTERRUPT_MARKER", &interrupt_marker);
            }
            let result = command
                .output()
                .unwrap_or_else(|error| panic!("run {mux} {probe} cleanup probe: {error}"));
            assert!(
                !result.status.success(),
                "{mux} {probe} probe unexpectedly passed"
            );
            if probe == "interrupt" {
                assert!(
                    interrupt_marker.exists(),
                    "{mux} interrupt probe did not start"
                );
            } else {
                let stderr = String::from_utf8_lossy(&result.stderr);
                assert!(
                    stderr.contains(&format!("intentional multiplexer cleanup {probe} probe")),
                    "{mux} {probe} probe failed before exercising cleanup:\n{stderr}"
                );
            }
            assert_no_project_processes(&probe_project);
        }
    }
    if !ran {
        eprintln!(
            "skipping multiplexer pane-prefix check: neither GNU Screen nor tmux is installed"
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[cfg(target_os = "linux")]
#[test]
fn ordinary_authoring_workflow_needs_no_function_keys() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("No Function Keys Project");
    let mut app = WriterApp::create_project(&project, "No Function Keys").unwrap();
    let chapter = app.create_chapter(None, "The Arrival", 0).unwrap();
    let scene = app.create_scene(chapter, "A New Sentence", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Opening words.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("no-function-authoring")
        .output()
        .expect("exercise ordinary authoring without function keys in a production PTY");
    assert!(
        result.status.success(),
        "no-function-key author workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let text = reopened.load_scene_text(scene).unwrap().0;
    assert!(text.contains("Opening words."));
    assert!(text.contains("The author-facing keyboard path works."));
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_find_navigates_away_from_dirty_focused_manuscript_without_data_loss() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Find From Dirty Manuscript");
    let mut app = WriterApp::create_project(&project, "Find From Dirty Manuscript").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let source = app.create_scene(chapter, "Source Scene", 0).unwrap();
    let target = app.create_scene(chapter, "Target Scene", 1).unwrap();
    let (_, source_hash) = app.load_scene_text(source).unwrap();
    app.save_scene_text(source, Some(&source_hash), "Original source prose.")
        .unwrap();
    let (_, target_hash) = app.load_scene_text(target).unwrap();
    app.save_scene_text(
        target,
        Some(&target_hash),
        "The target phrase appears here.",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("dirty-find-navigation")
        .output()
        .expect("exercise Find navigation from a dirty manuscript in the production PTY");
    assert!(
        result.status.success(),
        "dirty Find navigation PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .load_scene_text(source)
            .unwrap()
            .0
            .contains("Unsaved source edit"),
        "the dirty source must remain available and be saved after navigating away"
    );
    assert_eq!(
        reopened.load_scene_text(target).unwrap().0,
        "The target phrase appears here.",
        "Find must open the matching scene without editing it"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn failed_autosave_survives_crash_as_a_recoverable_copy_in_a_real_pty() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Crash recovery");
    let mut app = story_app::WriterApp::create_project(&project, "Crash recovery").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original passage.")
        .unwrap();
    drop(app);
    let manuscript = project.join("manuscript").join(format!("{scene}.md"));
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["manuscript-crash", "manuscript-crash-reopen"] {
        let result = std::process::Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript)
            .output()
            .expect("run failed-autosave crash recovery in the production PTY");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            std::fs::read_to_string(&manuscript).unwrap(),
            "External passage."
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn project_save_from_scratch_and_discard_after_autosave_preserve_explicit_state_through_reopen() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Project persistence");
    let mut app = story_app::WriterApp::create_project(&project, "Project persistence").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Original project passage.")
        .unwrap();
    let attachment = project.join("attachments/cover.png");
    std::fs::create_dir_all(attachment.parent().unwrap()).unwrap();
    std::fs::write(&attachment, b"saved image bytes").unwrap();
    app.save_project_state().unwrap();
    let node_count = app.list_structural_nodes().unwrap().len();
    drop(app);
    std::fs::write(root.path().join("occupied.txt"), "External file.").unwrap();
    let manuscript = project.join("manuscript").join(format!("{scene}.md"));
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["project-save-recovery", "project-save-recovery-reopen"] {
        let result = std::process::Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &manuscript)
            .env("WIDE_PTY_EXTERNAL_ATTACHMENT", &attachment)
            .output()
            .expect("run project persistence/recovery in the production PTY");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let reopened = story_app::WriterApp::open_project(&project).unwrap();
        assert_eq!(
            reopened.load_scene_text(scene).unwrap().0,
            "PROJECT-SAVE Original project passage."
        );
        assert_eq!(reopened.list_structural_nodes().unwrap().len(), node_count);
        assert!(!reopened.project_has_unsaved_changes().unwrap());
        drop(reopened);
    }
    assert_eq!(
        std::fs::read_to_string(root.path().join("occupied.txt")).unwrap(),
        "External file."
    );
    assert_eq!(
        std::fs::read_to_string(root.path().join("uat-scratch.txt")).unwrap(),
        "SCRATCH-RECOVERY"
    );
    assert_eq!(std::fs::read(&attachment).unwrap(), b"external image bytes");
}

#[cfg(target_os = "linux")]
#[test]
fn modified_scratch_can_be_saved_discarded_or_cancelled_from_the_quit_workflow() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scratch exit choices");
    let mut app = story_app::WriterApp::create_project(&project, "Scratch exit choices").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript baseline.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = std::process::Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("quit-scratch-discard")
        .output()
        .expect("exercise Scratch save/discard/cancel through the production terminal PTY");
    assert!(
        result.status.success(),
        "Scratch exit PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let session = std::fs::read_to_string(project.join(".writers-ide/session.json")).unwrap();
    assert!(
        !session.contains("UNSAVED-SCRATCH-EXIT"),
        "explicit Scratch discard must remove the stale session recovery copy"
    );
    assert_eq!(
        std::fs::read_to_string(project.join("manuscript").join(format!("{scene}.md"))).unwrap(),
        "Saved manuscript baseline.",
        "discarding Scratch must not change the saved manuscript"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn modified_scratch_can_be_saved_to_a_separate_file_before_project_discard_and_quit() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scratch save exit choices");
    let mut app =
        story_app::WriterApp::create_project(&project, "Scratch save exit choices").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript baseline.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = std::process::Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("quit-scratch-save")
        .output()
        .expect("exercise Scratch Save As during the production terminal quit workflow");
    assert!(
        result.status.success(),
        "Scratch save-exit PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn modified_scratch_must_be_resolved_before_discarding_and_closing_a_project() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scratch close choices");
    let mut app = story_app::WriterApp::create_project(&project, "Scratch close choices").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Saved manuscript baseline.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = std::process::Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("close-scratch-discard")
        .output()
        .expect("exercise Scratch resolution during production project close");
    assert!(
        result.status.success(),
        "Scratch close PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        story_app::WriterApp::open_project(&project)
            .unwrap()
            .load_scene_text(scene)
            .unwrap()
            .0,
        "Saved manuscript baseline."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn restored_pane_focus_uses_loaded_buffers_without_reloading_changed_files_in_a_real_pty() {
    run_restored_pane_focus_journey(false);
}

#[cfg(target_os = "linux")]
#[test]
fn remapped_pane_identities_survive_split_close_and_hidden_draft_recovery_in_a_real_pty() {
    run_restored_pane_focus_journey(true);
}

#[cfg(target_os = "linux")]
fn run_restored_pane_focus_journey(remap_identities: bool) {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Cached pane focus");
    let mut app = story_app::WriterApp::create_project(&project, "Cached pane focus").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let mut scenes = Vec::new();
    for (position, marker) in ["CACHED-DOC-ONE", "CACHED-DOC-TWO", "CACHED-DOC-THREE"]
        .into_iter()
        .enumerate()
    {
        let scene = app
            .create_scene(
                chapter,
                &format!("Document {}", position + 1),
                u32::try_from(position).unwrap(),
            )
            .unwrap();
        let (_, hash) = app.load_scene_text(scene).unwrap();
        let text = if position == 2 {
            format!("**{marker}**")
        } else {
            marker.to_owned()
        };
        app.save_scene_text(scene, Some(&hash), &text).unwrap();
        scenes.push(scene);
    }
    drop(app);
    let changed = project.join("manuscript").join(format!("{}.md", scenes[1]));
    for mode in ["cached-pane-focus-create", "cached-pane-focus-restore"] {
        let result = std::process::Command::new("python3")
            .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_PTY_EXTERNAL_MANUSCRIPT", &changed)
            .env("WIDE_PTY_EXTERNAL_DOCUMENT_ID", scenes[1].to_string())
            .env(
                "WIDE_PTY_PANE_IDENTITY_STRESS",
                if remap_identities { "1" } else { "0" },
            )
            .output()
            .expect("run restored document-owned focus regression");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        if remap_identities && mode == "cached-pane-focus-create" {
            let session = project.join(".writers-ide/session.json");
            let mut snapshot: serde_json::Value =
                serde_json::from_slice(&std::fs::read(&session).unwrap()).unwrap();
            assert_eq!(snapshot["pane_view_states"][0]["pane_id"], 1);
            snapshot["pane_view_states"][0]["pane_id"] = serde_json::json!(4);
            std::fs::write(session, serde_json::to_vec(&snapshot).unwrap()).unwrap();
        }
    }
    if remap_identities {
        let snapshot: serde_json::Value = serde_json::from_slice(
            &std::fs::read(project.join(".writers-ide/session.json")).unwrap(),
        )
        .unwrap();
        let recovered_text = (0..2)
            .rev()
            .map(|round| format!("PANE-ID-ROUND-{round}"))
            .collect::<String>();
        let recovered = snapshot["buffer_recovery"]
            .as_array()
            .unwrap()
            .iter()
            .find(|buffer| buffer["id"] == "scratch-buffer:singleton")
            .expect("the shared Scratch buffer remains recoverable after its pane closes");
        assert_eq!(recovered["lines"], serde_json::json!([recovered_text]));
        assert_eq!(recovered["dirty"], true);
        assert!(
            snapshot["pane_view_states"]
                .as_array()
                .unwrap()
                .iter()
                .all(|pane| pane["source_key"] != recovered["id"])
        );
    }
    assert_eq!(
        std::fs::read_to_string(changed).unwrap(),
        "EXTERNAL-DOC-TWO"
    );
    for (scene, expected) in [
        (scenes[0], "CACHED-DOC-ONE"),
        (scenes[2], "**CACHED-DOC-THREE**"),
    ] {
        assert_eq!(
            std::fs::read_to_string(project.join("manuscript").join(format!("{scene}.md")))
                .unwrap(),
            expected
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn shared_source_and_formatted_panes_keep_local_marks_and_saved_edits_in_a_real_pty() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Shared display");
    let mut app = story_app::WriterApp::create_project(&project, "Shared display").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Document 1", 0).unwrap();
    let source = "**CACHED-DOC-ONE**\n\nSecond paragraph.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    drop(app);
    for mode in ["shared-pane-display-create", "shared-pane-display-restore"] {
        let result = std::process::Command::new("python3")
            .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .output()
            .expect("run shared source/formatted production journey");
        assert!(
            result.status.success(),
            "{mode} failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let app = story_app::WriterApp::open_project(&project).unwrap();
        assert_eq!(
            app.load_scene_text(scene).unwrap().0,
            format!("{source} SHARED-VIEW-EDIT")
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn showing_editor_preserves_scratch_and_named_buffer_identity_and_history_in_a_real_pty() {
    let _guard = lock_pty_test();
    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scratch view identity");
    let mut app = story_app::WriterApp::create_project(&project, "Scratch view identity").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Unrelated manuscript.")
        .unwrap();
    drop(app);
    let result = std::process::Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("scratch-view-identity")
        .output()
        .expect("run production scratch-view identity regression");
    assert!(
        result.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        std::fs::read(root.path().join("scratch-view.txt")).unwrap(),
        b"INDEPENDENT-SCRATCH-HISTORY"
    );
    let reopened = story_app::WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Unrelated manuscript."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn edit_menu_is_visible_and_selection_commands_dispatch_from_writing_mode_in_a_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Edit Menu Project");
    let mut app = WriterApp::create_project(&project, "Edit Menu Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "An author can find the editing actions.\n\nA second paragraph waits.",
    )
    .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY Edit-menu workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("edit-menu")
        .output()
        .expect("run the Linux PTY Edit-menu workflow");
    assert!(
        result.status.success(),
        "PTY Edit-menu workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "An author can find the editing actions. A second paragraph waits."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn format_menu_unwraps_imported_prose_and_indents_visibly_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Format Menu Project");
    let mut app = WriterApp::create_project(&project, "Format Menu Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "An author can format\nthis paragraph.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("format-menu")
        .output()
        .expect("run the Linux PTY Format-menu workflow");
    assert!(
        result.status.success(),
        "PTY Format-menu workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "\u{00a0}\u{00a0}\u{00a0}\u{00a0}An author can format this paragraph."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn review_menu_exposes_spellcheck_and_grammar_actions_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Review Menu Project");
    let mut app = WriterApp::create_project(&project, "Review Menu Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    app.create_scene(chapter, "Arrival", 0).unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY Review-menu workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("review-menu")
        .output()
        .expect("run the Linux PTY Review-menu workflow");
    assert!(
        result.status.success(),
        "PTY Review-menu workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn grammar_provider_settings_are_discoverable_and_editable_through_review_menu_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Grammar Provider Settings");
    let app = WriterApp::create_project(&project, "Grammar Provider Settings").unwrap();
    app.save_proofreading_config(&story_analysis::ProofreadingConfig::default())
        .unwrap();
    drop(app);
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("grammar-settings")
        .output()
        .expect("run Grammar Engine Settings through the production Linux PTY");
    assert!(
        result.status.success(),
        "grammar settings PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .proofreading_config()
            .unwrap()
            .grammar
            .provider,
        story_analysis::GrammarProviderKind::LanguageTool
    );
    assert_eq!(
        WriterApp::open_project(&project)
            .unwrap()
            .proofreading_config()
            .unwrap()
            .grammar
            .rule_overrides
            .get("WHITESPACE_RULE"),
        Some(&true)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_from_review_can_correct_and_reopen_the_open_document() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Spell Check Scope Project");
    let mut app = WriterApp::create_project(&project, "Spell Check Scope Project").unwrap();
    // This journey verifies Spell Check, not the separately covered exit-time
    // backup path; use the isolated project preference to keep those concerns
    // independent.
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "Arrival", 0).unwrap();
    let second = app.create_scene(chapter, "Aftermath", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    let long_text = (1..=40)
        .map(|line| format!("A correctly spelled line {line}."))
        .chain(std::iter::once("Baad word. Baad again.".to_owned()))
        .collect::<Vec<_>>()
        .join("\n");
    app.save_scene_text(first, Some(&hash), &long_text).unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "Wrng word.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead, band, bat';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac; case \"$text\" in *Wrng*) echo Wrng;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-current")
        .env("WIDE_ASPELL", &mock_aspell)
        // Cargo sets NO_COLOR for captured test output. This production
        // workflow asserts visible yellow highlighting, so allow ANSI color.
        .env_remove("NO_COLOR")
        .output()
        .expect("run current-document Spell Check through the production Linux PTY");
    assert!(
        result.status.success(),
        "current-document Spell Check PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        long_text.replace("Baad word. Baad again.", "Baad word. Bad again.")
    );
    assert_eq!(reopened.load_scene_text(second).unwrap().0, "Wrng word.");
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_current_scope_covers_all_documents_in_a_continuous_view() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Continuous Spell Check");
    let mut app = WriterApp::create_project(&project, "Continuous Spell Check").unwrap();
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&hash), "Baad chapter prose.")
        .unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Scene prose Wrng.")
        .unwrap();
    drop(app);

    let mock = root.path().join("aspell-mock");
    std::fs::write(
        &mock,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 1 1: bad';; *Wrng*) echo '& Wrng 1 1: wrong';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac; case \"$text\" in *Wrng*) echo Wrng;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-continuous-current")
        .env("WIDE_ASPELL", &mock)
        .env_remove("NO_COLOR")
        .output()
        .expect(
            "run current-scope Spell Check in a continuous Chapter view through the production PTY",
        );
    assert!(
        result.status.success(),
        "continuous-view Spell Check PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_from_a_shared_second_pane_keeps_source_and_activity_identity() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Shared Pane Spell Check Project");
    let mut app = WriterApp::create_project(&project, "Shared Pane Spell Check Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead, band, bat';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("spellcheck-shared-origin")
        .env("WIDE_ASPELL", &mock_aspell)
        .env("WIDE_PTY_DEBUG", "1")
        // Cargo may set NO_COLOR for its own output; this production journey
        // specifically verifies the editor's yellow diagnostic highlighting.
        .env_remove("NO_COLOR")
        .output()
        .expect("exercise Spell Check from a second pane sharing a manuscript buffer");
    assert!(
        result.status.success(),
        "shared-origin Spell Check PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "Baad word.");
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_opens_after_another_author_pane_is_maximised() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Maximised Pane Spell Check Project");
    let mut app =
        WriterApp::create_project(&project, "Maximised Pane Spell Check Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead, band, bat';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("spellcheck-maximized-other-pane")
        .env("WIDE_ASPELL", &mock_aspell)
        .env_remove("NO_COLOR")
        .output()
        .expect("exercise Spell Check after maximising the other author pane");
    assert!(
        result.status.success(),
        "maximised-pane Spell Check PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "Baad word.");
}

#[cfg(target_os = "linux")]
#[test]
fn closing_spellcheck_origin_retires_activity_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Spell Check Origin Project");
    let mut app = WriterApp::create_project(&project, "Spell Check Origin Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead, band, bat';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-origin-close")
        .env("WIDE_ASPELL", &mock_aspell)
        .output()
        .expect("run Spell Check origin closure through the production Linux PTY");
    assert!(
        result.status.success(),
        "Spell Check origin closure PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "Baad word.");
}

#[cfg(target_os = "linux")]
#[test]
fn escape_dismisses_spellcheck_activity_and_returns_to_its_author_pane_through_production_pty() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Spell Check Escape Project");
    let mut app = WriterApp::create_project(&project, "Spell Check Escape Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word. Wrng night.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead, band, bat';; *Wrng*) echo '& Wrng 4 13: wrong, wring';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac; case \"$text\" in *Wrng*) echo Wrng;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-escape")
        .env("WIDE_ASPELL", &mock_aspell)
        .env_remove("NO_COLOR")
        .output()
        .expect("dismiss temporary Spell Check through the production Linux PTY");
    assert!(
        result.status.success(),
        "Spell Check Escape PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Baad word. Wrng night."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_can_choose_a_nonfirst_suggestion_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Spell Suggestion Project");
    let mut app = WriterApp::create_project(&project, "Spell Suggestion Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "Arrival", 0).unwrap();
    let second = app.create_scene(chapter, "Aftermath", 1).unwrap();
    let (_, hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&hash), "Baad word.\n\n")
        .unwrap();
    let (_, hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&hash), "Wrng word.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) case \"$text\" in *Baad*) echo '& Baad 4 1: bad, bead, band, bat';; esac;; *) case \"$text\" in *Baad*) echo Baad;; esac; case \"$text\" in *Wrng*) echo Wrng;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-suggestions")
        .env("WIDE_ASPELL", &mock_aspell)
        .output()
        .expect("select a spelling suggestion through the production Linux PTY");
    assert!(
        result.status.success(),
        "spelling suggestion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(first).unwrap().0, "bead word.\n\n");
    assert_eq!(reopened.load_scene_text(second).unwrap().0, "Wrng word.");
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_broader_scope_and_save_project_keep_review_focus_and_document_identity() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scoped Spelling Project");
    let mut app = WriterApp::create_project(&project, "Scoped Spelling Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "Arrival", 0).unwrap();
    let second = app.create_scene(chapter, "Aftermath", 1).unwrap();
    for (scene, text) in [(first, "Baad word.\n\n"), (second, "Wrng word.\n")] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);
    let mock = root.path().join("aspell-mock");
    std::fs::write(
        &mock,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) echo '# none 0';; *) case \"$text\" in *Baad*) echo Baad;; esac; case \"$text\" in *Wrng*) echo Wrng;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock, std::fs::Permissions::from_mode(0o755)).unwrap();
    let output = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-scope")
        .env("WIDE_ASPELL", &mock)
        .env(
            "WIDE_TEST_SPELLING_FIRST",
            project.join(format!("manuscript/{first}.md")),
        )
        .env(
            "WIDE_TEST_SPELLING_SECOND",
            project.join(format!("manuscript/{second}.md")),
        )
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(first).unwrap().0, "Bad word.\n\n");
    assert_eq!(reopened.load_scene_text(second).unwrap().0, "Right word.\n");
}

#[cfg(target_os = "linux")]
#[test]
fn spell_check_no_suggestions_can_ignore_all_without_changing_prose() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("No Suggestion Project");
    let mut app = WriterApp::create_project(&project, "No Suggestion Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word. Baad again.")
        .unwrap();
    drop(app);
    let mock = root.path().join("aspell-mock");
    std::fs::write(
        &mock,
        "#!/bin/sh\ncat >/dev/null\ncase \"$*\" in *pipe*) echo '# Baad 0';; *) echo Baad;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock, std::fs::Permissions::from_mode(0o755)).unwrap();
    let output = Command::new("python3")
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py"))
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("spellcheck-no-suggestions")
        .env("WIDE_ASPELL", &mock)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Baad word. Baad again."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn project_dictionary_addition_persists_and_suppresses_findings_in_the_production_pty() {
    let _guard = lock_pty_test();
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Project Dictionary Workflow");
    let mut app = WriterApp::create_project(&project, "Project Dictionary Workflow").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Baad word. Baad again.")
        .unwrap();
    drop(app);

    let mock_aspell = root.path().join("aspell-mock");
    std::fs::write(
        &mock_aspell,
        "#!/bin/sh\ntext=$(cat)\ncase \"$*\" in *pipe*) echo '& Baad 4 1: bad, bead, band, bat';; *) case \"$text\" in *Baad*) echo Baad;; esac;; esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&mock_aspell, std::fs::Permissions::from_mode(0o755)).unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    for mode in ["spellcheck-dictionary-add", "spellcheck-dictionary-recheck"] {
        if mode == "spellcheck-dictionary-recheck" {
            let _ = std::fs::remove_file(project.join(".writers-ide/session.json"));
        }
        let result = Command::new("python3")
            .arg(&harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_ASPELL", &mock_aspell)
            .output()
            .expect("run project dictionary workflow through production PTY");
        assert!(
            result.status.success(),
            "{mode} PTY failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    let dictionary =
        std::fs::read_to_string(project.join(".writers-ide/dictionaries/en-GB.txt")).unwrap();
    assert_eq!(dictionary, "Baad\n");
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Baad word. Baad again.",
        "dictionary management never rewrites manuscript prose"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn grammar_review_can_correct_and_reopen_a_scene_through_the_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Proofreading Workflow Project");
    let mut app = WriterApp::create_project(&project, "Proofreading Workflow Project").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "They is ready.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY proofreading workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("review-proofread")
        .output()
        .expect("run the Linux PTY proofreading workflow");
    assert!(
        result.status.success(),
        "PTY proofreading workflow failed\nstdout:\n{}\nstderr:\n{}\nscreen:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr),
        std::fs::read_to_string(root.path().join("proofread-screen.txt")).unwrap_or_default()
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "They are ready."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn grammar_review_corrects_container_prose_from_a_continuous_view_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Continuous Grammar Project");
    let mut app = WriterApp::create_project(&project, "Continuous Grammar Project").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, body_hash) = app.load_content_unit_text(body).unwrap();
    app.save_content_unit_text(body, Some(&body_hash), "They is ready.")
        .unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let (_, scene_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&scene_hash), "Mara waits.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("review-proofread-continuous")
        .output()
        .expect("run continuous Grammar through the production Linux PTY");
    assert!(
        result.status.success(),
        "continuous Grammar PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(body).unwrap().0,
        "They are ready."
    );
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "Mara waits.");
}

#[cfg(target_os = "linux")]
#[test]
fn escape_dismisses_grammar_activity_and_returns_to_its_author_pane_through_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Grammar Escape Project");
    let mut app = WriterApp::create_project(&project, "Grammar Escape Project").unwrap();
    app.set_project_language("en-GB").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "They is ready.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("review-proofread-escape")
        .output()
        .expect("dismiss temporary Grammar review through the production Linux PTY");
    assert!(
        result.status.success(),
        "Grammar Escape PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, "They is ready.");
}

#[cfg(target_os = "linux")]
#[test]
fn selected_text_thesaurus_can_replace_and_reopen_manuscript_text_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    for mode in [
        "review-thesaurus",
        "review-thesaurus-cursor",
        "review-thesaurus-manual",
        "review-thesaurus-whitespace-selection",
        "review-thesaurus-escape",
    ] {
        let root = tempfile::tempdir().unwrap();
        let project = root.path().join("Thesaurus Project");
        let mut app = WriterApp::create_project(&project, "Thesaurus Project").unwrap();
        let chapter = app.create_chapter(None, "Opening", 0).unwrap();
        let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
        let (_, source_hash) = app.load_scene_text(scene).unwrap();
        let source = if mode == "review-thesaurus-whitespace-selection" {
            "colour colour.\n\n"
        } else {
            "colour appears.\n\n"
        };
        app.save_scene_text(scene, Some(&source_hash), source)
            .unwrap();
        drop(app);
        let dictionary = root.path().join("test-mythes.dat");
        std::fs::write(&dictionary, "UTF-8\n1\ncolour|1\n(noun)|hue|pigment\n").unwrap();

        if Command::new("python3").arg("--version").output().is_err() {
            eprintln!("skipping Linux PTY thesaurus workflow: python3 is unavailable");
            return;
        }
        let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
        let result = Command::new("python3")
            .arg(harness)
            .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
            .arg(&project)
            .arg(root.path())
            .arg(mode)
            .env("WIDE_THESAURUS_DATA", &dictionary)
            .output()
            .expect("run the Linux PTY thesaurus workflow");
        assert!(
            result.status.success(),
            "PTY thesaurus workflow failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let reopened = WriterApp::open_project(&project).unwrap();
        let expected = match mode {
            "review-thesaurus-manual" | "review-thesaurus-escape" => "colour appears.\n\n",
            "review-thesaurus-whitespace-selection" => "colour hue.\n\n",
            _ => "hue appears.\n\n",
        };
        assert_eq!(reopened.load_scene_text(scene).unwrap().0, expected);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn empty_previous_position_from_navigate_menu_keeps_the_terminal_running() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Pty Project");
    let mut app = WriterApp::create_project(&project, "Pty Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (prose, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), &format!("{prose}Opening prose."))
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY navigation regression: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("previous-position")
        .output()
        .expect("run the Linux PTY navigation regression");
    assert!(
        result.status.success(),
        "empty Previous Position PTY flow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn previous_position_with_history_returns_once_and_preserves_unsaved_text_at_boundary() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Pty Project");
    let mut app = WriterApp::create_project(&project, "Pty Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let first = app.create_scene(chapter, "Arrival", 0).unwrap();
    let second = app.create_scene(chapter, "The Market", 1).unwrap();
    for (scene, text) in [
        (first, "Thomas waits beside the station clock."),
        (second, "A unique lantern-marker glows above the market."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY navigation regression: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("previous-position-history")
        .output()
        .expect("run the Linux PTY populated-history regression");
    assert!(
        result.status.success(),
        "populated Previous Position PTY flow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .load_scene_text(first)
            .unwrap()
            .0
            .contains("UNSAVED-PRESERVED")
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "A unique lantern-marker glows above the market."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn continuous_outline_edits_ordered_source_buffers_and_explicitly_switches_to_outline() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline PTY");
    let mut app = WriterApp::create_project(&project, "Outline PTY").unwrap();
    let section = app.create_section("Part I", 0).unwrap();
    let chapter = app.create_chapter(Some(section), "Chapter 1", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let prose_hash = app.load_content_unit_text(prose).unwrap().1;
    app.save_content_unit_text(
        prose,
        Some(&prose_hash),
        "Direct **chapter** prose remains unchanged.",
    )
    .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let expected = "Opening *paragraph* remains editable.";
    let expected_hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&expected_hash), expected)
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux unified Outline PTY workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("outline-enter")
        .output()
        .expect("run the Linux PTY unified Outline workflow");
    assert!(
        result.status.success(),
        "unified Outline PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let reopened_scene = reopened.load_scene_text(scene).unwrap().0;
    assert!(reopened_scene.starts_with(&format!("Edited scene: {expected}")));
    assert!(
        reopened_scene.contains("Direct **chapter** prose remains unchanged."),
        "the cross-document clipboard payload did not persist in the destination Scene: {reopened_scene:?}"
    );
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Direct **chapter** prose remains unchanged."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn continuous_find_searches_and_navigates_chapter_and_scene_prose_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Continuous Find PTY");
    let mut app = WriterApp::create_project(&project, "Continuous Find PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter 1", 0).unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&prose_hash), "A signal before the scene.")
        .unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, scene_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&scene_hash), "The signal sounds again.")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("continuous-find")
        .output()
        .expect("run continuous manuscript Find through the production Linux PTY");
    assert!(
        result.status.success(),
        "continuous Find PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "A signal before the scene."
    );
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The signal sounds again."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_scenes_open_as_continuous_view_through_outline_menu_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Selected Scenes PTY");
    let mut app = WriterApp::create_project(&project, "Selected Scenes PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let first = app.create_scene(chapter, "First Scene", 0).unwrap();
    let second = app.create_scene(chapter, "Second Scene", 1).unwrap();
    for (scene, text) in [
        (first, "First source paragraph."),
        (second, "Second source paragraph."),
    ] {
        let hash = app.load_scene_text(scene).unwrap().1;
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("selected-scenes-continuous")
        .output()
        .expect("run selected Scenes continuous-edit workflow through the production PTY");
    assert!(
        result.status.success(),
        "selected Scenes continuous PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "Edited First source paragraph."
    );
    assert_eq!(
        reopened.load_scene_text(second).unwrap().0,
        "Second source paragraph."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn selected_chapter_subtrees_edit_together_in_manuscript_order_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Selected Chapter Subtrees");
    let mut app = WriterApp::create_project(&project, "Selected Chapter Subtrees").unwrap();
    let first_chapter = app.create_chapter(None, "First Chapter", 0).unwrap();
    let first_body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "First Chapter prose",
            Some(first_chapter),
            0,
            None,
        )
        .unwrap();
    let first_body_hash = app.load_content_unit_text(first_body).unwrap().1;
    app.save_content_unit_text(
        first_body,
        Some(&first_body_hash),
        "Direct prose in the first Chapter.",
    )
    .unwrap();
    let first_scene = app.create_scene(first_chapter, "First Scene", 0).unwrap();
    let first_scene_hash = app.load_scene_text(first_scene).unwrap().1;
    app.save_scene_text(
        first_scene,
        Some(&first_scene_hash),
        "First descendant Scene.",
    )
    .unwrap();
    let second_chapter = app.create_chapter(None, "Second Chapter", 1).unwrap();
    let second_body = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Second Chapter prose",
            Some(second_chapter),
            0,
            None,
        )
        .unwrap();
    let second_body_hash = app.load_content_unit_text(second_body).unwrap().1;
    app.save_content_unit_text(
        second_body,
        Some(&second_body_hash),
        "Direct prose in the second Chapter.",
    )
    .unwrap();
    let second_scene = app.create_scene(second_chapter, "Second Scene", 0).unwrap();
    let second_scene_hash = app.load_scene_text(second_scene).unwrap().1;
    app.save_scene_text(
        second_scene,
        Some(&second_scene_hash),
        "Second descendant Scene.",
    )
    .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("selected-subtrees-continuous")
        .output()
        .expect("run selected Chapter subtree editing through the production PTY");
    assert!(
        result.status.success(),
        "selected Chapter subtree PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_content_unit_text(first_body).unwrap().0,
        "Edited Direct prose in the first Chapter."
    );
    assert_eq!(
        reopened.load_scene_text(first_scene).unwrap().0,
        "First descendant Scene."
    );
    assert_eq!(
        reopened.load_content_unit_text(second_body).unwrap().0,
        "Direct prose in the second Chapter."
    );
    assert_eq!(
        reopened.load_scene_text(second_scene).unwrap().0,
        "Second descendant Scene."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn report_builder_saves_runs_and_reopens_a_definition_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Report Builder PTY");
    let mut app = WriterApp::create_project(&project, "Report Builder PTY").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let hash = app.load_scene_text(scene).unwrap().1;
    app.save_scene_text(scene, Some(&hash), "One two three four.")
        .unwrap();
    let plot = app.create_plotline("Harbor thread").unwrap();
    app.set_scene_plotlines(
        scene,
        &[story_core::ScenePlotline {
            plotline_id: plot,
            role: "primary".into(),
            share_basis_points: None,
        }],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    let pov = app.create_character("Mara").unwrap();
    app.set_scene_characters(scene, &[(pov, story_core::ParticipationRole::Pov)])
        .unwrap();
    let second_chapter = app.create_chapter(None, "Chapter Two", 1).unwrap();
    let second_scene = app.create_scene(second_chapter, "Later", 0).unwrap();
    let second_hash = app.load_scene_text(second_scene).unwrap().1;
    app.save_scene_text(
        second_scene,
        Some(&second_hash),
        "Five six seven eight nine.",
    )
    .unwrap();
    app.set_scene_plotlines(
        second_scene,
        &[story_core::ScenePlotline {
            plotline_id: plot,
            role: "primary".into(),
            share_basis_points: None,
        }],
        story_core::WordAttributionPolicy::Overlap,
    )
    .unwrap();
    app.set_scene_characters(second_scene, &[(pov, story_core::ParticipationRole::Pov)])
        .unwrap();
    app.set_scene_included(second_scene, false).unwrap();
    app.create_builtin_compile_configuration("uat-profile", "submission")
        .unwrap();
    drop(app);
    std::fs::create_dir_all(project.join(".writers-ide")).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\nbackup_on_exit = false\n",
    )
    .unwrap();

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("report-builder")
        .output()
        .expect("run custom Analysis report workflow through the production PTY");
    assert!(
        result.status.success(),
        "Report Builder PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .list_analysis_report_definitions()
            .unwrap()
            .is_empty(),
        "the production PTY edited, renamed, confirmed deletion and reopened the project"
    );
    assert_eq!(
        reopened
            .load_analysis_report_definition("UAT Plotline Words")
            .unwrap(),
        None
    );
    assert_eq!(
        reopened
            .load_analysis_report_definition("Renamed Report")
            .unwrap(),
        None
    );
    assert!(
        project
            .join(".writers-ide/reports/renamed-report.toml")
            .parent()
            .unwrap()
            .is_dir()
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_and_reference_removal_dialogues_are_cancellable_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Removal Project");
    let source = root.path().join("Field Notes.txt");
    std::fs::write(&source, "A read-only field reference.").unwrap();
    let mut app = WriterApp::create_project(&project, "Removal Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The traveler arrives.")
        .unwrap();
    let reference = story_reading::import_reference(&source).unwrap();
    let reference_id = app
        .import_reading_document(&reference, source.to_str().unwrap())
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY removal workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("removal-dialogs")
        .output()
        .expect("run the Linux PTY removal-dialog workflow");
    assert!(
        result.status.success(),
        "PTY removal workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(!reopened.get_scene(scene).unwrap().scene.archived);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
    let active_references = reopened.list_reading_documents().unwrap();
    assert_eq!(active_references.len(), 1);
    assert_eq!(active_references[0].id, reference_id);
    assert_eq!(
        std::fs::read_to_string(source).unwrap(),
        "A read-only field reference."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn confirmed_reference_removal_never_modifies_its_source_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Reference Removal Project");
    let source = root.path().join("Field Notes.txt");
    std::fs::write(&source, "A read-only field reference.").unwrap();
    let mut app = WriterApp::create_project(&project, "Reference Removal Project").unwrap();
    let reference = story_reading::import_reference(&source).unwrap();
    let reference_id = app
        .import_reading_document(&reference, source.to_str().unwrap())
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY reference-removal workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("reference-removal")
        .output()
        .expect("run the Linux PTY reference-removal workflow");
    assert!(
        result.status.success(),
        "PTY reference-removal workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    assert!(reopened.list_reading_documents().unwrap().is_empty());
    let removed = reopened.list_removed_reading_documents().unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].id, reference_id);
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        "A read-only field reference."
    );
    reopened.restore_reading_document(reference_id).unwrap();
    assert_eq!(
        reopened.list_reading_documents().unwrap()[0].id,
        reference_id
    );
}

#[cfg(target_os = "linux")]
#[test]
fn populated_chapter_removal_retains_scenes_through_the_real_terminal_workflow() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Chapter Removal Project");
    let mut app = WriterApp::create_project(&project, "Chapter Removal Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The traveler arrives.")
        .unwrap();
    let prose = app
        .create_content_unit(
            story_core::ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(
        prose,
        Some(&prose_hash),
        "Direct chapter prose remains recoverable.",
    )
    .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY chapter-removal workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("chapter-removal")
        .output()
        .expect("run the Linux PTY populated-chapter removal workflow");
    assert!(
        result.status.success(),
        "PTY chapter-removal workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    let moved_scene = reopened.get_scene(scene).unwrap();
    assert!(!moved_scene.scene.archived);
    assert_eq!(moved_scene.chapter_id, None);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
    assert!(reopened.get_content_unit(prose).unwrap().archived);
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Direct chapter prose remains recoverable."
    );
    assert!(
        reopened
            .list_archived_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapter)
    );
    let compiled = reopened
        .compile_artifact(story_document::CompileFormat::Markdown, false)
        .unwrap();
    assert!(
        !String::from_utf8(compiled.bytes)
            .unwrap()
            .contains("The traveler arrives.")
    );
    assert!(
        !String::from_utf8(
            reopened
                .compile_artifact(story_document::CompileFormat::Markdown, false)
                .unwrap()
                .bytes
        )
        .unwrap()
        .contains("Direct chapter prose remains recoverable.")
    );

    reopened.restore_latest_structural_removal(chapter).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert!(!reopened.get_content_unit(prose).unwrap().archived);
    assert!(!reopened.get_content_unit(prose).unwrap().archived);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Direct chapter prose remains recoverable."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn empty_chapters_created_from_the_scene_outliner_persist_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Chapter Creation Project");
    WriterApp::create_project(&project, "Chapter Creation Project").unwrap();

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY chapter-creation workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("chapter-creation")
        .output()
        .expect("run the Linux PTY chapter-creation workflow");
    assert!(
        result.status.success(),
        "PTY chapter-creation workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let chapters = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .filter(|node| node.kind == "chapter")
        .map(|node| node.title)
        .collect::<Vec<_>>();
    assert_eq!(chapters, ["Alpha", "Gamma", "Beta"]);
    let section = reopened
        .list_structural_nodes()
        .unwrap()
        .into_iter()
        .find(|node| node.kind == "section" && node.title == "Part One")
        .expect("Ctrl+Shift+Insert creates the named section");
    let body = reopened
        .list_content_units(false)
        .unwrap()
        .into_iter()
        .find(|unit| unit.parent_id == Some(section.id))
        .expect("Open Item creates accessible prose for an empty section");
    assert_eq!(
        reopened.load_content_unit_text(body.id).unwrap().0,
        "EMPTY-SECTION-PROSE"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn nonprimary_outline_insert_shortcuts_mutate_and_reopen_the_tree() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Outline Shortcut Project");
    let mut app = WriterApp::create_project(&project, "Outline Shortcut Project").unwrap();
    let chapter = app.create_chapter(None, "Original Chapter", 0).unwrap();
    let original_scene = app.create_scene(chapter, "Original", 0).unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\ncontextual_help = false\n",
    )
    .unwrap();
    drop(app);
    let harness =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/outline_shortcuts_pty.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "Outline PTY failed:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    let chapters = nodes
        .iter()
        .filter(|node| node.kind == "chapter")
        .map(|node| node.title.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        chapters,
        ["Original Chapter", "Inserted Chapter", "Following Chapter"]
    );
    let inserted_section = nodes
        .iter()
        .find(|node| node.kind == "section" && node.title == "Inserted Section")
        .expect("Alt+Shift+Insert creates a Section after the selected Chapter");
    let following_chapter = nodes
        .iter()
        .find(|node| node.kind == "chapter" && node.title == "Following Chapter")
        .expect("Shift+Insert creates the following Chapter");
    let scenes = reopened.list_scenes(false).unwrap();
    let inserted_scene = scenes
        .iter()
        .find(|scene| scene.scene.title == "Inserted Scene")
        .unwrap();
    // Recursive B34 authoring allows these structural items beneath the
    // selected Scene. Repeated insertion must retain that Scene parent and
    // allocate each sibling after the selected item.
    assert_eq!(
        inserted_section.parent_scene_id,
        Some(inserted_scene.scene.id)
    );
    assert_eq!(
        following_chapter.parent_scene_id,
        Some(inserted_scene.scene.id)
    );
    assert!(inserted_section.position > following_chapter.position);
    assert_eq!(inserted_scene.parent_scene_id, Some(original_scene));
    assert_eq!(inserted_scene.position, Some(0));
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_story_clock_edits_calendar_chronology_and_reopens() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Historical Story Clock");
    let mut app = WriterApp::create_project(&project, "Historical Story Clock").unwrap();
    let chapter = app.create_chapter(None, "Four Days", 0).unwrap();
    let scene = app.create_scene(chapter, "Wednesday Station", 0).unwrap();
    let flashback = app.create_scene(chapter, "1958 Flashback", 1).unwrap();
    let overnight = app.create_scene(chapter, "Overnight Journey", 2).unwrap();
    let after_deadline = app.create_scene(chapter, "After Deadline", 3).unwrap();
    let undated = app.create_scene(chapter, "Undated Scene", 4).unwrap();
    let calendar = story_core::StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap();
    let chronology = [
        (flashback, "1958-04-02 10:00", "1958-04-02 11:00"),
        (overnight, "1960-07-14 22:00", "1960-07-15 06:00"),
        (after_deadline, "1960-07-15 10:00", "1960-07-15 11:00"),
    ];
    for (id, start, end) in chronology {
        app.update_scene_story_time(
            id,
            calendar.parse_time(start).unwrap(),
            calendar.parse_time(end).unwrap(),
        )
        .unwrap();
    }
    // Deliberately leave the final scene undated and put the manuscript's
    // first scene in a different position from its chronological order.
    assert_eq!(
        app.get_scene(undated).unwrap().scene.start_time.nominal,
        None
    );
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("story-clock")
        .output()
        .expect("run chronology workflow in the production terminal");
    assert!(
        result.status.success(),
        "story clock production PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    let preferences = reopened.chronology_preferences().unwrap();
    assert_eq!(
        preferences.calendar_origin,
        Some(story_core::StoryCalendarOrigin::new(1960, 7, 11, 9, 0).unwrap())
    );
    assert_eq!(preferences.active_deadline.as_deref(), Some("Deadline"));
    let event = reopened
        .list_events()
        .unwrap()
        .into_iter()
        .find(|event| event.title == "Timed conference")
        .expect("guided event creation persists the selected event");
    assert_eq!(event.start, story_core::StoryTime::exact(100_000));
    assert_eq!(event.end, story_core::StoryTime::exact(104_000));
    assert_eq!(event.source_time, "Tuesday afternoon");
    let record = reopened.get_scene(scene).unwrap();
    assert_eq!(
        record.scene.start_time,
        preferences
            .calendar_origin
            .unwrap()
            .parse_time("1960-07-13 18:00")
            .unwrap()
    );
    assert_eq!(
        record.scene.end_time,
        preferences
            .calendar_origin
            .unwrap()
            .parse_time("1960-07-14 03:00")
            .unwrap()
    );
    let scenes = reopened.list_scenes(false).unwrap();
    assert_eq!(
        scenes
            .iter()
            .map(|scene| scene.scene.title.as_str())
            .collect::<Vec<_>>(),
        [
            "Wednesday Station",
            "1958 Flashback",
            "Overnight Journey",
            "After Deadline",
            "Undated Scene"
        ],
        "saving chronology must not reorder manuscript placement"
    );
    assert_eq!(
        reopened.get_scene(overnight).unwrap().scene.start_time,
        preferences
            .calendar_origin
            .unwrap()
            .parse_time("1960-07-14 22:00")
            .unwrap()
    );
    assert_eq!(
        reopened.get_scene(after_deadline).unwrap().scene.start_time,
        preferences
            .calendar_origin
            .unwrap()
            .parse_time("1960-07-15 10:00")
            .unwrap()
    );
    assert_eq!(
        reopened
            .get_scene(undated)
            .unwrap()
            .scene
            .start_time
            .nominal,
        None
    );
    assert!(
        reopened
            .load_scene_text(scene)
            .unwrap()
            .0
            .contains("UNSAVED-TIMELINE-CONTEXT"),
        "Save All from the Timeline-focused workspace must preserve the adjacent manuscript buffer"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn production_pty_marks_semantic_index_entry_and_compiles_generated_index() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Semantic Index Novel");
    let mut app = WriterApp::create_project(&project, "Semantic Index Novel").unwrap();
    let chapter = app.create_chapter(None, "Maps and Bearings", 0).unwrap();
    let scene = app.create_scene(chapter, "The Harbour", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "Mara studied the compass before dawn.")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(&harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("semantic-index-entry")
        .output()
        .expect("run the semantic index workflow in the production terminal");
    assert!(
        result.status.success(),
        "semantic index PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let entries = reopened.list_semantic_index_entries().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].entry.term, "Navigation");
    assert_eq!(entries[0].scene_id, scene);
    let artifact = reopened
        .compile_artifact_with_profile(
            story_document::CompileFormat::Markdown,
            false,
            story_document::BookDesign::TradePaperback.profile(),
        )
        .unwrap();
    let output = String::from_utf8(artifact.bytes).unwrap();
    assert!(
        output.contains("# Index"),
        "compiled manuscript omitted generated index: {output}"
    );
    assert!(
        output.contains("Navigation"),
        "compiled manuscript omitted semantic subject: {output}"
    );
    assert!(
        output.contains("The Harbour"),
        "generated index omitted its manuscript destination: {output}"
    );
    drop(reopened);
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home-delete"))
        .arg("semantic-index-delete")
        .output()
        .expect("run confirmed index entry removal through the production terminal");
    assert!(
        result.status.success(),
        "index deletion PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(reopened.list_semantic_index_entries().unwrap().is_empty());
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "Mara studied the compass before dawn."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn structural_synopsis_paragraphs_remain_visible_in_the_outline_inspector() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Structural Synopsis Project");
    let mut app = WriterApp::create_project(&project, "Structural Synopsis").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    app.update_structural_node_synopsis(
        chapter,
        "A lantern appears at the headland.\n\nThe keeper recognizes its signal.",
    )
    .unwrap();
    std::fs::write(
        project.join(".writers-ide/editor-preferences.toml"),
        "[editor]\ncontextual_help = false\n",
    )
    .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("structural-synopsis-display")
        .output()
        .expect("inspect a multiline structural synopsis through the production Linux PTY");
    assert!(
        result.status.success(),
        "structural synopsis display PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn outline_insertion_shortcuts_work_in_cards_and_outline_from_an_empty_fiction_project() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Card Shortcut Project");
    WriterApp::create_project(&project, "Card Shortcut Project").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("outline-insert-shortcuts")
        .output()
        .expect("run outline insert shortcuts through the Linux PTY");
    assert!(
        result.status.success(),
        "empty-fiction Outline/Cards insertion shortcut workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let nodes = reopened.list_structural_nodes().unwrap();
    assert!(
        nodes
            .iter()
            .any(|node| node.kind == "chapter" && node.title == "Chapter Alpha")
    );
    assert!(
        nodes
            .iter()
            .any(|node| node.kind == "section" && node.title == "Part One")
    );
    assert!(
        nodes
            .iter()
            .any(|node| { node.kind == "chapter" && node.title == "Outline Chapter" })
    );
    assert!(
        nodes
            .iter()
            .any(|node| { node.kind == "section" && node.title == "Outline Section" })
    );
    let section = nodes
        .iter()
        .find(|node| node.kind == "section" && node.title == "Outline Section")
        .expect("the selected Outline Section is persisted")
        .id;
    assert!(
        reopened
            .list_scenes(false)
            .unwrap()
            .iter()
            .any(|scene| scene.scene.title == "Opening Scene")
    );
    let section_scene = reopened
        .list_scenes(false)
        .unwrap()
        .into_iter()
        .find(|scene| scene.scene.title == "Section Scene")
        .expect("scene inserted from the selected Section is persisted");
    assert_eq!(section_scene.chapter_id, Some(section));
}

#[cfg(target_os = "linux")]
#[test]
fn production_menu_authoring_workflow_creates_edits_and_links_manuscript_documents() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Authoring Audit Project");
    WriterApp::create_project(&project, "Authoring Audit Project").unwrap();
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("authoring-audit")
        .output()
        .expect("run the production authoring-audit PTY workflow");
    assert!(
        result.status.success(),
        "production authoring audit failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.get_project().unwrap().book_type,
        story_core::BookType::Nonfiction
    );
    let nodes = reopened.list_structural_nodes().unwrap();
    let section = nodes.iter().find(|node| node.title == "Part One").unwrap();
    let chapter = nodes
        .iter()
        .find(|node| node.title == "Chapter One")
        .unwrap();
    assert_eq!(chapter.parent_id, Some(section.id));
    let scenes = reopened.list_scenes(false).unwrap();
    let opening = scenes
        .iter()
        .find(|scene| scene.scene.title == "Opening")
        .unwrap();
    let discovery = scenes
        .iter()
        .find(|scene| scene.scene.title == "Discovery")
        .unwrap();
    assert!(reopened.scene_is_included(opening.scene.id).unwrap());
    assert_eq!(opening.chapter_id, Some(chapter.id));
    assert_eq!(
        reopened.load_scene_text(opening.scene.id).unwrap().0,
        "The map revealed a hidden pass."
    );
    let links = reopened
        .outgoing_links(story_core::EntityRef::Scene(opening.scene.id))
        .unwrap();
    assert_eq!(links.len(), 2);
    let cross_reference = links
        .iter()
        .find(|link| link.label == "Read onward")
        .expect("the Insert menu cross-reference persists as a Story Link");
    let source_anchor_id = cross_reference
        .source_anchor
        .expect("selected source prose is retained as a passage anchor");
    assert!(
        reopened
            .list_passage_anchors(opening.scene.id)
            .unwrap()
            .iter()
            .any(|anchor| anchor.id == source_anchor_id && anchor.quote == "hidden pass.")
    );
    let target_anchor_id = cross_reference
        .target_anchor
        .expect("the destination phrase is retained as a passage anchor");
    assert!(
        reopened
            .list_passage_anchors(discovery.scene.id)
            .unwrap()
            .iter()
            .any(|anchor| anchor.id == target_anchor_id && anchor.quote == "sealed letter")
    );
    assert!(links.iter().any(|link| {
        link.kind == story_core::LinkKind::Navigates
            && link.target == story_core::EntityRef::Scene(discovery.scene.id)
            && link.label == "Read onward"
    }));
    let artifact = reopened
        .compile_artifact_with_profile(
            story_document::CompileFormat::Markdown,
            false,
            story_document::BookDesign::TradePaperback.profile(),
        )
        .unwrap();
    let compiled = String::from_utf8(artifact.bytes).unwrap();
    assert!(
        compiled.contains("# Cross-references"),
        "generated reference content is missing: {compiled}"
    );
    assert!(
        compiled.contains("[hidden pass.](#wide-xref-")
            && compiled.contains(" — Read onward: [Discovery](#wide-xref-target-"),
        "generated reference does not resolve the source and target: {compiled}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn structural_undo_and_redo_work_from_outline_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Structural Undo Project");
    let mut app = WriterApp::create_project(&project, "Structural Undo Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY structural undo/redo workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("chapter-removal-undo-redo")
        .output()
        .expect("run the structural undo/redo Linux PTY workflow");
    assert!(
        result.status.success(),
        "structural undo/redo PTY workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let removed = reopened.get_scene(scene).unwrap();
    assert!(removed.scene.archived);
    assert_eq!(removed.chapter_id, Some(chapter));
    assert!(reopened.list_structural_nodes().unwrap().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn populated_chapter_removal_can_rehome_scenes_to_a_selected_chapter_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Chapter Rehome Project");
    let mut app = WriterApp::create_project(&project, "Chapter Rehome Project").unwrap();
    let source = app.create_chapter(None, "Opening", 0).unwrap();
    let target = app.create_chapter(None, "Destination", 1).unwrap();
    let scene = app.create_scene(source, "Arrival", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The traveler arrives.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY chapter-rehome workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("chapter-removal-target")
        .output()
        .expect("run the Linux PTY chapter-rehome workflow");
    assert!(
        result.status.success(),
        "PTY chapter-rehome workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(target));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
    let compiled = String::from_utf8(
        reopened
            .compile_artifact(story_document::CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    assert!(compiled.contains("Destination"));
    assert!(compiled.contains("The traveler arrives."));

    reopened.restore_latest_structural_removal(source).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(source));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn cancelling_populated_chapter_removal_preserves_hierarchy_and_prose_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::ContentUnitKind;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Chapter Cancellation Project");
    let mut app = WriterApp::create_project(&project, "Chapter Cancellation Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let (_, scene_hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&scene_hash), "The traveler arrives.")
        .unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Chapter prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&prose_hash), "The road was quiet.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY chapter-removal cancellation: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("chapter-removal-cancel")
        .output()
        .expect("run the Linux PTY chapter-removal cancellation workflow");
    assert!(
        result.status.success(),
        "PTY chapter-removal cancellation failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
    assert!(!reopened.get_content_unit(prose).unwrap().archived);
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "The road was quiet."
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapter && node.title == "Opening")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn populated_chapter_subtree_deletion_is_recoverable_through_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{
        ContentUnitKind, EntityRef, LinkKind, ParticipationRole, ScenePlotline, StoryLink,
        WordAttributionPolicy,
    };
    use story_document::CompileFormat;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Chapter Removal Project");
    let mut app = WriterApp::create_project(&project, "Chapter Removal Project").unwrap();
    let chapter = app.create_chapter(None, "Opening", 0).unwrap();
    let scene = app.create_scene(chapter, "Arrival", 0).unwrap();
    let nested_section = app
        .create_structural_node_under_scene(
            scene,
            story_core::NodeKind::Section,
            "Scene-owned section",
            0,
        )
        .unwrap();
    let nested_scene = app.create_scene(nested_section, "Nested scene", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "The traveler arrives.")
        .unwrap();
    let (_, nested_hash) = app.load_scene_text(nested_scene).unwrap();
    app.save_scene_text(
        nested_scene,
        Some(&nested_hash),
        "The second passage follows.",
    )
    .unwrap();
    let snapshot = app
        .create_snapshot(scene, "Before chapter removal")
        .unwrap();
    let anchor = app
        .create_passage_anchor(scene, 0, 3, "The", "", " traveler")
        .unwrap();
    let character = app.create_character("Mara").unwrap();
    app.link_character(scene, character, ParticipationRole::Major)
        .unwrap();
    let plotline = app.create_plotline("The journey").unwrap();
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
    let event = app.add_event("Arrival", "day 1").unwrap();
    app.link_event(scene, event, "depicts").unwrap();
    let link = StoryLink {
        id: story_core::LinkId::new(),
        source: EntityRef::Scene(scene),
        source_anchor: Some(anchor),
        target: EntityRef::Character(character),
        target_anchor: None,
        kind: LinkKind::Related,
        label: "Mara's arrival".into(),
    };
    app.create_story_link(&link).unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::ChapterBody,
            "Opening prose",
            Some(chapter),
            0,
            None,
        )
        .unwrap();
    let (_, prose_hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&prose_hash), "A chapter introduction.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY subtree-deletion workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("chapter-removal-delete")
        .output()
        .expect("run the Linux PTY chapter-subtree deletion workflow");
    assert!(
        result.status.success(),
        "PTY chapter-subtree deletion workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    assert!(reopened.list_scenes(false).unwrap().is_empty());
    assert!(
        reopened
            .list_archived_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == chapter)
    );
    assert!(reopened.get_content_unit(prose).unwrap().archived);
    assert!(reopened.get_scene(nested_scene).unwrap().scene.archived);
    let compiled = String::from_utf8(
        reopened
            .compile_artifact(CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    assert!(!compiled.contains("The traveler arrives."));
    assert!(!compiled.contains("A chapter introduction."));

    reopened.restore_latest_structural_removal(chapter).unwrap();
    assert_eq!(reopened.get_scene(scene).unwrap().chapter_id, Some(chapter));
    assert_eq!(
        reopened.get_scene(nested_scene).unwrap().chapter_id,
        Some(nested_section)
    );
    assert!(!reopened.get_content_unit(prose).unwrap().archived);
    assert_eq!(
        reopened.load_scene_text(scene).unwrap().0,
        "The traveler arrives."
    );
    assert_eq!(
        reopened.load_scene_text(nested_scene).unwrap().0,
        "The second passage follows."
    );
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "A chapter introduction."
    );
    assert_eq!(
        reopened.scene_character_analytics(scene).unwrap(),
        vec![(character.to_string(), "Mara".into(), "major".into())]
    );
    assert_eq!(
        reopened.scene_plotline_links(scene).unwrap()[0].plotline_id,
        plotline
    );
    assert_eq!(
        reopened.scene_event_links(scene).unwrap(),
        vec![(event, "depicts".into())]
    );
    assert_eq!(reopened.list_snapshots(scene).unwrap()[0].id, snapshot);
    assert_eq!(reopened.list_passage_anchors(scene).unwrap()[0].id, anchor);
    assert_eq!(
        reopened.outgoing_links(EntityRef::Scene(scene)).unwrap(),
        vec![link]
    );
}

#[cfg(target_os = "linux")]
#[test]
fn nested_scene_subtree_removal_and_restore_work_through_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Subtree Removal Project");
    let mut app = WriterApp::create_project(&project, "Scene Subtree Removal Project").unwrap();
    let root_scene = app.create_book_scene("Root Scene", 0).unwrap();
    let section = app
        .create_structural_node_under_scene(
            root_scene,
            story_core::NodeKind::Section,
            "Nested Section",
            0,
        )
        .unwrap();
    let nested_scene = app.create_scene(section, "Nested Scene", 0).unwrap();
    for (scene, text) in [
        (root_scene, "Root passage survives."),
        (nested_scene, "Nested passage survives."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
    }
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY recursive Scene removal workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("scene-subtree-removal")
        .output()
        .expect("run the Linux PTY recursive Scene removal workflow");
    assert!(
        result.status.success(),
        "recursive Scene removal PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 2);
    assert_eq!(
        reopened.get_scene(nested_scene).unwrap().parent_scene_id,
        None
    );
    assert_eq!(
        reopened.get_scene(nested_scene).unwrap().chapter_id,
        Some(section)
    );
    assert_eq!(
        reopened.load_scene_text(root_scene).unwrap().0,
        "Root passage survives."
    );
    assert_eq!(
        reopened.load_scene_text(nested_scene).unwrap().0,
        "Nested passage survives."
    );
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == section && node.parent_scene_id == Some(root_scene))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn nonfiction_section_subtree_deletion_preserves_owned_prose_for_recovery_in_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{BookType, ContentUnitKind, NodeKind};
    use story_document::CompileFormat;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Non-fiction Removal Project");
    let mut app =
        WriterApp::create_project_with_type(&project, "Field Guide", BookType::Nonfiction).unwrap();
    let parent = app
        .create_structural_node(None, NodeKind::Section, "Part One", 0)
        .unwrap();
    let section = app
        .create_structural_node(Some(parent), NodeKind::Section, "Old Heading", 0)
        .unwrap();
    let child = app
        .create_structural_node(Some(section), NodeKind::Section, "Subsection", 0)
        .unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Old Heading prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "Field notes under this heading.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!(
            "skipping Linux PTY non-fiction section-removal workflow: python3 is unavailable"
        );
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("section-removal-delete")
        .output()
        .expect("run the Linux PTY non-fiction section-removal workflow");
    assert!(
        result.status.success(),
        "PTY non-fiction section-removal workflow failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .list_archived_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == section)
    );
    assert!(
        !reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == child)
    );
    assert!(reopened.get_content_unit(prose).unwrap().archived);
    let compiled = String::from_utf8(
        reopened
            .compile_artifact(CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    assert!(!compiled.contains("Field notes under this heading."));

    reopened.restore_latest_structural_removal(section).unwrap();
    let restored_nodes = reopened.list_structural_nodes().unwrap();
    assert!(restored_nodes.iter().any(|node| node.id == section));
    assert_eq!(
        restored_nodes
            .iter()
            .find(|node| node.id == child)
            .unwrap()
            .parent_id,
        Some(section)
    );
    assert!(!reopened.get_content_unit(prose).unwrap().archived);
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Field notes under this heading."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn nonfiction_section_owned_prose_rehomes_through_a_real_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;
    use story_core::{BookType, ContentUnitKind, NodeKind};
    use story_document::CompileFormat;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Non-fiction Rehome Project");
    let mut app =
        WriterApp::create_project_with_type(&project, "Field Guide", BookType::Nonfiction).unwrap();
    let parent = app
        .create_structural_node(None, NodeKind::Section, "Part One", 0)
        .unwrap();
    let section = app
        .create_structural_node(Some(parent), NodeKind::Section, "Old Heading", 0)
        .unwrap();
    let child = app
        .create_structural_node(Some(section), NodeKind::Section, "Subsection", 0)
        .unwrap();
    let prose = app
        .create_content_unit(
            ContentUnitKind::SectionBody,
            "Old Heading prose",
            Some(section),
            0,
            None,
        )
        .unwrap();
    let (_, hash) = app.load_content_unit_text(prose).unwrap();
    app.save_content_unit_text(prose, Some(&hash), "Field notes stay in the manuscript.")
        .unwrap();
    drop(app);

    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("skipping Linux PTY non-fiction prose rehome workflow: python3 is unavailable");
        return;
    }
    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("section-removal-rehome")
        .output()
        .expect("run the Linux PTY non-fiction prose rehome workflow");
    assert!(
        result.status.success(),
        "PTY non-fiction prose rehome failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let mut reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .list_structural_nodes()
            .unwrap()
            .iter()
            .any(|node| node.id == child && node.parent_id == Some(parent))
    );
    let active_prose = reopened.get_content_unit(prose).unwrap();
    assert!(!active_prose.archived);
    assert_eq!(active_prose.parent_id, Some(parent));
    assert_eq!(active_prose.position, 0);
    let compiled = String::from_utf8(
        reopened
            .compile_artifact(CompileFormat::Markdown, false)
            .unwrap()
            .bytes,
    )
    .unwrap();
    assert!(compiled.contains("Field notes stay in the manuscript."));
    reopened.restore_latest_structural_removal(section).unwrap();
    let restored = reopened.get_content_unit(prose).unwrap();
    assert_eq!(restored.parent_id, Some(section));
    assert_eq!(restored.position, 0);
    assert_eq!(
        reopened.load_content_unit_text(prose).unwrap().0,
        "Field notes stay in the manuscript."
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scene_card_reference_uses_author_names_and_configured_status_through_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Scene Card Labels Project");
    let mut app = WriterApp::create_project(&project, "Scene Card Labels").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let pov = app.create_character("Mara Vale").unwrap();
    let mut record = app.get_scene(scene).unwrap().scene;
    record.pov_character = Some(pov);
    app.update_scene_metadata(&record).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("scene-card-pov")
        .env("WIDE_PTY_SCENE_ID", scene.to_string())
        .output()
        .expect("render the scene-card reference through the production Linux PTY");
    assert!(
        result.status.success(),
        "scene-card labels PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn macro_actions_are_discoverable_and_invokable_from_the_tools_menu_through_production_pty() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Macro Menu Project");
    let mut app = WriterApp::create_project(&project, "Macro Menu").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let _scene = app.create_scene(chapter, "Opening", 0).unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path())
        .arg("macro-menu")
        .output()
        .expect("open the Tools macro actions and invoke one through the production Linux PTY");
    assert!(
        result.status.success(),
        "Tools macro menu PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[cfg(target_os = "linux")]
#[test]
fn publication_endnotes_are_configurable_and_rendered_from_the_publish_menu() {
    let _guard = lock_pty_test();
    use std::process::Command;
    use story_app::WriterApp;

    if !Command::new("pandoc")
        .arg("--version")
        .output()
        .is_ok_and(|result| result.status.success())
    {
        eprintln!("skipping endnote PTY output inspection: pandoc is unavailable");
        return;
    }

    let root = tempfile::tempdir().unwrap();
    let project = root.path().join("Publication Endnotes Project");
    let mut app = WriterApp::create_project(&project, "Publication Endnotes").unwrap();
    let chapter = app.create_chapter(None, "Chapter One", 0).unwrap();
    let scene = app.create_scene(chapter, "The letter", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(
        scene,
        Some(&hash),
        "The clue was a letter.[^source]\n\n[^source]: Retrieved from the town archive.",
    )
    .unwrap();
    app.create_builtin_compile_configuration("notes", "ebook")
        .unwrap();
    drop(app);

    let harness = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pty_smoke.py");
    let result = Command::new("python3")
        .arg(harness)
        .arg(env!("CARGO_BIN_EXE_writers-ide-terminal"))
        .arg(&project)
        .arg(root.path().join("isolated-home"))
        .arg("publication-endnotes")
        .output()
        .expect("configure the note layout through the production Publish menu");
    assert!(
        result.status.success(),
        "publication endnote PTY failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    let recipe = reopened.get_compile_configuration("notes").unwrap();
    assert!(recipe.presentation.endnotes);
    let output = reopened.compile_configuration("notes", false).unwrap();
    assert_eq!(output.status, "success");
    let bytes = std::fs::read(project.join(&recipe.output)).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let endnote = (0..archive.len()).any(|index| {
        let mut file = archive.by_index(index).unwrap();
        if !file.name().ends_with(".xhtml") {
            return false;
        }
        let mut body = String::new();
        std::io::Read::read_to_string(&mut file, &mut body).unwrap();
        body.contains("footnotes-end-of-document")
            && body.contains("Retrieved from the town archive.")
    });
    assert!(endnote, "compiled EPUB omitted the saved endnote section");
}
