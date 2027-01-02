use super::*;

#[test]
fn custom_field_rename_preserves_values_and_rejects_invalid_names() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let first = story_core::FieldId::new();
    let second = story_core::FieldId::new();
    for (id, name) in [(first, "Beat"), (second, "Note")] {
        app.define_custom_field(&story_core::CustomFieldDefinition {
            id,
            name: name.into(),
            field_type: story_core::FieldType::Text,
            required: false,
            default_value: None,
            enum_values: Vec::new(),
            reference_kind: None,
        })
        .unwrap();
    }
    app.set_custom_field(
        scene,
        first,
        &story_core::FieldValue::Text("The promise".into()),
    )
    .unwrap();

    app.rename_custom_field(first, "Turning point").unwrap();
    assert!(app.rename_custom_field(first, "").is_err());
    assert!(app.rename_custom_field(first, "Note").is_err());

    let definitions = app.list_custom_field_definitions().unwrap();
    assert!(
        definitions
            .iter()
            .any(|definition| definition.id == first && definition.name == "Turning point")
    );
    assert!(
        definitions
            .iter()
            .any(|definition| definition.id == second && definition.name == "Note")
    );
    assert_eq!(
        app.scene_custom_field_values(scene)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == first)
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Text("The promise".into()))
    );

    let reopened = WriterApp::open_project(&project).unwrap();
    assert!(
        reopened
            .list_custom_field_definitions()
            .unwrap()
            .iter()
            .any(|definition| definition.id == first && definition.name == "Turning point")
    );
    assert_eq!(
        reopened
            .scene_custom_field_values(scene)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == first)
            .and_then(|(_, value)| value),
        Some(story_core::FieldValue::Text("The promise".into()))
    );
}

#[test]
fn scene_participation_updates_are_atomic_and_validate_unique_pov() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let mara = app.create_character("Mara").unwrap();
    let orin = app.create_character("Orin").unwrap();
    let absent = app.create_character("Absent").unwrap();
    let original = [
        (mara, ParticipationRole::Major),
        (orin, ParticipationRole::Minor),
    ];
    app.set_scene_characters(scene, &original).unwrap();
    app.record_character_absence(scene, absent, "not present")
        .unwrap();

    assert!(
        app.set_scene_characters(
            scene,
            &[
                (mara, ParticipationRole::Major),
                (absent, ParticipationRole::Major),
            ],
        )
        .is_err()
    );
    assert!(
        app.set_scene_characters(
            scene,
            &[
                (mara, ParticipationRole::Pov),
                (orin, ParticipationRole::Pov),
            ],
        )
        .is_err()
    );
    assert!(
        app.set_scene_characters(
            scene,
            &[
                (mara, ParticipationRole::Major),
                (mara, ParticipationRole::Minor),
            ],
        )
        .is_err()
    );

    let unchanged = app.scene_character_analytics(scene).unwrap();
    assert_eq!(unchanged.len(), 2);
    assert!(
        unchanged
            .iter()
            .any(|(_, name, role)| name == "Mara" && role == "major")
    );
    assert!(
        unchanged
            .iter()
            .any(|(_, name, role)| name == "Orin" && role == "minor")
    );

    app.set_scene_characters(
        scene,
        &[
            (mara, ParticipationRole::Pov),
            (orin, ParticipationRole::Major),
        ],
    )
    .unwrap();
    let updated = app.scene_character_analytics(scene).unwrap();
    assert!(
        updated
            .iter()
            .any(|(_, name, role)| name == "Mara" && role == "pov")
    );
    assert!(
        updated
            .iter()
            .any(|(_, name, role)| name == "Orin" && role == "major")
    );

    app.set_scene_characters(scene, &[(orin, ParticipationRole::Minor)])
        .unwrap();
    let cleared = app.scene_character_analytics(scene).unwrap();
    assert_eq!(cleared.len(), 1);
    assert_eq!(cleared[0].1, "Orin");
    assert_eq!(cleared[0].2, "minor");
}

