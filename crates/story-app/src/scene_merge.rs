//! Scene document merge planning, atomic application, and guarded Undo/Redo.

use super::{AppError, Result, WriterApp};
use story_core::{
    CharacterId, CustomFieldDefinition, CustomFieldOwner, EventId, FieldValue, NodeId,
    ParticipationRole, Scene, SceneId, ScenePlotline, WordAttributionPolicy,
};
use story_storage::{SceneRecord, StorageError};

#[derive(Clone)]
struct SceneMergeCheckpoint {
    primary: SceneId,
    metadata: Scene,
    original_text: String,
    merged_text: String,
    characters: Vec<(CharacterId, ParticipationRole)>,
    plots: Vec<ScenePlotline>,
    events: Vec<(EventId, String)>,
    custom: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
}

#[derive(Clone)]
struct SceneMergeUndoState {
    checkpoint: SceneMergeCheckpoint,
    scene_ids: Vec<SceneId>,
    archived_sources: Vec<SceneId>,
    source_states: Vec<SceneMergeSceneState>,
    merged_metadata: Scene,
    merged_characters: Vec<(CharacterId, ParticipationRole)>,
    merged_plots: Vec<ScenePlotline>,
    merged_events: Vec<(EventId, String)>,
    merged_custom: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
    included: bool,
    applied: bool,
}

#[derive(Clone)]
struct SceneMergeSceneState {
    metadata: Scene,
    text: String,
    chapter_id: Option<NodeId>,
    parent_scene_id: Option<SceneId>,
    position: Option<u32>,
    characters: Vec<(CharacterId, ParticipationRole)>,
    plots: Vec<ScenePlotline>,
    events: Vec<(EventId, String)>,
    custom: Vec<(CustomFieldDefinition, Option<FieldValue>)>,
    included: bool,
}

fn scene_merge_metadata_matches(left: &Scene, right: &Scene) -> bool {
    left.id == right.id
        && left.title == right.title
        && left.synopsis == right.synopsis
        && left.status == right.status
        && left.target_words == right.target_words
        && left.purpose == right.purpose
        && left.goal == right.goal
        && left.outcome == right.outcome
        && left.start_time == right.start_time
        && left.end_time == right.end_time
        && left.pov_character == right.pov_character
        && left.start_location == right.start_location
        && left.end_location == right.end_location
        && left.language_code == right.language_code
        && left.word_count_policy == right.word_count_policy
        && left.archived == right.archived
}

fn scene_plotlines_match(left: &[ScenePlotline], right: &[ScenePlotline]) -> bool {
    left.len() == right.len()
        && left.iter().all(|plot| {
            right.iter().any(|candidate| {
                candidate.plotline_id == plot.plotline_id
                    && candidate.role == plot.role
                    && candidate.share_basis_points == plot.share_basis_points
            })
        })
}

fn custom_field_values_match(
    left: &[(CustomFieldDefinition, Option<FieldValue>)],
    right: &[(CustomFieldDefinition, Option<FieldValue>)],
) -> bool {
    left.len() == right.len()
        && left.iter().all(|(definition, value)| {
            right
                .iter()
                .any(|(candidate, other_value)| candidate == definition && other_value == value)
        })
}
#[derive(Default)]
pub(super) struct SceneMergeHistory {
    last: Option<SceneMergeUndoState>,
}

