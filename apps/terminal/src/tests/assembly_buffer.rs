use super::*;

#[test]
fn continuous_assembly_buffer_round_trips_scene_text_and_rejects_marker_damage() {
    let draft_id = story_core::AssemblyDraftId::new();
    let first = SceneId::new();
    let second = SceneId::new();
    let draft = story_core::AssemblyDraft {
        id: draft_id,
        assembly_id: story_core::AssemblyId::new(),
        project_id: story_core::ProjectId::new(),
        created_at: String::new(),
        items: vec![
            story_core::AssemblyDraftItem {
                scene_id: first,
                expected_hash: "a".into(),
                text: "Opening line\nSecond line".into(),
            },
            story_core::AssemblyDraftItem {
                scene_id: second,
                expected_hash: "b".into(),
                text: String::new(),
            },
        ],
    };
    let rendered = format_assembly_draft(&draft);
    assert_eq!(
        parse_assembly_draft(&draft, &rendered).unwrap(),
        vec![
            (first, "Opening line\nSecond line".into()),
            (second, String::new())
        ]
    );
    let edited = rendered.replace("Opening line", "Revised opening");
    assert_eq!(
        parse_assembly_draft(&draft, &edited).unwrap()[0].1,
        "Revised opening\nSecond line"
    );
    assert!(
        parse_assembly_draft(
            &draft,
            &rendered.replace(&assembly_scene_marker(draft_id, first), "removed marker")
        )
        .is_err()
    );
}
