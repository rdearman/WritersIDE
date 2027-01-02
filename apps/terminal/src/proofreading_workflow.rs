use super::*;
use std::path::{Path, PathBuf};

pub(super) fn proofreading_review_text(review: &ProofreadingReview) -> String {
    let mut lines = review
        .findings
        .iter()
        .map(|finding| {
            let marker = match finding.status {
                ProofreadingActionStatus::Pending => "○",
                ProofreadingActionStatus::Accepted => "✓",
                ProofreadingActionStatus::Ignored => "–",
            };
            let suggestion = finding
                .suggestion
                .as_ref()
                .map(|value| format!(" · Suggestion: {value}"))
                .unwrap_or_default();
            let excerpt = finding
                .expected_text
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(72)
                .collect::<String>();
            format!(
                "{marker} {} [{} · {}] · {} · Text: “{}” · {}{}",
                finding.scene_title,
                finding.language,
                finding.severity,
                finding.category,
                excerpt,
                finding.message,
                suggestion
            )
        })
        .collect::<Vec<_>>();
    if lines.is_empty() {
        lines.push("No grammar suggestions found.".into());
    }
    if !review.notes.is_empty() {
        lines.push(String::new());
        lines.push("Grammar checking notes:".into());
        lines.extend(review.notes.iter().cloned());
    }
    lines.push(String::new());
    lines.push(
        "↑/↓ Select finding · A Apply suggestion · I Ignore once · Esc Return to manuscript".into(),
    );
    lines.join("\n")
}

impl AppState {
    pub(super) fn select_proofreading_finding(&mut self, forward: bool) -> bool {
        let (review_pane_id, selected_action) = {
            let Some(pane) = self.focused_registered_pane_mut() else {
                return false;
            };
            let review_pane_id = pane.id();
            let Some(review) = &mut pane.proofreading else {
                return false;
            };
            if review.findings.is_empty() {
                return true;
            }
            review.selected = if forward {
                (review.selected + 1) % review.findings.len()
            } else {
                (review.selected + review.findings.len() - 1) % review.findings.len()
            };
            pane.scroll = review
                .selected
                .min(pane.content.lines().count().saturating_sub(1));
            (
                review_pane_id,
                review.findings.get(review.selected).cloned(),
            )
        };
        if let Some(action) = selected_action
            && let Err(error) = self.follow_proofreading_source(
                review_pane_id,
                &action,
                action.byte_range.clone(),
                &action.expected_text,
            )
        {
            self.message = format!("Could not follow Grammar finding: {error}");
        }
        true
    }

    /// Resolve a proofreading target against the current source text. A stale
    /// offset may be moved only when the original finding text occurs exactly
    /// once; repeated text is ambiguous and must be reviewed again.
    pub(super) fn resolve_proofreading_range(
        source: &str,
        original: std::ops::Range<usize>,
        expected_text: &str,
        context_before: &str,
        context_after: &str,
    ) -> Option<std::ops::Range<usize>> {
        let context_matches = |range: &std::ops::Range<usize>| {
            range.start >= context_before.len()
                && range.end.saturating_add(context_after.len()) <= source.len()
                && source.get(range.start - context_before.len()..range.start)
                    == Some(context_before)
                && source.get(range.end..range.end + context_after.len()) == Some(context_after)
        };
        let range_is_current = original.start <= original.end
            && original.end <= source.len()
            && source.is_char_boundary(original.start)
            && source.is_char_boundary(original.end)
            && source.get(original.clone()) == Some(expected_text)
            && context_matches(&original);
        if range_is_current {
            return Some(original);
        }
        if expected_text.is_empty() {
            return None;
        }
        let matches = source
            .match_indices(expected_text)
            .filter_map(|(start, matched)| {
                let range = start..start + matched.len();
                context_matches(&range).then_some(range)
            })
            .take(2)
            .collect::<Vec<_>>();
        if matches.len() != 1 {
            return None;
        }
        matches.into_iter().next()
    }

    pub(super) fn proofreading_context(
        source: &str,
        range: std::ops::Range<usize>,
    ) -> Option<(String, String)> {
        if range.start > range.end
            || range.end > source.len()
            || !source.is_char_boundary(range.start)
            || !source.is_char_boundary(range.end)
        {
            return None;
        }
        let line_start = source[..range.start]
            .rfind('\n')
            .map_or(0, |newline| newline + 1);
        let mut before_start = range.start.saturating_sub(32).max(line_start);
        while !source.is_char_boundary(before_start) {
            before_start += 1;
        }
        let line_end = source[range.end..]
            .find('\n')
            .map_or(source.len(), |newline| range.end + newline);
        let mut after_end = range.end.saturating_add(32).min(line_end);
        while !source.is_char_boundary(after_end) {
            after_end -= 1;
        }
        Some((
            source[before_start..range.start].to_owned(),
            source[range.end..after_end].to_owned(),
        ))
    }

