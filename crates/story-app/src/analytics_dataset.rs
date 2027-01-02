//! Author-facing scene analysis dataset assembled from canonical project data.

use super::{Result, WriterApp};
use story_core::ParticipationRole;

impl WriterApp {
    pub fn analytics_dataset(&self) -> Result<Vec<story_analysis::SceneAnalysisInput>> {
        let mut result = Vec::new();
        let all_scenes = self.store.list_scenes(false)?;
        let scene_parents = all_scenes
            .iter()
            .map(|row| (row.scene.id, (row.chapter_id, row.parent_scene_id)))
            .collect::<std::collections::HashMap<_, _>>();
        let structural_nodes = self.store.list_structural_nodes()?;
        let structural_parents = structural_nodes
            .iter()
            .map(|node| (node.id, node.parent_id))
            .collect::<std::collections::HashMap<_, _>>();
        let locations = self
            .store
            .list_locations()?
            .into_iter()
            .map(|item| (item.id.to_string(), item.name))
            .collect::<std::collections::HashMap<_, _>>();
        let events = self
            .store
            .list_events()?
            .into_iter()
            .map(|item| (item.id.to_string(), item.title))
            .collect::<std::collections::HashMap<_, _>>();
        for row in all_scenes {
            let mut structural_path = Vec::new();
            let mut visited_nodes = std::collections::HashSet::new();
            let mut structural_id = row.chapter_id;
            let mut parent_scene_id = row.parent_scene_id;
            while structural_id.is_none()
                && let Some(parent_scene) = parent_scene_id
            {
                if let Some((parent_structure, next_parent_scene)) =
                    scene_parents.get(&parent_scene)
                {
                    structural_id = *parent_structure;
                    parent_scene_id = *next_parent_scene;
                } else {
                    break;
                }
            }
            while let Some(node_id) = structural_id {
                if !visited_nodes.insert(node_id) {
                    break;
                }
                structural_path.push(node_id.to_string());
                structural_id = structural_parents.get(&node_id).copied().flatten();
            }
            structural_path.reverse();
            let characters = self
                .store
                .scene_character_analytics(row.scene.id)?
                .into_iter()
                .map(|(id, name, role)| {
                    let role = match role.as_str() {
                        "pov" => ParticipationRole::Pov,
                        "major" => ParticipationRole::Major,
                        "minor" => ParticipationRole::Minor,
                        "off_camera" => ParticipationRole::OffCamera,
                        _ => ParticipationRole::Mentioned,
                    };
                    story_analysis::CharacterOnScene { id, name, role }
                })
                .collect();
            let plotlines = self
                .store
                .scene_plotline_analytics(row.scene.id)?
                .into_iter()
                .map(|(id, name)| story_analysis::PlotlineOnScene { id, name })
                .collect();
            let mut location_ids = std::collections::BTreeSet::new();
            location_ids.extend(row.scene.start_location.map(|id| id.to_string()));
            location_ids.extend(row.scene.end_location.map(|id| id.to_string()));
            let locations = location_ids
                .into_iter()
                .map(|id| story_analysis::StoryEntityOnScene {
                    name: locations.get(&id).cloned().unwrap_or_else(|| id.clone()),
                    id,
                })
                .collect();
            let events = self
                .store
                .scene_event_links(row.scene.id)?
                .into_iter()
                .map(|(id, _kind)| id.to_string())
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .map(|id| story_analysis::StoryEntityOnScene {
                    name: events.get(&id).cloned().unwrap_or_else(|| id.clone()),
                    id,
                })
                .collect();
            let (start_boundary, end_boundary) =
                self.store.scene_interval_boundaries(row.scene.id)?;
            result.push(story_analysis::SceneAnalysisInput {
                scene_id: row.scene.id.to_string(),
                title: row.scene.title,
                chapter_id: row.chapter_id.map(|id| id.to_string()),
                structural_path,
                actual_words: row.actual_words,
                target_words: row.scene.target_words,
                start_time: row.scene.start_time,
                end_time: row.scene.end_time,
                start_boundary,
                end_boundary,
                characters,
                plotlines,
                locations,
                events,
            });
        }
        Ok(result)
    }
}
