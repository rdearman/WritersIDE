//! Preflight diagnostics, their suppressions, and source revision fingerprints.

use super::{AppError, DiagnosticSuppressionRecord, Result, WriterApp, compile_sha256};
use std::time::{SystemTime, UNIX_EPOCH};
use story_storage::StorageError;

impl WriterApp {
    pub fn compile_diagnostics(&self) -> Result<Vec<story_document::CompileDiagnostic>> {
        match self.compile_diagnostics_with_policy(&story_document::DiagnosticPolicy::default()) {
            Ok(diagnostics) => Ok(diagnostics),
            Err(AppError::Storage(StorageError::Conflict(_))) => {
                // Compilation still refuses an unresolved external edit. The
                // diagnostic workflow can safely inspect the external bytes
                // without adopting them, so authors can find Unicode issues
                // before choosing which version to retain.
                let external = self.store.list_external_manuscript_text_versions()?;
                let mut diagnostics = Vec::new();
                for document in external {
                    diagnostics.push(story_document::CompileDiagnostic {
                        code: "external-manuscript-change".into(),
                        category: "external-change".into(),
                        severity: story_document::DiagnosticSeverity::Warning,
                        effective_level: None,
                        message: format!(
                            "External changes need review in '{}'",
                            document.title
                        ),
                        remediation_hint: Some(
                            "Review and resolve the external manuscript version before compiling; Unicode findings below inspect it without changing either version".into(),
                        ),
                        source_entity_id: Some(document.document_id.clone()),
                        source_range: None,
                        generated_file: None,
                        generated_line: None,
                        suppressed_by: None,
                        suppressed: false,
                    });
                    let language = document.language_code.as_deref().unwrap_or("en-GB");
                    for finding in
                        story_core::unicode_hygiene::inspect(&document.text, Some(language))
                    {
                        diagnostics.push(story_document::CompileDiagnostic {
                            code: format!(
                                "external-unicode-{}",
                                finding
                                    .code_point
                                    .to_ascii_lowercase()
                                    .replace("u+", "u")
                                    .replace(' ', "-")
                            ),
                            category: "unicode-hygiene".into(),
                            severity: match finding.action {
                                story_core::unicode_hygiene::HygieneAction::Review
                                | story_core::unicode_hygiene::HygieneAction::Inspect => {
                                    story_document::DiagnosticSeverity::Information
                                }
                                _ => story_document::DiagnosticSeverity::Warning,
                            },
                            effective_level: None,
                            message: format!(
                                "{} in externally changed '{}' at line {}, column {}",
                                finding.code_point,
                                document.title,
                                finding.line,
                                finding.column
                            ),
                            remediation_hint: Some(
                                "Inspect the external version and choose how to resolve the save conflict; WIDE has not normalised it".into(),
                            ),
                            source_entity_id: Some(document.document_id.clone()),
                            source_range: Some(story_document::SourceRange {
                                start: finding.byte_range.start,
                                end: finding.byte_range.end,
                            }),
                            generated_file: None,
                            generated_line: None,
                            suppressed_by: None,
                            suppressed: false,
                        });
                    }
                }
                if diagnostics.is_empty() {
                    return Err(AppError::Storage(StorageError::Conflict(
                        "external manuscript modification could not be read for inspection".into(),
                    )));
                }
                Ok(diagnostics)
            }
            Err(error) => Err(error),
        }
    }

