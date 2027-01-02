//! Cross-document story links and inclusion expansion services.

use super::{Result, WriterApp};
use story_core::{EntityRef, SceneId, StoryLink};

impl WriterApp {
    pub fn backlinks(&self, target: EntityRef) -> Result<Vec<StoryLink>> {
        Ok(self.store.backlinks(target)?)
    }
    pub fn outgoing_links(&self, source: EntityRef) -> Result<Vec<StoryLink>> {
        Ok(self.store.outgoing_links(source)?)
    }
    pub fn expand_scene_transclusions(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::TranscludedPassage>> {
        self.expand_document_inclusions(EntityRef::Scene(scene))
    }
    pub fn expand_document_inclusions(
        &self,
        root: EntityRef,
    ) -> Result<Vec<story_storage::TranscludedPassage>> {
        Ok(self.store.expand_document_inclusions(root)?)
    }
    pub fn broken_links(&self) -> Result<Vec<story_storage::BrokenLink>> {
        Ok(self.store.broken_links()?)
    }
}
