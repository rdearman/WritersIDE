//! Asynchronous background grammar jobs and revision-safe result routing.

use crate::{
    AppState, GrammarBackgroundJob, GrammarBackgroundResult, GrammarBackgroundWorker,
    ProofreadingAction, ProofreadingActionStatus, ProofreadingReview,
    grammar_job_generation_is_current, next_grammar_job_generation, proofreading_review_text,
};
use std::{
    collections::BTreeMap,
    io,
    sync::{Arc, Mutex, mpsc},
    thread,
};
use story_core::SceneId;

impl AppState {
    pub(super) fn queue_background_grammar_check(
        &mut self,
        scene_id: SceneId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let settings = self.app.proofreading_config()?;
        if !settings.grammar.background_enabled {
            return Ok(());
        }
        self.enqueue_grammar_check(scene_id, settings.grammar)
    }

    pub(super) fn queue_manual_grammar_check(
        &mut self,
        scene_id: SceneId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let settings = self.app.proofreading_config()?;
        self.enqueue_grammar_check(scene_id, settings.grammar)
    }

    pub(super) fn enqueue_grammar_check(
        &mut self,
        scene_id: SceneId,
        config: story_analysis::GrammarProofreadingConfig,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let record = self.app.get_scene(scene_id)?;
        let project = self.app.get_project()?;
        let project_root = self
            .app
            .project_root()
            .canonicalize()?
            .to_string_lossy()
            .into_owned();
        let (text, source_hash) = self.app.load_scene_text(scene_id)?;
        let tags = self.app.list_passage_language_tags(scene_id)?;
        let stale_tags = tags
            .iter()
            .filter(|tag| tag.anchor.state != "current")
            .count();
        let language_overrides = tags
            .iter()
            .filter(|tag| tag.anchor.state == "current")
            .map(|tag| {
                let start = usize::try_from(tag.anchor.start_byte)
                    .map_err(|_| io::Error::other("passage start offset overflow"))?;
                let end = usize::try_from(tag.anchor.end_byte)
                    .map_err(|_| io::Error::other("passage end offset overflow"))?;
                Ok((start..end, tag.language_code.clone()))
            })
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        let mut notes = Vec::new();
        if stale_tags > 0 {
            notes.push(format!(
                "{}: skipped {stale_tags} passage language tag(s) that need re-anchoring",
                record.scene.title
            ));
        }
        if self.grammar_worker.is_none() {
            let (job_tx, job_rx) = mpsc::channel::<GrammarBackgroundJob>();
            let (result_tx, result_rx) = mpsc::channel::<GrammarBackgroundResult>();
            let generations = Arc::new(Mutex::new(BTreeMap::new()));
            let worker_generations = Arc::clone(&generations);
            thread::spawn(move || {
                while let Ok(job) = job_rx.recv() {
                    let project_scene_key = format!("{}:{}", job.project_root, job.scene_id);
                    if !grammar_job_generation_is_current(
                        &worker_generations,
                        &project_scene_key,
                        job.generation,
                    ) {
                        continue;
                    }
                    let result = story_analysis::grammar_check_with_passage_languages_and_config(
                        &job.text,
                        &job.language,
                        &job.language_overrides,
                        &job.config,
                    );
                    if !grammar_job_generation_is_current(
                        &worker_generations,
                        &project_scene_key,
                        job.generation,
                    ) {
                        continue;
                    }
                    if result_tx
                        .send(GrammarBackgroundResult {
                            scene_id: job.scene_id,
                            scene_title: job.scene_title,
                            project_root: job.project_root,
                            source_hash: job.source_hash,
                            generation: job.generation,
                            result,
                            notes: job.notes,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            self.grammar_worker = Some(GrammarBackgroundWorker {
                sender: job_tx,
                receiver: result_rx,
                generations,
            });
        }
        if let Some(worker) = &self.grammar_worker {
            let project_scene_key = format!("{project_root}:{scene_id}");
            let generation = next_grammar_job_generation(&worker.generations, &project_scene_key)?;
            worker
                .sender
                .send(GrammarBackgroundJob {
                    scene_id,
                    project_root,
                    language: record.scene.effective_language_code(&project).to_owned(),
                    scene_title: record.scene.title,
                    source_hash,
                    generation,
                    text,
                    language_overrides,
                    config,
                    notes,
                })
                .map_err(|error| format!("queue background grammar check: {error}"))?;
        }
        Ok(())
    }

    pub(super) fn poll_background_grammar(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(worker) = &self.grammar_worker else {
            return Ok(());
        };
        let results = worker.receiver.try_iter().collect::<Vec<_>>();
        let generations = Arc::clone(&worker.generations);
        for result in results {
            let project_scene_key = format!("{}:{}", result.project_root, result.scene_id);
            let current_project_root = self
                .app
                .project_root()
                .canonicalize()
                .ok()
                .map(|path| path.to_string_lossy().into_owned());
            if current_project_root.as_deref() != Some(result.project_root.as_str())
                || !grammar_job_generation_is_current(
                    &generations,
                    &project_scene_key,
                    result.generation,
                )
            {
                continue;
            }
            if self
                .editor
                .get_buffer(&format!("scene:{}", result.scene_id))
                .is_some_and(|buffer| buffer.dirty)
            {
                continue;
            }
            let Ok((current_text, current_hash)) = self.app.load_scene_text(result.scene_id) else {
                continue;
            };
            if current_hash != result.source_hash {
                continue;
            }
            let mut actions = Vec::new();
            let mut notes = result.notes;
            match result.result {
                Ok(report) => {
                    for localized in report.findings {
                        let finding = localized.finding;
                        let Some(expected_text) = current_text
                            .get(finding.byte_range.clone())
                            .map(str::to_owned)
                        else {
                            continue;
                        };
                        let Some((context_before, context_after)) =
                            Self::proofreading_context(&current_text, finding.byte_range.clone())
                        else {
                            continue;
                        };
                        actions.push(ProofreadingAction {
                            scene_id: Some(result.scene_id),
                            content_unit_id: None,
                            scene_title: result.scene_title.clone(),
                            language: localized.language,
                            source_hash: result.source_hash.clone(),
                            byte_range: finding.byte_range,
                            expected_text,
                            context_before,
                            context_after,
                            suggestion: finding.suggestions.into_iter().next(),
                            accepted_text: None,
                            category: finding.category,
                            severity: finding.severity,
                            message: finding.message,
                            status: ProofreadingActionStatus::Pending,
                        });
                    }
                    for unsupported_language in report.unsupported_languages {
                        notes.push(format!(
                            "{} [{unsupported_language}]: offline grammar is unavailable; use local spelling tools",
                            result.scene_title
                        ));
                    }
                }
                Err(error) => notes.push(error),
            }
            let count = actions.len();
            let review = ProofreadingReview {
                findings: actions,
                selected: 0,
                notes,
            };
            let body = if count == 0 && review.notes.is_empty() {
                "Background grammar check complete. No findings.".to_owned()
            } else {
                proofreading_review_text(&review)
            };
            self.open_temporary_activity_buffer(
                "review-language-tools",
                format!("grammar-background:{}", result.scene_id),
                None,
                format!("Grammar · {}", result.scene_title),
                body,
            );
            if let Some(pane) = self.focused_registered_pane_mut() {
                pane.proofreading = Some(review);
            }
            self.focus_other_pane();
            self.message = if count == 0 {
                format!(
                    "Background grammar check complete · {} · no findings",
                    result.scene_title
                )
            } else {
                format!(
                    "Background grammar check complete · {} · {count} finding(s) in reference pane",
                    result.scene_title
                )
            };
        }
        Ok(())
    }
}
