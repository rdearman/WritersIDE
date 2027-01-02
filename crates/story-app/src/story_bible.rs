//! Project Story Bible template and profile persistence.

use super::{Result, WriterApp};
use story_core::{
    StoryBibleEntityKind, StoryBibleProfile, StoryBibleTemplate, StoryBibleTemplateId,
};

impl WriterApp {
    pub fn save_story_bible_template(&self, template: &StoryBibleTemplate) -> Result<()> {
        Ok(self.store.save_story_bible_template(template)?)
    }

    pub fn list_story_bible_templates(&self) -> Result<Vec<StoryBibleTemplate>> {
        Ok(self.store.list_story_bible_templates()?)
    }

    pub fn load_story_bible_template(
        &self,
        id: StoryBibleTemplateId,
    ) -> Result<StoryBibleTemplate> {
        Ok(self.store.load_story_bible_template(id)?)
    }

    pub fn save_story_bible_profile(&mut self, profile: &StoryBibleProfile) -> Result<()> {
        Ok(self.store.save_story_bible_profile(profile)?)
    }

    pub fn load_story_bible_profile(
        &self,
        kind: StoryBibleEntityKind,
        id: &str,
    ) -> Result<StoryBibleProfile> {
        Ok(self.store.load_story_bible_profile(kind, id)?)
    }
}