    /// Follow a grammar finding in its originating manuscript pane while
    /// restoring focus to the review pane. The source range is shown with a
    /// transient diagnostic highlight, preserving the author's selection.
    pub(super) fn follow_proofreading_source(
        &mut self,
        review_pane_id: u64,
        action: &ProofreadingAction,
        highlight_range: std::ops::Range<usize>,
        expected_text: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(source_key) = action.source_key() else {
            return Err("Grammar finding has no unique manuscript source identity".into());
        };
        let origin_pane_id =
            self.pane_states
                .get(review_pane_id)
                .and_then(|pane| match &pane.ownership {
                    PaneOwnership::ApplicationTemporary { origin_pane_id, .. } => *origin_pane_id,
                    PaneOwnership::Author => None,
                });
        let source_pane_id = origin_pane_id
            .filter(|pane_id| {
                self.pane_states.get(*pane_id).is_some_and(|pane| {
                    pane.source_key == source_key
                        && matches!(pane.ownership, PaneOwnership::Author)
                        && pane.workspace == Workspace::Editor
                })
            })
            .or_else(|| {
                self.pane_states
                    .panes()
                    .iter()
                    .find(|pane| {
                        pane.source_key == source_key
                            && matches!(pane.ownership, PaneOwnership::Author)
                            && pane.workspace == Workspace::Editor
                    })
                    .map(|pane| pane.id())
            })
            .or_else(|| {
                origin_pane_id.filter(|pane_id| {
                    self.pane_states
                        .get(*pane_id)
                        .is_some_and(|pane| matches!(pane.ownership, PaneOwnership::Author))
                })
            })
            .or_else(|| {
                self.pane_states
                    .panes()
                    .iter()
                    .find(|pane| {
                        matches!(pane.ownership, PaneOwnership::Author)
                            && pane.workspace == Workspace::Editor
                            && pane_is_authoring_view(pane)
                    })
                    .map(|pane| pane.id())
            });
        let Some(source_pane_id) = source_pane_id else {
            self.message = "Grammar source pane is unavailable; review remains open".into();
            return Ok(false);
        };
        if !self.focus_manual_pane(source_pane_id) {
            self.message = "Grammar source pane could not be focused; review remains open".into();
            return Ok(false);
        }
        let source_is_loaded = self
            .pane_states
            .get(source_pane_id)
            .is_some_and(|pane| pane.source_key == source_key)
            && self.editor.get_buffer(&source_key).is_some();
        if !source_is_loaded {
            match (action.scene_id, action.content_unit_id) {
                (Some(scene), None) => self.open_scene(scene)?,
                (None, Some(unit)) => self.open_content_unit(unit)?,
                _ => return Err("Grammar finding has no unique manuscript source identity".into()),
            }
        }
        let source_text = self
            .editor
            .get_buffer(&source_key)
            .map(|buffer| buffer.join("\n"));
        let resolved_range = source_text.as_deref().and_then(|text| {
            Self::resolve_proofreading_range(
                text,
                highlight_range.clone(),
                expected_text,
                &action.context_before,
                &action.context_after,
            )
        });
        if let Some(resolved_range) = resolved_range.as_ref() {
            let text = source_text.as_deref().unwrap_or_default();
            let start = editor_position_from_byte(text, resolved_range.start);
            let buffer_state = self
                .editor
                .get_buffer(&source_key)
                .map(|buffer| (buffer.revision, buffer.saved_hash.clone(), buffer.dirty));
            let source_revision = buffer_state.as_ref().map(|(revision, _, _)| *revision);
            if let (Some(start), Some(revision), Some(pane)) = (
                start,
                source_revision,
                self.pane_states.get_mut(source_pane_id),
            ) {
                pane.proofreading_highlight = Some(ProofreadingHighlight {
                    start_byte: resolved_range.start,
                    end_byte: resolved_range.end,
                    buffer_revision: revision,
                });
                pane.scroll = start
                    .0
                    .saturating_sub(pane.editor_viewport_height.saturating_div(2));
            }
            // Once the source is saved, retain the newly validated position
            // and revision fingerprint in the selected review action. Dirty
            // text can be followed visually, but cannot authorize a rewrite.
            if expected_text == action.expected_text
                && let Some((_, saved_hash, false)) = buffer_state
                && let Some(review) = self
                    .pane_states
                    .get_mut(review_pane_id)
                    .and_then(|pane| pane.proofreading.as_mut())
                && let Some(finding) = review.findings.get_mut(review.selected)
                && finding.scene_id == action.scene_id
                && finding.content_unit_id == action.content_unit_id
                && finding.source_hash == action.source_hash
                && finding.byte_range == action.byte_range
                && finding.expected_text == action.expected_text
                && finding.status == ProofreadingActionStatus::Pending
            {
                finding.byte_range = resolved_range.clone();
                finding.source_hash = saved_hash;
            }
        } else {
            if let Some(pane) = self.pane_states.get_mut(source_pane_id) {
                pane.proofreading_highlight = None;
            }
            self.message =
                "Grammar source changed · rerun Grammar Check to refresh this finding".into();
        }
        if self.pane_states.get(review_pane_id).is_some() && !self.focus_manual_pane(review_pane_id)
        {
            self.message = "Grammar source followed, but review focus could not be restored".into();
            return Ok(false);
        }
        Ok(resolved_range.is_some())
    }

    /// Keep the selected Grammar result truthful when its source document is
    /// undone or redone while the reviewer has keyboard focus.
    pub(super) fn refresh_proofreading_after_history(&mut self, buffer_id: &str) {
        let Some((review_pane_id, mut action)) = self.focused_registered_pane().and_then(|pane| {
            let review = pane.proofreading.as_ref()?;
            let action = review.findings.get(review.selected)?.clone();
            (action.source_key().as_deref() == Some(buffer_id)).then_some((pane.id(), action))
        }) else {
            return;
        };
        if action.status == ProofreadingActionStatus::Ignored {
            return;
        }
        let Some(text) = self
            .editor
            .get_buffer(buffer_id)
            .map(|buffer| buffer.lines().join("\n"))
        else {
            return;
        };
        let expected_range = Self::resolve_proofreading_range(
            &text,
            action.byte_range.clone(),
            &action.expected_text,
            &action.context_before,
            &action.context_after,
        );
        let accepted_range = action.accepted_text.as_ref().and_then(|replacement| {
            Self::resolve_proofreading_range(
                &text,
                action.byte_range.start..action.byte_range.start + replacement.len(),
                replacement,
                &action.context_before,
                &action.context_after,
            )
        });
        let (status, range, visible_text) = if let Some(range) = expected_range {
            (
                ProofreadingActionStatus::Pending,
                range,
                action.expected_text.clone(),
            )
        } else if let (Some(range), Some(replacement)) =
            (accepted_range, action.accepted_text.as_ref())
        {
            (
                ProofreadingActionStatus::Accepted,
                range,
                replacement.clone(),
            )
        } else {
            return;
        };
        action.status = status;
        if let Some(review) = self
            .pane_states
            .get_mut(review_pane_id)
            .and_then(|pane| pane.proofreading.as_mut())
            && let Some(finding) = review.findings.get_mut(review.selected)
        {
            finding.status = status;
            finding.byte_range = range.clone();
        }
        self.refresh_proofreading_pane();
        if let Err(error) =
            self.follow_proofreading_source(review_pane_id, &action, range, &visible_text)
        {
            self.message = format!("Could not refresh Grammar source after Undo/Redo: {error}");
        }
    }
    pub(super) fn start_spelling_review(
        &mut self,
        scope: UnicodeInspectionScope,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let executable = std::env::var_os("WIDE_ASPELL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "aspell".into());
        self.start_spelling_review_with_engine(scope, &executable)
    }

    pub(super) fn start_spelling_review_with_engine(
        &mut self,
        scope: UnicodeInspectionScope,
        executable: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let previous_focus = self.focused_pane_id();
        let origin_workspace = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .map_or(self.workspace, |review| review.origin_workspace);
        let origin_pane_id = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .map_or(previous_focus, |review| review.origin_pane_id);
        if previous_focus != origin_pane_id {
            let Some(pane) = self.pane_states.get(origin_pane_id) else {
                self.message = "The originating manuscript pane is no longer available".into();
                return Ok(());
            };
            self.focus_manual_pane(pane.id());
        }
        let scope_label = unicode_scope_label_for_state(self, scope);
        let result = (|| {
            let documents = self.unicode_inspection_documents(scope)?;
            let mut reviews = Vec::new();
            for mut document in documents {
                let buffer_id = document
                    .scene_id
                    .map(|id| format!("scene:{id}"))
                    .or_else(|| {
                        document
                            .content_unit_id
                            .map(|id| format!("content-unit:{id}"))
                    })
                    .ok_or("Spelling document has no manuscript identity")?;
                if let Some(buffer) = self.editor.get_buffer(&buffer_id) {
                    document.source_text = buffer.join("\n");
                }
                let allowed =
                    load_project_spelling_dictionary(self.app.project_root(), &document.language)?;
                let finding = spellcheck_text_with_engine(
                    &document.source_text,
                    &document.title,
                    &document.language,
                    &allowed,
                    executable.to_string_lossy().as_ref(),
                    story_document::SpellcheckEngine::Aspell,
                )?;
                let occurrences = finding
                    .map(|finding| spelling_occurrences(&document.source_text, &finding.candidates))
                    .unwrap_or_default();
                reviews.push(SpellingDocumentReview {
                    document,
                    occurrences,
                });
            }
            Ok::<_, Box<dyn std::error::Error>>(reviews)
        })();
        if previous_focus != origin_pane_id
            && let Some(pane) = self.pane_states.get(previous_focus)
        {
            self.focus_manual_pane(pane.id());
        }
        let documents = result?;
        let Some(first) = documents.first() else {
            self.message = "No manuscript documents in the selected spelling scope".into();
            return Ok(());
        };
        let document = first.document.clone();
        let occurrences = first.occurrences.clone();
        self.menu_state.close();
        if let Some(origin) = self.pane_states.get_mut(origin_pane_id) {
            // Spell Check owns the transient source highlight for the life of
            // this review. Clear any previous review marker before assigning
            // the first spelling occurrence so closing the activity can
            // reliably remove only the current transient state.
            origin.proofreading_highlight = None;
        }
        self.open_temporary_activity_buffer(
            "review-language-tools",
            "spellcheck:current".into(),
            None,
            "Spell Check".into(),
            spelling_review_pane_text(&document.title, &document.language, &occurrences),
        );
        if !self.focused_registered_pane().is_some_and(|pane| {
            pane.source_key == "spellcheck:current"
                && matches!(
                    &pane.ownership,
                    PaneOwnership::ApplicationTemporary { activity_id, .. }
                        if activity_id == "review-language-tools"
                )
        }) {
            return Err(format!("Could not open Spell Check: {}", self.message).into());
        }
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.spelling = Some(SpellCheckReview {
                document_title: document.title,
                origin_pane_id,
                highlighted_pane_id: None,
                origin_workspace,
                scene_id: document.scene_id,
                content_unit_id: document.content_unit_id,
                language: document.language,
                spellchecker_executable: executable.to_path_buf(),
                source_text: document.source_text,
                occurrences,
                selected: 0,
                selected_action: 0,
                jumped_to_source: false,
                suggestions: Vec::new(),
                selected_suggestion: 0,
                choosing_suggestion: false,
                choosing_scope: false,
                documents,
                selected_document: 0,
            });
        }
        self.refresh_selected_spelling_suggestions();
        self.set_spelling_review_notice(&format!("{scope_label} · N/P documents"));
        self.message =
            "Spell Check · Tab actions · Enter selected action · ↑/↓ errors · Esc closes".into();
        // Keep the review pane as the input target while the originating
        // manuscript pane immediately follows the first selected finding.
        self.jump_to_selected_spelling_occurrence()?;
        Ok(())
    }

