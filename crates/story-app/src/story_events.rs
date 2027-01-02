//! Story event chronology and continuity application use cases.

use super::{AppError, Result, WriterApp};
use story_core::{
    ContinuityRuleId, EventCharacterParticipation, EventId, EventLocationAssociation,
    LocationIncompatibilityRule, SceneId, StoryEvent, StoryEventDependency, StoryInterval,
};

impl WriterApp {
    pub fn list_events(&self) -> Result<Vec<story_storage::EventSummary>> {
        Ok(self.store.list_events()?)
    }

    pub fn add_event(&mut self, title: &str, source_time: &str) -> Result<EventId> {
        let id = EventId::new();
        self.store.add_event(id, title, source_time)?;
        Ok(id)
    }

    pub fn add_story_event(&mut self, event: &StoryEvent) -> Result<()> {
        Ok(self.store.add_story_event(event)?)
    }

    pub fn update_story_event(&mut self, event: &StoryEvent) -> Result<()> {
        Ok(self.store.update_story_event(event)?)
    }

    pub fn update_story_event_time(
        &mut self,
        id: EventId,
        start: story_core::StoryTime,
        end: story_core::StoryTime,
        source_time_text: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .update_story_event_time(id, start, end, source_time_text)?)
    }

    pub fn story_event_interval(&self, id: EventId) -> Result<StoryInterval> {
        let event = self
            .store
            .list_events()?
            .into_iter()
            .find(|event| event.id == id)
            .ok_or_else(|| AppError::Domain(format!("story event {id} does not exist")))?;
        let (start_boundary, end_boundary) = self.store.story_event_interval_boundaries(id)?;
        Ok(StoryInterval {
            start: event.start,
            end: event.end,
            start_boundary,
            end_boundary,
        })
    }

    pub fn update_story_event_interval(
        &mut self,
        id: EventId,
        interval: StoryInterval,
    ) -> Result<()> {
        Ok(self.store.update_story_event_interval(id, interval)?)
    }

    pub fn link_event(&mut self, scene: SceneId, event: EventId, kind: &str) -> Result<()> {
        Ok(self.store.link_event(scene, event, kind)?)
    }

    pub fn set_scene_event_links(
        &mut self,
        scene: SceneId,
        links: &[(EventId, String)],
    ) -> Result<()> {
        Ok(self.store.set_scene_event_links(scene, links)?)
    }

    pub fn scene_event_links(&self, scene: SceneId) -> Result<Vec<(EventId, String)>> {
        Ok(self.store.scene_event_links(scene)?)
    }

    pub fn set_event_characters(
        &mut self,
        event: EventId,
        participants: &[EventCharacterParticipation],
    ) -> Result<()> {
        Ok(self.store.set_event_characters(event, participants)?)
    }

    pub fn event_characters(&self, event: EventId) -> Result<Vec<EventCharacterParticipation>> {
        Ok(self.store.event_characters(event)?)
    }

    pub fn set_event_locations(
        &mut self,
        event: EventId,
        locations: &[EventLocationAssociation],
    ) -> Result<()> {
        Ok(self.store.set_event_locations(event, locations)?)
    }

    pub fn set_event_relationships(
        &mut self,
        event: EventId,
        participants: &[EventCharacterParticipation],
        locations: &[EventLocationAssociation],
    ) -> Result<()> {
        Ok(self
            .store
            .set_event_relationships(event, participants, locations)?)
    }

    pub fn event_locations(&self, event: EventId) -> Result<Vec<EventLocationAssociation>> {
        Ok(self.store.event_locations(event)?)
    }

    pub fn add_event_dependency(&mut self, dependency: &StoryEventDependency) -> Result<()> {
        Ok(self.store.add_event_dependency(dependency)?)
    }

    pub fn list_event_dependencies(&self) -> Result<Vec<StoryEventDependency>> {
        Ok(self.store.list_event_dependencies()?)
    }

    pub fn update_event_dependency(&mut self, dependency: &StoryEventDependency) -> Result<()> {
        Ok(self.store.update_event_dependency(dependency)?)
    }

    pub fn remove_event_dependency(
        &mut self,
        predecessor: EventId,
        successor: EventId,
        kind: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .remove_event_dependency(predecessor, successor, kind)?)
    }

    pub fn inspect_event_dependencies(
        &self,
    ) -> Result<Vec<(StoryEventDependency, story_analysis::InspectionResult)>> {
        let events = self.store.list_events()?;
        self.store
            .list_event_dependencies()
            .map(|dependencies| {
                dependencies
                    .into_iter()
                    .map(|dependency| {
                        let earlier = events
                            .iter()
                            .find(|event| event.id == dependency.predecessor);
                        let later = events.iter().find(|event| event.id == dependency.successor);
                        let comparison = earlier.zip(later).map(|(a, b)| a.end.compare(b.start));
                        let result = story_analysis::evaluate_event_precedence(
                            &dependency.predecessor.to_string(),
                            &dependency.successor.to_string(),
                            comparison,
                        );
                        (dependency, result)
                    })
                    .collect()
            })
            .map_err(Into::into)
    }

    pub fn add_location_incompatibility_rule(
        &mut self,
        rule: &LocationIncompatibilityRule,
    ) -> Result<()> {
        Ok(self.store.add_location_incompatibility_rule(rule)?)
    }

    pub fn list_location_incompatibility_rules(&self) -> Result<Vec<LocationIncompatibilityRule>> {
        Ok(self.store.list_location_incompatibility_rules()?)
    }

    pub fn update_location_incompatibility_rule(
        &mut self,
        rule: &LocationIncompatibilityRule,
    ) -> Result<()> {
        Ok(self.store.update_location_incompatibility_rule(rule)?)
    }

    pub fn remove_location_incompatibility_rule(&mut self, id: ContinuityRuleId) -> Result<()> {
        Ok(self.store.remove_location_incompatibility_rule(id)?)
    }

    pub fn inspect_location_incompatibilities(
        &self,
    ) -> Result<Vec<story_analysis::LocationRuleFinding>> {
        Ok(story_analysis::location_incompatibility_findings(
            &self.analytics_dataset()?,
            &self.store.list_location_incompatibility_rules()?,
        ))
    }
}
