use super::*;

#[test]
fn splitting_a_scene_preserves_formatted_passages_order_metadata_and_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let source = "First **bold** passage.\n\nSelected title and the second _scene_ passage.";
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), source).unwrap();
    let mut metadata = app.get_scene_metadata(scene).unwrap();
    metadata.synopsis = "The shared planning context".into();
    metadata.target_words = Some(1200);
    app.update_scene_metadata(&metadata).unwrap();
    let (source, expected_hash) = app.load_scene_text(scene).unwrap();
    let selected = "Selected title";
    let selected_start = source.find(selected).unwrap();
    let selected_end = selected_start + selected.len();
    let prefix = &source[..selected_start];
    let suffix = &source[selected_end..];

    let (created, prefix_hash, suffix_hash) = app
        .split_scene_document(
            scene,
            &expected_hash,
            selected_end,
            selected,
            prefix,
            suffix,
        )
        .unwrap();

    assert_eq!(
        app.load_scene_text(scene).unwrap(),
        (prefix.into(), prefix_hash)
    );
    assert_eq!(
        app.load_scene_text(created).unwrap(),
        (suffix.into(), suffix_hash)
    );
    let created_metadata = app.get_scene_metadata(created).unwrap();
    assert_eq!(created_metadata.title, selected);
    assert_eq!(created_metadata.synopsis, "The shared planning context");
    let source_metadata = app.get_scene_metadata(scene).unwrap();
    let policy = app.effective_scene_word_count_policy(scene).unwrap();
    let prefix_words = u64::from(story_core::count_words_with_policy(prefix, policy));
    let suffix_words = u64::from(story_core::count_words_with_policy(suffix, policy));
    let expected_source_target = 1200 * prefix_words / (prefix_words + suffix_words);
    assert_eq!(source_metadata.target_words, Some(expected_source_target));
    assert_eq!(
        created_metadata.target_words,
        Some(1200 - expected_source_target)
    );
    assert_eq!(
        source_metadata.target_words.unwrap() + created_metadata.target_words.unwrap(),
        1200
    );
    let rows = app.list_scenes(false).unwrap();
    let order = rows
        .iter()
        .filter(|row| row.chapter_id == Some(chapter))
        .map(|row| row.scene.id)
        .collect::<Vec<_>>();
    assert_eq!(order, [scene, created]);
    assert!(
        app.list_snapshots(scene)
            .unwrap()
            .iter()
            .any(|snapshot| { snapshot.label == "Before splitting Scene document" })
    );

    drop(app);
    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(reopened.load_scene_text(scene).unwrap().0, prefix);
    assert_eq!(reopened.load_scene_text(created).unwrap().0, suffix);
    assert_eq!(
        reopened.get_scene_metadata(created).unwrap().title,
        selected
    );
    assert_eq!(
        reopened
            .get_scene_metadata(scene)
            .unwrap()
            .target_words
            .unwrap()
            + reopened
                .get_scene_metadata(created)
                .unwrap()
                .target_words
                .unwrap(),
        1200
    );
}

#[test]
fn splitting_a_scene_rejects_stale_or_invalid_boundaries_without_new_scene() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let scene = app.create_scene(chapter, "Opening", 0).unwrap();
    let (_, hash) = app.load_scene_text(scene).unwrap();
    app.save_scene_text(scene, Some(&hash), "A café passage.")
        .unwrap();
    let (source, current_hash) = app.load_scene_text(scene).unwrap();
    let before = app.list_scenes(false).unwrap().len();

    assert!(
        app.split_scene_document(scene, &hash, 2, "Next", "A ", "café passage.")
            .is_err()
    );
    assert!(
        app.split_scene_document(
            scene,
            &current_hash,
            source.find('é').unwrap() + 1,
            "Next",
            "",
            ""
        )
        .is_err()
    );
    assert_eq!(app.list_scenes(false).unwrap().len(), before);
    assert_eq!(app.load_scene_text(scene).unwrap().0, source);
}

