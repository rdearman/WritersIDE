//! Cached Scene rows shared by terminal projections.
//!
//! The application owns the authoritative records; this state owns only the
//! terminal's active and removed-list projections.

use super::SceneRow;

#[derive(Default)]
pub(super) struct SceneProjectionState {
    scenes: Vec<SceneRow>,
    removed_scene_rows: Vec<SceneRow>,
}

impl SceneProjectionState {
    #[cfg(test)]
    pub(super) fn from_parts(scenes: Vec<SceneRow>, removed_scene_rows: Vec<SceneRow>) -> Self {
        Self {
            scenes,
            removed_scene_rows,
        }
    }

    pub(super) fn scenes(&self) -> &[SceneRow] {
        &self.scenes
    }

    pub(super) fn removed(&self) -> &[SceneRow] {
        &self.removed_scene_rows
    }

    pub(super) fn replace_scenes(&mut self, scenes: Vec<SceneRow>) {
        self.scenes = scenes;
    }

    #[cfg(test)]
    pub(super) fn clear_scenes(&mut self) {
        self.scenes.clear();
    }

    pub(super) fn replace_removed(&mut self, rows: Vec<SceneRow>) {
        self.removed_scene_rows = rows;
    }

    pub(super) fn update_word_count(&mut self, scene: story_core::SceneId, words: u32) {
        if let Some(row) = self
            .scenes
            .iter_mut()
            .chain(self.removed_scene_rows.iter_mut())
            .find(|row| row.0 == scene)
        {
            row.3 = words;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use story_core::SceneId;
    use story_core::SceneStatus;

    #[test]
    fn word_count_updates_the_active_or_removed_projection_by_identity() {
        let active = SceneId::new();
        let removed = SceneId::new();
        let mut state = SceneProjectionState::from_parts(
            vec![(active, "Active".into(), SceneStatus::Idea, 10)],
            vec![(removed, "Removed".into(), SceneStatus::Idea, 20)],
        );

        state.update_word_count(active, 11);
        state.update_word_count(removed, 21);
        state.update_word_count(SceneId::new(), 99);

        assert_eq!(state.scenes()[0].3, 11);
        assert_eq!(state.removed()[0].3, 21);
    }
}
