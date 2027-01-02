//! Project language, word-count and Unicode input-policy use cases.

use super::{AnchorId, AppError, Result, WriterApp, write_project_file_atomically};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};
use story_core::{SceneId, WordCountPolicy};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserPreferences {
    /// Interface language is independent of manuscript language.
    pub ui_language: String,
    /// Applied to projects created through the default project creation flow.
    pub default_writing_language: String,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            ui_language: "en".into(),
            default_writing_language: story_core::default_language_code(),
        }
    }
}

pub(crate) fn user_preferences_path() -> Option<PathBuf> {
    if let Some(config_home) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(config_home).join("writers-ide/preferences.toml"));
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join(".config/writers-ide/preferences.toml"))
}

pub(crate) fn read_user_preferences_at(path: &Path) -> Result<UserPreferences> {
    let preferences = match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text)
            .map_err(|error| AppError::Preferences(format!("{}: {error}", path.display())))?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => UserPreferences::default(),
        Err(error) => {
            return Err(AppError::Preferences(format!(
                "{}: {error}",
                path.display()
            )));
        }
    };
    if !story_core::is_valid_language_tag(&preferences.ui_language)
        || !story_core::is_valid_language_tag(&preferences.default_writing_language)
    {
        return Err(AppError::Preferences(format!(
            "{} contains an invalid BCP 47 language tag",
            path.display()
        )));
    }
    Ok(preferences)
}

pub(crate) fn write_user_preferences_at(path: &Path, preferences: &UserPreferences) -> Result<()> {
    if !story_core::is_valid_language_tag(&preferences.ui_language)
        || !story_core::is_valid_language_tag(&preferences.default_writing_language)
    {
        return Err(AppError::Domain(
            "preferences require valid BCP 47 language tags".into(),
        ));
    }
    let parent = path
        .parent()
        .ok_or_else(|| AppError::Preferences("preferences path has no parent".into()))?;
    fs::create_dir_all(parent).map_err(|error| AppError::Preferences(error.to_string()))?;
    let temporary = path.with_extension("toml.tmp");
    let bytes = toml::to_string_pretty(preferences)
        .map_err(|error| AppError::Preferences(error.to_string()))?;
    use std::io::Write;
    let mut file =
        fs::File::create(&temporary).map_err(|error| AppError::Preferences(error.to_string()))?;
    file.write_all(bytes.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|error| AppError::Preferences(error.to_string()))?;
    fs::rename(&temporary, path).map_err(|error| AppError::Preferences(error.to_string()))?;
    Ok(())
}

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