#[test]
fn character_profile_use_cases_validate_and_persist_fields_and_aliases() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Novel"), "Novel").unwrap();
    let id = app.create_character("Mara Venn").unwrap();
    app.set_character_field(id, "preferred_name", "Mara")
        .unwrap();
    app.set_character_field(id, "goals", "Find the atlas")
        .unwrap();
    let plotline = app.create_plotline("The Missing Atlas").unwrap();
    app.set_character_field(id, "role", "Walk-on").unwrap();
    app.set_character_field(id, "primary_plotline_id", "The Missing Atlas")
        .unwrap();
    app.add_character_alias(id, "The Cartographer").unwrap();
    assert!(app.add_character_alias(id, "the cartographer").is_err());
    app.set_character_aliases(
        id,
        &["  The Cartographer  ".into(), "Mapmaker".into(), "".into()],
    )
    .unwrap();
    assert!(
        app.set_character_aliases(id, &["Mara".into(), " mara ".into()])
            .is_err()
    );
    app.remove_character_alias(id, "THE CARTOGRAPHER").unwrap();
    assert!(app.remove_character_alias(id, "unknown").is_err());
    assert!(app.set_character_field(id, "unknown", "value").is_err());
    let character = app.get_character(id).unwrap();
    assert_eq!(character.preferred_name, "Mara");
    assert_eq!(character.goals, "Find the atlas");
    assert_eq!(character.role, "walk_on");
    assert_eq!(character.primary_plotline_id, Some(plotline));
    assert_eq!(character.aliases, vec!["Mapmaker"]);
    drop(app);
    let app = WriterApp::open_project(dir.path().join("Novel")).unwrap();
    assert_eq!(app.get_character(id).unwrap(), character);
}

#[test]
fn plugin_character_batch_is_atomic_and_has_one_guarded_undo_redo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let character = |name: &str| Character {
        id: CharacterId::new(),
        full_name: name.into(),
        preferred_name: name.into(),
        aliases: Vec::new(),
        description: String::new(),
        background: String::new(),
        goals: String::new(),
        motivations: String::new(),
        secrets: String::new(),
        internal_conflict: String::new(),
        external_conflict: String::new(),
        status: "active".into(),
        role: "supporting".into(),
        public_mask: String::new(),
        vulnerability: String::new(),
        moral_boundary: String::new(),
        notes: String::new(),
        primary_plotline_id: None,
    };
    let first = character("Mara Venn");
    let second = character("Ivo Sorn");

    let invalid = Character {
        id: first.id,
        full_name: "Duplicate identity".into(),
        ..character("Duplicate identity")
    };
    assert!(
        app.create_character_records_from_plugin(&[first.clone(), invalid])
            .is_err()
    );
    assert!(app.list_characters().unwrap().is_empty());
    assert!(!app.can_undo_plugin_character_creation());

    let ids = app
        .create_character_records_from_plugin(&[first.clone(), second.clone()])
        .unwrap();
    assert_eq!(ids, vec![first.id, second.id]);
    assert_eq!(app.list_characters().unwrap().len(), 2);
    assert_eq!(
        app.undo_plugin_character_creation().unwrap(),
        Some(first.id)
    );
    assert!(app.get_character(first.id).is_err());
    assert!(app.get_character(second.id).is_err());
    assert!(app.can_redo_plugin_character_creation());
    assert_eq!(
        app.redo_plugin_character_creation().unwrap(),
        Some(first.id)
    );
    assert_eq!(app.get_character(first.id).unwrap(), first);
    assert_eq!(app.get_character(second.id).unwrap(), second);
}