    pub fn add_diagnostic_suppression(
        &mut self,
        diagnostic: &story_document::CompileDiagnostic,
        scope: &str,
        reason: &str,
        expires_unix_ms: Option<i64>,
    ) -> Result<String> {
        if matches!(diagnostic.category.as_str(), "renderer" | "operational")
            || (diagnostic.severity == story_document::DiagnosticSeverity::Error
                && diagnostic.category == "renderer")
        {
            return Err(AppError::Domain(
                "operational and renderer diagnostics cannot be suppressed".into(),
            ));
        }
        let (scene_id, finding_fingerprint) = match scope {
            "rule" => (None, None),
            "scene" => (
                Some(diagnostic.source_entity_id.clone().ok_or_else(|| {
                    AppError::Domain("scene suppression requires a source entity".into())
                })?),
                None,
            ),
            "finding" => (
                Some(diagnostic.source_entity_id.clone().ok_or_else(|| {
                    AppError::Domain("finding suppression requires a source entity".into())
                })?),
                Some(diagnostic.finding_fingerprint()),
            ),
            _ => {
                return Err(AppError::Domain(
                    "suppression scope must be rule, scene, or finding".into(),
                ));
            }
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        if reason.trim().is_empty() || expires_unix_ms.is_some_and(|expiry| expiry <= now) {
            return Err(AppError::Domain(
                "suppression requires a reason and any expiry must be in the future".into(),
            ));
        }
        let id = uuid::Uuid::new_v4().to_string();
        let record = DiagnosticSuppressionRecord {
            id: id.clone(),
            rule_id: diagnostic.code.clone(),
            scope: scope.to_owned(),
            scene_id,
            finding_fingerprint,
            reason: reason.trim().to_owned(),
            created_unix_ms: now,
            expires_unix_ms,
            triggering_fingerprint: self.compile_source_fingerprint().ok(),
            status: "active".into(),
            last_checked_unix_ms: now,
        };
        self.store.create_diagnostic_suppression(&record)?;
        Ok(id)
    }

    pub fn diagnostic_suppressions(&self) -> Result<Vec<DiagnosticSuppressionRecord>> {
        self.store
            .list_diagnostic_suppressions()
            .map_err(Into::into)
    }

    pub fn revoke_diagnostic_suppression(&self, id: &str) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        self.store
            .update_diagnostic_suppression_state(id, "revoked", now)
            .map_err(Into::into)
    }

    pub(super) fn compile_diagnostics_with_policy(
        &self,
        policy: &story_document::DiagnosticPolicy,
    ) -> Result<Vec<story_document::CompileDiagnostic>> {
        let input = self.processing_input()?;
        let ir = story_pipeline::compile_ir(&input);
        self.compile_diagnostics_for_ir(&ir, policy)
    }