    pub(super) fn select_spelling_document(&mut self, forward: bool) {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return;
        };
        let Some(review) = pane.spelling.as_mut() else {
            return;
        };
        if review.documents.is_empty() {
            return;
        }
        let current = &mut review.documents[review.selected_document];
        current.document.source_text = review.source_text.clone();
        current.occurrences = review.occurrences.clone();
        review.selected_document = if forward {
            (review.selected_document + 1) % review.documents.len()
        } else {
            (review.selected_document + review.documents.len() - 1) % review.documents.len()
        };
        let next = &review.documents[review.selected_document];
        review.document_title = next.document.title.clone();
        review.language = next.document.language.clone();
        review.source_text = next.document.source_text.clone();
        review.scene_id = next.document.scene_id;
        review.content_unit_id = next.document.content_unit_id;
        review.occurrences = next.occurrences.clone();
        review.selected = 0;
        review.selected_action = 0;
        review.jumped_to_source = false;
        review.choosing_suggestion = false;
        review.choosing_scope = false;
        review.suggestions.clear();
        review.selected_suggestion = 0;
        let notice = format!(
            "Document {}/{} · N/P next/previous document · B Change Scope · manuscript unchanged",
            review.selected_document + 1,
            review.documents.len()
        );
        self.refresh_selected_spelling_suggestions();
        self.set_spelling_review_notice(&notice);
        self.message = notice;
    }

    pub(super) fn select_spelling_occurrence(&mut self, forward: bool) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = &mut pane.spelling else {
            return false;
        };
        if review.occurrences.is_empty() {
            return true;
        }
        review.jumped_to_source = false;
        review.choosing_suggestion = false;
        review.suggestions.clear();
        review.selected_suggestion = 0;
        review.selected = if forward {
            (review.selected + 1) % review.occurrences.len()
        } else {
            (review.selected + review.occurrences.len() - 1) % review.occurrences.len()
        };
        pane.content = spelling_review_detail_text(review, None);
        pane.scroll = 0;
        self.refresh_selected_spelling_suggestions();
        true
    }

    pub(super) fn refresh_selected_spelling_suggestions(&mut self) {
        let Some((word, language, executable)) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .and_then(|review| {
                review.occurrences.get(review.selected).map(|occurrence| {
                    (
                        occurrence.word.clone(),
                        review.language.clone(),
                        review.spellchecker_executable.clone(),
                    )
                })
            })
        else {
            if let Some(pane) = self.focused_registered_pane_mut()
                && let Some(review) = pane.spelling.as_mut()
            {
                review.suggestions.clear();
                review.selected_suggestion = 0;
                pane.content = spelling_review_detail_text(review, None);
            }
            return;
        };
        let suggestions =
            match spelling_suggestions(&word, &language, executable.to_string_lossy().as_ref()) {
                Ok(suggestions) => suggestions,
                Err(error) => {
                    self.message = format!("Spell-check suggestions unavailable: {error}");
                    Vec::new()
                }
            };
        if let Some(pane) = self.focused_registered_pane_mut()
            && let Some(review) = pane.spelling.as_mut()
        {
            review.suggestions = suggestions;
            review.selected_suggestion = 0;
            pane.content = spelling_review_detail_text(review, None);
        }
    }
    pub(super) fn ignore_selected_spelling_occurrence(&mut self) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = &mut pane.spelling else {
            return false;
        };
        if review.occurrences.is_empty() {
            return false;
        }
        review.occurrences.remove(review.selected);
        review.selected = review
            .selected
            .min(review.occurrences.len().saturating_sub(1));
        review.suggestions.clear();
        review.selected_suggestion = 0;
        review.choosing_suggestion = false;
        review.jumped_to_source = false;
        pane.content = spelling_review_detail_text(review, None);
        pane.scroll = 0;
        self.refresh_selected_spelling_suggestions();
        true
    }
    pub(super) fn ignore_all_selected_spelling_occurrences(&mut self) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = &mut pane.spelling else {
            return false;
        };
        let Some(word) = review
            .occurrences
            .get(review.selected)
            .map(|item| item.word.to_lowercase())
        else {
            return false;
        };
        review
            .occurrences
            .retain(|item| item.word.to_lowercase() != word);
        for document in &mut review.documents {
            document
                .occurrences
                .retain(|item| item.word.to_lowercase() != word);
        }
        review.selected = review
            .selected
            .min(review.occurrences.len().saturating_sub(1));
        review.suggestions.clear();
        review.selected_suggestion = 0;
        review.choosing_suggestion = false;
        review.jumped_to_source = false;
        pane.content = spelling_review_detail_text(review, None);
        pane.scroll = 0;
        self.refresh_selected_spelling_suggestions();
        true
    }
    pub(super) fn add_selected_spelling_word_to_project_dictionary(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(review) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
        else {
            return Ok(false);
        };
        let Some(word) = review
            .occurrences
            .get(review.selected)
            .map(|occurrence| occurrence.word.clone())
        else {
            return Ok(false);
        };
        let language = review.language.clone();
        let added =
            add_word_to_project_spelling_dictionary(self.app.project_root(), &language, &word)?;
        {
            let Some(pane) = self.focused_registered_pane_mut() else {
                return Ok(false);
            };
            let Some(review) = &mut pane.spelling else {
                return Ok(false);
            };
            review
                .occurrences
                .retain(|occurrence| occurrence.word.to_lowercase() != word.to_lowercase());
            for document in &mut review.documents {
                if document.document.language == language {
                    document
                        .occurrences
                        .retain(|occurrence| occurrence.word.to_lowercase() != word.to_lowercase());
                }
            }
            review.selected = review
                .selected
                .min(review.occurrences.len().saturating_sub(1));
            review.suggestions.clear();
            review.selected_suggestion = 0;
            review.choosing_suggestion = false;
            review.jumped_to_source = false;
        }
        self.refresh_selected_spelling_suggestions();
        if added {
            self.set_spelling_review_notice(&format!(
                "Added ‘{word}’ to this project's dictionary · manuscript unchanged"
            ));
        }
        Ok(added)
    }
    pub(super) fn set_spelling_review_notice(&mut self, notice: &str) {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return;
        };
        let Some(review) = &pane.spelling else {
            return;
        };
        pane.content = spelling_review_detail_text(review, Some(notice));
        pane.scroll = 0;
    }
    pub(super) fn focus_spelling_source_pane(
        &mut self,
        origin_pane_id: u64,
        buffer_id: &str,
    ) -> bool {
        let target = self
            .pane_states
            .get(origin_pane_id)
            .filter(|pane| pane.source_key == buffer_id && pane.workspace == Workspace::Editor)
            .map(|pane| pane.id());
        if let Some(target) = target {
            self.focus_manual_pane(target)
        } else if self.focus_document_buffer_pane(buffer_id) {
            true
        } else if let Some(pane) = self.pane_states.get(origin_pane_id) {
            let target = pane.id();
            if !self.focus_manual_pane(target) {
                return false;
            }
            let result = if let Some(scene) = buffer_id.strip_prefix("scene:") {
                scene
                    .parse::<uuid::Uuid>()
                    .map_err(Into::into)
                    .and_then(|id| self.open_scene(SceneId(id)))
            } else if let Some(unit) = buffer_id.strip_prefix("content-unit:") {
                unit.parse::<uuid::Uuid>()
                    .map_err(Into::into)
                    .and_then(|id| self.open_content_unit(story_core::ContentUnitId(id)))
            } else {
                return false;
            };
            if let Err(error) = result {
                self.message = format!("Could not open spelling source: {error}");
                false
            } else {
                true
            }
        } else {
            false
        }
    }
    pub(super) fn spelling_source_text(
        &self,
        scene: Option<SceneId>,
        unit: Option<story_core::ContentUnitId>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let buffer_id = scene
            .map(|id| format!("scene:{id}"))
            .or_else(|| unit.map(|id| format!("content-unit:{id}")))
            .ok_or("Spelling source has no manuscript identity")?;
        if let Some(buffer) = self.editor.get_buffer(&buffer_id) {
            return Ok(buffer.join("\n"));
        }
        if let Some(scene) = scene {
            Ok(self.app.load_scene_text(scene)?.0.replace("\r\n", "\n"))
        } else {
            Ok(self
                .app
                .load_content_unit_text(unit.ok_or("Spelling document is unavailable")?)?
                .0
                .replace("\r\n", "\n"))
        }
    }
    pub(super) fn jump_to_selected_spelling_occurrence(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let review_pane_id = self.focused_pane_id();
        let Some(pane) = self.focused_registered_pane() else {
            return Ok(());
        };
        let Some(review) = &pane.spelling else {
            return Ok(());
        };
        let Some(occurrence) = review.occurrences.get(review.selected).cloned() else {
            self.message = "No spelling occurrence is selected".into();
            return Ok(());
        };
        let source_text = review.source_text.clone();
        let origin_pane_id = review.origin_pane_id;
        let scene_id = review.scene_id;
        let content_unit_id = review.content_unit_id;
        let buffer_id = scene_id
            .map(|scene| format!("scene:{scene}"))
            .or_else(|| content_unit_id.map(|unit| format!("content-unit:{unit}")))
            .ok_or("Spelling result has no manuscript document identity")?;
        let text = self.spelling_source_text(scene_id, content_unit_id)?;
        if text != source_text {
            let notice = "Spelling result is stale · run Spell Check again for the current text";
            self.set_spelling_review_notice(notice);
            self.message = notice.into();
            return Ok(());
        }
        let Some(start) = editor_position_from_byte(&text, occurrence.byte_range.start) else {
            self.message = "Spelling result no longer points to a valid text position".into();
            return Ok(());
        };
        let Some(_end) = editor_position_from_byte(&text, occurrence.byte_range.end) else {
            self.message = "Spelling result no longer points to a valid text boundary".into();
            return Ok(());
        };
        if !self.focus_spelling_source_pane(origin_pane_id, &buffer_id) {
            self.message =
                "Spelling source pane is no longer available · open the document and check again"
                    .into();
            return Ok(());
        }
        self.switch(Workspace::Editor);
        let source_pane_id = self.focused_pane_id();
        if let (Some(buffer_revision), Some(source_pane)) = (
            self.editor
                .get_buffer(&buffer_id)
                .map(|buffer| buffer.revision),
            self.pane_states.get_mut(source_pane_id),
        ) {
            source_pane.proofreading_highlight = Some(ProofreadingHighlight {
                start_byte: occurrence.byte_range.start,
                end_byte: occurrence.byte_range.end,
                buffer_revision,
            });
            // Following a diagnostic changes this pane's viewport and
            // transient highlight, not the author's edit cursor or selection.
            source_pane.scroll = start
                .0
                .saturating_sub(source_pane.editor_viewport_height.saturating_div(2));
        }
        if let Some(review) = self
            .pane_states
            .get_mut(review_pane_id)
            .and_then(|pane| pane.spelling.as_mut())
        {
            review.jumped_to_source = true;
            review.highlighted_pane_id = Some(source_pane_id);
        }
        self.message = format!(
            "Highlighted spelling occurrence '{}' at line {}, column {} · manuscript unchanged",
            occurrence.word, occurrence.line, occurrence.column
        );
        if self.pane_states.get(review_pane_id).is_some() {
            self.focus_manual_pane(review_pane_id);
        }
        Ok(())
    }
    pub(super) fn correct_selected_spelling_occurrence(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some((review_suggestions, language, executable)) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .map(|review| {
                (
                    review.suggestions.clone(),
                    review.language.clone(),
                    review.spellchecker_executable.clone(),
                )
            })
        else {
            return Ok(());
        };
        let Some(occurrence) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .and_then(|review| review.occurrences.get(review.selected).cloned())
        else {
            self.message = "No spelling occurrence is selected".into();
            return Ok(());
        };
        let suggestions = if review_suggestions.is_empty() {
            spelling_suggestions(
                &occurrence.word,
                &language,
                executable.to_string_lossy().as_ref(),
            )?
        } else {
            review_suggestions
        };
        let Some(replacement) = suggestions.first() else {
            let notice = format!("No spelling suggestions for '{}'", occurrence.word);
            self.set_spelling_review_notice(&notice);
            self.message = notice;
            return Ok(());
        };
        self.apply_selected_spelling_replacement(replacement)
    }

    pub(super) fn open_spelling_suggestions(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some((word, language, cached_suggestions, executable)) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .and_then(|review| {
                review.occurrences.get(review.selected).map(|occurrence| {
                    (
                        occurrence.word.clone(),
                        review.language.clone(),
                        review.suggestions.clone(),
                        review.spellchecker_executable.clone(),
                    )
                })
            })
        else {
            self.message = "No spelling occurrence is selected".into();
            return Ok(());
        };
        let suggestions = if cached_suggestions.is_empty() {
            spelling_suggestions(&word, &language, executable.to_string_lossy().as_ref())?
        } else {
            cached_suggestions
        };
        if suggestions.is_empty() {
            let notice = format!("No spelling suggestions for ‘{word}’");
            self.set_spelling_review_notice(&notice);
            self.message = notice;
            return Ok(());
        }
        if let Some(review) = self
            .focused_registered_pane_mut()
            .and_then(|pane| pane.spelling.as_mut())
        {
            review.suggestions = suggestions;
            review.selected_suggestion = 0;
            review.choosing_suggestion = true;
        }
        if let Some(pane) = self.focused_registered_pane_mut()
            && let Some(review) = pane.spelling.as_ref()
        {
            pane.content = spelling_review_detail_text(review, None);
        }
        Ok(())
    }

    pub(super) fn apply_selected_spelling_replacement(
        &mut self,
        replacement: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let review_pane_id = self.focused_pane_id();
        let Some(review) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
        else {
            return Ok(());
        };
        let Some(occurrence) = review.occurrences.get(review.selected).cloned() else {
            self.message = "No spelling occurrence is selected".into();
            return Ok(());
        };
        if replacement.trim().is_empty() {
            self.message = "Correction cancelled · replacement cannot be empty".into();
            return Ok(());
        }
        let source_text = review.source_text.clone();
        let origin_pane_id = review.origin_pane_id;
        let scene_id = review.scene_id;
        let content_unit_id = review.content_unit_id;
        let buffer_id = scene_id
            .map(|scene| format!("scene:{scene}"))
            .or_else(|| content_unit_id.map(|unit| format!("content-unit:{unit}")))
            .ok_or("Spelling result has no manuscript document identity")?;
        let current = self.spelling_source_text(scene_id, content_unit_id)?;
        if current != source_text
            || current.get(occurrence.byte_range.clone()) != Some(occurrence.word.as_str())
        {
            let notice = "Spelling result is stale · run Spell Check again";
            self.set_spelling_review_notice(notice);
            self.message = notice.into();
            return Ok(());
        }
        if !self.focus_spelling_source_pane(origin_pane_id, &buffer_id) {
            self.message =
                "Spelling source pane is no longer available · open the document and check again"
                    .into();
            return Ok(());
        }
        let mut corrected = current.clone();
        corrected.replace_range(occurrence.byte_range.clone(), replacement);
        self.push_undo();
        let lines = corrected.split('\n').map(str::to_owned).collect::<Vec<_>>();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("Spelling source buffer is not loaded")?;
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor =
            editor_position_from_byte(&corrected, occurrence.byte_range.start + replacement.len())
                .unwrap_or(self.cursor);
        self.editor_selection = None;
        self.update_narrowed_passage_with_text(&current, &corrected);
        if let Some(pane) = self.pane_states.get_mut(review_pane_id)
            && let Some(review) = pane.spelling.as_mut()
        {
            review.occurrences.remove(review.selected);
            for item in &mut review.occurrences {
                if item.byte_range.start >= occurrence.byte_range.end {
                    item.byte_range.start =
                        item.byte_range.start - occurrence.word.len() + replacement.len();
                    item.byte_range.end =
                        item.byte_range.end - occurrence.word.len() + replacement.len();
                }
                let (line, column) = editor_position_from_byte(&corrected, item.byte_range.start)
                    .expect("remaining spelling occurrence must retain a valid boundary");
                item.line = line + 1;
                item.column = column + 1;
            }
            review.source_text = corrected;
            review.selected = review
                .selected
                .min(review.occurrences.len().saturating_sub(1));
            review.jumped_to_source = false;
            review.suggestions.clear();
            review.selected_suggestion = 0;
            review.choosing_suggestion = false;
            pane.content = spelling_review_detail_text(review, None);
            pane.scroll = 0;
        }
        if let Some(pane) = self.pane_states.get(review_pane_id) {
            self.focus_manual_pane(pane.id());
        }
        self.refresh_selected_spelling_suggestions();
        let notice = format!(
            "Changed '{}' to '{}' · Undo available · save to keep the correction",
            occurrence.word, replacement
        );
        self.set_spelling_review_notice(&notice);
        self.message = notice;
        Ok(())
    }
    pub(super) fn replace_thesaurus_selection(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(review) = self
            .focused_registered_pane()
            .and_then(|pane| pane.thesaurus.as_ref())
        else {
            return Ok(());
        };
        let (buffer_id, source, range, word, replacement) = (
            review.buffer_id.clone(),
            review.source_text.clone(),
            review.selected_range.clone(),
            review.selected_word.clone(),
            review.replacement.clone(),
        );
        let Some(range) = range else {
            self.message = "Select a manuscript word before replacement".into();
            return Ok(());
        };
        let Some(replacement) = replacement else {
            self.message = "No thesaurus suggestion is available for replacement".into();
            return Ok(());
        };
        if !self.focus_document_buffer_pane(&buffer_id) {
            self.message = "The source document pane is no longer available".into();
            return Ok(());
        }
        let current = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("thesaurus source buffer is not loaded")?
            .lines()
            .join("\n");
        if current != source || current.get(range.clone()) != Some(word.as_str()) {
            self.message = "Manuscript selection changed · run Thesaurus again".into();
            return Ok(());
        }
        let mut updated = current.clone();
        updated.replace_range(range.clone(), &replacement);
        self.push_undo();
        let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("thesaurus source buffer is not loaded")?;
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(&updated, range.start + replacement.len())
            .unwrap_or(self.cursor);
        self.editor_selection = None;
        self.update_narrowed_passage_with_text(&current, &updated);
        self.message = format!("Replaced selected text with ‘{replacement}’ · Undo available");
        Ok(())
    }

    pub(super) fn cycle_thesaurus_synonym(&mut self, forward: bool) {
        let Some(review) = self
            .focused_registered_pane_mut()
            .and_then(|pane| pane.thesaurus.as_mut())
        else {
            return;
        };
        if review.synonyms.is_empty() {
            self.message = "No thesaurus alternatives are available".into();
            return;
        }
        review.selected_synonym = if forward {
            (review.selected_synonym + 1) % review.synonyms.len()
        } else {
            (review.selected_synonym + review.synonyms.len() - 1) % review.synonyms.len()
        };
        review.replacement = review.synonyms.get(review.selected_synonym).cloned();
        self.message = format!(
            "Thesaurus replacement {}/{}: {} · R replaces selected text",
            review.selected_synonym + 1,
            review.synonyms.len(),
            review.replacement.as_deref().unwrap_or_default()
        );
    }
    pub(super) fn refresh_proofreading_pane(&mut self) {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return;
        };
        let Some(review) = &pane.proofreading else {
            return;
        };
        pane.content = proofreading_review_text(review);
        pane.scroll = review
            .selected
            .min(pane.content.lines().count().saturating_sub(1));
    }
    pub(super) fn accept_selected_proofreading_finding(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pane) = self.focused_registered_pane() else {
            return Ok(());
        };
        let review_pane_id = pane.id();
        let Some(review) = &pane.proofreading else {
            return Ok(());
        };
        let Some(action) = review.findings.get(review.selected).cloned() else {
            self.message = "No proofreading suggestion is selected".into();
            return Ok(());
        };
        let Some(replacement) = action.suggestion.clone() else {
            self.message = "This finding has no automatic replacement suggestion".into();
            return Ok(());
        };
        let Some(buffer_id) = action.source_key() else {
            self.message = "Grammar finding has no unique manuscript source identity".into();
            return Ok(());
        };
        if !self.follow_proofreading_source(
            review_pane_id,
            &action,
            action.byte_range.clone(),
            &action.expected_text,
        )? {
            return Ok(());
        }
        // Following may safely re-anchor this pending finding after a saved
        // edit elsewhere in the same document. Use the refreshed action.
        let action = self
            .pane_states
            .get(review_pane_id)
            .and_then(|pane| pane.proofreading.as_ref())
            .and_then(|review| review.findings.get(review.selected))
            .cloned()
            .unwrap_or(action);
        if self
            .editor
            .get_buffer(&buffer_id)
            .is_some_and(|buffer| buffer.dirty)
        {
            self.message =
                "Save or discard the current edit before applying a proofreading suggestion".into();
            return Ok(());
        }
        if !self
            .editor
            .get_buffer(&buffer_id)
            .is_some_and(|buffer| buffer.saved_hash == action.source_hash)
        {
            self.message =
                "Suggestion is stale · run Grammar Check again for the current text".into();
            return Ok(());
        }
        self.push_undo_for_buffer(&buffer_id);
        let result = match (action.scene_id, action.content_unit_id) {
            (Some(scene), None) => self.app.apply_scene_text_suggestion(
                scene,
                &action.source_hash,
                action.byte_range.clone(),
                &action.expected_text,
                &replacement,
            ),
            (None, Some(unit)) => self.app.apply_content_unit_text_suggestion(
                unit,
                &action.source_hash,
                action.byte_range.clone(),
                &action.expected_text,
                &replacement,
            ),
            _ => Err(story_app::AppError::Domain(
                "Grammar finding has no unique manuscript source identity".into(),
            )),
        };
        let hash = match result {
            Ok(hash) => hash,
            Err(error) => {
                if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                    buffer.undo_stack.pop();
                }
                self.message = format!("Suggestion was not applied: {error}");
                return Ok(());
            }
        };
        let text = match (action.scene_id, action.content_unit_id) {
            (Some(scene), None) => self.app.load_scene_text(scene)?.0,
            (None, Some(unit)) => self.app.load_content_unit_text(unit)?.0,
            _ => return Err("Grammar finding has no unique manuscript source identity".into()),
        };
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("proofreading scene buffer is not loaded")?;
        buffer.replace_lines(manuscript_editor_lines(&text));
        if buffer.is_empty() {
            buffer.push(String::new());
        }
        buffer.saved_hash = hash;
        buffer.dirty = false;
        if let Some(pane) = self.pane_states.get_mut(review_pane_id)
            && let Some(review) = &mut pane.proofreading
            && let Some(finding) = review.findings.get_mut(review.selected)
        {
            finding.status = ProofreadingActionStatus::Accepted;
            finding.accepted_text = Some(replacement.clone());
        }
        self.refresh_proofreading_pane();
        let replacement_range =
            action.byte_range.start..action.byte_range.start + replacement.len();
        self.follow_proofreading_source(review_pane_id, &action, replacement_range, &replacement)?;
        self.message = "Suggestion applied · review stays focused · Ctrl+Z undoes it".into();
        Ok(())
    }
    pub(super) fn ignore_selected_proofreading_finding(&mut self) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = &mut pane.proofreading else {
            return false;
        };
        if let Some(finding) = review.findings.get_mut(review.selected) {
            finding.status = ProofreadingActionStatus::Ignored;
        }
        let selected = review.selected;
        pane.content = proofreading_review_text(review);
        pane.scroll = selected.min(pane.content.lines().count().saturating_sub(1));
        true
    }
}