#[test]
fn external_character_service_creation_supports_conflict_checked_undo_and_redo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let faction = CustomFieldDefinition {
        id: FieldId::new(),
        name: "Faction".into(),
        field_type: FieldType::Enum,
        required: false,
        default_value: Some(FieldValue::Enum("Unassigned".into())),
        enum_values: vec!["Unassigned".into(), "Harbour Office".into()],
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&faction, &[CustomFieldOwnerKind::Character])
        .unwrap();
    let character = Character {
        id: CharacterId::new(),
        full_name: "Nadia Vale".into(),
        preferred_name: "Nadia".into(),
        aliases: vec!["The Keeper".into()],
        description: "Archivist".into(),
        background: "Raised near the harbour".into(),
        goals: "Find the ledger".into(),
        motivations: "Protect her family".into(),
        secrets: String::new(),
        internal_conflict: String::new(),
        external_conflict: String::new(),
        status: "active".into(),
        role: "supporting".into(),
        public_mask: String::new(),
        vulnerability: String::new(),
        moral_boundary: String::new(),
        notes: String::new(),
        primary_plotline_id: None,
    };
    let id = app.create_character_record(&character).unwrap();
    assert_eq!(id, character.id);
    assert_eq!(app.get_character(id).unwrap(), character);
    assert!(app.can_undo_plugin_character_creation());

    assert_eq!(app.undo_plugin_character_creation().unwrap(), Some(id));
    assert!(app.get_character(id).is_err());
    assert!(app.can_redo_plugin_character_creation());

    assert_eq!(app.redo_plugin_character_creation().unwrap(), Some(id));
    assert_eq!(app.get_character(id).unwrap(), character);
    app.set_custom_field_for_owner(
        CustomFieldOwner::Character(id),
        faction.id,
        &FieldValue::Enum("Harbour Office".into()),
    )
    .unwrap();
    assert!(app.undo_plugin_character_creation().is_err());
    assert_eq!(
        app.custom_field_values_for_owner(CustomFieldOwner::Character(id))
            .unwrap()[0]
            .1,
        Some(FieldValue::Enum("Harbour Office".into()))
    );

    let mut edited = character.clone();
    edited.goals = "Protect the ledger".into();
    app.update_character(&edited).unwrap();
    assert!(app.undo_plugin_character_creation().is_err());
    assert_eq!(app.get_character(id).unwrap(), edited);
}

#[test]
fn external_character_association_has_conflict_checked_undo_and_redo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let existing = app.create_character("Existing").unwrap();
    let added = app.create_character("Added").unwrap();
    app.link_character(scene, existing, ParticipationRole::Major)
        .unwrap();

    assert!(app.associate_character_from_plugin(scene, added).unwrap());
    assert_eq!(app.scene_character_participation(scene).unwrap().len(), 2);
    assert!(app.can_undo_plugin_character_association());
    assert_eq!(
        app.undo_plugin_character_association().unwrap(),
        Some(added)
    );
    assert_eq!(
        app.scene_character_participation(scene).unwrap(),
        vec![(existing, ParticipationRole::Major)]
    );
    assert!(app.can_redo_plugin_character_association());
    assert_eq!(
        app.redo_plugin_character_association().unwrap(),
        Some(added)
    );
    assert_eq!(app.scene_character_participation(scene).unwrap().len(), 2);

    let other = app.create_character("Other").unwrap();
    app.link_character(scene, other, ParticipationRole::Minor)
        .unwrap();
    assert!(app.undo_plugin_character_association().is_err());
    assert_eq!(app.scene_character_participation(scene).unwrap().len(), 3);
}

#[test]
fn external_character_association_batch_is_atomic_and_conflict_checked() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Scene", 0).unwrap();
    let existing = app.create_character("Existing").unwrap();
    let mara = app.create_character("Mara Venn").unwrap();
    let nadia = app.create_character("Nadia Vale").unwrap();
    app.link_character(scene, existing, ParticipationRole::Major)
        .unwrap();

    assert_eq!(
        app.associate_characters_from_plugin(scene, &[mara, nadia])
            .unwrap(),
        Some(mara)
    );
    assert_eq!(app.scene_character_participation(scene).unwrap().len(), 3);
    assert_eq!(
        app.scene_character_participation(scene)
            .unwrap()
            .iter()
            .filter(|(id, role)| {
                (*id == mara || *id == nadia) && *role == ParticipationRole::Mentioned
            })
            .count(),
        2
    );
    assert_eq!(app.undo_plugin_character_association().unwrap(), Some(mara));
    assert_eq!(
        app.scene_character_participation(scene).unwrap(),
        vec![(existing, ParticipationRole::Major)]
    );
    assert_eq!(app.redo_plugin_character_association().unwrap(), Some(mara));
    assert_eq!(app.scene_character_participation(scene).unwrap().len(), 3);

    let before = app.scene_character_participation(scene).unwrap();
    let ivo = app.create_character("Ivo").unwrap();
    assert!(
        app.associate_characters_from_plugin(scene, &[mara, ivo])
            .is_err()
    );
    assert_eq!(app.scene_character_participation(scene).unwrap(), before);

    let other = app.create_character("Other").unwrap();
    app.link_character(scene, other, ParticipationRole::Minor)
        .unwrap();
    assert!(app.undo_plugin_character_association().is_err());
    assert_eq!(app.scene_character_participation(scene).unwrap().len(), 4);
}

