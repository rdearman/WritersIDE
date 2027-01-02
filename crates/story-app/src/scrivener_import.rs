//! Scrivener binder inventory mapping into validated WIDE project services.

use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use story_core::{ContentUnitKind, ImportRunId, NodeKind, ProvenanceId, SceneId, SourceItemId};

use super::{
    AppError, Result, ScrivenerPublicationEntities, WriterApp, copy_scrivener_source_tree,
    import_unicode_feedback, scrivener_scene_status,
};

impl WriterApp {
    pub(super) fn import_scrivener_inventory_impl(
        &mut self,
        inventory: &story_import::ScrivenerProjectInventory,
        plan: &story_import::ScrivenerImportPlan,
        mode: story_import::ScrivenerImportMode,
    ) -> Result<(ImportRunId, Vec<SceneId>)> {
        use story_import::ScrivenerDestinationKind as Target;

        inventory
            .validate()
            .map_err(|error| AppError::Domain(error.to_string()))?;
        plan.validate_for_import(inventory)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        let preview = plan
            .preview(inventory)
            .map_err(|error| AppError::Domain(error.to_string()))?;
        let project_language = self.get_project()?.language_code;
        let unicode_policy = self.unicode_hygiene_policy()?;
        let effective_unicode_policy = unicode_policy.policy_for_language(Some(&project_language));
        let decisions = plan
            .decisions
            .iter()
            .map(|decision| (decision.source_document_id.as_str(), decision))
            .collect::<std::collections::BTreeMap<_, _>>();
        for item in &inventory.items {
            let decision = decisions
                .get(item.source_document_id.as_str())
                .ok_or_else(|| AppError::Domain("Scrivener import plan is incomplete".into()))?;
            if let Some(parent) = item.parent_source_id.as_deref() {
                let parent_decision = decisions.get(parent).ok_or_else(|| {
                    AppError::Domain(format!("missing mapping for binder parent {parent}"))
                })?;
                if parent_decision.destination_kind == Target::Skip
                    && decision.destination_kind != Target::Skip
                {
                    return Err(AppError::Domain(format!(
                        "binder item {} is selected under a skipped parent",
                        item.source_document_id
                    )));
                }
            }
        }

        let run = ImportRunId::new();
        let mut provenance_source = inventory.source_path.clone();
        if mode == story_import::ScrivenerImportMode::Both {
            let source = Path::new(&inventory.source_path);
            let current_source = story_import::inspect_scrivener_project(source)
                .map_err(|error| AppError::Domain(error.to_string()))?;
            if current_source.source_fingerprint != inventory.source_fingerprint {
                return Err(AppError::Domain(
                    "Scrivener source changed after preview; inspect it again before importing"
                        .into(),
                ));
            }
            let snapshot = self
                .project_root()
                .join("research/imported_sources")
                .join(format!("{run}.scriv"));
            copy_scrivener_source_tree(source, &snapshot)?;
            let copied = story_import::inspect_scrivener_project(&snapshot)
                .map_err(|error| AppError::Domain(error.to_string()))?;
            if copied.source_fingerprint != inventory.source_fingerprint {
                let _ = fs::remove_dir_all(&snapshot);
                return Err(AppError::Domain(
                    "Scrivener source snapshot failed fingerprint verification".into(),
                ));
            }
            provenance_source = format!("research/imported_sources/{run}.scriv");
        }
        self.store.record_import_run(
            run,
            "scrivener",
            &provenance_source,
            &inventory.source_fingerprint,
        )?;
        let mut outline_parents =
            std::collections::BTreeMap::<String, story_storage::OutlineParent>::new();
        let mut outline_positions =
            std::collections::HashMap::<story_storage::OutlineParent, u32>::new();
        let mut front_matter_position = 0u32;
        let mut back_matter_position = 0u32;
        let mut imported_scenes = Vec::new();
        // Keep source-to-destination identities while importing. Compile
        // profiles are assembled from these stable entities after the full
        // binder has been mapped; they never infer identity from titles.
        let mut publication_entities = ScrivenerPublicationEntities::new();
        let mut unsupported = preview.unsupported.clone();
        let mut unicode_findings = 0usize;
        let mut unicode_normalised = 0usize;

        for item in &inventory.items {
            let decision = decisions[item.source_document_id.as_str()];
            let title = decision
                .title_override
                .as_deref()
                .unwrap_or(item.title.as_str());
            let mut destinations = Vec::new();
            let destination_kind = if decision.include_in_import {
                decision.destination_kind
            } else {
                Target::Skip
            };
            match destination_kind {
                Target::Skip => {}
                Target::Unmapped => unreachable!("preview rejected unresolved mappings"),
                Target::Section => {
                    let parent = match item.parent_source_id.as_deref() {
                        None => story_storage::OutlineParent::Book,
                        Some(source_parent) => {
                            *outline_parents.get(source_parent).ok_or_else(|| {
                                AppError::Domain(format!(
                                    "section {} must be nested under a mapped outline item",
                                    item.source_document_id
                                ))
                            })?
                        }
                    };
                    let position = match outline_positions.get(&parent) {
                        Some(position) => *position,
                        None => self.store.next_outline_item_position(parent)?,
                    };
                    outline_positions.insert(
                        parent,
                        position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("outline ordering position overflow".into())
                        })?,
                    );
                    let node = self
                        .create_structural_nodes_batch_under_outline(
                            parent,
                            NodeKind::Section,
                            &[title.to_owned()],
                            position,
                        )?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            AppError::Domain("Section import did not create an outline item".into())
                        })?;
                    outline_parents.insert(
                        item.source_document_id.clone(),
                        story_storage::OutlineParent::Structural(node),
                    );
                    destinations.push(("structural_node", node.to_string(), "section"));
                    if let Some(text) = item.content_markdown.as_deref()
                        && !text.is_empty()
                    {
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let unit = self.create_content_unit(
                            ContentUnitKind::SectionBody,
                            title,
                            Some(node),
                            0,
                            None,
                        )?;
                        let (_, expected) = self.load_content_unit_text(unit)?;
                        self.save_content_unit_text(unit, Some(&expected), &unicode.text)?;
                        if item.include_in_compile == Some(false) {
                            self.set_content_unit_included(unit, false)?;
                        }
                        publication_entities
                            .entry(item.source_document_id.clone())
                            .or_default()
                            .push((None, Some(unit)));
                        destinations.push(("content_unit", unit.to_string(), "content_markdown"));
                    }
                }
                Target::Chapter => {
                    let parent = match item.parent_source_id.as_deref() {
                        None => story_storage::OutlineParent::Book,
                        Some(source_parent) => {
                            *outline_parents.get(source_parent).ok_or_else(|| {
                                AppError::Domain(format!(
                                    "chapter {} must be nested under a mapped outline item",
                                    item.source_document_id
                                ))
                            })?
                        }
                    };
                    let position = match outline_positions.get(&parent) {
                        Some(position) => *position,
                        None => self.store.next_outline_item_position(parent)?,
                    };
                    outline_positions.insert(
                        parent,
                        position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("outline ordering position overflow".into())
                        })?,
                    );
                    let node = self
                        .create_structural_nodes_batch_under_outline(
                            parent,
                            NodeKind::Chapter,
                            &[title.to_owned()],
                            position,
                        )?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            AppError::Domain("Chapter import did not create an outline item".into())
                        })?;
                    outline_parents.insert(
                        item.source_document_id.clone(),
                        story_storage::OutlineParent::Structural(node),
                    );
                    if let Some(text) = item.content_markdown.as_deref()
                        && !text.is_empty()
                    {
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let unit = self.create_content_unit(
                            ContentUnitKind::ChapterBody,
                            title,
                            Some(node),
                            0,
                            None,
                        )?;
                        let (_, expected) = self.load_content_unit_text(unit)?;
                        self.save_content_unit_text(unit, Some(&expected), &unicode.text)?;
                        if item.include_in_compile == Some(false) {
                            self.set_content_unit_included(unit, false)?;
                        }
                        publication_entities
                            .entry(item.source_document_id.clone())
                            .or_default()
                            .push((None, Some(unit)));
                        destinations.push(("content_unit", unit.to_string(), "content_markdown"));
                    }
                    destinations.push(("structural_node", node.to_string(), "chapter"));
                }
                Target::Scene => {
                    let parent = match item.parent_source_id.as_deref() {
                        None => story_storage::OutlineParent::Book,
                        Some(source_parent) => {
                            *outline_parents.get(source_parent).ok_or_else(|| {
                                AppError::Domain(format!(
                                    "scene {} must have an explicitly mapped outline parent",
                                    item.source_document_id
                                ))
                            })?
                        }
                    };
                    let position = match outline_positions.get(&parent) {
                        Some(position) => *position,
                        None => self.store.next_outline_item_position(parent)?,
                    };
                    outline_positions.insert(
                        parent,
                        position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("outline ordering position overflow".into())
                        })?,
                    );
                    let scene = self
                        .create_scenes_batch_at_outline_parent(
                            Some((parent, position)),
                            &[title.to_owned()],
                        )?
                        .into_iter()
                        .next()
                        .ok_or_else(|| {
                            AppError::Domain("Scene import did not create an outline item".into())
                        })?;
                    outline_parents.insert(
                        item.source_document_id.clone(),
                        story_storage::OutlineParent::Scene(scene),
                    );
                    if item.include_in_compile == Some(false) {
                        // Scrivener compile exclusion is not a request to drop
                        // the binder item from the imported project. Keep its
                        // identity and prose available for later editing.
                        self.set_scene_included(scene, false)?;
                    }
                    let mut metadata = self.get_scene(scene)?.scene;
                    metadata.synopsis = item.synopsis.clone().unwrap_or_default();
                    metadata.status = scrivener_scene_status(inventory, item);
                    self.update_scene_metadata(&metadata)?;
                    if item.content_markdown.is_some() {
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let (_, expected) = self.load_scene_text(scene)?;
                        self.save_scene_text(scene, Some(&expected), &unicode.text)?;
                    }
                    if let Some(notes) = item.notes_markdown.as_deref()
                        && !notes.is_empty()
                    {
                        let bytes = notes.as_bytes().to_vec();
                        let reference = story_reading::ReferenceDocument {
                            title: format!("{} — Scrivener notes", title),
                            media_type: "text/markdown".into(),
                            sha256: format!("{:x}", Sha256::digest(&bytes)),
                            source_bytes: bytes,
                            extracted_text: notes.to_owned(),
                            language_code: None,
                            original_source: None,
                        };
                        let reading = self.import_reading_document(
                            &reference,
                            &format!(
                                "{}#{}:notes",
                                inventory.source_path, item.source_document_id
                            ),
                        )?;
                        destinations.push(("reading", reading.to_string(), "notes"));
                    }
                    imported_scenes.push(scene);
                    publication_entities
                        .entry(item.source_document_id.clone())
                        .or_default()
                        .push((Some(scene), None));
                    destinations.push(("scene", scene.to_string(), "scene"));
                }
                Target::FrontMatter | Target::BackMatter => {
                    if item.content_markdown.is_some() {
                        let kind = if decision.destination_kind == Target::FrontMatter {
                            ContentUnitKind::FrontMatter
                        } else {
                            ContentUnitKind::BackMatter
                        };
                        let position = if kind == ContentUnitKind::FrontMatter {
                            &mut front_matter_position
                        } else {
                            &mut back_matter_position
                        };
                        let unit = self.create_content_unit(kind, title, None, *position, None)?;
                        *position = position.checked_add(1).ok_or_else(|| {
                            AppError::Domain("matter ordering position overflow".into())
                        })?;
                        let text = self.materialize_scrivener_assets(item)?;
                        let unicode = story_core::unicode_hygiene::apply_input_policy(
                            &text,
                            Some(&project_language),
                            effective_unicode_policy,
                        )
                        .map_err(AppError::Domain)?;
                        unicode_findings = unicode_findings.saturating_add(unicode.findings.len());
                        unicode_normalised =
                            unicode_normalised.saturating_add(unicode.normalised_count);
                        let (_, expected) = self.load_content_unit_text(unit)?;
                        self.save_content_unit_text(unit, Some(&expected), &unicode.text)?;
                        // Alternative matter belongs to named publication
                        // editions. Keep it in the project but exclude it
                        // from ordinary compilation until selected explicitly.
                        self.set_content_unit_included(unit, false)?;
                        publication_entities
                            .entry(item.source_document_id.clone())
                            .or_default()
                            .push((None, Some(unit)));
                        destinations.push(("content_unit", unit.to_string(), kind.as_str()));
                    }
                }
                Target::Research => {
                    let source_text = item
                        .content_markdown
                        .as_deref()
                        .or(item.notes_markdown.as_deref())
                        .or(item.synopsis.as_deref())
                        .unwrap_or_default();
                    let bytes = source_text.as_bytes().to_vec();
                    let reference = story_reading::ReferenceDocument {
                        title: title.to_owned(),
                        media_type: "text/markdown".into(),
                        sha256: format!("{:x}", Sha256::digest(&bytes)),
                        source_bytes: bytes,
                        extracted_text: source_text.to_owned(),
                        language_code: None,
                        original_source: None,
                    };
                    let id = self.import_reading_document(
                        &reference,
                        &format!("{}#{}", inventory.source_path, item.source_document_id),
                    )?;
                    destinations.push(("reading", id.to_string(), "research"));
                }
            }

            let source_item = SourceItemId::new();
            let raw_fields = serde_json::to_string(&serde_json::json!({
                "binder_item": item,
                "mapping_decision": decision
            }))
            .map_err(|error| AppError::Domain(error.to_string()))?;
            let fingerprint = format!("{:x}", Sha256::digest(raw_fields.as_bytes()));
            self.store
                .record_source_item(story_storage::ImportSourceItemRecord {
                    id: source_item,
                    run,
                    source_document_id: &item.source_document_id,
                    source_sheet: None,
                    source_row: Some(item.position.saturating_add(1)),
                    fingerprint: &fingerprint,
                    inventory_type: item.type_code.as_deref().unwrap_or("binder-item"),
                    raw_fields: &raw_fields,
                })?;
            for (destination_type, destination_id, mapped_type) in destinations {
                self.store
                    .record_provenance(story_storage::EntityProvenanceRecord {
                        id: ProvenanceId::new(),
                        source_item,
                        destination_type,
                        destination_id: &destination_id,
                        source_field: None,
                        destination_field: Some(mapped_type),
                        mapping: "scrivener-preview-v1",
                    })?;
            }
            unsupported.extend(item.unsupported.iter().cloned());
        }

        self.create_scrivener_edition_profiles(inventory, plan, run, &publication_entities)?;

        // Keep imports deterministic and preserve binder order separately from
        // fictional chronology.
        unsupported.sort();
        unsupported.dedup();
        let status = if unsupported.is_empty() && inventory.warnings.is_empty() {
            "completed"
        } else {
            "incomplete"
        };
        self.store.finish_import_run(
            run,
            status,
            &{
                let mut warnings = inventory.warnings.clone();
                if let Some(feedback) = import_unicode_feedback(
                    effective_unicode_policy,
                    unicode_findings,
                    unicode_normalised,
                ) {
                    warnings.push(feedback);
                }
                format!(
                "{} binder items; {} manuscript entries; {} research references; {} skipped; warnings: {}",
                inventory.items.len(),
                preview.manuscript_items,
                preview.research_items,
                preview.skipped_items,
                    warnings.join("; ")
                )
            },
            &unsupported.join("; "),
        )?;
        Ok((run, imported_scenes))
    }
}