pub(super) fn draw_spelling_suggestions_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(review) = s
        .focused_registered_pane()
        .and_then(|pane| pane.spelling.as_ref())
        .filter(|review| review.choosing_suggestion)
    else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(64);
    let height = (review.suggestions.len() as u16 + 4).min(area.height.saturating_sub(2));
    if width < 30 || height < 5 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(if review.choosing_scope {
            " Spelling Scope "
        } else {
            " Spelling Suggestions "
        })
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(inner);
    let items = review
        .suggestions
        .iter()
        .map(|suggestion| ListItem::new(suggestion.as_str()))
        .collect::<Vec<_>>();
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        rows[0],
        &mut ListState::default()
            .with_selected((!review.suggestions.is_empty()).then_some(review.selected_suggestion)),
    );
    f.render_widget(
        Paragraph::new("↑/↓ choose · Enter apply · Esc cancel"),
        rows[1],
    );
}

#[cfg(test)]
pub(super) fn spellcheck_terminal_project(
    app: &WriterApp,
    language: &str,
    dictionary: Option<&str>,
    executable: &str,
) -> Result<Vec<TerminalSpellingFinding>, Box<dyn std::error::Error>> {
    spellcheck_terminal_project_with_engine(
        app,
        language,
        dictionary,
        executable,
        story_document::SpellcheckEngine::Aspell,
    )
}