#[test]
fn external_character_relationship_updates_one_direction_with_conflict_checked_undo_redo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mara = app.create_character("Mara Venn").unwrap();
    let orin = app.create_character("Orin Hale").unwrap();
    let reverse = CharacterRelationship {
        source_character_id: orin,
        target_character_id: mara,
        public_relationship: "colleagues".into(),
        private_attitude: "Orin trusts Mara".into(),
        hidden_agenda: String::new(),
        leverage: String::new(),
        trust: Some(60),
        notes: String::new(),
    };
    app.set_character_relationship(&reverse).unwrap();
    let forward = CharacterRelationship {
        source_character_id: mara,
        target_character_id: orin,
        public_relationship: "former colleagues".into(),
        private_attitude: "Mara distrusts Orin".into(),
        hidden_agenda: "Protect the atlas".into(),
        leverage: "Knows his old route".into(),
        trust: Some(-35),
        notes: "Synthetic external plugin proposal".into(),
    };
    app.set_character_relationship_from_plugin(&forward)
        .unwrap();
    assert!(
        app.character_relationships(mara)
            .unwrap()
            .contains(&forward)
    );
    assert!(
        app.character_relationships(orin)
            .unwrap()
            .contains(&reverse)
    );
    assert!(app.can_undo_plugin_character_relationship());
    assert!(app.undo_plugin_character_relationship().unwrap());
    assert!(
        !app.character_relationships(mara)
            .unwrap()
            .contains(&forward)
    );
    assert!(
        app.character_relationships(orin)
            .unwrap()
            .contains(&reverse)
    );
    assert!(app.can_redo_plugin_character_relationship());
    assert!(app.redo_plugin_character_relationship().unwrap());
    assert!(
        app.character_relationships(mara)
            .unwrap()
            .contains(&forward)
    );

    let mut author_edit = forward.clone();
    author_edit.private_attitude = "Mara is cautiously curious".into();
    app.set_character_relationship(&author_edit).unwrap();
    assert!(app.undo_plugin_character_relationship().is_err());
    let current_forward =
        app.character_relationships(mara)
            .unwrap()
            .into_iter()
            .find(|relationship| {
                relationship.source_character_id == mara && relationship.target_character_id == orin
            });
    assert_eq!(
        current_forward,
        Some(author_edit),
        "conflict refusal must preserve the author's later directional edit"
    );
}

#[test]
fn external_relationship_batch_has_one_atomic_conflict_checked_undo_redo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let mara = app.create_character("Mara Venn").unwrap();
    let orin = app.create_character("Orin Hale").unwrap();
    let nadia = app.create_character("Nadia Vale").unwrap();
    let forward = CharacterRelationship {
        source_character_id: mara,
        target_character_id: orin,
        public_relationship: "former colleagues".into(),
        private_attitude: "Mara distrusts Orin".into(),
        hidden_agenda: String::new(),
        leverage: String::new(),
        trust: Some(-35),
        notes: String::new(),
    };
    let reciprocal = CharacterRelationship {
        source_character_id: orin,
        target_character_id: mara,
        public_relationship: "colleagues".into(),
        private_attitude: "Orin trusts Mara".into(),
        hidden_agenda: String::new(),
        leverage: String::new(),
        trust: Some(60),
        notes: String::new(),
    };
    let second_pair = CharacterRelationship {
        source_character_id: nadia,
        target_character_id: mara,
        public_relationship: "protective".into(),
        private_attitude: String::new(),
        hidden_agenda: String::new(),
        leverage: String::new(),
        trust: Some(10),
        notes: String::new(),
    };

    app.set_character_relationships_from_plugin(&[
        forward.clone(),
        reciprocal.clone(),
        second_pair.clone(),
    ])
    .unwrap();
    assert!(app.can_undo_plugin_character_relationship());
    assert!(
        app.character_relationships(mara)
            .unwrap()
            .contains(&forward)
    );
    assert!(
        app.character_relationships(orin)
            .unwrap()
            .contains(&reciprocal)
    );
    assert!(
        app.character_relationships(nadia)
            .unwrap()
            .contains(&second_pair)
    );
    assert!(app.undo_plugin_character_relationship().unwrap());
    assert!(app.character_relationships(mara).unwrap().is_empty());
    assert!(app.character_relationships(orin).unwrap().is_empty());
    assert!(app.character_relationships(nadia).unwrap().is_empty());
    assert!(app.redo_plugin_character_relationship().unwrap());
    assert!(
        app.character_relationships(mara)
            .unwrap()
            .contains(&forward)
    );
    assert!(
        app.character_relationships(orin)
            .unwrap()
            .contains(&reciprocal)
    );
    assert!(
        app.character_relationships(nadia)
            .unwrap()
            .contains(&second_pair)
    );

    let mut author_edit = second_pair.clone();
    author_edit.private_attitude = "A later author change".into();
    app.set_character_relationship(&author_edit).unwrap();
    assert!(app.undo_plugin_character_relationship().is_err());
    assert!(
        app.character_relationships(mara)
            .unwrap()
            .contains(&forward)
    );
    assert!(
        app.character_relationships(orin)
            .unwrap()
            .contains(&reciprocal)
    );
    assert!(
        app.character_relationships(nadia)
            .unwrap()
            .contains(&author_edit)
    );
}

