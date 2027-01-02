//! Narrative entity and scene-association application use cases.

use super::{AppError, Result, WriterApp};
use story_core::{
    Character, CharacterId, LocationId, ParticipationRole, PlotlineId, SceneId, ScenePlotline,
    WordAttributionPolicy,
};
use story_storage::StorageError;

impl WriterApp {
    pub fn list_characters(&self) -> Result<Vec<story_storage::CharacterSummary>> {
        Ok(self.store.list_characters()?)
    }

    pub fn search_character_ids(&self, query: &str) -> Result<Vec<CharacterId>> {
        Ok(self.store.search_character_ids(query)?)
    }

    pub fn character_relationships(
        &self,
        id: CharacterId,
    ) -> Result<Vec<story_core::CharacterRelationship>> {
        Ok(self.store.character_relationships(id)?)
    }

    pub fn set_character_relationship(
        &mut self,
        value: &story_core::CharacterRelationship,
    ) -> Result<()> {
        Ok(self.store.set_character_relationship(value)?)
    }

    pub fn delete_character_relationship(
        &mut self,
        source: CharacterId,
        target: CharacterId,
    ) -> Result<()> {
        Ok(self.store.delete_character_relationship(source, target)?)
    }

    pub fn delete_character(&mut self, id: CharacterId) -> Result<()> {
        Ok(self.store.delete_character(id)?)
    }

    pub fn list_locations(&self) -> Result<Vec<story_storage::LocationSummary>> {
        Ok(self.store.list_locations()?)
    }

    pub fn list_plotlines(&self) -> Result<Vec<story_storage::PlotlineSummary>> {
        Ok(self.store.list_plotlines()?)
    }

    pub fn scene_character_analytics(&self, id: SceneId) -> Result<Vec<(String, String, String)>> {
        Ok(self.store.scene_character_analytics(id)?)
    }

    pub fn scene_character_participation(
        &self,
        id: SceneId,
    ) -> Result<Vec<(CharacterId, ParticipationRole)>> {
        Ok(self.store.scene_character_participation(id)?)
    }

    pub fn create_character(&mut self, name: &str) -> Result<CharacterId> {
        let id = CharacterId::new();
        self.store.add_character(id, name)?;
        Ok(id)
    }

    /// Create a complete Character record through the application boundary.
    /// External integrations must use this service instead of accessing the
    /// project database directly.
    pub fn create_character_record(&mut self, character: &Character) -> Result<CharacterId> {
        self.create_character_records_from_plugin(std::slice::from_ref(character))?
            .into_iter()
            .next()
            .ok_or_else(|| {
                StorageError::Invalid("Character creation returned no identity".into()).into()
            })
    }

    pub fn get_character(&self, id: CharacterId) -> Result<story_core::Character> {
        Ok(self.store.get_character(id)?)
    }

    pub fn update_character(&mut self, character: &story_core::Character) -> Result<()> {
        Ok(self.store.update_character(character)?)
    }

    pub fn set_character_field(&mut self, id: CharacterId, field: &str, value: &str) -> Result<()> {
        let mut character = self.get_character(id)?;
        match field {
            "full_name" => character.full_name = value.into(),
            "preferred_name" => character.preferred_name = value.into(),
            "description" => character.description = value.into(),
            "background" => character.background = value.into(),
            "goals" => character.goals = value.into(),
            "motivations" => character.motivations = value.into(),
            "secrets" => character.secrets = value.into(),
            "internal_conflict" => character.internal_conflict = value.into(),
            "external_conflict" => character.external_conflict = value.into(),
            "status" => character.status = value.into(),
            "role" => {
                character.role = match value.trim().to_ascii_lowercase().as_str() {
                    "major" => "major",
                    "supporting" => "supporting",
                    "walk-on" | "walk_on" => "walk_on",
                    _ => {
                        return Err(AppError::Domain(
                            "role must be Major, Supporting, or Walk-on".into(),
                        ));
                    }
                }
                .into();
            }
            "public_mask" => character.public_mask = value.into(),
            "vulnerability" => character.vulnerability = value.into(),
            "moral_boundary" => character.moral_boundary = value.into(),
            "notes" => character.notes = value.into(),
            "primary_plotline_id" => {
                character.primary_plotline_id = if value.trim().is_empty() || value.trim() == "none"
                {
                    None
                } else {
                    let value = value.trim();
                    let id = value
                        .parse::<uuid::Uuid>()
                        .ok()
                        .map(PlotlineId)
                        .or_else(|| {
                            self.list_plotlines()
                                .ok()?
                                .into_iter()
                                .find_map(|plotline| {
                                    plotline
                                        .name
                                        .eq_ignore_ascii_case(value)
                                        .then_some(plotline.id)
                                })
                        })
                        .ok_or_else(|| {
                            AppError::Domain(format!(
                                "no plotline matches ‘{value}’; enter its name or identity"
                            ))
                        })?;
                    Some(id)
                };
            }
            _ => {
                return Err(AppError::Domain(format!(
                    "unknown character field '{field}'"
                )));
            }
        }
        self.update_character(&character)
    }