pub(super) fn spellcheck_terminal_project_with_engine(
    app: &WriterApp,
    language: &str,
    dictionary: Option<&str>,
    executable: &str,
    engine: story_document::SpellcheckEngine,
) -> Result<Vec<TerminalSpellingFinding>, Box<dyn std::error::Error>> {
    if language.trim().is_empty() {
        return Err("spellcheck language tag cannot be empty".into());
    }
    let root = app.project_root().canonicalize()?;
    let allowed = if let Some(relative) = dictionary {
        let path = root.join(relative).canonicalize()?;
        if !path.starts_with(&root) || !path.is_file() {
            return Err("personal dictionary must be a regular project-local file".into());
        }
        story_document::parse_personal_dictionary(&fs::read_to_string(path)?)?
    } else {
        std::collections::BTreeSet::new()
    };
    let input = app.processing_input()?;
    let allowed = &allowed;
    let prose = input
        .scenes
        .into_iter()
        .map(|scene| ("scene".to_owned(), scene.title, scene.text))
        .chain(
            input
                .content_units
                .into_iter()
                .map(|unit| ("content-unit".to_owned(), unit.title, unit.text)),
        );
    let mut findings = Vec::new();
    for (kind, title, text) in prose {
        if let Some(finding) =
            spellcheck_text_with_engine(&text, &title, language, allowed, executable, engine)?
        {
            let mut finding = finding;
            finding.entity_kind = kind;
            findings.push(finding);
        }
    }
    Ok(findings)
}

