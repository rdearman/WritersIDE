//! Project chronology preferences and scene-time use cases.

use super::{AppError, Result, WriterApp, write_project_file_atomically};
use serde::{Deserialize, Serialize};
use std::fs;
use story_core::{SceneId, StoryInterval, StoryTime, TimePrecision};

/// Optional, per-book chronology behavior. Story-time fields remain stored even
/// while the feature is disabled; disabling it only suppresses timeline analysis
/// and any optional missing-time prompts.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChronologyPreferences {
    pub enabled: bool,
    pub prompt_for_missing_scene_time: bool,
    pub missing_scene_time_prompt_dismissed: bool,
    /// Exact fictional-calendar anchor. Story-time ticks are relative to this
    /// date and time; disabling chronology preserves this configuration.
    pub calendar_origin: Option<story_core::StoryCalendarOrigin>,
    pub deadlines: Vec<StoryDeadline>,
    pub active_deadline: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoryDeadline {
    pub name: String,
    /// Author-entered ISO calendar date/time, retained independently of the
    /// current anchor so changing a book's start does not corrupt the value.
    pub calendar_time: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct ChronologyPreferencesFile {
    version: u16,
    preferences: ChronologyPreferences,
}

impl WriterApp {
    pub fn chronology_preferences(&self) -> Result<ChronologyPreferences> {
        let path = self
            .store
            .project_root()
            .join(".writers-ide/chronology.toml");
        let source = match fs::read_to_string(&path) {
            Ok(source) => source,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(ChronologyPreferences::default());
            }
            Err(error) => {
                return Err(AppError::Preferences(format!(
                    "read chronology preferences: {error}"
                )));
            }
        };
        let file: ChronologyPreferencesFile = toml::from_str(&source).map_err(|error| {
            AppError::Preferences(format!("invalid chronology preferences: {error}"))
        })?;
        if file.version != 1 {
            return Err(AppError::Preferences(format!(
                "unsupported chronology preferences version {}",
                file.version
            )));
        }
        Ok(file.preferences)
    }
    pub fn set_chronology_preferences(&mut self, preferences: ChronologyPreferences) -> Result<()> {
        if preferences.active_deadline.as_ref().is_some_and(|name| {
            !preferences
                .deadlines
                .iter()
                .any(|deadline| &deadline.name == name)
        }) {
            return Err(AppError::Domain(
                "active story deadline must name a configured deadline".into(),
            ));
        }
        if preferences
            .deadlines
            .iter()
            .any(|deadline| deadline.name.trim().is_empty())
        {
            return Err(AppError::Domain("story deadlines must have a name".into()));
        }
        let file = ChronologyPreferencesFile {
            version: 1,
            preferences,
        };
        let source = toml::to_string_pretty(&file).map_err(|error| {
            AppError::Preferences(format!("serialize chronology preferences: {error}"))
        })?;
        write_project_file_atomically(
            &self
                .store
                .project_root()
                .join(".writers-ide/chronology.toml"),
            source.as_bytes(),
        )
    }

    pub fn set_story_calendar_origin(
        &mut self,
        origin: story_core::StoryCalendarOrigin,
    ) -> Result<()> {
        let mut preferences = self.chronology_preferences()?;
        preferences.calendar_origin = Some(origin);
        preferences.enabled = true;
        self.set_chronology_preferences(preferences)
    }

    pub fn set_story_deadline(&mut self, deadline: StoryDeadline) -> Result<()> {
        let mut preferences = self.chronology_preferences()?;
        if let Some(existing) = preferences
            .deadlines
            .iter_mut()
            .find(|existing| existing.name == deadline.name)
        {
            *existing = deadline;
        } else {
            preferences.deadlines.push(deadline);
            preferences.deadlines.sort_by(|a, b| a.name.cmp(&b.name));
        }
        if preferences.active_deadline.is_none() {
            preferences.active_deadline =
                preferences.deadlines.first().map(|item| item.name.clone());
        }
        self.set_chronology_preferences(preferences)
    }
    pub fn update_scene_story_time(
        &mut self,
        id: SceneId,
        start: StoryTime,
        end: StoryTime,
    ) -> Result<()> {
        let (start_boundary, end_boundary) = self.store.scene_interval_boundaries(id)?;
        self.update_scene_story_interval(
            id,
            StoryInterval {
                start,
                end,
                start_boundary,
                end_boundary,
            },
        )
    }
    pub fn update_scene_story_interval(
        &mut self,
        id: SceneId,
        interval: StoryInterval,
    ) -> Result<()> {
        Ok(self.store.update_scene_story_interval(id, interval)?)
    }
    pub fn scene_story_interval(&self, id: SceneId) -> Result<StoryInterval> {
        let scene = self.get_scene(id)?.scene;
        let (start_boundary, end_boundary) = self.store.scene_interval_boundaries(id)?;
        Ok(StoryInterval {
            start: scene.start_time,
            end: scene.end_time,
            start_boundary,
            end_boundary,
        })
    }
    pub fn should_prompt_for_missing_scene_time(&self, id: SceneId) -> Result<bool> {
        let preferences = self.chronology_preferences()?;
        if !preferences.enabled
            || !preferences.prompt_for_missing_scene_time
            || preferences.missing_scene_time_prompt_dismissed
        {
            return Ok(false);
        }
        let scene = self.get_scene(id)?.scene;
        Ok(scene.start_time.precision == TimePrecision::Unknown
            && scene.end_time.precision == TimePrecision::Unknown)
    }
}
