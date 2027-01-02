use serde::{Deserialize, Serialize};
#[cfg(test)]
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use story_core::*;
use story_storage::{
    ApprovedKnowledgeClaim, DiagnosticSuppressionRecord, ProjectStore, Result as StorageResult,
    SceneRecord, StorageError,
};
use thiserror::Error;

mod analytics_dataset;
mod chronology;
mod compilation;
mod generated_text_validation;
#[cfg(test)]
pub(crate) use generated_text_validation::{
    generated_text_payloads_with_extractors, validate_generated_unicode_with_extractors,
    validate_generated_unicode_with_pdf_extractor,
};
pub(crate) use generated_text_validation::{import_unicode_feedback, validate_generated_unicode};
mod publication_files;
#[cfg(test)]
pub(crate) use publication_files::{
    CompilePublishFailpoint, compile_publication_journal_path,
    publish_compile_file_set_with_failpoint,
};
pub(crate) use publication_files::{
    compile_sha256, compile_source_map_bytes, create_project_file_new, publish_compile_file_set,
    recover_compile_file_set, reject_absolute_symlink_components,
    reject_project_symlink_components, sync_output_directory, validate_compile_configuration_name,
    validate_managed_compile_output, write_project_file_atomically,
};
mod compilation_profiles;
mod compile_diagnostics;
mod custom_metadata;
mod manuscript_documents;
mod manuscript_import;
mod narrative_entities;
mod outline_operations;
mod planning_boards;
mod plugin_transactions;
mod processing;
mod project_history;
mod project_lifecycle;
mod project_preferences;
pub(crate) use project_preferences::{
    UserPreferences, read_user_preferences_at, user_preferences_path, write_user_preferences_at,
};
mod project_recovery;
mod proofreading_preferences;
mod publication_assemblies;
mod ranperen_import;
mod reading_library;
mod saved_analysis_reports;
mod scene_merge;
mod scene_queries;
mod scrivener_compile;
mod scrivener_import;
mod scrivener_source;
pub(crate) use scrivener_source::{copy_scrivener_source_tree, scrivener_scene_status};
mod story_bible;
mod story_events;
mod story_links;
mod symbol_export;
mod writing_progress;
pub use chronology::{ChronologyPreferences, StoryDeadline};
#[cfg(test)]
use ranperen_import::{ranperen_character_mentions, ranperen_entity_key};
use scrivener_compile::ScrivenerPublicationEntities;
pub use scrivener_compile::{
    ScrivenerCompilePresentation, ScrivenerEditionProfile, scrivener_compile_presentation,
};

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("invalid domain input: {0}")]
    Domain(String),
    #[error(transparent)]
    Pipeline(#[from] story_pipeline::PipelineError),
    #[error(transparent)]
    Git(#[from] story_git::GitError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("user preferences error: {0}")]
    Preferences(String),
}
pub type Result<T> = std::result::Result<T, AppError>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectSymbolDefinition {
    pub entity_kind: String,
    pub entity_id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub source_path: Option<PathBuf>,
}

/// Stable identity of one prose source participating in an authoring view.
/// The view is only a projection: persistence and undo remain owned by the
/// referenced scene or direct-prose document.
pub type ManuscriptDocumentIdentity = story_storage::ManuscriptTextDocumentId;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManuscriptDocumentReference {
    pub identity: ManuscriptDocumentIdentity,
    pub title: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmacsTagsExport {
    pub symbols_markdown: String,
    pub tags_file: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileBuildResult {
    pub configuration: String,
    pub format: String,
    pub status: String,
    pub outputs: Vec<String>,
    pub elapsed_millis: u128,
    pub warnings: Vec<String>,
    pub diagnostics: Vec<story_document::CompileDiagnostic>,
    pub log_path: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CompileRunRecord {
    pub version: u16,
    #[serde(default)]
    pub run_id: String,
    pub configuration: String,
    #[serde(default)]
    pub format: Option<String>,
    pub succeeded: bool,
    pub created_unix_millis: u128,
    pub elapsed_millis: u128,
    pub outputs: Vec<String>,
    pub warnings: Vec<String>,
    #[serde(default)]
    pub diagnostics: Vec<story_document::CompileDiagnostic>,
    pub error: Option<String>,
    #[serde(default)]
    pub source_fingerprint: Option<String>,
    #[serde(skip)]
    pub stale: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RanperenImportResult {
    pub run_id: ImportRunId,
    pub status: String,
    pub sections: usize,
    pub chapters: usize,
    pub scenes: Vec<SceneId>,
    pub characters: usize,
    pub plotlines: usize,
    pub locations: usize,
    pub source_rows: usize,
    pub warnings: Vec<String>,
    pub unsupported: Vec<String>,
}

/// Application façade: frontends use use cases here and never issue domain SQL.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EntityMentionAppearance {
    pub scene_id: SceneId,
    pub scene_title: String,
    pub mention: story_storage::DetectedMentionRecord,
}

pub struct WriterApp {
    store: ProjectStore,
    compile_recovery_notice: RefCell<Option<String>>,
    scene_merge: scene_merge::SceneMergeHistory,
    plugin_transactions: plugin_transactions::PluginTransactionState,
}
impl WriterApp {
    /// Return externally changed manuscript text for read-only review. This
    /// does not reconcile the files with the database or alter conflict state.
    pub fn create_scene(&mut self, chapter: NodeId, title: &str, position: u32) -> Result<SceneId> {
        Ok(self.store.create_scene(chapter, position, title)?)
    }
    pub fn create_book_scene(&mut self, title: &str, position: u32) -> Result<SceneId> {
        Ok(self.store.create_book_scene(position, title)?)
    }
    pub fn create_scene_under_scene(
        &mut self,
        parent: SceneId,
        title: &str,
        position: u32,
    ) -> Result<SceneId> {
        Ok(self
            .store
            .create_scene_under_scene(parent, position, title)?)
    }
    pub fn create_structural_node_under_scene(
        &mut self,
        parent: SceneId,
        kind: NodeKind,
        title: &str,
        position: u32,
    ) -> Result<NodeId> {
        Ok(self
            .store
            .create_node_under_scene(parent, kind, title, position)?)
    }
    pub fn duplicate_scene(&mut self, scene: SceneId) -> Result<SceneId> {
        Ok(self.store.duplicate_scene(scene)?)
    }
    /// Summarize metadata conflicts that require explicit author consent before
    /// the first selected Scene's values become the surviving document values.
    pub fn create_unplaced_scene(&mut self, title: &str) -> Result<SceneId> {
        Ok(self.store.create_unplaced_scene(title)?)
    }
    pub fn create_scenes_batch(
        &mut self,
        placement: Option<(NodeId, u32)>,
        titles: &[String],
    ) -> Result<Vec<SceneId>> {
        Ok(self.store.create_scenes_batch(placement, titles)?)
    }
    pub fn create_scenes_batch_at_outline_parent(
        &mut self,
        placement: Option<(story_storage::OutlineParent, u32)>,
        titles: &[String],
    ) -> Result<Vec<SceneId>> {
        Ok(self
            .store
            .create_scenes_batch_at_outline_parent(placement, titles)?)
    }
    pub fn reorder_unplaced_scene(&mut self, scene: SceneId, position: u32) -> Result<()> {
        Ok(self.store.reorder_unplaced_scene(scene, position)?)
    }
    pub fn unplace_scene(&mut self, scene: SceneId, position: u32) -> Result<()> {
        Ok(self.store.unplace_scene(scene, position)?)
    }
    pub fn create_content_unit(
        &mut self,
        kind: ContentUnitKind,
        title: &str,
        parent: Option<NodeId>,
        position: u32,
        target_words: Option<u64>,
    ) -> Result<ContentUnitId> {
        Ok(self
            .store
            .create_content_unit(kind, title, parent, position, target_words)?)
    }
    pub fn move_content_unit(
        &mut self,
        id: ContentUnitId,
        parent: Option<NodeId>,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_content_unit(id, parent, position)?)
    }
    pub fn duplicate_content_unit(&mut self, id: ContentUnitId) -> Result<ContentUnitId> {
        Ok(self.store.duplicate_content_unit(id)?)
    }
    pub fn get_content_unit(&self, id: ContentUnitId) -> Result<story_storage::ContentUnitRecord> {
        Ok(self.store.get_content_unit(id)?)
    }
    pub fn set_content_unit_language(
        &mut self,
        id: ContentUnitId,
        language_code: Option<&str>,
    ) -> Result<()> {
        Ok(self.store.set_content_unit_language(id, language_code)?)
    }
    pub fn list_content_units(
        &self,
        include_archived: bool,
    ) -> Result<Vec<story_storage::ContentUnitRecord>> {
        Ok(self.store.list_content_units(include_archived)?)
    }
    pub fn archive_content_unit(&mut self, id: ContentUnitId) -> Result<()> {
        Ok(self.store.archive_content_unit(id)?)
    }
    pub fn restore_archived_content_unit(&mut self, id: ContentUnitId) -> Result<()> {
        Ok(self.store.restore_archived_content_unit(id)?)
    }
    pub fn load_content_unit_text(&self, id: ContentUnitId) -> Result<(String, String)> {
        Ok(self.store.load_content_unit_text(id)?)
    }
    pub fn read_external_content_unit_text(&self, id: ContentUnitId) -> Result<(String, String)> {
        Ok(self.store.read_external_content_unit_text(id)?)
    }
    pub fn accept_external_content_unit_text(
        &mut self,
        id: ContentUnitId,
        expected_project_hash: &str,
        expected_external_hash: &str,
    ) -> Result<(String, String)> {
        Ok(self.store.accept_external_content_unit_text(
            id,
            expected_project_hash,
            expected_external_hash,
        )?)
    }
    pub fn save_content_unit_text(
        &mut self,
        id: ContentUnitId,
        expected: Option<&str>,
        text: &str,
    ) -> Result<String> {
        Ok(self.store.save_content_unit_text(id, expected, text)?)
    }
    pub fn content_unit_is_included(&self, id: ContentUnitId) -> Result<bool> {
        Ok(self.store.content_unit_is_included(id)?)
    }
    pub fn set_content_unit_included(&mut self, id: ContentUnitId, included: bool) -> Result<()> {
        Ok(self.store.set_content_unit_included(id, included)?)
    }
    pub fn set_manuscript_inclusions(
        &mut self,
        content_units: &[ContentUnitId],
        scenes: &[SceneId],
        included: bool,
    ) -> Result<()> {
        Ok(self
            .store
            .set_manuscript_inclusions(content_units, scenes, included)?)
    }
    pub fn rename_content_unit(&mut self, id: ContentUnitId, title: &str) -> Result<()> {
        Ok(self.store.rename_content_unit(id, title)?)
    }
    pub fn list_structural_nodes(&self) -> Result<Vec<story_storage::StructuralNodeSummary>> {
        Ok(self.store.list_structural_nodes()?)
    }

    pub fn rename_structural_node(&mut self, id: NodeId, title: &str) -> Result<()> {
        Ok(self.store.rename_structural_node(id, title)?)
    }
    pub fn update_structural_node_synopsis(&mut self, id: NodeId, synopsis: &str) -> Result<()> {
        Ok(self.store.update_structural_node_synopsis(id, synopsis)?)
    }
    pub fn update_structural_node_target_words(
        &mut self,
        id: NodeId,
        target_words: Option<u64>,
    ) -> Result<()> {
        Ok(self
            .store
            .update_structural_node_target_words(id, target_words)?)
    }
    pub fn word_budget_allocation(&self, owner: WordBudgetOwner) -> Result<WordBudgetAllocation> {
        Ok(self.store.word_budget_allocation(owner)?)
    }
    pub fn set_word_budget_target(
        &mut self,
        owner: WordBudgetOwner,
        target_words: Option<u64>,
    ) -> Result<Vec<WordBudgetSummary>> {
        Ok(self.store.set_word_budget_target(owner, target_words)?)
    }
    pub fn recalculate_word_budgets(&mut self) -> Result<Vec<WordBudgetSummary>> {
        Ok(self.store.recalculate_word_budgets()?)
    }
    pub fn convert_structural_node(&mut self, id: NodeId, kind: NodeKind) -> Result<()> {
        Ok(self.store.convert_structural_node(id, kind)?)
    }
    pub fn undo_structural_conversion(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.undo_structural_conversion(id)?)
    }
    pub fn redo_structural_conversion(&mut self, id: uuid::Uuid) -> Result<NodeId> {
        Ok(self.store.redo_structural_conversion(id)?)
    }
    pub fn latest_structural_conversion(
        &self,
        undone: bool,
    ) -> Result<Option<(uuid::Uuid, NodeId)>> {
        Ok(self.store.latest_structural_conversion(undone)?)
    }
    pub fn convert_structural_node_to_scene(&mut self, id: NodeId) -> Result<()> {
        Ok(self.store.convert_structural_node_to_scene(id)?)
    }
    pub fn convert_scene_to_structural_node(&mut self, id: SceneId, kind: NodeKind) -> Result<()> {
        Ok(self.store.convert_scene_to_structural_node(id, kind)?)
    }
    pub fn list_archived_structural_nodes(
        &self,
    ) -> Result<Vec<story_storage::StructuralNodeSummary>> {
        Ok(self.store.list_archived_structural_nodes()?)
    }
    pub fn next_structural_node_position(&self, parent: Option<NodeId>) -> Result<u32> {
        Ok(self.store.next_structural_node_position(parent)?)
    }
    pub fn next_outline_item_position(&self, parent: story_storage::OutlineParent) -> Result<u32> {
        Ok(self.store.next_outline_item_position(parent)?)
    }
    pub fn get_scene(&self, id: SceneId) -> Result<SceneRecord> {
        Ok(self.store.get_scene(id)?)
    }
    pub fn list_scenes(&self, include_archived: bool) -> Result<Vec<SceneRecord>> {
        Ok(self.store.list_scenes(include_archived)?)
    }
    pub fn list_scene_placements(
        &self,
        include_archived: bool,
    ) -> Result<Vec<(SceneId, Option<NodeId>)>> {
        Ok(self.store.list_scene_placements(include_archived)?)
    }
    pub fn list_unplaced_scene_ids(&self, include_archived: bool) -> Result<Vec<SceneId>> {
        Ok(self.store.list_unplaced_scene_ids(include_archived)?)
    }
    pub fn list_scene_placement_summaries(
        &self,
        include_archived: bool,
    ) -> Result<Vec<story_storage::ScenePlacementSummary>> {
        Ok(self
            .store
            .list_scene_placement_summaries(include_archived)?)
    }
    pub fn list_scene_synopses(&self, include_archived: bool) -> Result<Vec<(SceneId, String)>> {
        Ok(self.store.list_scene_synopses(include_archived)?)
    }
    pub fn list_scene_outliner_sort_metadata(
        &self,
    ) -> Result<Vec<story_storage::SceneOutlinerSortMetadata>> {
        Ok(self.store.list_scene_outliner_sort_metadata()?)
    }
    pub fn list_manuscript_statuses(&self) -> Result<Vec<story_core::ManuscriptStatusDefinition>> {
        Ok(self.store.list_manuscript_statuses()?)
    }
    pub fn update_manuscript_statuses(
        &mut self,
        definitions: &[story_core::ManuscriptStatusDefinition],
    ) -> Result<()> {
        Ok(self.store.update_manuscript_statuses(definitions)?)
    }
    pub fn scene_is_included(&self, id: SceneId) -> Result<bool> {
        Ok(self.store.scene_is_included(id)?)
    }
    pub fn set_scene_included(&mut self, id: SceneId, included: bool) -> Result<()> {
        Ok(self.store.set_scene_included(id, included)?)
    }
    pub fn set_scene_inclusions(&mut self, ids: &[SceneId], included: bool) -> Result<()> {
        Ok(self.store.set_scene_inclusions(ids, included)?)
    }
    pub fn list_excluded_scene_ids(&self) -> Result<Vec<SceneId>> {
        Ok(self.store.list_excluded_scene_ids()?)
    }
    pub fn update_scene_metadata(&mut self, scene: &Scene) -> Result<()> {
        Ok(self.store.update_scene(scene)?)
    }
    pub fn update_scene_statuses(
        &mut self,
        scenes: &[SceneId],
        status: story_core::SceneStatus,
    ) -> Result<()> {
        Ok(self.store.update_scene_statuses(scenes, status)?)
    }
    pub fn update_scene_target_words(
        &mut self,
        scenes: &[SceneId],
        target_words: Option<u64>,
    ) -> Result<()> {
        Ok(self.store.update_scene_target_words(scenes, target_words)?)
    }
    pub fn update_scene_synopses(&mut self, scenes: &[SceneId], synopsis: &str) -> Result<()> {
        Ok(self.store.update_scene_synopses(scenes, synopsis)?)
    }
    pub fn update_scene_purposes(&mut self, scenes: &[SceneId], purpose: &str) -> Result<()> {
        Ok(self.store.update_scene_purposes(scenes, purpose)?)
    }
    pub fn update_scene_goals(&mut self, scenes: &[SceneId], goal: &str) -> Result<()> {
        Ok(self.store.update_scene_goals(scenes, goal)?)
    }
    pub fn update_scene_outcomes(&mut self, scenes: &[SceneId], outcome: &str) -> Result<()> {
        Ok(self.store.update_scene_outcomes(scenes, outcome)?)
    }
    pub fn update_scene_pov_characters(
        &mut self,
        scenes: &[SceneId],
        character: Option<story_core::CharacterId>,
    ) -> Result<()> {
        Ok(self.store.update_scene_pov_characters(scenes, character)?)
    }
    pub fn update_scene_start_locations(
        &mut self,
        scenes: &[SceneId],
        location: Option<story_core::LocationId>,
    ) -> Result<()> {
        Ok(self.store.update_scene_start_locations(scenes, location)?)
    }
    pub fn update_scene_end_locations(
        &mut self,
        scenes: &[SceneId],
        location: Option<story_core::LocationId>,
    ) -> Result<()> {
        Ok(self.store.update_scene_end_locations(scenes, location)?)
    }
    pub fn move_scene(&mut self, scene: SceneId, destination: NodeId, position: u32) -> Result<()> {
        Ok(self.store.move_scene(scene, destination, position)?)
    }
    pub fn move_scene_to_book(&mut self, scene: SceneId, position: u32) -> Result<()> {
        Ok(self.store.move_scene_to_book(scene, position)?)
    }
    pub fn move_scene_to_scene(
        &mut self,
        scene: SceneId,
        parent: SceneId,
        position: u32,
    ) -> Result<()> {
        Ok(self.store.move_scene_to_scene(scene, parent, position)?)
    }
    pub fn reorder_scene(&mut self, scene: SceneId, position: u32) -> Result<()> {
        let record = self.store.get_scene(scene)?;
        if let Some(chapter) = record.chapter_id {
            Ok(self.store.move_scene(scene, chapter, position)?)
        } else if record.position.is_some() {
            Ok(self.store.move_scene_to_book(scene, position)?)
        } else {
            Err(AppError::Domain("scene has no manuscript placement".into()))
        }
    }
    pub fn archive_scene(&mut self, id: SceneId) -> Result<()> {
        Ok(self.store.archive_scene(id)?)
    }
    pub fn restore_archived_scene(&mut self, id: SceneId) -> Result<()> {
        Ok(self.store.restore_archived_scene(id)?)
    }

    pub fn create_research_item(
        &mut self,
        title: &str,
        body: &str,
        media_type: &str,
        source_path: Option<&str>,
        source_hash: Option<&str>,
    ) -> Result<ResearchId> {
        Ok(self
            .store
            .create_research_item(title, body, media_type, source_path, source_hash)?)
    }
    pub fn list_research_items(&self) -> Result<Vec<story_storage::ResearchSummary>> {
        Ok(self.store.list_research_items()?)
    }
    pub fn load_research_text(&self, id: ResearchId) -> Result<String> {
        Ok(self.store.load_research_text(id)?)
    }
    pub fn create_issue(&mut self, title: &str) -> Result<IssueId> {
        Ok(self.store.create_issue(title)?)
    }
    pub fn set_issue_status(&mut self, issue: IssueId, status: &str) -> Result<()> {
        Ok(self.store.set_issue_status(issue, status)?)
    }
    pub fn link_issue(&mut self, scene: SceneId, issue: IssueId) -> Result<()> {
        Ok(self.store.link_issue(scene, issue)?)
    }
    pub fn list_issues(&self) -> Result<Vec<story_storage::IssueSummary>> {
        Ok(self.store.list_issues()?)
    }
    pub fn list_issue_scenes(
        &self,
        issue: IssueId,
    ) -> Result<Vec<story_storage::IssueSceneSummary>> {
        Ok(self.store.list_issue_scenes(issue)?)
    }
    pub fn import_reading_document(
        &mut self,
        document: &story_reading::ReferenceDocument,
        source: &str,
    ) -> Result<ReadingId> {
        Ok(self.store.import_reading_document(document, source)?)
    }
    pub fn set_reading_document_language(
        &mut self,
        id: ReadingId,
        language_code: Option<&str>,
    ) -> Result<()> {
        Ok(self
            .store
            .set_reading_document_language(id, language_code)?)
    }
    /// Applies a previously inspected manuscript staging object to a new project.
    /// Callers should import into a fresh destination so any failed write can
    /// be discarded without touching the source document.
    pub fn import_staged_manuscript(
        &mut self,
        staging: &story_import::ManuscriptStaging,
    ) -> Result<(ImportRunId, Vec<SceneId>)> {
        self.import_staged_manuscript_impl(staging)
    }

    /// Maps a read-only Scrivener inventory into a fresh WIDE project.
    /// The CLI caller must stage the destination and publish it only after
    /// import and project validation both succeed.
    pub fn import_scrivener_inventory(
        &mut self,
        inventory: &story_import::ScrivenerProjectInventory,
        plan: &story_import::ScrivenerImportPlan,
        mode: story_import::ScrivenerImportMode,
    ) -> Result<(ImportRunId, Vec<SceneId>)> {
        self.import_scrivener_inventory_impl(inventory, plan, mode)
    }

    pub fn get_import_run_summary(
        &self,
        run: ImportRunId,
    ) -> Result<story_storage::ImportRunSummary> {
        Ok(self.store.get_import_run_summary(run)?)
    }
    pub fn merge_review_text(
        &mut self,
        scene: SceneId,
        base: &str,
        reviewed_text: &str,
    ) -> Result<story_import::ThreeWayMerge> {
        let (current, expected_hash) = self.load_scene_text(scene)?;
        let result = story_import::three_way_merge(base, &current, reviewed_text);
        if let Some(merged) = &result.merged_text {
            self.save_scene_text(scene, Some(&expected_hash), merged)?;
        }
        Ok(result)
    }
    pub fn resolve_review_text(
        &mut self,
        scene: SceneId,
        base: &str,
        reviewed_text: &str,
        choices: &[story_import::MergeConflictChoice],
    ) -> Result<String> {
        let (current, expected_hash) = self.load_scene_text(scene)?;
        let merged = story_import::resolve_three_way_merge(base, &current, reviewed_text, choices)
            .map_err(AppError::Domain)?;
        self.save_scene_text(scene, Some(&expected_hash), &merged)?;
        Ok(merged)
    }
    pub fn merge_docx_review(
        &mut self,
        scene: SceneId,
        base: &str,
        review_file: impl AsRef<Path>,
        accept_changes: bool,
    ) -> Result<story_import::ThreeWayMerge> {
        let reviewed = story_import::docx_review_text(review_file, accept_changes)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        self.merge_review_text(scene, base, &reviewed)
    }
    pub fn inspect_docx_review(
        &self,
        review_file: impl AsRef<Path>,
    ) -> Result<Vec<story_import::DocxReviewItem>> {
        story_import::inspect_docx_review(review_file)
            .map_err(|error| AppError::Domain(error.to_string()))
    }
    pub fn effective_scene_word_count_policy(&self, id: SceneId) -> Result<WordCountPolicy> {
        Ok(self.store.effective_scene_word_count_policy(id)?)
    }
    pub fn get_scene_metadata(&self, id: SceneId) -> Result<Scene> {
        Ok(self.store.get_scene_metadata(id)?)
    }
    pub fn save_scene_text(
        &mut self,
        id: SceneId,
        expected_hash: Option<&str>,
        text: &str,
    ) -> Result<String> {
        Ok(self.store.save_text(id, expected_hash, text)?)
    }
    /// Apply a single explicit editor suggestion to a scene only if the source
    /// revision and selected passage still match the values shown to the author.
    /// The replacement is persisted through the normal journalled save path.
    pub fn apply_scene_text_suggestion(
        &mut self,
        id: SceneId,
        expected_hash: &str,
        byte_range: std::ops::Range<usize>,
        expected_text: &str,
        replacement: &str,
    ) -> Result<String> {
        let (mut text, current_hash) = self.load_scene_text(id)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(
                "suggestion is stale because the manuscript changed after analysis".into(),
            )
            .into());
        }
        if byte_range.start > byte_range.end
            || byte_range.end > text.len()
            || !text.is_char_boundary(byte_range.start)
            || !text.is_char_boundary(byte_range.end)
        {
            return Err(AppError::Domain(
                "suggestion range is not a valid UTF-8 byte range".into(),
            ));
        }
        if &text[byte_range.clone()] != expected_text {
            return Err(StorageError::Conflict(
                "suggestion is stale because the selected passage no longer matches".into(),
            )
            .into());
        }
        text.replace_range(byte_range, replacement);
        self.save_scene_text(id, Some(expected_hash), &text)
    }
    /// Apply an explicit proofreading suggestion to structural-container prose
    /// only when its saved revision and exact source passage still match.
    pub fn apply_content_unit_text_suggestion(
        &mut self,
        id: ContentUnitId,
        expected_hash: &str,
        byte_range: std::ops::Range<usize>,
        expected_text: &str,
        replacement: &str,
    ) -> Result<String> {
        let (mut text, current_hash) = self.load_content_unit_text(id)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(
                "suggestion is stale because the manuscript changed after analysis".into(),
            )
            .into());
        }
        if byte_range.start > byte_range.end
            || byte_range.end > text.len()
            || !text.is_char_boundary(byte_range.start)
            || !text.is_char_boundary(byte_range.end)
        {
            return Err(AppError::Domain(
                "suggestion range is not a valid UTF-8 byte range".into(),
            ));
        }
        if &text[byte_range.clone()] != expected_text {
            return Err(StorageError::Conflict(
                "suggestion is stale because the selected passage no longer matches".into(),
            )
            .into());
        }
        text.replace_range(byte_range, replacement);
        self.save_content_unit_text(id, Some(expected_hash), &text)
    }
    pub fn create_story_object(&mut self, name: &str, description: &str) -> Result<StoryObjectId> {
        Ok(self.store.create_story_object(name, description)?)
    }
    pub fn list_story_objects(&self) -> Result<Vec<story_storage::StoryObjectRecord>> {
        Ok(self.store.list_story_objects()?)
    }
    pub fn list_scene_mentions(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::DetectedMentionRecord>> {
        Ok(self.store.list_scene_mentions(scene)?)
    }
    pub fn confirmed_entity_mention_appearances(
        &self,
        kind: MentionEntityKind,
        entity_id: &str,
    ) -> Result<Vec<EntityMentionAppearance>> {
        let mut appearances = Vec::new();
        for scene in self.store.list_scenes(false)? {
            for mention in self.store.list_scene_mentions(scene.scene.id)? {
                if mention.state == "confirmed"
                    && mention.entity_kind.as_deref() == Some(kind.as_str())
                    && mention.entity_id.as_deref() == Some(entity_id)
                {
                    appearances.push(EntityMentionAppearance {
                        scene_id: scene.scene.id,
                        scene_title: scene.scene.title.clone(),
                        mention,
                    });
                }
            }
        }
        Ok(appearances)
    }

    pub fn reindex_scene_mentions(&mut self, scene: SceneId, text: &str, hash: &str) -> Result<()> {
        Ok(self.store.reindex_scene_mentions(scene, text, hash)?)
    }
    pub fn confirm_scene_mention(
        &mut self,
        mention: MentionId,
        kind: MentionEntityKind,
        entity_id: &str,
    ) -> Result<()> {
        Ok(self.store.confirm_scene_mention(mention, kind, entity_id)?)
    }
    pub fn dismiss_scene_mention(&mut self, mention: MentionId) -> Result<()> {
        Ok(self.store.dismiss_scene_mention(mention)?)
    }
    pub fn create_personal_comment(
        &mut self,
        scene: SceneId,
        start: u64,
        end: u64,
        quote: &str,
        body: &str,
    ) -> Result<PersonalCommentId> {
        Ok(self
            .store
            .create_personal_comment(scene, start, end, quote, body)?)
    }
    pub fn list_scene_comments(
        &self,
        scene: SceneId,
    ) -> Result<Vec<story_storage::PersonalCommentRecord>> {
        Ok(self.store.list_scene_comments(scene)?)
    }
    pub fn set_personal_comment_state(
        &mut self,
        comment: PersonalCommentId,
        state: &str,
    ) -> Result<()> {
        Ok(self.store.set_personal_comment_state(comment, state)?)
    }
    pub fn create_scratchpad_note(&mut self, title: &str, body: &str) -> Result<ScratchpadId> {
        Ok(self.store.create_scratchpad_note(title, body)?)
    }
    pub fn list_scratchpad_notes(&self, include_archived: bool) -> Result<Vec<ScratchpadNote>> {
        Ok(self.store.list_scratchpad_notes(include_archived)?)
    }
    pub fn update_scratchpad_note(
        &mut self,
        id: ScratchpadId,
        title: &str,
        body: &str,
        pinned: bool,
    ) -> Result<()> {
        Ok(self.store.update_scratchpad_note(id, title, body, pinned)?)
    }
    pub fn promote_scratchpad_note(
        &mut self,
        id: ScratchpadId,
        destination_kind: &str,
        destination_id: &str,
    ) -> Result<()> {
        Ok(self
            .store
            .promote_scratchpad_note(id, destination_kind, destination_id)?)
    }
    pub fn load_scene_text(&self, id: SceneId) -> Result<(String, String)> {
        Ok(self.store.load_text(id)?)
    }
    pub fn read_external_scene_text(&self, id: SceneId) -> Result<(String, String)> {
        Ok(self.store.read_external_scene_text(id)?)
    }
    pub fn accept_external_scene_text(
        &mut self,
        id: SceneId,
        expected_project_hash: &str,
        expected_external_hash: &str,
    ) -> Result<(String, String)> {
        Ok(self.store.accept_external_scene_text(
            id,
            expected_project_hash,
            expected_external_hash,
        )?)
    }
}

#[allow(dead_code)]
fn _storage_result(_: StorageResult<()>) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    mod compilation;
    mod document_import;
    mod project_history;
    mod ranperen;
    mod scene_merge;
    mod scrivener;
    use std::fs;

    mod analysis;
    mod narrative_entities;
    mod processing;
    mod project_model;
    mod publication;
}