pub(super) fn spelling_occurrences(
    text: &str,
    candidates: &BTreeMap<String, u32>,
) -> Vec<SpellCheckOccurrence> {
    let mut occurrences = text
        .split_word_bound_indices()
        .filter_map(|(start, word)| {
            let has_letter_or_digit = word.chars().any(char::is_alphanumeric);
            let normalized = word.to_lowercase();
            if !has_letter_or_digit || !candidates.contains_key(&normalized) {
                return None;
            }
            let line = text[..start].bytes().filter(|byte| *byte == b'\n').count();
            let line_start = text[..start].rfind('\n').map_or(0, |index| index + 1);
            let column = text[line_start..start].graphemes(true).count();
            Some(SpellCheckOccurrence {
                word: word.to_owned(),
                byte_range: start..start + word.len(),
                line: line + 1,
                column: column + 1,
            })
        })
        .collect::<Vec<_>>();
    occurrences.sort_by_key(|occurrence| occurrence.byte_range.start);
    occurrences
}

pub(super) const SPELLING_REVIEW_ACTIVE_ERROR_LINE: usize = 4;

pub(super) fn spelling_review_pane_text(
    document_title: &str,
    language: &str,
    occurrences: &[SpellCheckOccurrence],
) -> String {
    let mut review = format!(
        "Spell Check · {document_title}\nLanguage: {language} · {} error(s) remaining",
        occurrences.len()
    );
    if let Some(occurrence) = occurrences.first() {
        review.push_str(&format!(
            "\n\nNot in dictionary: {} · line {}, column {}",
            occurrence.word, occurrence.line, occurrence.column
        ));
    } else {
        review.push_str("\n\nNo spelling errors remaining");
    }
    review
}