    pub(super) fn compile_diagnostics_for_ir(
        &self,
        ir: &story_document::CompileIr,
        policy: &story_document::DiagnosticPolicy,
    ) -> Result<Vec<story_document::CompileDiagnostic>> {
        let mut diagnostics = story_document::deterministic_diagnostics(ir, policy);
        let included_scene_ids = ir
            .units
            .iter()
            .filter(|unit| unit.kind == story_document::ContentUnitKind::Scene)
            .map(|unit| unit.id.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let known_scene_ids = self
            .list_scenes(false)?
            .into_iter()
            .map(|record| record.scene.id.to_string())
            .collect::<std::collections::BTreeSet<_>>();
        for entry in &ir.index_entries {
            if included_scene_ids.contains(entry.scene_id.as_str()) {
                continue;
            }
            let known = known_scene_ids.contains(entry.scene_id.as_str());
            let (message, remediation_hint) = if known {
                (
                    format!(
                        "subject index entry ‘{}’ is omitted because its Scene is not in this publication",
                        entry.term
                    ),
                    "Include the Scene in this publication or move the index mark to an included Scene".into(),
                )
            } else {
                (
                    format!(
                        "subject index entry ‘{}’ refers to a Scene that no longer exists",
                        entry.term
                    ),
                    "Remove the stale index entry or recreate it on an existing Scene".into(),
                )
            };
            diagnostics.push(story_document::CompileDiagnostic {
                code: "index-entry-source-unavailable".into(),
                category: "publication".into(),
                severity: story_document::DiagnosticSeverity::Warning,
                effective_level: None,
                message,
                remediation_hint: Some(remediation_hint),
                source_entity_id: Some(entry.scene_id.clone()),
                source_range: None,
                generated_file: None,
                generated_line: None,
                suppressed_by: None,
                suppressed: false,
            });
        }
        let project_language = ir.language_code.as_deref().unwrap_or("en-GB");
        for unit in &ir.units {
            let language = unit.language_code.as_deref().unwrap_or(project_language);
            for segment in &unit.segments {
                let source = &segment.document.source;
                let mut findings = story_core::unicode_hygiene::inspect(source, Some(language));
                findings.retain(|finding| {
                    let Some(span) = segment.language_spans.iter().find(|span| {
                        usize::try_from(span.start_byte).ok().is_some_and(|start| {
                            start <= finding.byte_range.start
                                && usize::try_from(span.end_byte)
                                    .ok()
                                    .is_some_and(|end| finding.byte_range.end <= end)
                        })
                    }) else {
                        return true;
                    };
                    if span.language_code == language {
                        return true;
                    }
                    let Some(start) = usize::try_from(span.start_byte).ok() else {
                        return true;
                    };
                    let Some(end) = usize::try_from(span.end_byte).ok() else {
                        return true;
                    };
                    if end > source.len()
                        || !source.is_char_boundary(start)
                        || !source.is_char_boundary(end)
                    {
                        return true;
                    }
                    let local_range =
                        (finding.byte_range.start - start)..(finding.byte_range.end - start);
                    story_core::unicode_hygiene::inspect(
                        &source[start..end],
                        Some(&span.language_code),
                    )
                    .iter()
                    .any(|localized| localized.byte_range == local_range)
                });
                let mut counts = std::collections::BTreeMap::<String, usize>::new();
                for finding in &findings {
                    *counts.entry(finding.code_point.clone()).or_default() += 1;
                }
                let mut seen = std::collections::BTreeMap::<String, usize>::new();
                for finding in findings {
                    *seen.entry(finding.code_point.clone()).or_default() += 1;
                    let code = format!(
                        "unicode-{}",
                        finding
                            .code_point
                            .to_ascii_lowercase()
                            .replace("u+", "u")
                            .replace(' ', "-")
                    );
                    let severity = match finding.action {
                        story_core::unicode_hygiene::HygieneAction::Review
                        | story_core::unicode_hygiene::HygieneAction::Inspect => {
                            story_document::DiagnosticSeverity::Information
                        }
                        story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding
                        | story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace
                        | story_core::unicode_hygiene::HygieneAction::Remove => {
                            story_document::DiagnosticSeverity::Warning
                        }
                    };
                    let remediation_hint = match finding.action {
                        story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding => {
                            "Review the line ending; publication output uses the canonical text stream"
                        }
                        story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace => {
                            "Preview an explicit replacement with an ordinary space"
                        }
                        story_core::unicode_hygiene::HygieneAction::Remove => {
                            "Preview removal only if this character is unintended"
                        }
                        story_core::unicode_hygiene::HygieneAction::Review
                        | story_core::unicode_hygiene::HygieneAction::Inspect => {
                            "Review the character in context; it may be intentional"
                        }
                    };
                    diagnostics.push(story_document::CompileDiagnostic {
                        code,
                        category: "unicode-hygiene".into(),
                        severity,
                        effective_level: None,
                        message: format!(
                            "{} in '{}' at line {}, column {} (occurrence {} of {})",
                            finding.code_point,
                            unit.title,
                            finding.line,
                            finding.column,
                            seen[&finding.code_point],
                            counts[&finding.code_point]
                        ),
                        remediation_hint: Some(remediation_hint.into()),
                        source_entity_id: Some(segment.source_entity_id.clone()),
                        source_range: Some(story_document::SourceRange {
                            start: finding.byte_range.start,
                            end: finding.byte_range.end,
                        }),
                        generated_file: None,
                        generated_line: None,
                        suppressed_by: None,
                        suppressed: false,
                    });
                }
            }
        }
        let proofreading = self.proofreading_config()?;
        for unit in &ir.units {
            for segment in &unit.segments {
                for finding in
                    story_analysis::proofread_with_config(&segment.document.source, &proofreading)
                        .map_err(AppError::Domain)?
                {
                    let severity = match finding.severity.as_str() {
                        "error" => story_document::DiagnosticSeverity::Error,
                        "warning" => story_document::DiagnosticSeverity::Warning,
                        "information" | "info" => story_document::DiagnosticSeverity::Information,
                        "off" => continue,
                        other => {
                            return Err(AppError::Domain(format!(
                                "unsupported proofreading severity {other}"
                            )));
                        }
                    };
                    diagnostics.push(story_document::CompileDiagnostic {
                        code: finding.category,
                        category: "mechanical-proofreading".into(),
                        severity,
                        effective_level: None,
                        message: finding.message,
                        remediation_hint: None,
                        source_entity_id: Some(segment.source_entity_id.clone()),
                        source_range: Some(story_document::SourceRange {
                            start: finding.byte_range.start,
                            end: finding.byte_range.end,
                        }),
                        generated_file: None,
                        generated_line: None,
                        suppressed_by: None,
                        suppressed: false,
                    });
                }
            }
        }
        if proofreading.grammar.compile_enabled {
            let project_language = ir.language_code.as_deref().unwrap_or("en-GB");
            for unit in &ir.units {
                for segment in &unit.segments {
                    let base_language = unit.language_code.as_deref().unwrap_or(project_language);
                    let overrides = segment
                        .language_spans
                        .iter()
                        .map(|span| {
                            let start = usize::try_from(span.start_byte).map_err(|_| {
                                AppError::Domain(
                                    "compile language span exceeds address space".into(),
                                )
                            })?;
                            let end = usize::try_from(span.end_byte).map_err(|_| {
                                AppError::Domain(
                                    "compile language span exceeds address space".into(),
                                )
                            })?;
                            Ok((start..end, span.language_code.clone()))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let report = story_analysis::grammar_check_with_passage_languages_and_config(
                        &segment.document.source,
                        base_language,
                        &overrides,
                        &proofreading.grammar,
                    )
                    .map_err(AppError::Domain)?;
                    for localized in report.findings {
                        let finding = localized.finding;
                        let severity = match finding.severity.as_str() {
                            "error" => story_document::DiagnosticSeverity::Error,
                            "warning" => story_document::DiagnosticSeverity::Warning,
                            "information" | "info" => {
                                story_document::DiagnosticSeverity::Information
                            }
                            "suggestion" => story_document::DiagnosticSeverity::Information,
                            "off" => continue,
                            other => {
                                return Err(AppError::Domain(format!(
                                    "unsupported grammar severity {other}"
                                )));
                            }
                        };
                        diagnostics.push(story_document::CompileDiagnostic {
                            code: finding.category,
                            category: "grammar".into(),
                            severity,
                            effective_level: None,
                            message: format!("{} [{}]", finding.message, localized.language),
                            remediation_hint: finding.suggestions.first().cloned(),
                            source_entity_id: Some(segment.source_entity_id.clone()),
                            source_range: Some(story_document::SourceRange {
                                start: finding.byte_range.start,
                                end: finding.byte_range.end,
                            }),
                            generated_file: None,
                            generated_line: None,
                            suppressed_by: None,
                            suppressed: false,
                        });
                    }
                    for language in report.unsupported_languages {
                        diagnostics.push(story_document::CompileDiagnostic {
                            code: "grammar-language-unsupported".into(),
                            category: "grammar-capability".into(),
                            severity: story_document::DiagnosticSeverity::Information,
                            effective_level: None,
                            message: format!(
                                "Grammar check unavailable for {language}; spelling checks remain available"
                            ),
                            remediation_hint: None,
                            source_entity_id: Some(segment.source_entity_id.clone()),
                            source_range: None,
                            generated_file: None,
                            generated_line: None,
                            suppressed_by: None,
                            suppressed: false,
                        });
                    }
                }
            }
        }
        let chronology_enabled = self.chronology_preferences()?.enabled;
        let plotline_gap_threshold = policy.minimum_plotline_gap_scenes.or(match policy.preset {
            story_document::DiagnosticPreset::Thorough => Some(8),
            story_document::DiagnosticPreset::Extended => Some(4),
            story_document::DiagnosticPreset::Pedantic => Some(1),
            story_document::DiagnosticPreset::Quiet
            | story_document::DiagnosticPreset::Standard => None,
        });
        if plotline_gap_threshold.is_some() || chronology_enabled {
            let scenes = self.analytics_dataset()?;
            if let Some(threshold) = plotline_gap_threshold {
                for gap in story_analysis::subplot_gaps(&scenes, threshold as usize) {
                    diagnostics.push(Self::source_compile_diagnostic(
                        "PLOT001",
                        "plotting",
                        story_document::DiagnosticSeverity::Information,
                        format!(
                            "plotline '{}' has a gap of {} intervening scene(s), meeting the configured {}-scene threshold",
                            gap.plotline_name, gap.intervening_scenes, threshold
                        ),
                        Some(gap.from_scene_id),
                        Some("Review the recorded gap against the intended subplot rhythm"),
                    ));
                }
            }
            if chronology_enabled {
                for finding in story_analysis::character_chronology_findings(&scenes) {
                    let (code, severity, label) = match finding.status {
                        story_analysis::CharacterChronologyStatus::DefiniteOverlap => (
                            "CHR001",
                            story_document::DiagnosticSeverity::Warning,
                            "recorded character intervals overlap",
                        ),
                        story_analysis::CharacterChronologyStatus::PossibleOverlap => (
                            "CHR002",
                            story_document::DiagnosticSeverity::Information,
                            "recorded character intervals may overlap",
                        ),
                        story_analysis::CharacterChronologyStatus::Unverified => (
                            "CHR003",
                            story_document::DiagnosticSeverity::Information,
                            "character chronology cannot be verified from incomplete times",
                        ),
                    };
                    diagnostics.push(Self::source_compile_diagnostic(
                        code,
                        "chronology",
                        severity,
                        format!(
                            "{label} in scenes {} and {} for character record(s) {}",
                            finding.first_scene_id,
                            finding.second_scene_id,
                            finding.shared_character_ids.join(", ")
                        ),
                        Some(finding.first_scene_id),
                        Some("Review both recorded story-time intervals and participation roles"),
                    ));
                }
                for finding in self.inspect_location_incompatibilities()? {
                    let (code, severity, label) = match finding.status {
                        story_analysis::LocationRuleFindingStatus::DefiniteConflict => (
                            "LOC001",
                            story_document::DiagnosticSeverity::Warning,
                            "explicit incompatible-location rule conflicts with the recorded intervals",
                        ),
                        story_analysis::LocationRuleFindingStatus::PossibleConflict => (
                            "LOC002",
                            story_document::DiagnosticSeverity::Information,
                            "explicit incompatible-location rule may conflict with the recorded intervals",
                        ),
                        story_analysis::LocationRuleFindingStatus::Unverified => (
                            "LOC003",
                            story_document::DiagnosticSeverity::Information,
                            "explicit incompatible-location rule cannot be verified from incomplete times",
                        ),
                    };
                    diagnostics.push(Self::source_compile_diagnostic(
                        code,
                        "continuity",
                        severity,
                        format!(
                            "{label}: {} between scenes {} and {}",
                            finding.description, finding.first_scene_id, finding.second_scene_id
                        ),
                        Some(finding.first_scene_id),
                        Some("Review the rule, location assignments, and story-time intervals"),
                    ));
                }
                let event_scene_ids = scenes
                    .iter()
                    .flat_map(|scene| {
                        scene
                            .events
                            .iter()
                            .map(move |event| (event.id.clone(), scene.scene_id.clone()))
                    })
                    .collect::<std::collections::BTreeMap<_, _>>();
                for (dependency, result) in self.inspect_event_dependencies()? {
                    let (code, severity) = match result.status {
                        story_analysis::InspectionStatus::Fail => {
                            ("EVT001", story_document::DiagnosticSeverity::Warning)
                        }
                        story_analysis::InspectionStatus::Unknown => {
                            ("EVT002", story_document::DiagnosticSeverity::Information)
                        }
                        story_analysis::InspectionStatus::Pass
                        | story_analysis::InspectionStatus::Skip => continue,
                    };
                    let source = event_scene_ids
                        .get(&dependency.predecessor.to_string())
                        .or_else(|| event_scene_ids.get(&dependency.successor.to_string()))
                        .cloned();
                    diagnostics.push(Self::source_compile_diagnostic(
                        code,
                        "chronology",
                        severity,
                        format!(
                            "recorded event prerequisite is {:?}: {}",
                            result.status, result.assertion
                        ),
                        source,
                        Some("Review the prerequisite relation and both event times"),
                    ));
                }
            }
        }
        self.apply_diagnostic_suppressions(&mut diagnostics)?;
        Ok(diagnostics)
    }

    fn source_compile_diagnostic(
        code: &str,
        category: &str,
        severity: story_document::DiagnosticSeverity,
        message: String,
        source_entity_id: Option<String>,
        remediation_hint: Option<&str>,
    ) -> story_document::CompileDiagnostic {
        story_document::CompileDiagnostic {
            code: code.into(),
            category: category.into(),
            severity,
            effective_level: None,
            message,
            remediation_hint: remediation_hint.map(str::to_owned),
            source_entity_id,
            source_range: None,
            generated_file: None,
            generated_line: None,
            suppressed_by: None,
            suppressed: false,
        }
    }

    fn apply_diagnostic_suppressions(
        &self,
        diagnostics: &mut [story_document::CompileDiagnostic],
    ) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .min(i64::MAX as u128) as i64;
        let suppressions = self.store.list_diagnostic_suppressions()?;
        for suppression in suppressions {
            if suppression.status == "revoked" {
                continue;
            }
            let source_match = diagnostics.iter().any(|diagnostic| {
                diagnostic.code == suppression.rule_id
                    && match suppression.scope.as_str() {
                        "rule" => true,
                        "scene" => diagnostic.source_entity_id == suppression.scene_id,
                        "finding" => {
                            diagnostic.source_entity_id == suppression.scene_id
                                && Some(diagnostic.finding_fingerprint())
                                    == suppression.finding_fingerprint
                        }
                        _ => false,
                    }
            });
            let state = if suppression
                .expires_unix_ms
                .is_some_and(|expiry| expiry <= now)
            {
                "expired"
            } else if source_match || suppression.scope == "rule" {
                "active"
            } else {
                "stale"
            };
            self.store
                .update_diagnostic_suppression_state(&suppression.id, state, now)?;
            if state != "active" {
                continue;
            }
            if suppression.scope == "rule" || source_match {
                for diagnostic in diagnostics.iter_mut().filter(|diagnostic| {
                    diagnostic.code == suppression.rule_id
                        && match suppression.scope.as_str() {
                            "rule" => true,
                            "scene" => diagnostic.source_entity_id == suppression.scene_id,
                            "finding" => {
                                diagnostic.source_entity_id == suppression.scene_id
                                    && Some(diagnostic.finding_fingerprint())
                                        == suppression.finding_fingerprint
                            }
                            _ => false,
                        }
                        && !matches!(diagnostic.category.as_str(), "renderer" | "operational")
                }) {
                    diagnostic.suppressed = true;
                    diagnostic.suppressed_by = Some(suppression.id.clone());
                }
            }
        }
        Ok(())
    }
    pub(super) fn compile_source_fingerprint(&self) -> Result<String> {
        let input = self.processing_input()?;
        let ir = story_pipeline::compile_ir(&input);
        let bytes = serde_json::to_vec(&ir).map_err(|error| {
            AppError::Domain(format!("serialize Compile source snapshot: {error}"))
        })?;
        Ok(compile_sha256(&bytes))
    }
}