impl WriterApp {
    pub fn scene_merge_conflicts(&self, scenes: &[SceneId]) -> Result<Vec<String>> {
        let records = self.contiguous_scene_merge_records(scenes)?;
        let first = &records[0].scene;
        let mut conflicts = Vec::new();
        for record in records.iter().skip(1) {
            let other = &record.scene;
            for (label, differs) in [
                (
                    "synopsis",
                    !first.synopsis.is_empty()
                        && !other.synopsis.is_empty()
                        && first.synopsis != other.synopsis,
                ),
                ("status", first.status != other.status),
                (
                    "purpose",
                    !first.purpose.is_empty()
                        && !other.purpose.is_empty()
                        && first.purpose != other.purpose,
                ),
                (
                    "goal",
                    !first.goal.is_empty() && !other.goal.is_empty() && first.goal != other.goal,
                ),
                (
                    "outcome",
                    !first.outcome.is_empty()
                        && !other.outcome.is_empty()
                        && first.outcome != other.outcome,
                ),
                (
                    "story start/end time",
                    ((!first.start_time.eq(&story_core::StoryTime::unknown())
                        && !other.start_time.eq(&story_core::StoryTime::unknown())
                        && first.start_time != other.start_time)
                        || (!first.end_time.eq(&story_core::StoryTime::unknown())
                            && !other.end_time.eq(&story_core::StoryTime::unknown())
                            && first.end_time != other.end_time)),
                ),
                (
                    "POV character",
                    first.pov_character.is_some()
                        && other.pov_character.is_some()
                        && first.pov_character != other.pov_character,
                ),
                (
                    "start/end location",
                    (first.start_location.is_some()
                        && other.start_location.is_some()
                        && first.start_location != other.start_location)
                        || (first.end_location.is_some()
                            && other.end_location.is_some()
                            && first.end_location != other.end_location),
                ),
                (
                    "language",
                    first.language_code.is_some()
                        && other.language_code.is_some()
                        && first.language_code != other.language_code,
                ),
                (
                    "word-count policy",
                    first.word_count_policy.is_some()
                        && other.word_count_policy.is_some()
                        && first.word_count_policy != other.word_count_policy,
                ),
                (
                    "publication inclusion",
                    self.scene_is_included(first.id)? != self.scene_is_included(other.id)?,
                ),
            ] {
                if differs {
                    conflicts.push(label.to_owned());
                }
            }
        }

        let first_characters = self.scene_character_participation(first.id)?;
        let mut characters = first_characters.clone();
        let first_plots = self.scene_plotline_links(first.id)?;
        let mut plots = first_plots.clone();
        let first_events = self.scene_event_links(first.id)?;
        let mut events = first_events.clone();
        let first_fields = self.scene_custom_field_values(first.id)?;
        let mut custom_values = first_fields;
        let mut first_pov = first_characters
            .iter()
            .find_map(|(character, role)| (*role == ParticipationRole::Pov).then_some(*character));
        for record in records.iter().skip(1) {
            for character in self.scene_character_participation(record.scene.id)? {
                if character.1 == ParticipationRole::Pov {
                    if first_pov.is_some_and(|pov| pov != character.0) {
                        conflicts.push("POV character".into());
                    } else if first_pov.is_none() {
                        first_pov = Some(character.0);
                    }
                }
                if let Some((_, role)) = characters.iter().find(|entry| entry.0 == character.0) {
                    if *role != character.1 {
                        conflicts.push("character participation roles".into());
                    }
                } else {
                    characters.push(character);
                }
            }
            for plot in self.scene_plotline_links(record.scene.id)? {
                if let Some(existing) = plots
                    .iter()
                    .find(|entry| entry.plotline_id == plot.plotline_id)
                {
                    if existing.role != plot.role
                        || existing.share_basis_points != plot.share_basis_points
                    {
                        conflicts.push("plotline roles or word shares".into());
                    }
                } else {
                    plots.push(plot);
                }
            }
            for event in self.scene_event_links(record.scene.id)? {
                if let Some(existing) = events.iter().find(|entry| entry.0 == event.0) {
                    if existing.1 != event.1 {
                        conflicts.push("story-event relationships".into());
                    }
                } else {
                    events.push(event);
                }
            }
            let other_fields = self.scene_custom_field_values(record.scene.id)?;
            for (definition, value) in other_fields {
                if let Some((_, existing)) = custom_values
                    .iter_mut()
                    .find(|(candidate, _)| candidate.id == definition.id)
                {
                    if let (
                        Some(FieldValue::EntityRefs(current)),
                        Some(FieldValue::EntityRefs(additional)),
                    ) = (existing.as_mut(), value.as_ref())
                    {
                        for target in additional {
                            if !current.contains(target) {
                                current.push(target.clone());
                            }
                        }
                    } else if existing.is_some() && value.is_some() && existing != &value {
                        conflicts.push(format!("custom metadata: {}", definition.name));
                    }
                } else {
                    custom_values.push((definition, value));
                }
            }
        }
        conflicts.sort();
        conflicts.dedup();
        Ok(conflicts)
    }