pub(super) fn spelling_review_detail_text(
    review: &SpellCheckReview,
    notice: Option<&str>,
) -> String {
    let remaining = review.occurrences.len();
    let progress = if review.occurrences.get(review.selected).is_some() {
        format!(
            "Error {}/{} · {remaining} remaining",
            review.selected + 1,
            remaining
        )
    } else {
        "No spelling errors remaining".into()
    };
    let status = notice
        .unwrap_or("Ready")
        .chars()
        .take(80)
        .collect::<String>();
    let suggestions = review
        .suggestions
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            if index == review.selected_suggestion {
                format!("  › {candidate}")
            } else {
                format!("    {candidate}")
            }
        })
        .collect::<Vec<_>>();
    let suggestions = if suggestions.is_empty() {
        "  No spelling suggestions available".to_owned()
    } else {
        format!("Suggested corrections\n{}", suggestions.join("\n"))
    };
    let action_label = |index: usize| {
        let label = SPELLING_REVIEW_ACTIONS[index];
        if index == review.selected_action {
            format!("› {label}")
        } else {
            label.to_owned()
        }
    };
    let actions = format!(
        "Tab/Shift+Tab choose · Enter: {} · {} · {}\n{}\n{}\n{}",
        action_label(0),
        action_label(1),
        action_label(2),
        action_label(3),
        (4..6).map(action_label).collect::<Vec<_>>().join(" · "),
        (6..8).map(action_label).collect::<Vec<_>>().join(" · "),
    );
    let location_and_context = review
        .occurrences
        .get(review.selected)
        .map(|occurrence| {
            let context = review
                .source_text
                .lines()
                .nth(occurrence.line.saturating_sub(1))
                .unwrap_or("");
            format!(
                "Context: {context}\nLine {}, column {}",
                occurrence.line, occurrence.column
            )
        })
        .unwrap_or_else(|| "Context: —\nLocation: —".into());
    format!(
        "Spell Check · {}\n{} · {}\nScope: {} document(s)\n{status}\n{actions}\nNot in dictionary: {}\n{}\n{}\n↑↓ Next/Prev · Esc Close",
        review.document_title,
        review.language,
        progress,
        review.documents.len().max(1),
        review
            .occurrences
            .get(review.selected)
            .map_or("—", |item| item.word.as_str()),
        location_and_context,
        suggestions,
    )
}

