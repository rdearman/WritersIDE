//! Project language, word-count and Unicode input-policy use cases.

use super::{AnchorId, AppError, Result, WriterApp, write_project_file_atomically};
use serde::{Deserialize, Serialize};
use std::fs;
use story_core::{SceneId, WordCountPolicy};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct UnicodeHygienePolicyFile {
    version: u16,
    policy: story_core::unicode_hygiene::UnicodeHygienePolicy,
}

impl WriterApp {
    pub fn unicode_hygiene_policy(
        &self,
    ) -> Result<story_core::unicode_hygiene::UnicodeHygienePolicy> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/unicode-hygiene.toml");
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(story_core::unicode_hygiene::UnicodeHygienePolicy::default());
            }
            Err(error) => {
                return Err(AppError::Preferences(format!(
                    "read Unicode hygiene policy: {error}"
                )));
            }
        };
        let file: UnicodeHygienePolicyFile = toml::from_str(&source).map_err(|error| {
            AppError::Preferences(format!("invalid Unicode hygiene policy: {error}"))
        })?;
        if file.version != 1 {
            return Err(AppError::Preferences(format!(
                "unsupported Unicode hygiene policy version {}",
                file.version
            )));
        }
        file.policy.validate().map_err(AppError::Preferences)?;
        Ok(file.policy)
    }
    pub fn set_unicode_hygiene_policy(
        &mut self,
        policy: &story_core::unicode_hygiene::UnicodeHygienePolicy,
    ) -> Result<()> {
        policy.validate().map_err(AppError::Preferences)?;
        let file = UnicodeHygienePolicyFile {
            version: 1,
            policy: policy.clone(),
        };
        let source = toml::to_string_pretty(&file).map_err(|error| {
            AppError::Preferences(format!("serialize Unicode hygiene policy: {error}"))
        })?;
        write_project_file_atomically(
            &self
                .store
                .project_root()
                .join(".writers-ide/unicode-hygiene.toml"),
            source.as_bytes(),
        )
    }
    pub fn set_project_language(&mut self, language_code: &str) -> Result<()> {
        Ok(self.store.set_project_language(language_code)?)
    }
    pub fn set_scene_language(
        &mut self,
        scene_id: SceneId,
        language_code: Option<&str>,
    ) -> Result<()> {
        Ok(self.store.set_scene_language(scene_id, language_code)?)
    }
    pub fn tag_passage_language(
        &mut self,
        scene_id: SceneId,
        start_byte: u64,
        end_byte: u64,
        language_code: &str,
    ) -> Result<AnchorId> {
        Ok(self
            .store
            .tag_passage_language(scene_id, start_byte, end_byte, language_code)?)
    }
    pub fn list_passage_language_tags(
        &self,
        scene_id: SceneId,
    ) -> Result<Vec<story_storage::PassageLanguageRecord>> {
        Ok(self.store.list_passage_language_tags(scene_id)?)
    }
    pub fn remove_passage_language_tag(&mut self, anchor_id: AnchorId) -> Result<()> {
        Ok(self.store.remove_passage_language_tag(anchor_id)?)
    }
    pub fn set_project_word_count_policy(&mut self, policy: WordCountPolicy) -> Result<()> {
        Ok(self.store.set_project_word_count_policy(policy)?)
    }
}