    /// Merge adjacent sibling Scenes in manuscript order. The first Scene
    /// keeps its stable identity. Source Scenes are archived, not hard-deleted,
    /// and a pre-merge snapshot is created for each document. When conflicts
    /// exist, callers must obtain explicit author consent to retain the first
    /// Scene's conflicting values. Distinct character, plotline, event and
    /// custom entity-reference associations are combined.
    pub fn merge_scene_documents(
        &mut self,
        scenes: &[SceneId],
        expected_hashes: &[String],
        keep_first_conflicts: bool,
    ) -> Result<SceneId> {
        self.merge_scene_documents_with_hook(scenes, expected_hashes, keep_first_conflicts, |_| {
            Ok(())
        })
    }

    /// Reverse the most recently completed Scene merge while its resulting
    /// manuscript and metadata are unchanged. The archive records and the
    /// pre-merge snapshots remain the durable recovery path after this
    /// process exits; this operation provides immediate, conflict-checked
    /// Ctrl+Z behavior in the current session.
    pub fn has_scene_merge_undo(&self) -> bool {
        self.scene_merge
            .last
            .as_ref()
            .is_some_and(|undo| undo.applied)
    }

    pub fn has_scene_merge_redo(&self) -> bool {
        self.scene_merge
            .last
            .as_ref()
            .is_some_and(|undo| !undo.applied)
    }

    pub fn undo_last_scene_merge(&mut self) -> Result<Option<SceneId>> {
        let Some(undo) = self.scene_merge.last.clone() else {
            return Ok(None);
        };
        if !undo.applied {
            return Ok(None);
        }
        if !self.scene_merge_matches_undo(&undo)? {
            return Err(AppError::Domain(
                "the merged Scene changed after the merge; Undo was not applied, and the archived source Scenes remain available for recovery".into(),
            ));
        }
        let records = self.list_scenes(true)?;
        if undo.archived_sources.iter().any(|source| {
            !records
                .iter()
                .any(|record| record.scene.id == *source && record.scene.archived)
        }) {
            return Err(AppError::Domain(
                "an archived source Scene changed state after the merge; Undo was not applied"
                    .into(),
            ));
        }
        self.rollback_scene_merge(&undo.archived_sources, &undo.checkpoint)?;
        if let Some(undo) = self.scene_merge.last.as_mut() {
            undo.applied = false;
        }
        Ok(Some(undo.checkpoint.primary))
    }

    pub fn redo_last_scene_merge(&mut self) -> Result<Option<SceneId>> {
        let Some(undo) = self.scene_merge.last.clone() else {
            return Ok(None);
        };
        if undo.applied {
            return Ok(None);
        }
        if !self.scene_merge_matches_original(&undo)? {
            return Err(AppError::Domain(
                "a Scene changed after merge Undo; Redo was not applied".into(),
            ));
        }
        let hashes = undo
            .scene_ids
            .iter()
            .map(|scene| self.load_scene_text(*scene).map(|(_, hash)| hash))
            .collect::<Result<Vec<_>>>()?;
        self.merge_scene_documents(&undo.scene_ids, &hashes, true)
            .map(Some)
    }

    fn scene_merge_matches_undo(&self, undo: &SceneMergeUndoState) -> Result<bool> {
        let primary = undo.checkpoint.primary;
        let (text, _) = self.load_scene_text(primary)?;
        let metadata = self.get_scene_metadata(primary)?;
        if text != undo.checkpoint.merged_text
            || !scene_merge_metadata_matches(&metadata, &undo.merged_metadata)
            || self.scene_character_participation(primary)? != undo.merged_characters
            || !scene_plotlines_match(&self.scene_plotline_links(primary)?, &undo.merged_plots)
            || self.scene_event_links(primary)? != undo.merged_events
            || !custom_field_values_match(
                &self.scene_custom_field_values(primary)?,
                &undo.merged_custom,
            )
            || self.scene_is_included(primary)? != undo.included
        {
            return Ok(false);
        }
        Ok(true)
    }