#[test]
fn external_character_dossier_update_has_field_scoped_undo_and_redo() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let id = app.create_character("Mara Venn").unwrap();
    let fields = BTreeMap::from([
        ("goals".into(), serde_json::json!("Find the hidden ledger")),
        ("primary_plotline_id".into(), serde_json::Value::Null),
    ]);

    let preview = app.preview_plugin_character_update(id, &fields).unwrap();
    assert_eq!(preview.goals, "Find the hidden ledger");
    assert!(app.get_character(id).unwrap().goals.is_empty());
    app.update_character_from_plugin(id, &fields).unwrap();
    assert_eq!(
        app.get_character(id).unwrap().goals,
        "Find the hidden ledger"
    );

    app.set_character_field(id, "background", "A later author edit")
        .unwrap();
    assert!(app.undo_plugin_character_update().unwrap());
    let undone = app.get_character(id).unwrap();
    assert!(undone.goals.is_empty());
    assert_eq!(undone.background, "A later author edit");

    assert!(app.redo_plugin_character_update().unwrap());
    let redone = app.get_character(id).unwrap();
    assert_eq!(redone.goals, "Find the hidden ledger");
    assert_eq!(redone.background, "A later author edit");

    app.set_character_field(id, "goals", "Changed by author")
        .unwrap();
    assert!(app.undo_plugin_character_update().is_err());
    assert_eq!(app.get_character(id).unwrap().goals, "Changed by author");
}

#[test]
fn external_plugin_custom_metadata_update_is_typed_and_conflict_checked() {
    let directory = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(directory.path().join("Novel"), "Novel").unwrap();
    let character = app.create_character("Mara Venn").unwrap();
    let definition = CustomFieldDefinition {
        id: FieldId::new(),
        name: "Faction".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    };
    app.define_custom_field_for_owners(&definition, &[CustomFieldOwnerKind::Character])
        .unwrap();
    let owner = CustomFieldOwner::Character(character);
    app.set_custom_field_for_owner(
        owner,
        definition.id,
        &FieldValue::Text("Harbour Office".into()),
    )
    .unwrap();

    let (resolved, before, after) = app
        .preview_plugin_custom_metadata(
            owner,
            definition.id,
            Some(FieldValue::Text("Tower Guard".into())),
        )
        .unwrap();
    assert_eq!(resolved, definition);
    assert_eq!(before, Some(FieldValue::Text("Harbour Office".into())));
    assert_eq!(after, Some(FieldValue::Text("Tower Guard".into())));
    app.set_custom_metadata_from_plugin(owner, definition.id, after)
        .unwrap();
    assert_eq!(
        app.custom_field_values_for_owner(owner).unwrap()[0].1,
        Some(FieldValue::Text("Tower Guard".into()))
    );
    assert!(app.undo_plugin_custom_metadata().unwrap());
    assert_eq!(
        app.custom_field_values_for_owner(owner).unwrap()[0].1,
        Some(FieldValue::Text("Harbour Office".into()))
    );
    assert!(app.redo_plugin_custom_metadata().unwrap());
    assert_eq!(
        app.custom_field_values_for_owner(owner).unwrap()[0].1,
        Some(FieldValue::Text("Tower Guard".into()))
    );
    app.set_custom_field_for_owner(
        owner,
        definition.id,
        &FieldValue::Text("Later author edit".into()),
    )
    .unwrap();
    assert!(app.undo_plugin_custom_metadata().is_err());
    assert_eq!(
        app.custom_field_values_for_owner(owner).unwrap()[0].1,
        Some(FieldValue::Text("Later author edit".into()))
    );
    assert!(
        app.preview_plugin_custom_metadata(owner, definition.id, Some(FieldValue::Integer(4)),)
            .is_err()
    );
}

