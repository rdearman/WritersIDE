use super::*;

impl AppState {
    pub(super) fn open_unicode_scope_picker(&mut self) {
        let current = self.workspace == Workspace::Editor
            && (self.focused_scene_id().is_some() || self.focused_content_unit_id().is_some());
        let branch = self.selected_unicode_branch().is_some();
        let mut choices = Vec::new();
        if current {
            choices.push(UnicodeInspectionScope::CurrentDocument);
        }
        if branch {
            choices.push(UnicodeInspectionScope::SelectedBranch);
        }
        choices.push(UnicodeInspectionScope::EntireManuscript);
        self.unicode_dialog_state
            .set_scope_picker(UnicodeScopePicker {
                selected: 0,
                choices,
            });
        self.menu_state.close();
        self.message = "Inspect Unicode · ↑/↓ scope · Enter scans · Esc cancels".into();
    }
    pub(super) fn selected_outline_branch(&self) -> Option<NodeId> {
        match self.workspace {
            Workspace::Outline => match outline_rows(self).get(self.selected)? {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => Some(*id),
                _ => None,
            },
            Workspace::Cards => self.selected_card_chapter.map(|(id, _)| id),
            _ => None,
        }
    }

    pub(super) fn selected_unicode_branch(
        &self,
    ) -> Option<(
        Option<story_core::NodeId>,
        Option<SceneId>,
        Option<story_core::ContentUnitId>,
    )> {
        match self.workspace {
            Workspace::Outline => match outline_rows(self).get(self.selected)? {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                    Some((Some(*id), None, None))
                }
                OutlineRow::Scene(scene) => Some((None, Some(*scene), None)),
                OutlineRow::ContentUnit(unit) => Some((None, None, Some(*unit))),
                OutlineRow::Book(_) => None,
            },
            Workspace::Cards => {
                if let Some((chapter, _)) = self.selected_card_chapter {
                    Some((Some(chapter), None, None))
                } else {
                    selected_scene_for_workspace(self).map(|scene| (None, Some(scene), None))
                }
            }
            Workspace::Editor => {
                if let Some(scene) = self.focused_scene_id() {
                    Some((None, Some(scene), None))
                } else {
                    self.focused_content_unit_id()
                        .map(|unit| (None, None, Some(unit)))
                }
            }
            _ => None,
        }
    }
    pub(super) fn finish_unicode_scope_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scope) = self
            .unicode_dialog_state
            .scope_picker()
            .and_then(|picker| picker.choices.get(picker.selected))
            .copied()
        else {
            self.message = "Choose a Unicode inspection scope".into();
            return Ok(());
        };
        self.unicode_dialog_state.clear_scope_picker();
        let documents = self.unicode_inspection_documents(scope)?;
        let findings = unicode_findings(&documents);
        let scope_label = unicode_scope_label_for_state(self, scope);
        let title = format!("Unicode Inspection · {scope_label}");
        let body = unicode_review_text(&documents, &findings, 0);
        self.open_temporary_activity_buffer(
            "review-language-tools",
            "unicode:scope".into(),
            None,
            title.clone(),
            body,
        );
        if self.pane_layout.is_none() {
            self.ensure_manual_pane_layout()?;
        }
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.unicode = Some(UnicodeReview {
                documents,
                findings,
                selected: 0,
                preview: None,
            });
        }
        self.focus_other_pane();
        let count = self
            .focused_registered_pane()
            .and_then(|pane| pane.unicode.as_ref())
            .map_or(0, |review| review.findings.len());
        self.message = format!(
            "Unicode inspection complete · {} · {count} finding(s) · manuscript unchanged",
            scope_label
        );
        Ok(())
    }
    pub(super) fn unicode_inspection_documents(
        &self,
        scope: UnicodeInspectionScope,
    ) -> Result<Vec<UnicodeReviewDocument>, Box<dyn std::error::Error>> {
        let project = self.app.get_project()?;
        if scope == UnicodeInspectionScope::CurrentDocument
            && let Some(sources) = self
                .focused_registered_pane()
                .and_then(|pane| pane.continuous_edit.as_ref())
                .map(|view| view.sources.clone())
        {
            let external_versions = self
                .app
                .external_manuscript_text_versions()?
                .into_iter()
                .map(|version| {
                    let key = (version.document_type.clone(), version.document_id.clone());
                    (key, version)
                })
                .collect::<BTreeMap<_, _>>();
            let mut documents = Vec::with_capacity(sources.len());
            for source in sources {
                let buffer_text = self
                    .editor
                    .get_buffer(&source.key)
                    .map(|buffer| buffer.lines().join("\n"));
                if let Some(identity) = source.key.strip_prefix("scene:") {
                    let id = SceneId(identity.parse()?);
                    let scene = self.app.get_scene(id)?;
                    let external = external_versions.get(&("scene".to_owned(), id.to_string()));
                    let source_text = if let Some(external) = external {
                        external.text.clone()
                    } else if let Some(buffer) = buffer_text {
                        buffer
                    } else {
                        self.app.load_scene_text(id)?.0.replace("\r\n", "\n")
                    };
                    documents.push(UnicodeReviewDocument {
                        title: source.title,
                        language: scene.scene.effective_language_code(&project).to_owned(),
                        source_text,
                        scene_id: Some(id),
                        content_unit_id: None,
                    });
                } else if let Some(identity) = source.key.strip_prefix("content-unit:") {
                    let id = story_core::ContentUnitId(identity.parse()?);
                    let unit = self.app.get_content_unit(id)?;
                    let external =
                        external_versions.get(&("content-unit".to_owned(), id.to_string()));
                    let source_text = if let Some(external) = external {
                        external.text.clone()
                    } else if let Some(buffer) = buffer_text {
                        buffer
                    } else {
                        self.app.load_content_unit_text(id)?.0.replace("\r\n", "\n")
                    };
                    documents.push(UnicodeReviewDocument {
                        title: source.title,
                        language: unit
                            .language_code
                            .unwrap_or_else(|| project.language_code.clone()),
                        source_text,
                        scene_id: None,
                        content_unit_id: Some(id),
                    });
                } else {
                    return Err(format!(
                        "continuous manuscript has unsupported source identity {}",
                        source.key
                    )
                    .into());
                }
            }
            if !documents.is_empty() {
                return Ok(documents);
            }
        }
        if scope == UnicodeInspectionScope::CurrentDocument {
            let external_versions = self
                .app
                .external_manuscript_text_versions()?
                .into_iter()
                .map(|version| {
                    let key = (version.document_type.clone(), version.document_id.clone());
                    (key, version)
                })
                .collect::<BTreeMap<_, _>>();
            let document = if let Some(scene) = self.focused_scene_id() {
                let record = self.app.get_scene(scene)?;
                let language = record.scene.effective_language_code(&project).to_owned();
                let external = external_versions.get(&("scene".to_owned(), scene.to_string()));
                let source_text = if let Some(external) = external {
                    external.text.clone()
                } else if let Some(buffer) = self.editor.get_buffer(&format!("scene:{scene}")) {
                    buffer.lines().join("\n")
                } else {
                    self.app.load_scene_text(scene)?.0.replace("\r\n", "\n")
                };
                UnicodeReviewDocument {
                    title: record.scene.title,
                    language,
                    source_text,
                    scene_id: Some(scene),
                    content_unit_id: None,
                }
            } else if let Some(unit) = self.focused_content_unit_id() {
                let record = self.app.get_content_unit(unit)?;
                let external =
                    external_versions.get(&("content-unit".to_owned(), unit.to_string()));
                let source_text = if let Some(external) = external {
                    external.text.clone()
                } else if let Some(buffer) = self.editor.get_buffer(&format!("content-unit:{unit}"))
                {
                    buffer.lines().join("\n")
                } else {
                    self.app
                        .load_content_unit_text(unit)?
                        .0
                        .replace("\r\n", "\n")
                };
                UnicodeReviewDocument {
                    title: record.title,
                    language: record
                        .language_code
                        .unwrap_or_else(|| project.language_code.clone()),
                    source_text,
                    scene_id: None,
                    content_unit_id: Some(unit),
                }
            } else {
                return Err("open a manuscript document before inspecting Unicode".into());
            };
            return Ok(vec![document]);
        }

        let (branch_node, branch_scene, branch_unit) =
            if scope == UnicodeInspectionScope::SelectedBranch {
                self.selected_unicode_branch()
                    .ok_or("select a manuscript branch in Outline first")?
            } else {
                (None, None, None)
            };
        // Normal document loaders intentionally reject external modifications.
        // Unicode inspection is read-only, so use a separately identified
        // external snapshot when one exists and never adopt it into the buffer.
        let external_versions = self
            .app
            .external_manuscript_text_versions()?
            .into_iter()
            .map(|version| {
                let key = (version.document_type.clone(), version.document_id.clone());
                (key, version)
            })
            .collect::<BTreeMap<_, _>>();
        let mut branch_nodes = BTreeSet::new();
        if let Some(root) = branch_node {
            branch_nodes.insert(root);
            loop {
                let before = branch_nodes.len();
                for node in self.app.list_structural_nodes()? {
                    if !node.archived
                        && node
                            .parent_id
                            .is_some_and(|parent| branch_nodes.contains(&parent))
                    {
                        branch_nodes.insert(node.id);
                    }
                }
                if branch_nodes.len() == before {
                    break;
                }
            }
        }
        let mut documents = Vec::new();
        for record in self.app.list_scenes(false)? {
            let scene = record.scene;
            let in_scope = scope == UnicodeInspectionScope::EntireManuscript
                || branch_scene == Some(scene.id)
                || record
                    .chapter_id
                    .is_some_and(|chapter| branch_nodes.contains(&chapter));
            if !in_scope {
                continue;
            }
            let external = external_versions.get(&("scene".to_owned(), scene.id.to_string()));
            let (saved, _) = if let Some(external) = external {
                (external.text.clone(), String::new())
            } else {
                self.app.load_scene_text(scene.id)?
            };
            let source_text = if external.is_some() {
                saved
            } else {
                self.editor
                    .get_buffer(&format!("scene:{}", scene.id))
                    .map(|buffer| buffer.lines().join("\n"))
                    .unwrap_or_else(|| saved.replace("\r\n", "\n"))
            };
            documents.push(UnicodeReviewDocument {
                language: scene.effective_language_code(&project).to_owned(),
                title: scene.title,
                source_text,
                scene_id: Some(scene.id),
                content_unit_id: None,
            });
        }
        for record in self.app.list_content_units(false)? {
            let in_scope = scope == UnicodeInspectionScope::EntireManuscript
                || branch_unit == Some(record.id)
                || record
                    .parent_id
                    .is_some_and(|parent| branch_nodes.contains(&parent));
            if !in_scope {
                continue;
            }
            let external =
                external_versions.get(&("content-unit".to_owned(), record.id.to_string()));
            let (saved, _) = if let Some(external) = external {
                (external.text.clone(), String::new())
            } else {
                self.app.load_content_unit_text(record.id)?
            };
            let source_text = if external.is_some() {
                saved
            } else {
                self.editor
                    .get_buffer(&format!("content-unit:{}", record.id))
                    .map(|buffer| buffer.lines().join("\n"))
                    .unwrap_or_else(|| saved.replace("\r\n", "\n"))
            };
            documents.push(UnicodeReviewDocument {
                title: record.title,
                language: record
                    .language_code
                    .unwrap_or_else(|| project.language_code.clone()),
                source_text,
                scene_id: None,
                content_unit_id: Some(record.id),
            });
        }
        Ok(documents)
    }
    pub(super) fn select_unicode_finding(&mut self, forward: bool) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = &mut pane.unicode else {
            return false;
        };
        if review.findings.is_empty() || review.preview.is_some() {
            return true;
        }
        review.selected = if forward {
            (review.selected + 1) % review.findings.len()
        } else {
            (review.selected + review.findings.len() - 1) % review.findings.len()
        };
        pane.scroll = review.selected;
        pane.content = unicode_review_text(&review.documents, &review.findings, review.selected);
        true
    }
    pub(super) fn preview_unicode_finding(&mut self) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = pane.unicode.as_mut() else {
            return false;
        };
        let Some(entry) = review.findings.get(review.selected) else {
            return false;
        };
        let Some(document) = review.documents.get(entry.document) else {
            return false;
        };
        let finding = &entry.finding;
        let Some(replacement) = finding.suggested_replacement.as_deref() else {
            return false;
        };
        review.preview = Some(finding.byte_range.clone());
        pane.content = format!(
            "Unicode change preview · {} · one occurrence\n\n{} {} at line {}, column {}\nCurrent: {:?}\nProposed: {:?}\n\nEnter apply · Esc cancel",
            document.title,
            finding.code_point,
            finding.name,
            finding.line,
            finding.column,
            finding.matched,
            replacement
        );
        pane.scroll = 0;
        true
    }
    pub(super) fn cancel_unicode_preview(&mut self) -> bool {
        let Some(pane) = self.focused_registered_pane_mut() else {
            return false;
        };
        let Some(review) = pane.unicode.as_mut() else {
            return false;
        };
        if review.preview.take().is_none() {
            return false;
        }
        pane.content = unicode_review_text(&review.documents, &review.findings, review.selected);
        pane.scroll = review.selected;
        true
    }
    pub(super) fn jump_to_selected_unicode_finding(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pane) = self.focused_registered_pane() else {
            return Ok(());
        };
        let Some(review) = &pane.unicode else {
            return Ok(());
        };
        let Some(entry) = review.findings.get(review.selected).cloned() else {
            self.message = "No Unicode finding is selected".into();
            return Ok(());
        };
        let Some(document) = review.documents.get(entry.document).cloned() else {
            self.message = "Unicode result has lost its source document".into();
            return Ok(());
        };
        if review.preview.is_some() {
            return self.apply_unicode_preview();
        }
        let finding = entry.finding;
        let scene_id = document.scene_id;
        let content_unit_id = document.content_unit_id;
        let buffer_id = scene_id
            .map(|scene| format!("scene:{scene}"))
            .or_else(|| content_unit_id.map(|unit| format!("content-unit:{unit}")))
            .ok_or("Unicode finding has no manuscript document identity")?;
        if !self.focus_document_buffer_pane(&buffer_id) {
            self.focus_editor_pane();
        }
        if let Some(scene) = scene_id {
            if self.focused_scene_id() != Some(scene) {
                self.open_scene(scene)?;
            }
        } else if let Some(unit) = content_unit_id
            && self.focused_content_unit_id() != Some(unit)
        {
            self.open_content_unit(unit)?;
        }
        let text = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("Unicode source buffer is not loaded")?
            .lines()
            .join("\n");
        if text != document.source_text {
            self.message = "Unicode result is stale · inspect the current document again".into();
            return Ok(());
        }
        let Some(start) = editor_position_from_byte(&text, finding.byte_range.start) else {
            self.message = "Unicode result no longer points to a valid text position".into();
            return Ok(());
        };
        let Some(end) = editor_position_from_byte(&text, finding.byte_range.end) else {
            self.message = "Unicode result no longer points to a valid text boundary".into();
            return Ok(());
        };
        self.switch(Workspace::Editor);
        self.editor_selection = Some(end);
        self.cursor = start;
        self.ensure_editor_cursor_visible();
        self.message = format!(
            "Selected {} {} in {} at line {}, column {} · manuscript unchanged",
            document.title, finding.code_point, finding.name, finding.line, finding.column
        );
        Ok(())
    }
    pub(super) fn apply_unicode_preview(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let review_pane_id = self.focused_pane_id();
        let Some(pane) = self.focused_registered_pane() else {
            return Ok(());
        };
        let Some(review) = &pane.unicode else {
            return Ok(());
        };
        let Some(range) = review.preview.clone() else {
            return Ok(());
        };
        let Some(entry) = review.findings.get(review.selected).cloned() else {
            self.message = "No Unicode finding is selected".into();
            return Ok(());
        };
        let Some(document) = review.documents.get(entry.document).cloned() else {
            self.message = "Unicode result has lost its source document".into();
            return Ok(());
        };
        let source = document.source_text.clone();
        let scene_id = document.scene_id;
        let content_unit_id = document.content_unit_id;
        let buffer_id = scene_id
            .map(|scene| format!("scene:{scene}"))
            .or_else(|| content_unit_id.map(|unit| format!("content-unit:{unit}")))
            .ok_or_else(|| {
                io::Error::other("Unicode finding has no manuscript document identity")
            })?;
        if !self.focus_document_buffer_pane(&buffer_id) {
            self.focus_editor_pane();
        }
        if let Some(scene) = scene_id {
            if self.focused_scene_id() != Some(scene) {
                self.open_scene(scene)?;
            }
        } else if let Some(unit) = content_unit_id
            && self.focused_content_unit_id() != Some(unit)
        {
            self.open_content_unit(unit)?;
        }
        let current = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("Unicode source buffer is not loaded")?
            .lines()
            .join("\n");
        if current != source {
            self.message = "Unicode preview is stale · inspect the current document again".into();
            return Ok(());
        }
        let updated = story_core::unicode_hygiene::apply_selected(
            &source,
            std::slice::from_ref(&entry.finding),
            &[range],
        )
        .map_err(std::io::Error::other)?;
        let old_range = self
            .pane_states
            .get(review_pane_id)
            .and_then(|pane| pane.unicode.as_ref())
            .and_then(|review| review.findings.get(review.selected))
            .map(|finding| finding.finding.byte_range.clone())
            .unwrap_or(0..0);
        self.push_undo();
        let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("Unicode source buffer is not loaded")?;
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(&updated, old_range.start.min(updated.len()))
            .unwrap_or(self.cursor);
        self.editor_selection = None;
        self.persist_manuscript_buffer(&buffer_id)?;
        if let Some(scene) = scene_id {
            self.queue_background_grammar_check(scene)?;
        }
        self.record_tutorial_action("save");
        self.writing_activity.record_save();
        if let Some(pane) = self.pane_states.get_mut(review_pane_id)
            && let Some(review) = pane.unicode.as_mut()
        {
            review.documents[entry.document].source_text = updated.clone();
            review.findings = unicode_findings(&review.documents);
            review.selected = review.selected.min(review.findings.len().saturating_sub(1));
            review.preview = None;
            pane.content =
                unicode_review_text(&review.documents, &review.findings, review.selected);
            pane.scroll = review.selected;
        }
        if let Some(pane) = self.pane_states.get(review_pane_id) {
            self.focus_manual_pane(pane.id());
        }
        self.message =
            "Selected Unicode whitespace normalised · saved · Undo can restore the original".into();
        Ok(())
    }
}