#[test]
fn merging_adjacent_scenes_requires_conflict_confirmation_and_preserves_content_associations() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "Opening", 0).unwrap();
    let second = app.create_scene(chapter, "Arrival", 1).unwrap();
    let trailing = app.create_scene(chapter, "Aftermath", 2).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "The **gate** opens.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Mara enters.")
        .unwrap();
    let mut first_metadata = app.get_scene_metadata(first).unwrap();
    first_metadata.synopsis = "The gate opens".into();
    first_metadata.target_words = Some(600);
    app.update_scene_metadata(&first_metadata).unwrap();
    let mut second_metadata = app.get_scene_metadata(second).unwrap();
    second_metadata.synopsis = "Mara arrives".into();
    second_metadata.purpose = "Introduce the witness".into();
    second_metadata.target_words = Some(400);
    app.update_scene_metadata(&second_metadata).unwrap();
    let mara = app.create_character("Mara Vale").unwrap();
    let len = app.create_character("Len Orin").unwrap();
    app.set_scene_characters(first, &[(mara, ParticipationRole::Pov)])
        .unwrap();
    app.set_scene_characters(second, &[(len, ParticipationRole::Pov)])
        .unwrap();
    let mut first_metadata = app.get_scene_metadata(first).unwrap();
    first_metadata.pov_character = Some(mara);
    app.update_scene_metadata(&first_metadata).unwrap();
    let mut second_metadata = app.get_scene_metadata(second).unwrap();
    second_metadata.pov_character = Some(len);
    app.update_scene_metadata(&second_metadata).unwrap();
    let private_note = FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: private_note,
        name: "Merge preservation note".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(
        second,
        private_note,
        &FieldValue::Text("keep this metadata".into()),
    )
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

    let conflicts = app.scene_merge_conflicts(&[first, second]).unwrap();
    assert!(conflicts.iter().any(|conflict| conflict == "synopsis"));
    assert!(conflicts.iter().any(|conflict| conflict == "POV character"));
    assert!(!conflicts.iter().any(|conflict| conflict == "purpose"));
    assert!(
        app.merge_scene_documents(&[first, second], &[first_hash, second_hash.clone()], false)
            .is_err()
    );
    assert_eq!(app.load_scene_text(first).unwrap().0, "The **gate** opens.");
    assert_eq!(app.load_scene_text(second).unwrap().0, "Mara enters.");

    let hashes = [
        app.load_scene_text(first).unwrap().1,
        app.load_scene_text(second).unwrap().1,
    ];
    assert_eq!(
        app.merge_scene_documents(&[first, second], &hashes, true)
            .unwrap(),
        first
    );
    assert_eq!(
        app.load_scene_text(first).unwrap().0,
        "The **gate** opens.\n\nMara enters."
    );
    assert_eq!(
        app.get_scene_metadata(first).unwrap().target_words,
        Some(1000)
    );
    assert_eq!(
        app.get_scene_metadata(first).unwrap().purpose,
        "Introduce the witness"
    );
    assert_eq!(
        app.get_scene_metadata(first).unwrap().pov_character,
        Some(mara)
    );
    assert_eq!(app.scene_character_participation(first).unwrap().len(), 2);
    assert_eq!(
        app.scene_character_participation(first)
            .unwrap()
            .iter()
            .find(|(id, _)| *id == mara)
            .unwrap()
            .1,
        ParticipationRole::Pov
    );
    assert_eq!(
        app.scene_character_participation(first)
            .unwrap()
            .iter()
            .find(|(id, _)| *id == len)
            .unwrap()
            .1,
        ParticipationRole::Major
    );
    assert_eq!(
        app.scene_custom_field_values(first)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == private_note)
            .unwrap()
            .1,
        Some(FieldValue::Text("keep this metadata".into()))
    );
    assert_eq!(app.scene_plotline_links(first).unwrap().len(), 1);
    assert_eq!(app.list_scenes(false).unwrap().len(), 2);
    assert!(
        app.list_scenes(true)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == second && record.scene.archived)
    );
    assert_eq!(app.load_scene_text(trailing).unwrap().0, "");
    drop(app);

    let reopened = WriterApp::open_project(&project).unwrap();
    assert_eq!(
        reopened.load_scene_text(first).unwrap().0,
        "The **gate** opens.\n\nMara enters."
    );
    assert_eq!(
        reopened.scene_character_participation(first).unwrap().len(),
        2
    );
    assert_eq!(reopened.list_scenes(false).unwrap().len(), 2);
}

