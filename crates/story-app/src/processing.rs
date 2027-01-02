//! Processing input projections, extraction proposals, and knowledge claims.

use super::{AppError, ApprovedKnowledgeClaim, Result, WriterApp};
use sha2::{Digest, Sha256};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
use story_core::{ContentUnitKind, EntityRef, KnowledgeClaimId, LinkKind, ReadingId, SceneId};

impl WriterApp {
    pub(super) fn processing_input_mode(
        &self,
        expand_transclusions: bool,
    ) -> Result<story_pipeline::PipelineInput> {
        self.processing_input_mode_with_publication_overrides(
            expand_transclusions,
            &std::collections::BTreeMap::new(),
        )
    }

    pub(super) fn processing_input_mode_with_publication_overrides(
        &self,
        expand_transclusions: bool,
        item_inclusion_overrides: &std::collections::BTreeMap<String, bool>,
    ) -> Result<story_pipeline::PipelineInput> {
        let project = self.get_project()?;
        let chronology_enabled = self.chronology_preferences()?.enabled;
        let analytics = self.analytics_dataset()?;
        let groups = self
            .store
            .list_structural_nodes()?
            .into_iter()
            .map(|node| story_pipeline::PipelineGroup {
                id: node.id.to_string(),
                parent_id: node.parent_id.map(|id| id.to_string()),
                parent_scene_id: node.parent_scene_id.map(|id| id.to_string()),
                position: node.position,
                kind: match node.kind.as_str() {
                    "section" => story_document::StructuralKind::Section,
                    "chapter" => story_document::StructuralKind::Chapter,
                    _ => story_document::StructuralKind::Group,
                },
                title: node.title,
            })
            .collect::<Vec<_>>();
        let group_parents = groups
            .iter()
            .map(|group| {
                (
                    group.id.as_str(),
                    group
                        .parent_id
                        .as_deref()
                        .or(group.parent_scene_id.as_deref()),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let resolve_inclusion = |unit_id: &str, parent_id: Option<&str>, canonical: bool| {
            if let Some(included) = item_inclusion_overrides.get(&format!("unit:{unit_id}")) {
                return *included;
            }
            let mut parent = parent_id;
            let mut visited = std::collections::BTreeSet::new();
            while let Some(id) = parent {
                if !visited.insert(id) {
                    break;
                }
                if let Some(included) = item_inclusion_overrides.get(&format!("group:{id}")) {
                    return *included;
                }
                parent = group_parents.get(id).copied().flatten();
            }
            canonical
        };
        let mut scenes = Vec::new();
        let mut content_units = Vec::new();
        for unit in self.store.list_content_units(false)? {
            let (text, _) = self.store.load_content_unit_text(unit.id)?;
            let language_code = Some(unit.effective_language_code(&project).to_owned());
            content_units.push(story_pipeline::PipelineContentUnit {
                id: unit.id.to_string(),
                parent_id: unit.parent_id.map(|id| id.to_string()),
                parent_scene_id: None,
                kind: match unit.kind {
                    ContentUnitKind::FrontMatter => story_document::ContentUnitKind::FrontMatter,
                    ContentUnitKind::SectionBody => story_document::ContentUnitKind::SectionBody,
                    ContentUnitKind::ChapterBody => story_document::ContentUnitKind::ChapterBody,
                    ContentUnitKind::BackMatter => story_document::ContentUnitKind::BackMatter,
                },
                title: unit.title,
                language_code,
                text,
                included: resolve_inclusion(
                    &unit.id.to_string(),
                    unit.parent_id.map(|id| id.to_string()).as_deref(),
                    unit.included,
                ),
            });
        }
        let scene_rows = self.store.list_scenes(false)?;
        let known_scene_ids = scene_rows
            .iter()
            .map(|row| row.scene.id.to_string())
            .collect::<Vec<_>>();
        let mut snapshots = 0usize;
        for row in scene_rows {
            let included = self.store.scene_is_included(row.scene.id)?;
            if !resolve_inclusion(
                &row.scene.id.to_string(),
                row.chapter_id.map(|id| id.to_string()).as_deref(),
                included,
            ) {
                continue;
            }
            let (text, _) = self.store.load_text(row.scene.id)?;
            let language_code = Some(row.scene.effective_language_code(&project).to_owned());
            let language_spans = self
                .store
                .list_passage_language_tags(row.scene.id)?
                .into_iter()
                .filter(|tag| tag.anchor.state == "current")
                .map(|tag| story_document::CompileLanguageSpan {
                    start_byte: tag.anchor.start_byte,
                    end_byte: tag.anchor.end_byte,
                    language_code: tag.language_code,
                })
                .collect();
            let expanded_passages = if expand_transclusions {
                Some(
                    self.store
                        .expand_document_inclusions(EntityRef::Scene(row.scene.id))?
                        .into_iter()
                        .map(|passage| story_pipeline::PipelinePassage {
                            source_entity_id: format!(
                                "{}:{}",
                                passage.source.kind(),
                                passage.source.id()
                            ),
                            text: passage.text,
                        })
                        .collect::<Vec<_>>(),
                )
            } else {
                None
            };
            let expanded_text = expanded_passages.as_ref().map(|passages| {
                passages
                    .iter()
                    .map(|passage| passage.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n\n---\n\n")
            });
            let (start_boundary, end_boundary) =
                self.store.scene_interval_boundaries(row.scene.id)?;
            let linked = analytics
                .iter()
                .find(|data| data.scene_id == row.scene.id.to_string());
            let characters = linked
                .map(|d| {
                    d.characters
                        .iter()
                        .map(|c| story_pipeline::PipelineCharacter {
                            id: c.id.clone(),
                            name: c.name.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let plotlines = linked
                .map(|d| d.plotlines.iter().map(|p| p.name.clone()).collect())
                .unwrap_or_default();
            snapshots += self.store.list_snapshots(row.scene.id)?.len();
            scenes.push(story_pipeline::PipelineScene {
                id: row.scene.id.to_string(),
                chapter_id: row.chapter_id.map(|id| id.to_string()),
                parent_scene_id: row.parent_scene_id.map(|id| id.to_string()),
                position: row.position,
                title: row.scene.title,
                language_code,
                language_spans,
                text,
                expanded_text,
                expanded_passages,
                target_words: row.scene.target_words,
                word_count_policy: row.scene.word_count_policy,
                characters,
                plotlines,
                start: row.scene.start_time,
                end: row.scene.end_time,
                start_boundary,
                end_boundary,
            });
        }
        let events = self
            .store
            .list_events()?
            .into_iter()
            .map(|event| {
                let (start_boundary, end_boundary) =
                    self.store.story_event_interval_boundaries(event.id)?;
                Ok(story_pipeline::PipelineEvent {
                    id: event.id.to_string(),
                    title: event.title,
                    start: event.start,
                    end: event.end,
                    start_boundary,
                    end_boundary,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let event_dependencies = self
            .store
            .list_event_dependencies()?
            .into_iter()
            .map(|dependency| story_pipeline::PipelineEventDependency {
                predecessor: dependency.predecessor.to_string(),
                successor: dependency.successor.to_string(),
                kind: dependency.kind,
            })
            .collect();
        let index_entries = self
            .store
            .list_semantic_index_entries()?
            .into_iter()
            .map(|record| story_document::CompileIndexEntry {
                id: record.entry.id.to_string(),
                scene_id: record.scene_id.to_string(),
                start_byte: record.start_byte,
                stale: record.anchor_state != "current",
                term: record.entry.term,
                subentry: record.entry.subentry,
                sort_as: record.entry.sort_as,
                see: record.entry.see,
                see_also: record.entry.see_also,
            })
            .collect();
        let mut cross_references = Vec::new();
        for record in self.store.list_scenes(false)? {
            for link in self
                .store
                .outgoing_links(EntityRef::Scene(record.scene.id))?
                .into_iter()
                .filter(|link| link.kind == LinkKind::Navigates)
            {
                if let EntityRef::Scene(source) = link.source {
                    let (target_scene, target_group) = match link.target {
                        EntityRef::Scene(target) => (Some(target), None),
                        EntityRef::Structural(target) => (None, Some(target)),
                        _ => continue,
                    };
                    let source_anchor = if let Some(anchor_id) = link.source_anchor {
                        self.store
                            .list_scene_anchors(source)?
                            .into_iter()
                            .find(|anchor| anchor.id == anchor_id)
                    } else {
                        None
                    };
                    let source_anchor_stale = link.source_anchor.is_some()
                        && source_anchor
                            .as_ref()
                            .is_none_or(|anchor| anchor.state != "current");
                    let target_anchor = if let (Some(target), Some(anchor_id)) =
                        (target_scene, link.target_anchor)
                    {
                        self.store
                            .list_scene_anchors(target)?
                            .into_iter()
                            .find(|anchor| anchor.id == anchor_id)
                    } else {
                        None
                    };
                    let target_anchor_stale = link.target_anchor.is_some()
                        && target_anchor
                            .as_ref()
                            .is_none_or(|anchor| anchor.state != "current");
                    cross_references.push(story_document::CompileCrossReference {
                        id: link.id.to_string(),
                        source_scene_id: source.to_string(),
                        target_scene_id: target_scene.map_or_else(String::new, |id| id.to_string()),
                        target_group_id: target_group.map(|id| id.to_string()),
                        label: link.label,
                        source_anchor_id: link.source_anchor.map(|anchor_id| anchor_id.to_string()),
                        source_anchor_start_byte: source_anchor
                            .as_ref()
                            .filter(|_| !source_anchor_stale)
                            .map(|anchor| anchor.start_byte),
                        source_anchor_quote: source_anchor
                            .as_ref()
                            .filter(|_| !source_anchor_stale)
                            .map(|anchor| anchor.quote.clone()),
                        source_anchor_stale,
                        target_anchor_id: link.target_anchor.map(|anchor_id| anchor_id.to_string()),
                        target_anchor_start_byte: target_anchor
                            .as_ref()
                            .filter(|_| !target_anchor_stale)
                            .map(|anchor| anchor.start_byte),
                        target_anchor_quote: target_anchor
                            .as_ref()
                            .filter(|_| !target_anchor_stale)
                            .map(|anchor| anchor.quote.clone()),
                        target_anchor_stale,
                    });
                }
            }
        }
        Ok(story_pipeline::PipelineInput {
            title: project.title,
            author: (!project.author.trim().is_empty()).then_some(project.author),
            language_code: Some(project.language_code.clone()),
            target_words: project.target_words,
            word_count_policy: project.word_count_policy,
            expand_transclusions,
            chronology_enabled,
            groups,
            content_units,
            scenes,
            known_scene_ids,
            events,
            event_dependencies,
            index_entries,
            cross_references,
            revision_summary: format!(
                "{} scenes; {snapshots} stored snapshots",
                self.store.list_scenes(false)?.len()
            ),
        })
    }
    pub fn run_processing(&self) -> Result<Vec<story_pipeline::StageReport>> {
        self.run_processing_stages(&story_pipeline::Stage::ALL, false)
    }
    pub fn run_processing_with_transclusions(&self) -> Result<Vec<story_pipeline::StageReport>> {
        self.run_processing_stages(&story_pipeline::Stage::ALL, true)
    }
    pub fn run_processing_stages(
        &self,
        stages: &[story_pipeline::Stage],
        expand_transclusions: bool,
    ) -> Result<Vec<story_pipeline::StageReport>> {
        let input = self.processing_input_mode(expand_transclusions)?;
        Ok(
            story_pipeline::PipelineRunner::new(self.store.project_root())
                .run_selected(&input, stages)?,
        )
    }
    pub fn run_processing_recipe(
        &self,
        recipe: &story_pipeline::ProcessingRecipe,
    ) -> Result<Vec<story_pipeline::StageReport>> {
        let input = self.processing_input_mode(recipe.expand_transclusions)?;
        Ok(
            story_pipeline::PipelineRunner::new(self.store.project_root())
                .run_recipe(&input, recipe)?,
        )
    }
    pub fn save_extraction_proposal(
        &self,
        filename: &str,
        json: &[u8],
    ) -> Result<std::path::PathBuf> {
        Ok(self.store.save_proposal_file(filename, json)?)
    }
    pub fn list_extraction_proposal_files(&self) -> Result<Vec<std::path::PathBuf>> {
        Ok(self.store.list_proposal_files()?)
    }
    pub fn load_extraction_proposal_file(&self, path: &Path) -> Result<(Vec<u8>, String)> {
        let bytes = self.store.load_proposal_file(path)?;
        let fingerprint = format!("{:x}", Sha256::digest(&bytes));
        Ok((bytes, fingerprint))
    }
    pub fn update_extraction_proposal_file(
        &self,
        path: &Path,
        expected_fingerprint: &str,
        json: &[u8],
    ) -> Result<()> {
        Ok(self
            .store
            .update_proposal_file(path, expected_fingerprint, json)?)
    }
    pub fn dismiss_extraction_claim(
        &self,
        proposal: &mut story_ollama::ProvisionalExtraction,
        claim_index: usize,
    ) -> Result<()> {
        let claim = proposal.claims.get_mut(claim_index).ok_or_else(|| {
            AppError::Domain(format!("claim index {claim_index} is out of range"))
        })?;
        if claim.approved {
            return Err(AppError::Domain(
                "an approved claim cannot be dismissed; retract it through knowledge management"
                    .into(),
            ));
        }
        claim.dismissed = true;
        Ok(())
    }
    /// Promotes exactly one evidence-anchored provisional claim after revalidating its source.
    pub fn approve_extraction_claim(
        &mut self,
        proposal: &story_ollama::ProvisionalExtraction,
        claim_index: usize,
    ) -> Result<KnowledgeClaimId> {
        let claim = proposal.claims.get(claim_index).ok_or_else(|| {
            AppError::Domain(format!("claim index {claim_index} is out of range"))
        })?;
        if claim.dismissed {
            return Err(AppError::Domain(
                "dismissed extraction claims cannot be approved".into(),
            ));
        }
        let (source_id, source_text) = match proposal.source_kind.as_str() {
            "scene" => {
                let id = SceneId(
                    proposal
                        .source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|error| AppError::Domain(error.to_string()))?,
                );
                let (text, fingerprint) = self.load_scene_text(id)?;
                if fingerprint != proposal.source_fingerprint {
                    return Err(AppError::Domain(
                        "proposal source changed since extraction; regenerate or review the evidence".into(),
                    ));
                }
                (id.to_string(), text)
            }
            "reading" => {
                let id = ReadingId(
                    proposal
                        .source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|error| AppError::Domain(error.to_string()))?,
                );
                let reading = self.get_reading_document(id)?;
                let text = reading.extracted_text;
                let fingerprint = format!("{:x}", Sha256::digest(text.as_bytes()));
                if fingerprint != proposal.source_fingerprint {
                    return Err(AppError::Domain(
                        "proposal reading source changed since extraction; regenerate or review the evidence".into(),
                    ));
                }
                (id.to_string(), text)
            }
            other => {
                return Err(AppError::Domain(format!(
                    "unsupported extraction source kind: {other}"
                )));
            }
        };
        if proposal.source_length_bytes != source_text.len() {
            return Err(AppError::Domain(
                "proposal source length no longer matches its source".into(),
            ));
        }
        let start = claim
            .evidence_start_byte
            .ok_or_else(|| AppError::Domain("claim has no source evidence offset".into()))?;
        let end = claim
            .evidence_end_byte
            .ok_or_else(|| AppError::Domain("claim has no source evidence end offset".into()))?;
        let evidence = source_text
            .get(start..end)
            .ok_or_else(|| AppError::Domain("claim evidence offsets are invalid".into()))?;
        if evidence != claim.claim.evidence_quote || evidence.is_empty() {
            return Err(AppError::Domain(
                "claim evidence no longer matches its exact source passage".into(),
            ));
        }
        let matches_existing = |existing: &ApprovedKnowledgeClaim| {
            existing.source_kind == proposal.source_kind
                && existing.source_id == source_id
                && existing.source_fingerprint == proposal.source_fingerprint
                && existing.evidence_start_byte == start
                && existing.evidence_end_byte == end
                && existing.kind == claim.claim.kind
                && existing.name == claim.claim.name
                && existing.claim == claim.claim.claim
        };
        if let Some(existing) = self
            .store
            .list_approved_knowledge_claims()?
            .into_iter()
            .find(matches_existing)
        {
            return Ok(existing.id);
        }
        if claim.claim.kind.trim().is_empty()
            || claim.claim.name.trim().is_empty()
            || claim.claim.claim.trim().is_empty()
        {
            return Err(AppError::Domain(
                "approved claim kind, name, and statement must be non-empty".into(),
            ));
        }
        let approved_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        let record = ApprovedKnowledgeClaim {
            id: KnowledgeClaimId::new(),
            kind: claim.claim.kind.clone(),
            name: claim.claim.name.clone(),
            claim: claim.claim.claim.clone(),
            approximate_story_time: claim.claim.approximate_story_time.clone(),
            source_kind: proposal.source_kind.clone(),
            source_id,
            source_fingerprint: proposal.source_fingerprint.clone(),
            source_length_bytes: proposal.source_length_bytes,
            evidence_quote: claim.claim.evidence_quote.clone(),
            evidence_start_byte: start,
            evidence_end_byte: end,
            model: proposal.model.clone(),
            approved_at: format!(
                "{:010}.{:03}",
                approved_at.as_secs(),
                approved_at.subsec_millis()
            ),
        };
        self.store.add_approved_knowledge_claim(&record)?;
        Ok(record.id)
    }
    pub fn list_approved_knowledge_claims(&self) -> Result<Vec<ApprovedKnowledgeClaim>> {
        Ok(self.store.list_approved_knowledge_claims()?)
    }
    pub fn extract_with_ollama(
        &self,
        source_kind: &str,
        source_id: &str,
        model: &str,
        endpoint: &str,
    ) -> Result<story_ollama::ProvisionalExtraction> {
        let project = self.get_project()?;
        let (source, language_code, passage_languages) = match source_kind {
            "scene" => {
                let scene_id = SceneId(
                    source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|e| AppError::Domain(e.to_string()))?,
                );
                let scene = self.get_scene(scene_id)?;
                let passage_languages = self
                    .store
                    .list_passage_language_tags(scene_id)?
                    .into_iter()
                    .filter(|tag| tag.anchor.state == "current")
                    .map(|tag| {
                        Ok(story_ollama::LanguageContextSpan {
                            start_byte: usize::try_from(tag.anchor.start_byte)
                                .map_err(|error| AppError::Domain(error.to_string()))?,
                            end_byte: usize::try_from(tag.anchor.end_byte)
                                .map_err(|error| AppError::Domain(error.to_string()))?,
                            language_code: tag.language_code,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                (
                    self.load_scene_text(scene_id)?.0,
                    scene.scene.effective_language_code(&project).to_owned(),
                    passage_languages,
                )
            }
            "reading" => {
                let document = self.get_reading_document(ReadingId(
                    source_id
                        .parse::<uuid::Uuid>()
                        .map_err(|e| AppError::Domain(e.to_string()))?,
                ))?;
                (
                    document.extracted_text,
                    document.language_code.unwrap_or(project.language_code),
                    Vec::new(),
                )
            }
            _ => {
                return Err(AppError::Domain(
                    "source kind must be scene or reading".into(),
                ));
            }
        };
        let result = story_ollama::OllamaClient::new(endpoint, model)
            .map_err(|e| AppError::Domain(e.to_string()))?
            .extract_with_language_context(&source, Some(&language_code), &passage_languages)
            .map_err(|e| AppError::Domain(e.to_string()))?;
        Ok(story_ollama::attach_provenance(
            source_kind,
            source_id,
            &source,
            model,
            result,
        ))
    }
}