    fn scene_merge_matches_original(&self, undo: &SceneMergeUndoState) -> Result<bool> {
        let primary = undo.checkpoint.primary;
        let (text, _) = self.load_scene_text(primary)?;
        let metadata = self.get_scene_metadata(primary)?;
        if text != undo.checkpoint.original_text
            || !scene_merge_metadata_matches(&metadata, &undo.checkpoint.metadata)
            || self.scene_character_participation(primary)? != undo.checkpoint.characters
            || !scene_plotlines_match(&self.scene_plotline_links(primary)?, &undo.checkpoint.plots)
            || self.scene_event_links(primary)? != undo.checkpoint.events
            || !custom_field_values_match(
                &self.scene_custom_field_values(primary)?,
                &undo.checkpoint.custom,
            )
            || self.scene_is_included(primary)? != undo.included
        {
            return Ok(false);
        }
        for source in &undo.source_states {
            if !self.scene_merge_source_state_matches(source)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn scene_merge_source_state_matches(&self, expected: &SceneMergeSceneState) -> Result<bool> {
        let Some(record) = self
            .list_scenes(true)?
            .into_iter()
            .find(|record| record.scene.id == expected.metadata.id)
        else {
            return Ok(false);
        };
        let (text, _) = self.load_scene_text(expected.metadata.id)?;
        Ok(!record.scene.archived
            && scene_merge_metadata_matches(&record.scene, &expected.metadata)
            && text == expected.text
            && record.chapter_id == expected.chapter_id
            && record.parent_scene_id == expected.parent_scene_id
            && record.position == expected.position
            && self.scene_character_participation(expected.metadata.id)? == expected.characters
            && scene_plotlines_match(
                &self.scene_plotline_links(expected.metadata.id)?,
                &expected.plots,
            )
            && self.scene_event_links(expected.metadata.id)? == expected.events
            && custom_field_values_match(
                &self.scene_custom_field_values(expected.metadata.id)?,
                &expected.custom,
            )
            && self.scene_is_included(expected.metadata.id)? == expected.included)
    }

    pub(super) fn merge_scene_documents_with_hook(
        &mut self,
        scenes: &[SceneId],
        expected_hashes: &[String],
        keep_first_conflicts: bool,
        mut after_mutation: impl FnMut(&str) -> Result<()>,
    ) -> Result<SceneId> {
        let records = self.contiguous_scene_merge_records(scenes)?;
        if expected_hashes.len() != records.len() {
            return Err(AppError::Domain(
                "the selected Scenes changed before merge".into(),
            ));
        }
        let conflicts = self.scene_merge_conflicts(scenes)?;
        if !conflicts.is_empty() && !keep_first_conflicts {
            return Err(AppError::Domain(format!(
                "resolve or explicitly keep the first Scene's conflicting values: {}",
                conflicts.join(", ")
            )));
        }
        for (record, expected) in records.iter().zip(expected_hashes) {
            if record.content_hash != *expected {
                return Err(StorageError::Conflict(
                    "a selected Scene changed before the merge could begin".into(),
                )
                .into());
            }
        }

        let primary = records[0].scene.id;
        let original_metadata = records[0].scene.clone();
        let original_characters = self.scene_character_participation(primary)?;
        let original_plots = self.scene_plotline_links(primary)?;
        let original_events = self.scene_event_links(primary)?;
        let original_custom = self.scene_custom_field_values(primary)?;
        let mut texts = Vec::with_capacity(records.len());
        for record in &records {
            let (text, hash) = self.load_scene_text(record.scene.id)?;
            if hash != record.content_hash {
                return Err(StorageError::Conflict(
                    "a selected Scene changed while preparing the merge".into(),
                )
                .into());
            }
            texts.push(text);
            self.create_snapshot(record.scene.id, "Before merging Scene documents")?;
        }
        let merged_text = texts
            .iter()
            .filter(|text| !text.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n\n");
        let checkpoint = SceneMergeCheckpoint {
            primary,
            metadata: original_metadata,
            original_text: texts[0].clone(),
            merged_text: merged_text.clone(),
            characters: original_characters,
            plots: original_plots,
            events: original_events.clone(),
            custom: original_custom.clone(),
        };

        let mut characters: Vec<(CharacterId, ParticipationRole)> = Vec::new();
        let mut plots = Vec::new();
        let mut events = original_events.clone();
        let mut custom = original_custom.clone();
        for record in &records {
            for character in self.scene_character_participation(record.scene.id)? {
                if let Some(index) = characters.iter().position(|entry| entry.0 == character.0) {
                    let has_other_pov = characters
                        .iter()
                        .any(|(id, role)| *id != character.0 && *role == ParticipationRole::Pov);
                    if character.1 == ParticipationRole::Pov
                        && characters[index].1 != ParticipationRole::Pov
                        && !has_other_pov
                    {
                        characters[index].1 = ParticipationRole::Pov;
                    }
                } else {
                    let role = if character.1 == ParticipationRole::Pov
                        && characters
                            .iter()
                            .any(|(_, existing_role)| *existing_role == ParticipationRole::Pov)
                    {
                        // Keep the first POV when the author confirms a
                        // conflicting merge; retain later participants as
                        // ordinary characters rather than creating an
                        // invalid Scene with multiple POV characters.
                        ParticipationRole::Major
                    } else {
                        character.1
                    };
                    characters.push((character.0, role));
                }
            }
            for plot in self.scene_plotline_links(record.scene.id)? {
                if !plots
                    .iter()
                    .any(|existing: &ScenePlotline| existing.plotline_id == plot.plotline_id)
                {
                    plots.push(plot);
                }
            }
            for event in self.scene_event_links(record.scene.id)? {
                if !events
                    .iter()
                    .any(|existing: &(EventId, String)| existing.0 == event.0)
                {
                    events.push(event);
                }
            }
            for (definition, value) in self.scene_custom_field_values(record.scene.id)? {
                if let Some((_, current)) = custom
                    .iter_mut()
                    .find(|(candidate, _)| candidate.id == definition.id)
                {
                    if current.is_none() {
                        *current = value;
                    } else if let (
                        Some(FieldValue::EntityRefs(current)),
                        Some(FieldValue::EntityRefs(additional)),
                    ) = (current.as_mut(), value)
                    {
                        for target in additional {
                            if !current.contains(&target) {
                                current.push(target);
                            }
                        }
                    }
                } else {
                    custom.push((definition, value));
                }
            }
        }

        let mut merged_metadata = records[0].scene.clone();
        for record in records.iter().skip(1) {
            let other = &record.scene;
            if merged_metadata.synopsis.is_empty() && !other.synopsis.is_empty() {
                merged_metadata.synopsis.clone_from(&other.synopsis);
            }
            if merged_metadata.purpose.is_empty() && !other.purpose.is_empty() {
                merged_metadata.purpose.clone_from(&other.purpose);
            }
            if merged_metadata.goal.is_empty() && !other.goal.is_empty() {
                merged_metadata.goal.clone_from(&other.goal);
            }
            if merged_metadata.outcome.is_empty() && !other.outcome.is_empty() {
                merged_metadata.outcome.clone_from(&other.outcome);
            }
            if merged_metadata.start_time == story_core::StoryTime::unknown() {
                merged_metadata.start_time = other.start_time;
            }
            if merged_metadata.end_time == story_core::StoryTime::unknown() {
                merged_metadata.end_time = other.end_time;
            }
            if merged_metadata.pov_character.is_none() {
                merged_metadata.pov_character = other.pov_character;
            }
            if merged_metadata.start_location.is_none() {
                merged_metadata.start_location = other.start_location;
            }
            if merged_metadata.end_location.is_none() {
                merged_metadata.end_location = other.end_location;
            }
            if merged_metadata.language_code.is_none() {
                merged_metadata
                    .language_code
                    .clone_from(&other.language_code);
            }
            if merged_metadata.word_count_policy.is_none() {
                merged_metadata.word_count_policy = other.word_count_policy;
            }
        }
        if let Some((pov_character, _)) = characters
            .iter()
            .find(|(_, role)| *role == ParticipationRole::Pov)
        {
            merged_metadata.pov_character = Some(*pov_character);
        }
        let targets = records
            .iter()
            .map(|record| record.scene.target_words)
            .collect::<Vec<_>>();
        if targets.iter().any(Option::is_some) {
            merged_metadata.target_words =
                Some(targets.into_iter().flatten().try_fold(0u64, |sum, value| {
                    sum.checked_add(value).ok_or_else(|| {
                        AppError::Domain(
                            "combined planned word target exceeds the supported range".into(),
                        )
                    })
                })?);
        }

        let merged_hash = self.save_scene_text(primary, Some(&expected_hashes[0]), &merged_text)?;
        let update = (|| -> Result<()> {
            after_mutation("text")?;
            self.update_scene_metadata(&merged_metadata)?;
            after_mutation("metadata")?;
            self.set_scene_characters(primary, &characters)?;
            after_mutation("characters")?;
            self.set_scene_plotlines(primary, &plots, WordAttributionPolicy::EqualShare)?;
            after_mutation("plotlines")?;
            self.set_scene_event_links(primary, &events)?;
            after_mutation("events")?;
            for (definition, value) in custom {
                if let Some(value) = value {
                    self.set_custom_field_for_owner(
                        CustomFieldOwner::Scene(primary),
                        definition.id,
                        &value,
                    )?;
                }
            }
            after_mutation("custom metadata")?;
            let included = self.scene_is_included(primary)?;
            if records
                .iter()
                .skip(1)
                .any(|record| self.scene_is_included(record.scene.id).ok() != Some(included))
            {
                // Inclusion conflicts require the same explicit keep-first
                // confirmation as other scalar manuscript metadata.
                if !keep_first_conflicts {
                    return Err(AppError::Domain("publication inclusion differs between selected Scenes; confirm the first Scene's setting".into()));
                }
            }
            Ok(())
        })();
        if let Err(error) = update {
            let rollback = self.rollback_scene_merge(&[], &checkpoint);
            let rollback_detail = rollback
                .err()
                .map(|rollback| format!("; rollback also reported: {rollback}"))
                .unwrap_or_default();
            return Err(AppError::Domain(format!(
                "Scene merge did not complete; source Scenes remain recoverable and pre-merge snapshots were retained ({error}){rollback_detail}"
            )));
        }

        let mut archived = Vec::new();
        for record in records.iter().skip(1) {
            if let Err(error) = self.archive_scene(record.scene.id) {
                let rollback = self.rollback_scene_merge(&archived, &checkpoint);
                let rollback_detail = rollback
                    .err()
                    .map(|rollback| format!("; rollback also reported: {rollback}"))
                    .unwrap_or_default();
                return Err(AppError::Domain(format!(
                    "Scene merge stopped safely; selected source Scenes and snapshots remain recoverable ({error}){rollback_detail}"
                )));
            }
            archived.push(record.scene.id);
            if let Err(error) = after_mutation("archive") {
                let rollback = self.rollback_scene_merge(&archived, &checkpoint);
                let rollback_detail = rollback
                    .err()
                    .map(|rollback| format!("; rollback also reported: {rollback}"))
                    .unwrap_or_default();
                return Err(AppError::Domain(format!(
                    "Scene merge stopped safely; selected source Scenes and snapshots remain recoverable ({error}){rollback_detail}"
                )));
            }
        }
        let source_states = records
            .iter()
            .skip(1)
            .enumerate()
            .map(|(index, record)| {
                Ok(SceneMergeSceneState {
                    metadata: record.scene.clone(),
                    text: texts[index + 1].clone(),
                    chapter_id: record.chapter_id,
                    parent_scene_id: record.parent_scene_id,
                    position: record.position,
                    characters: self.scene_character_participation(record.scene.id)?,
                    plots: self.scene_plotline_links(record.scene.id)?,
                    events: self.scene_event_links(record.scene.id)?,
                    custom: self.scene_custom_field_values(record.scene.id)?,
                    included: self.scene_is_included(record.scene.id)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        self.scene_merge.last = Some(SceneMergeUndoState {
            checkpoint,
            scene_ids: scenes.to_vec(),
            archived_sources: archived,
            source_states,
            merged_metadata: self.get_scene_metadata(primary)?,
            merged_characters: self.scene_character_participation(primary)?,
            merged_plots: self.scene_plotline_links(primary)?,
            merged_events: self.scene_event_links(primary)?,
            merged_custom: self.scene_custom_field_values(primary)?,
            included: self.scene_is_included(primary)?,
            applied: true,
        });
        let _ = merged_hash;
        Ok(primary)
    }

    fn rollback_scene_merge(
        &mut self,
        archived: &[SceneId],
        checkpoint: &SceneMergeCheckpoint,
    ) -> Result<()> {
        let mut errors = Vec::new();
        for id in archived.iter().rev() {
            if let Err(error) = self.restore_archived_scene(*id) {
                errors.push(format!("source restoration failed: {error}"));
            }
        }
        if let Err(error) = self.rollback_scene_merge_primary(checkpoint) {
            errors.push(format!("primary Scene rollback failed: {error}"));
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(AppError::Domain(errors.join("; ")))
        }
    }

    fn rollback_scene_merge_primary(&mut self, checkpoint: &SceneMergeCheckpoint) -> Result<()> {
        let (current_text, current_hash) = self.load_scene_text(checkpoint.primary)?;
        if current_text == checkpoint.merged_text {
            self.save_scene_text(
                checkpoint.primary,
                Some(&current_hash),
                &checkpoint.original_text,
            )?;
        } else {
            return Err(AppError::Domain(
                "the surviving Scene changed after merge; its text was kept for recovery".into(),
            ));
        }
        self.update_scene_metadata(&checkpoint.metadata)?;
        self.set_scene_characters(checkpoint.primary, &checkpoint.characters)?;
        self.set_scene_plotlines(
            checkpoint.primary,
            &checkpoint.plots,
            WordAttributionPolicy::EqualShare,
        )?;
        self.set_scene_event_links(checkpoint.primary, &checkpoint.events)?;

        let current_custom = self.scene_custom_field_values(checkpoint.primary)?;
        for (definition, value) in current_custom {
            if value.is_some()
                && !checkpoint
                    .custom
                    .iter()
                    .any(|(original, _)| original.id == definition.id)
            {
                self.clear_custom_field_for_owner(
                    CustomFieldOwner::Scene(checkpoint.primary),
                    definition.id,
                )?;
            }
        }
        for (definition, value) in &checkpoint.custom {
            match value {
                Some(value) => self.set_custom_field_for_owner(
                    CustomFieldOwner::Scene(checkpoint.primary),
                    definition.id,
                    value,
                )?,
                None => self.clear_custom_field_for_owner(
                    CustomFieldOwner::Scene(checkpoint.primary),
                    definition.id,
                )?,
            }
        }
        Ok(())
    }

    fn contiguous_scene_merge_records(&self, scenes: &[SceneId]) -> Result<Vec<SceneRecord>> {
        if scenes.len() < 2 {
            return Err(AppError::Domain(
                "select at least two adjacent Scenes to merge".into(),
            ));
        }
        let mut unique = std::collections::BTreeSet::new();
        if scenes.iter().any(|scene| !unique.insert(*scene)) {
            return Err(AppError::Domain(
                "a Scene can appear only once in a merge selection".into(),
            ));
        }
        let records = self.store.list_scenes(false)?;
        let mut selected = scenes
            .iter()
            .map(|scene| {
                records
                    .iter()
                    .find(|record| record.scene.id == *scene)
                    .cloned()
                    .ok_or_else(|| AppError::Domain("a selected Scene is no longer active".into()))
            })
            .collect::<Result<Vec<_>>>()?;
        let first = &selected[0];
        let first_position = first
            .position
            .ok_or_else(|| AppError::Domain("unplaced Scenes cannot be merged".into()))?;
        for (index, record) in selected.iter().enumerate() {
            if record.chapter_id != first.chapter_id
                || record.parent_scene_id != first.parent_scene_id
                || record.position != Some(first_position + index as u32)
            {
                return Err(AppError::Domain(
                    "select contiguous sibling Scenes in manuscript order".into(),
                ));
            }
        }
        selected.shrink_to_fit();
        Ok(selected)
    }
    /// Split one Scene's canonical manuscript source at a UTF-8 boundary and
    /// create the trailing passage as a new adjacent Scene. The copied Scene
    /// starts with the source's associations and planning metadata; an explicit
    /// word target is divided in proportion to each passage's word count. A
    /// revision snapshot preserves the complete pre-split source. If either
    /// write fails, rollback restores the source before the new Scene is
    /// archived; if rollback cannot complete, both records remain available.
    pub fn split_scene_document(
        &mut self,
        scene: SceneId,
        expected_hash: &str,
        split_byte: usize,
        new_title: &str,
        prefix: &str,
        suffix: &str,
    ) -> Result<(SceneId, String, String)> {
        let title = new_title.trim();
        if title.is_empty() {
            return Err(AppError::Domain(
                "enter a title for the new Scene before splitting".into(),
            ));
        }
        let (current, current_hash) = self.load_scene_text(scene)?;
        if current_hash != expected_hash {
            return Err(StorageError::Conflict(
                "the source Scene changed before it could be split".into(),
            )
            .into());
        }
        if split_byte > current.len() || !current.is_char_boundary(split_byte) {
            return Err(AppError::Domain(
                "the split position is not a valid UTF-8 boundary".into(),
            ));
        }
        let Some(retained_len) = prefix.len().checked_add(suffix.len()) else {
            return Err(AppError::Domain(
                "the source text no longer matches the requested split".into(),
            ));
        };
        if retained_len > current.len() {
            return Err(AppError::Domain(
                "the source text no longer matches the requested split".into(),
            ));
        }
        let removed_len = current.len() - retained_len;
        let prefix_end = split_byte.checked_sub(removed_len);
        if prefix_end.is_none_or(|end| {
            end > current.len()
                || !current.is_char_boundary(end)
                || !current.is_char_boundary(split_byte)
                || current.get(..end) != Some(prefix)
                || current.get(split_byte..) != Some(suffix)
        }) {
            return Err(AppError::Domain(
                "the source text no longer matches the requested split".into(),
            ));
        }

        let mut source_metadata = self.get_scene_metadata(scene)?;
        let original_target = source_metadata.target_words;
        let word_count_policy = self.effective_scene_word_count_policy(scene)?;
        let target_allocations = original_target.map(|target| {
            let prefix_words = u128::from(story_core::count_words_with_policy(
                prefix,
                word_count_policy,
            ));
            let suffix_words = u128::from(story_core::count_words_with_policy(
                suffix,
                word_count_policy,
            ));
            let total_words = prefix_words + suffix_words;
            let target = u128::from(target);
            // With no prose there is no proportional weight. Keep the
            // deterministic remainder on the original identity.
            let original_allocation = target
                .checked_mul(prefix_words)
                .and_then(|weighted| weighted.checked_div(total_words))
                .unwrap_or(target - target / 2);
            let continued_allocation = target - original_allocation;
            (original_allocation as u64, continued_allocation as u64)
        });

        self.create_snapshot(scene, "Before splitting Scene document")?;
        let copy = self.duplicate_scene(scene)?;
        let operation = (|| -> Result<(String, String)> {
            let mut metadata = self.get_scene_metadata(copy)?;
            metadata.title = title.to_owned();
            metadata.target_words = target_allocations.map(|(_, continued)| continued);
            self.update_scene_metadata(&metadata)?;

            if let Some((original, _)) = target_allocations {
                source_metadata.target_words = Some(original);
                self.update_scene_metadata(&source_metadata)?;
            }

            let (_, copy_hash) = self.load_scene_text(copy)?;
            let suffix_hash = self.save_scene_text(copy, Some(&copy_hash), suffix)?;
            let prefix_hash = self.save_scene_text(scene, Some(expected_hash), prefix)?;
            Ok((prefix_hash, suffix_hash))
        })();
        match operation {
            Ok((prefix_hash, suffix_hash)) => Ok((copy, prefix_hash, suffix_hash)),
            Err(error) => {
                let restore = (|| -> Result<()> {
                    let (saved_source, saved_hash) = self.load_scene_text(scene)?;
                    // Only roll back a source write made by this operation.
                    // If another writer changed the source after the split
                    // began, preserve that content and retain both records.
                    if saved_source == prefix {
                        self.save_scene_text(scene, Some(&saved_hash), &current)?;
                    } else if saved_source != current {
                        return Err(StorageError::Conflict(
                            "the source Scene changed during split rollback; both records were retained"
                                .into(),
                        )
                        .into());
                    }
                    if let Some((original_target, split_target)) = target_allocations {
                        let current_metadata = self.get_scene_metadata(scene)?;
                        if current_metadata.target_words == Some(split_target) {
                            self.update_scene_target_words(&[scene], Some(original_target))?;
                        } else if current_metadata.target_words != Some(original_target) {
                            return Err(StorageError::Conflict(
                                "the source Scene word budget changed during split rollback; both records were retained"
                                    .into(),
                            )
                            .into());
                        }
                    }
                    Ok(())
                })();
                if let Err(restore_error) = restore {
                    return Err(AppError::Domain(format!(
                        "Scene split did not complete ({error}); the pre-split snapshot remains available, and rollback did not complete ({restore_error}). Both Scene records were retained for recovery."
                    )));
                }
                if let Err(cleanup_error) = self.archive_scene(copy) {
                    return Err(AppError::Domain(format!(
                        "Scene split did not complete ({error}); the source was restored, but the generated recovery Scene could not be archived ({cleanup_error})"
                    )));
                }
                Err(error)
            }
        }
    }
}