#[test]
fn scene_merge_undo_and_redo_restore_source_identity_content_and_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Merge Undo");
    let mut app = WriterApp::create_project(&project, "Merge Undo").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "First passage.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Second passage.")
        .unwrap();
    let mut second_metadata = app.get_scene_metadata(second).unwrap();
    second_metadata.purpose = "Introduce the witness".into();
    second_metadata.target_words = Some(500);
    app.update_scene_metadata(&second_metadata).unwrap();
    let witness = app.create_character("Witness").unwrap();
    app.set_scene_characters(second, &[(witness, ParticipationRole::Major)])
        .unwrap();
    let field = FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: field,
        name: "Evidence".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(second, field, &FieldValue::Text("wet footprints".into()))
        .unwrap();

    let hashes = [
        app.load_scene_text(first).unwrap().1,
        app.load_scene_text(second).unwrap().1,
    ];
    app.merge_scene_documents(&[first, second], &hashes, true)
        .unwrap();
    assert!(app.has_scene_merge_undo());
    assert_eq!(app.list_scenes(false).unwrap().len(), 1);
    assert_eq!(
        app.load_scene_text(first).unwrap().0,
        "First passage.\n\nSecond passage."
    );

    assert_eq!(app.undo_last_scene_merge().unwrap(), Some(first));
    assert!(!app.has_scene_merge_undo());
    assert!(app.has_scene_merge_redo());
    let restored_scenes = app.list_scenes(false).unwrap();
    assert_eq!(restored_scenes.len(), 2);
    assert_eq!(
        restored_scenes
            .iter()
            .map(|record| record.scene.id)
            .collect::<Vec<_>>(),
        [first, second],
        "undo restores the original manuscript order"
    );
    assert_eq!(app.load_scene_text(first).unwrap().0, "First passage.");
    assert_eq!(app.load_scene_text(second).unwrap().0, "Second passage.");
    assert_eq!(
        app.get_scene_metadata(second).unwrap().purpose,
        "Introduce the witness"
    );
    assert_eq!(
        app.scene_character_participation(second).unwrap(),
        [(witness, ParticipationRole::Major)]
    );
    assert_eq!(
        app.scene_custom_field_values(second).unwrap()[0].1,
        Some(FieldValue::Text("wet footprints".into()))
    );

    assert_eq!(app.redo_last_scene_merge().unwrap(), Some(first));
    assert!(app.has_scene_merge_undo());
    assert!(!app.has_scene_merge_redo());
    assert_eq!(app.list_scenes(false).unwrap().len(), 1);
    assert_eq!(
        app.load_scene_text(first).unwrap().0,
        "First passage.\n\nSecond passage."
    );
}

#[test]
fn scene_merge_undo_refuses_to_overwrite_post_merge_edits() {
    let dir = tempfile::tempdir().unwrap();
    let mut app =
        WriterApp::create_project(dir.path().join("Merge Conflict"), "Merge Conflict").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "First passage.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Second passage.")
        .unwrap();
    let hashes = [
        app.load_scene_text(first).unwrap().1,
        app.load_scene_text(second).unwrap().1,
    ];
    app.merge_scene_documents(&[first, second], &hashes, true)
        .unwrap();
    let (_, merged_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&merged_hash), "Author's newer revision.")
        .unwrap();

    assert!(app.undo_last_scene_merge().is_err());
    assert_eq!(app.list_scenes(false).unwrap().len(), 1);
    assert_eq!(
        app.load_scene_text(first).unwrap().0,
        "Author's newer revision."
    );
    assert!(
        app.list_scenes(true)
            .unwrap()
            .iter()
            .any(|record| record.scene.id == second && record.scene.archived)
    );
}

