use super::*;

impl AppState {
    pub(super) fn select_proofreading_finding(&mut self, forward: bool) -> bool {
        let (review_pane_id, selected_action) = {
            let Some(pane) = self.focused_registered_pane_mut() else {
                return false;
            };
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
            (pane.pane_id, review.findings.get(review.selected).cloned())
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
                    .panes
                    .iter()
                    .find(|pane| {
                        pane.source_key == source_key
                            && matches!(pane.ownership, PaneOwnership::Author)
                            && pane.workspace == Workspace::Editor
                    })
                    .map(|pane| pane.pane_id)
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
                    .panes
                    .iter()
                    .find(|pane| {
                        matches!(pane.ownership, PaneOwnership::Author)
                            && pane.workspace == Workspace::Editor
                            && pane_is_authoring_view(pane)
                    })
                    .map(|pane| pane.pane_id)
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
            (action.source_key().as_deref() == Some(buffer_id)).then_some((pane.pane_id, action))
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
            self.focus_manual_pane(pane.pane_id);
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
            self.focus_manual_pane(pane.pane_id);
        }
        let documents = result?;
        let Some(first) = documents.first() else {
            self.message = "No manuscript documents in the selected spelling scope".into();
            return Ok(());
        };
        let document = first.document.clone();
        let occurrences = first.occurrences.clone();
        self.menu = None;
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
}