pub(super) fn unicode_scope_label(scope: UnicodeInspectionScope) -> &'static str {
    match scope {
        UnicodeInspectionScope::CurrentDocument => "Current document",
        UnicodeInspectionScope::SelectedBranch => "Selected branch",
        UnicodeInspectionScope::EntireManuscript => "Entire manuscript",
    }
}

pub(super) fn unicode_scope_label_for_state(
    state: &AppState,
    scope: UnicodeInspectionScope,
) -> String {
    if scope == UnicodeInspectionScope::CurrentDocument
        && state
            .focused_registered_pane()
            .is_some_and(|pane| pane.continuous_edit.is_some())
    {
        "Current continuous view".into()
    } else {
        unicode_scope_label(scope).into()
    }
}

pub(super) fn unicode_policy_choice_index(
    policy: story_core::unicode_hygiene::UnicodeInputPolicy,
) -> usize {
    match policy {
        story_core::unicode_hygiene::UnicodeInputPolicy::Preserve => 0,
        story_core::unicode_hygiene::UnicodeInputPolicy::Review => 1,
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise => 2,
    }
}

pub(super) fn unicode_policy_from_choice(
    index: usize,
) -> story_core::unicode_hygiene::UnicodeInputPolicy {
    match index {
        0 => story_core::unicode_hygiene::UnicodeInputPolicy::Preserve,
        2 => story_core::unicode_hygiene::UnicodeInputPolicy::Normalise,
        _ => story_core::unicode_hygiene::UnicodeInputPolicy::Review,
    }
}