#[test]
fn failed_scene_merge_restores_primary_metadata_and_all_associations() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("Novel");
    let mut app = WriterApp::create_project(&project, "Novel").unwrap();
    let chapter = app.create_chapter(None, "Chapter", 0).unwrap();
    let first = app.create_scene(chapter, "First", 0).unwrap();
    let second = app.create_scene(chapter, "Second", 1).unwrap();
    let (_, first_hash) = app.load_scene_text(first).unwrap();
    app.save_scene_text(first, Some(&first_hash), "First prose.")
        .unwrap();
    let (_, second_hash) = app.load_scene_text(second).unwrap();
    app.save_scene_text(second, Some(&second_hash), "Second prose.")
        .unwrap();

    let mara = app.create_character("Mara").unwrap();
    let len = app.create_character("Len").unwrap();
    app.set_scene_characters(first, &[(mara, ParticipationRole::Pov)])
        .unwrap();
    app.set_scene_characters(second, &[(len, ParticipationRole::Pov)])
        .unwrap();
    let first_plot = app.create_plotline("First plot").unwrap();
    let second_plot = app.create_plotline("Second plot").unwrap();
    app.set_scene_plotlines(
        first,
        &[ScenePlotline {
            plotline_id: first_plot,
            role: "setup".into(),
            share_basis_points: None,
        }],
        WordAttributionPolicy::EqualShare,
    )
    .unwrap();
    app.set_scene_plotlines(
        second,
        &[ScenePlotline {
            plotline_id: second_plot,
            role: "resolution".into(),
            share_basis_points: None,
        }],
        WordAttributionPolicy::EqualShare,
    )
    .unwrap();
    let first_event = app.add_event("First event", "").unwrap();
    let second_event = app.add_event("Second event", "").unwrap();
    app.link_event(first, first_event, "depicts").unwrap();
    app.link_event(second, second_event, "depends-on").unwrap();
    let note = FieldId::new();
    app.define_custom_field(&CustomFieldDefinition {
        id: note,
        name: "Merge rollback note".into(),
        field_type: FieldType::Text,
        required: false,
        default_value: None,
        enum_values: Vec::new(),
        reference_kind: None,
    })
    .unwrap();
    app.set_custom_field(second, note, &FieldValue::Text("only on second".into()))
        .unwrap();
    let mut second_metadata = app.get_scene_metadata(second).unwrap();
    second_metadata.purpose = "Second-only purpose".into();
    app.update_scene_metadata(&second_metadata).unwrap();

    let result = app.merge_scene_documents_with_hook(
        &[first, second],
        &[first_hash, second_hash],
        true,
        |stage| {
            if stage == "custom metadata" {
                Err(AppError::Domain("injected merge failure".into()))
            } else {
                Ok(())
            }
        },
    );
    assert!(result.is_err());
    assert_eq!(app.load_scene_text(first).unwrap().0, "First prose.");
    assert_eq!(app.load_scene_text(second).unwrap().0, "Second prose.");
    assert_eq!(app.get_scene_metadata(first).unwrap().purpose, "");
    assert_eq!(
        app.get_scene_metadata(second).unwrap().purpose,
        "Second-only purpose"
    );
    assert_eq!(
        app.scene_character_participation(first).unwrap(),
        [(mara, ParticipationRole::Pov)]
    );
    assert_eq!(
        app.scene_plotline_links(first)
            .unwrap()
            .iter()
            .map(|link| link.plotline_id)
            .collect::<Vec<_>>(),
        [first_plot]
    );
    assert_eq!(
        app.scene_event_links(first).unwrap(),
        [(first_event, "depicts".into())]
    );
    assert_eq!(
        app.scene_custom_field_values(first)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == note)
            .and_then(|(_, value)| value),
        None
    );
    assert_eq!(app.list_scenes(false).unwrap().len(), 2);
    assert_eq!(
        app.scene_character_participation(second).unwrap(),
        [(len, ParticipationRole::Pov)]
    );

    let first_hash = app.load_scene_text(first).unwrap().1;
    let second_hash = app.load_scene_text(second).unwrap().1;
    let result = app.merge_scene_documents_with_hook(
        &[first, second],
        &[first_hash, second_hash],
        true,
        |stage| {
            if stage == "archive" {
                Err(AppError::Domain("injected post-archive failure".into()))
            } else {
                Ok(())
            }
        },
    );
    assert!(result.is_err());
    assert_eq!(app.list_scenes(false).unwrap().len(), 2);
    assert_eq!(app.load_scene_text(first).unwrap().0, "First prose.");
    assert_eq!(app.load_scene_text(second).unwrap().0, "Second prose.");
    assert_eq!(
        app.scene_event_links(first).unwrap(),
        [(first_event, "depicts".into())]
    );
    assert_eq!(
        app.scene_character_participation(first).unwrap(),
        [(mara, ParticipationRole::Pov)]
    );
    assert_eq!(
        app.scene_plotline_links(first)
            .unwrap()
            .iter()
            .map(|link| link.plotline_id)
            .collect::<Vec<_>>(),
        [first_plot]
    );
    assert_eq!(
        app.scene_custom_field_values(first)
            .unwrap()
            .into_iter()
            .find(|(definition, _)| definition.id == note)
            .and_then(|(_, value)| value),
        None
    );
}
