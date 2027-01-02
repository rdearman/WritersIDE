//! Canonical application workflow for applying inspected manuscript imports.

use sha2::{Digest, Sha256};
use story_core::{ImportRunId, ProvenanceId, SceneId, SourceItemId};

use super::{AppError, Result, WriterApp, import_unicode_feedback};

impl WriterApp {
    pub(super) fn import_staged_manuscript_impl(
        &mut self,
        staging: &story_import::ManuscriptStaging,
    ) -> Result<(ImportRunId, Vec<SceneId>)> {
        let source_type = match &staging.source_type {
            story_import::SourceType::Scrivener => "scrivener",
            story_import::SourceType::PlainText => "plain-text",
            story_import::SourceType::Markdown => "markdown",
            story_import::SourceType::Org => "org",
            story_import::SourceType::Docx => "docx",
            story_import::SourceType::Rtf => "rtf",
            story_import::SourceType::Odt => "odt",
            story_import::SourceType::Html => "html",
            story_import::SourceType::Epub => "epub",
            _ => {
                return Err(AppError::Domain(
                    "unsupported manuscript import source type".into(),
                ));
            }
        };
        let project_language = self.get_project()?.language_code;
        let unicode_policy = self.unicode_hygiene_policy()?;
        let effective_unicode_policy = unicode_policy.policy_for_language(Some(&project_language));
        let run = ImportRunId::new();
        self.store.record_import_run(
            run,
            source_type,
            &staging.source_path,
            &staging.source_fingerprint,
        )?;
        let mut imported = Vec::new();
        let mut unsupported = staging.unsupported.clone();
        let mut unicode_findings = 0usize;
        let mut unicode_normalised = 0usize;
        let mut chapter_position = self
            .list_structural_nodes()?
            .iter()
            .filter(|node| node.parent_id.is_none())
            .count() as u32;
        let mut current_chapter = None;
        let mut scene_position = 0u32;
        for (position, unit) in staging.units.iter().enumerate() {
            let nested_org_heading = source_type == "org"
                && unit
                    .heading_level
                    .is_some_and(|heading_level| heading_level >= 2);
            let chapter = if nested_org_heading {
                if current_chapter.is_none() {
                    let chapter = self.create_chapter(None, "Imported Text", chapter_position)?;
                    chapter_position = chapter_position
                        .checked_add(1)
                        .ok_or_else(|| AppError::Domain("chapter position overflow".into()))?;
                    current_chapter = Some(chapter);
                    scene_position = 0;
                }
                current_chapter.ok_or_else(|| {
                    AppError::Domain("Org heading could not be assigned to a chapter".into())
                })?
            } else {
                let chapter_title = if source_type == "org" && unit.heading_level == Some(1) {
                    unit.title.clone()
                } else {
                    format!("Chapter {}", position + 1)
                };
                let chapter = self.create_chapter(None, &chapter_title, chapter_position)?;
                chapter_position = chapter_position
                    .checked_add(1)
                    .ok_or_else(|| AppError::Domain("chapter position overflow".into()))?;
                current_chapter = Some(chapter);
                scene_position = 0;
                chapter
            };
            let scene_title = if source_type == "org" && unit.heading_level == Some(1) {
                format!("{} — opening", unit.title)
            } else {
                unit.title.clone()
            };
            let scene = self.create_scene(chapter, &scene_title, scene_position)?;
            scene_position = scene_position
                .checked_add(1)
                .ok_or_else(|| AppError::Domain("scene position overflow".into()))?;
            let (_, current_hash) = self.load_scene_text(scene)?;
            let unicode = story_core::unicode_hygiene::apply_input_policy(
                &unit.body_markdown,
                Some(&project_language),
                effective_unicode_policy,
            )
            .map_err(AppError::Domain)?;
            unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
            unicode_normalised = unicode_normalised.saturating_add(unicode.normalised_count);
            self.save_scene_text(scene, Some(&current_hash), &unicode.text)?;
            let source_item = SourceItemId::new();
            let source_fingerprint = format!("{:x}", Sha256::digest(unit.body_markdown.as_bytes()));
            let raw_fields =
                serde_json::to_string(unit).map_err(|error| AppError::Domain(error.to_string()))?;
            self.store
                .record_source_item(story_storage::ImportSourceItemRecord {
                    id: source_item,
                    run,
                    source_document_id: &unit.source_document_id,
                    source_sheet: None,
                    source_row: Some(position as u32 + 1),
                    fingerprint: &source_fingerprint,
                    inventory_type: "manuscript-unit",
                    raw_fields: &raw_fields,
                })?;
            for (source_field, destination_field) in
                [("title", "title"), ("body_markdown", "manuscript-text")]
            {
                self.store
                    .record_provenance(story_storage::EntityProvenanceRecord {
                        id: ProvenanceId::new(),
                        source_item,
                        destination_type: "scene",
                        destination_id: &scene.to_string(),
                        source_field: Some(source_field),
                        destination_field: Some(destination_field),
                        mapping: "manuscript-import-v1",
                    })?;
            }
            unsupported.extend(unit.unsupported.iter().cloned());
            imported.push(scene);
        }
        unsupported.sort();
        unsupported.dedup();
        let status = if unsupported.is_empty() && staging.warnings.is_empty() {
            "completed"
        } else {
            "incomplete"
        };
        let mut warnings = staging.warnings.clone();
        if let Some(feedback) = import_unicode_feedback(
            effective_unicode_policy,
            unicode_findings,
            unicode_normalised,
        ) {
            warnings.push(feedback);
        }
        self.store.finish_import_run(
            run,
            status,
            &serde_json::to_string(&warnings)
                .map_err(|error| AppError::Domain(error.to_string()))?,
            &serde_json::to_string(&unsupported)
                .map_err(|error| AppError::Domain(error.to_string()))?,
        )?;
        Ok((run, imported))
    }
}