pub(super) fn unicode_policy_label(
    policy: story_core::unicode_hygiene::UnicodeInputPolicy,
) -> &'static str {
    match policy {
        story_core::unicode_hygiene::UnicodeInputPolicy::Preserve => "Preserve unusual text",
        story_core::unicode_hygiene::UnicodeInputPolicy::Review => "Review before insertion",
        story_core::unicode_hygiene::UnicodeInputPolicy::Normalise => {
            "Normalise only unambiguous whitespace"
        }
    }
}

pub(super) fn unicode_findings(documents: &[UnicodeReviewDocument]) -> Vec<UnicodeReviewFinding> {
    documents
        .iter()
        .enumerate()
        .flat_map(|(document, source)| {
            story_core::unicode_hygiene::inspect(&source.source_text, Some(&source.language))
                .into_iter()
                .map(move |finding| UnicodeReviewFinding { document, finding })
        })
        .collect()
}

pub(super) fn unicode_review_text(
    documents: &[UnicodeReviewDocument],
    findings: &[UnicodeReviewFinding],
    selected: usize,
) -> String {
    if findings.is_empty() {
        return "No unusual Unicode whitespace or controls found. Manuscript unchanged.".into();
    }
    findings
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            let document = documents.get(entry.document)?;
            let finding = &entry.finding;
            let action = match finding.action {
                story_core::unicode_hygiene::HygieneAction::NormalizeLineEnding => {
                    "normalise line ending"
                }
                story_core::unicode_hygiene::HygieneAction::ReplaceWithSpace => {
                    "replace with ordinary space"
                }
                story_core::unicode_hygiene::HygieneAction::Remove => "remove if unintended",
                story_core::unicode_hygiene::HygieneAction::Review => {
                    "review; preserve unless intentional change"
                }
                story_core::unicode_hygiene::HygieneAction::Inspect => "inspect; no automatic edit",
            };
            Some(format!(
                "{} {} · {} {} · line {}, column {} · {}",
                if index == selected { "›" } else { " " },
                document.title,
                finding.code_point,
                finding.name,
                finding.line,
                finding.column,
                action
            ))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl AppState {
    pub(super) fn open_unicode_policy_dialog(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let policy = self.app.unicode_hygiene_policy()?;
        let project = self.app.get_project()?;
        let mut languages = BTreeSet::from([project.language_code.clone()]);
        for scene in self.app.list_scenes(false)? {
            languages.insert(scene.scene.effective_language_code(&project).to_owned());
        }
        for unit in self.app.list_content_units(false)? {
            languages.insert(unit.effective_language_code(&project).to_owned());
        }
        languages.extend(policy.language_overrides.keys().cloned());
        self.unicode_dialog_state
            .set_policy_dialog(UnicodePolicyDialog {
                policy,
                languages: languages.into_iter().collect(),
                stage: UnicodePolicyDialogStage::Scope,
                selected: 0,
            });
        self.menu_state.close();
        self.message =
            "Unicode Input Policy · choose project default or a document language".into();
        Ok(())
    }
    pub(super) fn handle_unicode_policy_dialog_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut dialog) = self.unicode_dialog_state.take_policy_dialog() else {
            return Ok(());
        };
        let choices = match &dialog.stage {
            UnicodePolicyDialogStage::Scope => 1 + dialog.languages.len(),
            UnicodePolicyDialogStage::Policy { language: Some(_) } => 4,
            UnicodePolicyDialogStage::Policy { language: None } => 3,
        };
        match key.code {
            KeyCode::Esc => match dialog.stage {
                UnicodePolicyDialogStage::Scope => {
                    self.message = "Unicode input policy unchanged".into();
                    return Ok(());
                }
                UnicodePolicyDialogStage::Policy { .. } => {
                    dialog.stage = UnicodePolicyDialogStage::Scope;
                    dialog.selected = 0;
                    self.unicode_dialog_state.set_policy_dialog(dialog);
                    return Ok(());
                }
            },
            KeyCode::Up | KeyCode::BackTab => {
                dialog.selected = dialog.selected.saturating_sub(1);
                self.unicode_dialog_state.set_policy_dialog(dialog);
                return Ok(());
            }
            KeyCode::Down | KeyCode::Tab => {
                dialog.selected = (dialog.selected + 1).min(choices.saturating_sub(1));
                self.unicode_dialog_state.set_policy_dialog(dialog);
                return Ok(());
            }
            KeyCode::Enter | KeyCode::Char(' ') => {}
            _ => {
                self.unicode_dialog_state.set_policy_dialog(dialog);
                return Ok(());
            }
        }

        match dialog.stage {
            UnicodePolicyDialogStage::Scope => {
                let language = dialog
                    .selected
                    .checked_sub(1)
                    .and_then(|index| dialog.languages.get(index).cloned());
                let current = language
                    .as_ref()
                    .and_then(|language| dialog.policy.language_overrides.get(language).copied());
                dialog.selected = current.map_or_else(
                    || {
                        if language.is_some() {
                            3
                        } else {
                            unicode_policy_choice_index(dialog.policy.default)
                        }
                    },
                    unicode_policy_choice_index,
                );
                dialog.stage = UnicodePolicyDialogStage::Policy { language };
                self.unicode_dialog_state.set_policy_dialog(dialog);
            }
            UnicodePolicyDialogStage::Policy { language } => {
                let policy_choice_count = if language.is_some() { 4 } else { 3 };
                if dialog.selected >= policy_choice_count {
                    if let Some(language) = language.as_ref() {
                        dialog.policy.language_overrides.remove(language);
                    }
                } else {
                    let selected_policy = unicode_policy_from_choice(dialog.selected);
                    if let Some(language) = language.as_ref() {
                        dialog
                            .policy
                            .language_overrides
                            .insert(language.clone(), selected_policy);
                    } else {
                        dialog.policy.default = selected_policy;
                    }
                }
                match self.app.set_unicode_hygiene_policy(&dialog.policy) {
                    Ok(()) => {
                        let scope = match language.as_ref() {
                            Some(language) => format!("{language} override"),
                            None => "project default".into(),
                        };
                        self.message = format!(
                            "Unicode input policy saved · {scope}: {}",
                            if dialog.selected >= policy_choice_count {
                                "inherit project default"
                            } else {
                                unicode_policy_label(unicode_policy_from_choice(dialog.selected))
                            }
                        );
                    }
                    Err(error) => {
                        self.message = format!("Could not save Unicode input policy: {error}");
                    }
                }
            }
        }
        Ok(())
    }
}
