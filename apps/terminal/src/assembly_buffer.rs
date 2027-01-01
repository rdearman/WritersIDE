use story_core::SceneId;

pub(super) fn assembly_scene_marker(draft: story_core::AssemblyDraftId, scene: SceneId) -> String {
    format!("<!-- WI-ASSEMBLY-DRAFT:{draft}:SCENE:{scene} -->")
}

pub(super) fn format_assembly_draft(draft: &story_core::AssemblyDraft) -> String {
    draft
        .items
        .iter()
        .map(|item| {
            format!(
                "{}\n{}",
                assembly_scene_marker(draft.id, item.scene_id),
                item.text
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(super) fn parse_assembly_draft(
    draft: &story_core::AssemblyDraft,
    text: &str,
) -> Result<Vec<(SceneId, String)>, Box<dyn std::error::Error>> {
    let lines = text.split('\n').collect::<Vec<_>>();
    let markers = draft
        .items
        .iter()
        .map(|item| assembly_scene_marker(draft.id, item.scene_id))
        .collect::<Vec<_>>();
    let mut result = Vec::with_capacity(draft.items.len());
    let mut cursor = 0;
    for (index, item) in draft.items.iter().enumerate() {
        if lines.get(cursor).copied() != Some(markers[index].as_str()) {
            return Err(format!(
                "expected stable scene marker for {} at buffer line {}",
                item.scene_id,
                cursor + 1
            )
            .into());
        }
        cursor += 1;
        let end = if index + 1 < markers.len() {
            (cursor..lines.len())
                .find(|line| lines[*line] == markers[index + 1])
                .ok_or("next assembly scene marker is missing or out of order")?
        } else {
            if lines[cursor..]
                .iter()
                .any(|line| markers.iter().any(|marker| line == marker))
            {
                return Err("assembly scene markers are duplicated or out of order".into());
            }
            lines.len()
        };
        let mut section = lines[cursor..end].to_vec();
        if index + 1 < markers.len() && section.last() == Some(&"") {
            section.pop();
        }
        result.push((item.scene_id, section.join("\n")));
        cursor = end;
    }
    if result.len() != draft.items.len() {
        return Err("assembly buffer is incomplete".into());
    }
    Ok(result)
}