    pub fn add_character_alias(&mut self, id: CharacterId, alias: &str) -> Result<()> {
        let mut character = self.get_character(id)?;
        if character
            .aliases
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(alias.trim()))
        {
            return Err(AppError::Domain("character alias already exists".into()));
        }
        character.aliases.push(alias.into());
        self.update_character(&character)
    }

    pub fn remove_character_alias(&mut self, id: CharacterId, alias: &str) -> Result<()> {
        let mut character = self.get_character(id)?;
        let Some(index) = character
            .aliases
            .iter()
            .position(|existing| existing.eq_ignore_ascii_case(alias.trim()))
        else {
            return Err(AppError::Domain("character alias does not exist".into()));
        };
        character.aliases.remove(index);
        self.update_character(&character)
    }

    pub fn set_character_aliases(&mut self, id: CharacterId, aliases: &[String]) -> Result<()> {
        let mut character = self.get_character(id)?;
        let mut normalized = Vec::with_capacity(aliases.len());
        for alias in aliases {
            let alias = alias.trim();
            if alias.is_empty() {
                continue;
            }
            if normalized
                .iter()
                .any(|existing: &String| existing.eq_ignore_ascii_case(alias))
            {
                return Err(AppError::Domain(format!(
                    "character aliases must be unique; ‘{alias}’ appears more than once"
                )));
            }
            normalized.push(alias.to_owned());
        }
        character.aliases = normalized;
        self.update_character(&character)
    }

    pub fn create_location(&mut self, name: &str) -> Result<LocationId> {
        let id = LocationId::new();
        self.store.add_location(id, name)?;
        Ok(id)
    }

    pub fn get_location(&self, id: story_core::LocationId) -> Result<story_core::Location> {
        Ok(self.store.get_location(id)?)
    }

    pub fn update_location(&mut self, location: &story_core::Location) -> Result<()> {
        Ok(self.store.update_location(location)?)
    }

    pub fn create_plotline(&mut self, name: &str) -> Result<PlotlineId> {
        let id = PlotlineId::new();
        self.store.add_plotline(id, name)?;
        Ok(id)
    }

    pub fn link_character(
        &mut self,
        scene: SceneId,
        character: CharacterId,
        role: ParticipationRole,
    ) -> Result<()> {
        Ok(self.store.link_character(scene, character, role)?)
    }

    pub fn link_character_to_scenes(
        &mut self,
        scenes: &[SceneId],
        character: CharacterId,
        role: ParticipationRole,
    ) -> Result<()> {
        Ok(self
            .store
            .link_character_to_scenes(scenes, character, role)?)
    }

    pub fn set_scene_characters(
        &mut self,
        scene: SceneId,
        participants: &[(CharacterId, ParticipationRole)],
    ) -> Result<()> {
        Ok(self.store.set_scene_characters(scene, participants)?)
    }

    pub fn set_scene_characters_for_scenes(
        &mut self,
        scenes: &[SceneId],
        participants: &[(CharacterId, ParticipationRole)],
    ) -> Result<()> {
        Ok(self
            .store
            .set_scene_characters_for_scenes(scenes, participants)?)
    }

    pub fn set_scene_plotlines(
        &mut self,
        scene: SceneId,
        links: &[ScenePlotline],
        policy: WordAttributionPolicy,
    ) -> Result<()> {
        Ok(self.store.set_scene_plotlines(scene, links, policy)?)
    }

    pub fn link_plotline_to_scenes(
        &mut self,
        scenes: &[SceneId],
        plotline: story_core::PlotlineId,
    ) -> Result<()> {
        Ok(self.store.link_plotline_to_scenes(scenes, plotline)?)
    }

    pub fn set_scene_plotline_membership(
        &mut self,
        scenes: &[SceneId],
        plotlines: &[story_core::PlotlineId],
    ) -> Result<()> {
        Ok(self
            .store
            .set_scene_plotline_membership(scenes, plotlines)?)
    }

    pub fn scene_plotline_links(&self, scene: SceneId) -> Result<Vec<ScenePlotline>> {
        Ok(self.store.scene_plotline_links(scene)?)
    }
}