pub(super) fn cycle_spelling_review_action(state: &mut AppState, forward: bool) {
    if let Some(pane) = state.focused_registered_pane_mut()
        && let Some(review) = pane.spelling.as_mut()
    {
        let count = SPELLING_REVIEW_ACTIONS.len();
        review.selected_action = if forward {
            (review.selected_action + 1) % count
        } else {
            (review.selected_action + count - 1) % count
        };
        pane.content = spelling_review_detail_text(review, None);
    }
}

pub(super) fn thesaurus_data_path(language: &str) -> Option<(PathBuf, Option<String>)> {
    let override_path = std::env::var_os("WIDE_THESAURUS_DATA").map(PathBuf::from);
    thesaurus_data_path_from(
        language,
        override_path.as_deref(),
        &[
            PathBuf::from("/usr/share/mythes"),
            PathBuf::from("/usr/local/share/mythes"),
        ],
    )
}

pub(super) fn thesaurus_data_path_from(
    language: &str,
    override_path: Option<&Path>,
    directories: &[PathBuf],
) -> Option<(PathBuf, Option<String>)> {
    if let Some(path) = override_path
        && path.is_file()
    {
        return Some((path.to_owned(), None));
    }
    let normalized = language.replace('-', "_");
    let mut candidates = vec![(normalized.clone(), None)];
    if normalized.eq_ignore_ascii_case("en_GB") {
        candidates.push((
            "en_AU".into(),
            Some(
                "No British English thesaurus dataset was found; using Australian English data."
                    .into(),
            ),
        ));
        candidates.push(("en_US".into(), Some("No British or Australian English thesaurus dataset was found; using US English data.".into())));
    }
    for (locale, note) in candidates {
        for directory in directories {
            for name in [
                format!("th_{locale}_v2.dat"),
                format!("th_{locale}.dat"),
                format!("thes_{locale}.dat"),
            ] {
                let path = directory.join(name);
                if path.is_file() {
                    return Some((path, note));
                }
            }
        }
    }
    None
}

impl AppState {
    pub(super) fn dispatch_grammar_settings_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if cmd == "grammar-rules" {
            self.open_grammar_rules_dialog()?;
            return Ok(true);
        }
        if cmd == "grammar-settings" || cmd.starts_with("grammar-settings ") {
            let mut config = self.app.proofreading_config()?;
            let mut parts = cmd.split_whitespace().skip(1);
            let Some(category) = parts.next() else {
                self.open_grammar_provider_dialog()?;
                return Ok(true);
            };
            let category = category.to_owned();
            let Some(action) = parts.next() else {
                return Err("usage: grammar-settings CATEGORY on|off|severity LEVEL | grammar-settings exclude add|remove TERM".into());
            };
            if category == "engine" {
                config.grammar.provider = match action {
                    "harper" => story_analysis::GrammarProviderKind::Harper,
                    "languagetool" => story_analysis::GrammarProviderKind::LanguageTool,
                    _ => return Err("use grammar-settings engine harper|languagetool".into()),
                };
                self.app.save_proofreading_config(&config)?;
                self.message = match config.grammar.provider {
                    story_analysis::GrammarProviderKind::Harper => {
                        "Grammar provider set to embedded Harper".into()
                    }
                    story_analysis::GrammarProviderKind::LanguageTool => format!(
                        "Grammar provider set to local LanguageTool at {} · manuscript text stays on this computer",
                        config.grammar.language_tool_endpoint
                    ),
                };
            } else if category == "endpoint" {
                let endpoint = action;
                story_analysis::LanguageToolGrammarProvider::new(endpoint)?;
                config.grammar.language_tool_endpoint = endpoint.to_owned();
                self.app.save_proofreading_config(&config)?;
                self.message = format!("Local LanguageTool endpoint saved: {endpoint}");
            } else if category == "rule" {
                let rule = action.to_owned();
                let enabled = match parts.next() {
                    Some("on") => true,
                    Some("off") => false,
                    _ => return Err("use grammar-settings rule RULE_ID on|off".into()),
                };
                if config.grammar.provider == story_analysis::GrammarProviderKind::Harper
                    && !story_analysis::harper_rule_names().contains(&rule)
                {
                    return Err(format!("unknown Harper rule: {rule}").into());
                }
                config.grammar.rule_overrides.insert(rule.clone(), enabled);
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Harper rule {rule} {}",
                    if enabled { "enabled" } else { "disabled" }
                );
            } else if category == "background" {
                config.grammar.background_enabled = match action {
                    "on" => true,
                    "off" => false,
                    _ => return Err("use grammar-settings background on|off".into()),
                };
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Background grammar checks {} · run after a scene is saved",
                    if config.grammar.background_enabled {
                        "on"
                    } else {
                        "off"
                    }
                );
            } else if category == "compile" {
                config.grammar.compile_enabled = match action {
                    "on" => true,
                    "off" => false,
                    _ => return Err("use grammar-settings compile on|off".into()),
                };
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Compile-time grammar checks {}",
                    if config.grammar.compile_enabled {
                        "on"
                    } else {
                        "off"
                    }
                );
            } else if category == "exclude" {
                let operation = action;
                let term = parts.collect::<Vec<_>>().join(" ");
                if term.trim().is_empty() {
                    return Err("excluded term cannot be empty".into());
                }
                match operation {
                    "add" => {
                        config.grammar.excluded_terms.insert(term.clone());
                    }
                    "remove" => {
                        config
                            .grammar
                            .excluded_terms
                            .retain(|existing| !existing.eq_ignore_ascii_case(&term));
                    }
                    _ => return Err("operation must be add or remove".into()),
                }
                self.app.save_proofreading_config(&config)?;
                self.message = format!("Proofreading exclusion {}: {term}", operation);
            } else {
                let setting = config
                    .grammar
                    .categories
                    .get_mut(&category)
                    .ok_or_else(|| format!("unknown grammar category: {category}"))?;
                match action {
                    "on" => setting.enabled = true,
                    "off" => setting.enabled = false,
                    "severity" => {
                        let level = parts.next().ok_or(
                            "provide severity: error, warning, information, suggestion, or off",
                        )?;
                        if !matches!(
                            level,
                            "error" | "warning" | "information" | "suggestion" | "off"
                        ) {
                            return Err("invalid severity".into());
                        }
                        setting.severity = level.to_owned();
                        if level == "off" {
                            setting.enabled = false;
                        }
                    }
                    _ => return Err("action must be on, off, or severity".into()),
                }
                let enabled = setting.enabled;
                let severity = setting.severity.clone();
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Grammar category {category}: {} ({}) · saved",
                    if enabled { "on" } else { "off" },
                    severity
                );
            }
            return Ok(true);
        }
        Ok(false)
    }
}