#[test]
fn location_incompatibility_rules_are_persisted_and_evaluated_read_only() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "One", 0).unwrap();
    let first = app.create_scene(chapter, "At the bridge", 0).unwrap();
    let second = app.create_scene(chapter, "In the vault", 1).unwrap();
    let character = app.create_character("Mara").unwrap();
    app.link_character(first, character, ParticipationRole::Major)
        .unwrap();
    app.link_character(second, character, ParticipationRole::Major)
        .unwrap();
    let bridge = app.create_location("Bridge").unwrap();
    let vault = app.create_location("Vault").unwrap();
    for (scene_id, location, start, end) in [(first, bridge, 0, 10), (second, vault, 5, 15)] {
        let mut scene = app.get_scene(scene_id).unwrap().scene;
        scene.start_location = Some(location);
        scene.start_time = StoryTime::exact(start);
        scene.end_time = StoryTime::exact(end);
        app.update_scene_metadata(&scene).unwrap();
    }
    let rule = LocationIncompatibilityRule {
        id: ContinuityRuleId::new(),
        first_location: bridge,
        second_location: vault,
        description: "Mara cannot be at both locations at once".into(),
        enabled: true,
    };
    app.add_location_incompatibility_rule(&rule).unwrap();
    assert_eq!(
        app.inspect_location_incompatibilities().unwrap()[0].status,
        story_analysis::LocationRuleFindingStatus::DefiniteConflict
    );
    let mut disabled = rule.clone();
    disabled.enabled = false;
    app.update_location_incompatibility_rule(&disabled).unwrap();
    assert!(app.inspect_location_incompatibilities().unwrap().is_empty());
    app.update_location_incompatibility_rule(&rule).unwrap();
    drop(app);
    let reopened = WriterApp::open_project(project).unwrap();
    let reopened_rules = reopened.list_location_incompatibility_rules().unwrap();
    assert_eq!(reopened_rules.len(), 1);
    assert_eq!(reopened_rules[0].id, rule.id);
    assert!(
        (reopened_rules[0].first_location == bridge && reopened_rules[0].second_location == vault)
            || (reopened_rules[0].first_location == vault
                && reopened_rules[0].second_location == bridge)
    );
    assert_eq!(
        reopened.inspect_location_incompatibilities().unwrap().len(),
        1
    );
}

#[test]
fn confirmed_mention_appearances_are_cross_scene_and_do_not_create_presence() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = WriterApp::create_project(dir.path().join("Mentions"), "Mentions").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let object = app
        .create_story_object("Silver Key", "A small key.")
        .unwrap();
    for (scene, text) in [
        (first, "Mara found the Silver Key."),
        (second, "The Silver Key was missing."),
    ] {
        let (_, hash) = app.load_scene_text(scene).unwrap();
        app.save_scene_text(scene, Some(&hash), text).unwrap();
        let records = app.list_scene_mentions(scene).unwrap();
        let mention = records
            .iter()
            .find(|mention| mention.quote == "Silver Key")
            .unwrap();
        app.confirm_scene_mention(mention.id, MentionEntityKind::Object, &object.to_string())
            .unwrap();
    }
    let appearances = app
        .confirmed_entity_mention_appearances(MentionEntityKind::Object, &object.to_string())
        .unwrap();
    assert_eq!(
        appearances
            .iter()
            .map(|item| item.scene_id)
            .collect::<Vec<_>>(),
        [first, second]
    );
    let first_analysis = app
        .analytics_dataset()
        .unwrap()
        .into_iter()
        .find(|row| row.scene_id == first.to_string())
        .unwrap();
    assert!(first_analysis.characters.is_empty());
}
