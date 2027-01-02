//! Saved scene-query and project-search application use cases.

use super::{Result, WriterApp};
use story_core::{CharacterId, QueryAssertion, QueryExpression, QueryId, SavedSceneQuery, SceneId};

impl WriterApp {
    pub fn save_scene_query(&mut self, query: &SavedSceneQuery) -> Result<()> {
        Ok(self.store.save_scene_query(query)?)
    }
    pub fn set_scene_query_expression(
        &mut self,
        query: QueryId,
        expression: Option<&QueryExpression>,
    ) -> Result<()> {
        Ok(self.store.set_scene_query_expression(query, expression)?)
    }
    pub fn get_scene_query_expression(&self, query: QueryId) -> Result<Option<QueryExpression>> {
        Ok(self.store.get_scene_query_expression(query)?)
    }
    pub fn list_saved_queries(&self) -> Result<Vec<story_storage::SavedQuerySummary>> {
        Ok(self.store.list_saved_queries()?)
    }
    pub fn run_scene_query(&self, query: QueryId) -> Result<Vec<SceneId>> {
        Ok(self.store.run_scene_query(query)?)
    }
    pub fn explain_scene_query_match(
        &self,
        query: QueryId,
        scene: SceneId,
    ) -> Result<Vec<story_core::QueryEvidence>> {
        Ok(self.store.explain_scene_query_match(query, scene)?)
    }
    pub fn record_character_absence(
        &mut self,
        scene: SceneId,
        character: CharacterId,
        notes: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .record_character_absence(scene, character, notes)?)
    }
    pub fn clear_character_absence(
        &mut self,
        scene: SceneId,
        character: CharacterId,
    ) -> Result<()> {
        Ok(self.store.clear_character_absence(scene, character)?)
    }
    pub fn set_query_assertions(
        &mut self,
        query: QueryId,
        assertions: &[QueryAssertion],
    ) -> Result<()> {
        Ok(self.store.set_query_assertions(query, assertions)?)
    }
    pub fn get_query_assertions(&self, query: QueryId) -> Result<Vec<QueryAssertion>> {
        Ok(self.store.get_query_assertions(query)?)
    }
    pub fn search_scenes(&self, terms: &str) -> Result<Vec<SceneId>> {
        Ok(self.store.search_scenes(terms)?)
    }
    pub fn search_project(
        &self,
        terms: &str,
        limit: u32,
    ) -> Result<Vec<story_storage::ProjectSearchHit>> {
        Ok(self.store.search_project(terms, limit)?)
    }
    pub fn rebuild_project_search_index(&mut self) -> Result<()> {
        Ok(self.store.rebuild_project_search_index()?)
    }
}
