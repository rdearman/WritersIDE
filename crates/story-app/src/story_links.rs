//! Cross-document story links and inclusion expansion services.

use super::{Result, WriterApp};
use story_core::{AnchorId, EntityRef, IndexEntryId, LinkId, SceneId, StoryLink};

impl WriterApp {
    pub fn create_passage_anchor(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        prefix: &str,
        suffix: &str,
    ) -> Result<AnchorId> {
        Ok(self
            .store
            .create_anchor(scene, start, end, quote, prefix, suffix)?)
    }

    pub fn list_passage_anchors(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::PassageAnchorRecord>> {
        Ok(self.store.list_scene_anchors(scene)?)
    }

    pub fn create_semantic_index_entry(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        prefix: &str,
        suffix: &str,
        term: &str,
        subentry: Option<&str>,
        sort_as: Option<&str>,
        see: Option<&str>,
        see_also: Option<&str>,
    ) -> Result<IndexEntryId> {
        Ok(self.store.create_semantic_index_entry(
            scene, start, end, quote, prefix, suffix, term, subentry, sort_as, see, see_also,
        )?)
    }

    pub fn list_semantic_index_entries(
        &self,
    ) -> Result<Vec<story_storage::SemanticIndexEntryRecord>> {
        Ok(self.store.list_semantic_index_entries()?)
    }

    pub fn delete_semantic_index_entry(&mut self, id: IndexEntryId) -> Result<()> {
        Ok(self.store.delete_semantic_index_entry(id)?)
    }

    pub fn update_semantic_index_entry(
        &mut self,
        id: IndexEntryId,
        term: &str,
        subentry: Option<&str>,
        sort_as: Option<&str>,
        see: Option<&str>,
        see_also: Option<&str>,
    ) -> Result<()> {
        Ok(self
            .store
            .update_semantic_index_entry(id, term, subentry, sort_as, see, see_also)?)
    }

    pub fn reanchor_passage(&mut self, anchor: AnchorId, start: u64, end: u64) -> Result<()> {
        Ok(self.store.reanchor_passage(anchor, start, end)?)
    }

    pub fn create_story_link(&mut self, link: &StoryLink) -> Result<()> {
        Ok(self.store.create_story_link(link)?)
    }

    pub fn delete_story_link(&mut self, id: LinkId) -> Result<()> {
        Ok(self.store.delete_story_link(id)?)
    }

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
