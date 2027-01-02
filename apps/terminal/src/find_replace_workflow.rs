use super::*;

impl AppState {
    pub(super) fn run_find_panel_search(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let panel = self
            .find_replace_state
            .panel()
            .ok_or("find panel is closed")?
            .clone();
        self.persist_find_panel_session()?;
        if panel.pattern.is_empty() && panel.format_filter.is_none() {
            return Err("enter a search pattern first".into());
        }
        if self
            .focused_registered_pane()
            .is_some_and(|pane| pane.continuous_edit.is_some())
        {
            return self.run_continuous_find(&panel);
        }
        let scenes = self.scenes_for_scope(&panel.scope)?;
        let project = self.app.get_project()?;
        let mut found = Vec::new();
        self.search_locations.clear();
        self.search_result_rows.clear();
        for record in scenes {
            let text = self.find_navigation_text(record.scene.id, &panel.scope)?;
            let document = story_document::SemanticDocument::parse(text.clone());
            let matches = if panel.pattern.is_empty() {
                document.ranges_with_format(
                    panel
                        .format_filter
                        .expect("empty pattern requires a formatting filter"),
                )
            } else {
                let matches = story_core::find_matches_with_locale(
                    &text,
                    &panel.pattern,
                    story_core::FindOptions {
                        mode: panel.mode,
                        case_sensitive: panel.case_sensitive,
                        whole_word: panel.whole_word,
                    },
                    record.scene.effective_language_code(&project),
                    panel.accent_sensitive,
                )?;
                panel.format_filter.map_or(matches.clone(), |format| {
                    document.filter_matches_by_format(&matches, format)
                })
            };
            if !matches.is_empty() {
                let fingerprint = search_source_fingerprint(&text);
                for matched in &matches {
                    self.search_locations.push((
                        record.scene.id,
                        matched.start,
                        matched.end,
                        fingerprint,
                    ));
                    self.search_result_rows.push(format_search_result_row(
                        &record.scene.title,
                        &text,
                        matched.start,
                    ));
                }
                found.push((record.scene.id, record.scene.title));
            }
        }
        if found.is_empty() {
            self.message = "No matches".into();
            return Ok(());
        }
        let search_signature = panel.search_signature();
        if let Some(panel) = self.find_replace_state.panel_mut() {
            panel.last_enter_search_signature = Some(search_signature);
        }
        self.record_tutorial_action("search");
        self.search_location_index = self.search_locations.len().saturating_sub(1);
        let (_scene, title) = &found[0];
        // Search navigation opens the matching source buffer without writing
        // the currently focused document. Dirty buffers remain registered and
        // are saved by the ordinary Save All/autosave path, so blocking here
        // would strand a valid result merely because the author is mid-edit.
        self.navigate_search_match(true)?;
        self.message = format!(
            "{} match(es) in {} scene(s); F3/Shift-F3 navigates · first in {title}",
            self.search_locations.len(),
            found.len()
        );
        Ok(())
    }

    pub(super) fn run_continuous_find(
        &mut self,
        panel: &FindPanel,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pane_id = self.pane_states.focused_id();
        let context = self
            .pane_states
            .get(pane_id)
            .and_then(|pane| pane.continuous_edit.as_ref())
            .cloned()
            .ok_or("continuous manuscript view is no longer active")?;
        let project = self.app.get_project()?;
        let options = story_core::FindOptions {
            mode: panel.mode,
            case_sensitive: panel.case_sensitive,
            whole_word: panel.whole_word,
        };
        let mut matches = Vec::new();
        self.search_result_rows.clear();
        self.search_locations.clear();
        for source in &context.sources {
            let text = self
                .editor
                .get_buffer(&source.key)
                .ok_or_else(|| format!("continuous source {} is not loaded", source.key))?
                .lines()
                .join("\n");
            let language = source
                .key
                .strip_prefix("scene:")
                .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
                .map(SceneId)
                .map(|scene| {
                    self.app
                        .get_scene(scene)
                        .map(|record| record.scene.effective_language_code(&project).to_owned())
                })
                .transpose()?
                .unwrap_or_else(|| project.language_code.clone());
            let document = story_document::SemanticDocument::parse(text.clone());
            let found = if panel.pattern.is_empty() {
                document.ranges_with_format(
                    panel
                        .format_filter
                        .expect("empty pattern requires a formatting filter"),
                )
            } else {
                let found = story_core::find_matches_with_locale(
                    &text,
                    &panel.pattern,
                    options,
                    &language,
                    panel.accent_sensitive,
                )?;
                panel.format_filter.map_or(found.clone(), |format| {
                    document.filter_matches_by_format(&found, format)
                })
            };
            let fingerprint = search_source_fingerprint(&text);
            for matched in found {
                self.search_result_rows.push(format_search_result_row(
                    &source.title,
                    &text,
                    matched.start,
                ));
                matches.push(pane_registry::ContinuousFindMatch {
                    source_key: source.key.clone(),
                    start: matched.start,
                    end: matched.end,
                    fingerprint,
                });
            }
        }
        if matches.is_empty() {
            if let Some(context) = self
                .pane_states
                .get_mut(pane_id)
                .and_then(|pane| pane.continuous_edit.as_mut())
            {
                context.find_matches.clear();
                context.find_index = 0;
            }
            self.message = "No matches in this continuous manuscript view".into();
            return Ok(());
        }
        let count = matches.len();
        if let Some(context) = self
            .pane_states
            .get_mut(pane_id)
            .and_then(|pane| pane.continuous_edit.as_mut())
        {
            context.find_matches = matches;
            context.find_index = count - 1;
        }
        if let Some(panel) = self.find_replace_state.panel_mut() {
            panel.last_enter_search_signature = Some(panel.search_signature());
        }
        self.record_tutorial_action("search");
        self.navigate_search_match(true)?;
        self.message =
            format!("{count} match(es) in continuous manuscript · F3/Shift-F3 navigates");
        Ok(())
    }

    pub(super) fn has_active_search_results(&self) -> bool {
        !self.search_locations.is_empty()
            || self
                .focused_registered_pane()
                .and_then(|pane| pane.continuous_edit.as_ref())
                .is_some_and(|view| !view.find_matches.is_empty())
    }
    pub(super) fn run_named_text_search(
        &mut self,
        query: &str,
        scope: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let query = query.trim();
        if query.is_empty() {
            return Err("enter a literal search term".into());
        }
        let session = load_find_panel_session(self.app.project_root());
        self.remember_editor_location();
        self.find_replace_state.set_panel(FindPanel {
            replacing: false,
            mode: story_core::FindMode::Normal,
            case_sensitive: false,
            whole_word: false,
            accent_sensitive: session.accent_sensitive,
            scope: scope.to_owned(),
            pattern: query.to_owned(),
            replacement: String::new(),
            pattern_cursor: query.graphemes(true).count(),
            replacement_cursor: 0,
            scope_cursor: scope.graphemes(true).count(),
            field: FindPanelField::Pattern,
            history_position: None,
            history_draft: None,
            format_filter: None,
            last_enter_search_signature: None,
        });
        self.run_find_panel_search()?;
        self.search_location_index = self.search_locations.len().saturating_sub(1);
        if !self.search_locations.is_empty() {
            self.navigate_search_match(true)?;
            self.message = format!(
                "{} occurrence(s) in {} scope · F3/Shift-F3 navigates",
                self.search_locations.len(),
                scope
            );
        }
        Ok(())
    }
    pub(super) fn search_symbol_definitions(
        &mut self,
        query: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return Err("enter a symbol name to find its definition".into());
        }
        let mut hits = Vec::new();
        for symbol in self.app.list_project_symbols()? {
            let matched_names = std::iter::once(&symbol.name)
                .chain(symbol.aliases.iter())
                .filter(|name| name.to_lowercase().contains(&query))
                .cloned()
                .collect::<Vec<_>>();
            if matched_names.is_empty() {
                continue;
            }
            let source = symbol
                .source_path
                .as_ref()
                .map(|path| format!(" · {}", path.display()))
                .unwrap_or_default();
            hits.push(story_storage::ProjectSearchHit {
                entity_kind: symbol.entity_kind.clone(),
                entity_id: symbol.entity_id.clone(),
                title: format!("{} · {}", symbol.entity_kind, symbol.name),
                excerpt: format!(
                    "definition · matched {} · stable ID {}{source}",
                    matched_names.join(", "),
                    symbol.entity_id
                ),
            });
        }
        hits.sort_by(|left, right| {
            left.title
                .to_lowercase()
                .cmp(&right.title.to_lowercase())
                .then_with(|| left.entity_kind.cmp(&right.entity_kind))
                .then_with(|| left.entity_id.cmp(&right.entity_id))
        });
        self.search_hits = hits;
        self.focused_registered_pane_mut()
            .ok_or("the focused Search pane is unavailable")?
            .scene_search_ids = Some(Vec::new());
        self.search_locations.clear();
        self.search_result_rows.clear();
        self.query_view = None;
        self.selected = 0;
        self.switch(Workspace::Search);
        self.message = format!(
            "{} symbol definition(s) matching ‘{query}’ · Enter opens a definition",
            self.search_hits.len()
        );
        Ok(())
    }
    pub(super) fn step_replace_preview_match(&mut self, forward: bool) {
        let Some(targets) = self.find_replace_state.pending_targets() else {
            self.navigate_search_match(forward).ok();
            return;
        };
        let positions = targets
            .iter()
            .enumerate()
            .flat_map(|(target_index, target)| {
                (0..target.selected_matches.len())
                    .map(move |match_index| (target_index, match_index))
            })
            .collect::<Vec<_>>();
        if positions.is_empty() {
            self.message = "Replacement preview contains no matches".into();
            return;
        }
        let current = positions
            .iter()
            .position(|(target, matched)| {
                *target == self.find_replace_state.target_index()
                    && *matched == self.find_replace_state.match_index()
            })
            .unwrap_or(0);
        let next = if forward {
            (current + 1) % positions.len()
        } else {
            (current + positions.len() - 1) % positions.len()
        };
        self.find_replace_state
            .set_preview_position(positions[next].0, positions[next].1);
        self.update_replace_preview_scroll();
    }
    pub(super) fn update_replace_preview_scroll(&mut self) {
        let Some(target) = self
            .find_replace_state
            .pending_targets()
            .and_then(|targets| targets.get(self.find_replace_state.target_index()))
        else {
            return;
        };
        let ranges = replace_preview_match_ranges(target);
        let Some(active) = ranges.get(self.find_replace_state.match_index()) else {
            return;
        };
        let source_line = target.original[..active.start]
            .bytes()
            .filter(|byte| *byte == b'\n')
            .count();
        // The preview has four context rows before the Original text. Scroll
        // the active occurrence to the top of the pane instead of leaving
        // later matches below the current viewport.
        self.scroll = source_line + 4;
    }
    pub(super) fn toggle_replace_preview_match(&mut self) {
        let target_index = self.find_replace_state.target_index();
        let match_index = self.find_replace_state.match_index();
        let Some(target) = self
            .find_replace_state
            .pending_targets_mut()
            .and_then(|targets| targets.get_mut(target_index))
        else {
            return;
        };
        let Some(selected) = target.selected_matches.get_mut(match_index) else {
            return;
        };
        *selected = !*selected;
        let is_selected = *selected;
        target.selected_file = target.selected_matches.iter().any(|selected| *selected);
        self.message = format!(
            "Match {} {} in the review",
            self.find_replace_state.match_index() + 1,
            if is_selected { "selected" } else { "skipped" }
        );
    }
    pub(super) fn toggle_replace_preview_file(&mut self) {
        let target_index = self.find_replace_state.target_index();
        let Some(target) = self
            .find_replace_state
            .pending_targets_mut()
            .and_then(|targets| targets.get_mut(target_index))
        else {
            return;
        };
        target.selected_file = !target.selected_file;
        target.selected_matches.fill(target.selected_file);
        self.message = format!(
            "Scene {} {} in the review",
            target.title,
            if target.selected_file {
                "included"
            } else {
                "skipped"
            }
        );
    }
    pub(super) fn find_scope_label(&self, scope: &str) -> String {
        match scope {
            "current" => "Current scene".into(),
            "open" => "Open scenes".into(),
            "selected" => "Selected scenes".into(),
            "all" => "All scenes".into(),
            value if value.starts_with("chapter:") => value
                .strip_prefix("chapter:")
                .and_then(|id| id.parse::<uuid::Uuid>().ok().map(story_core::NodeId))
                .and_then(|id| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == id)
                        .map(|node| node.title)
                })
                .map(|title| format!("Chapter: {title}"))
                .unwrap_or_else(|| "Chapter".into()),
            value if value.starts_with("assembly:") => value
                .strip_prefix("assembly:")
                .and_then(|id| id.parse::<uuid::Uuid>().ok())
                .map(story_core::AssemblyId)
                .and_then(|id| {
                    self.app
                        .list_assemblies()
                        .ok()?
                        .into_iter()
                        .find(|assembly| assembly.id == id)
                        .map(|assembly| assembly.title)
                })
                .map(|title| format!("Assembly: {title}"))
                .unwrap_or_else(|| "Assembly".into()),
            _ => "Search scope".into(),
        }
    }
    pub(super) fn stage_replace_preview(
        &mut self,
        scope: &str,
        pattern: &str,
        replacement: &str,
        options: story_core::FindOptions,
        accent_sensitive: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.stage_replace_preview_with_format(
            scope,
            pattern,
            replacement,
            options,
            accent_sensitive,
            None,
        )
    }

    pub(super) fn stage_replace_preview_with_format(
        &mut self,
        scope: &str,
        pattern: &str,
        replacement: &str,
        options: story_core::FindOptions,
        accent_sensitive: bool,
        format_filter: Option<story_document::InlineFormatting>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = self.scenes_for_scope(scope)?;
        if let Some(panel) = self.find_replace_state.panel()
            && panel.pattern == pattern
        {
            self.remember_find_panel_query()?;
        }
        let mut targets = Vec::new();
        let mut total = 0usize;
        let project = self.app.get_project()?;
        for record in scenes {
            let (source, expected_hash) = self.find_scope_text(record.scene.id, scope)?;
            let language_tag = record.scene.effective_language_code(&project).to_owned();
            let matches = story_core::find_matches_with_locale(
                &source,
                pattern,
                options,
                &language_tag,
                accent_sensitive,
            )?;
            let matching_ranges = format_filter.map_or(matches.clone(), |format| {
                story_document::SemanticDocument::parse(source.clone())
                    .filter_matches_by_format(&matches, format)
            });
            let matching_range_starts = matching_ranges
                .iter()
                .map(|matched| matched.start)
                .collect::<std::collections::BTreeSet<_>>();
            let selected_matches = matches
                .iter()
                .map(|matched| matching_range_starts.contains(&matched.start))
                .collect::<Vec<_>>();
            if matching_ranges.is_empty() {
                continue;
            }
            let (updated, count) = story_core::replace_selected_matches_with_locale(
                &source,
                pattern,
                replacement,
                options,
                &selected_matches,
                &language_tag,
                accent_sensitive,
            )?;
            if count > 0 {
                total += count;
                targets.push(ReplaceTarget {
                    scene: record.scene.id,
                    title: record.scene.title.clone(),
                    expected_hash,
                    original: source.clone(),
                    proposed: updated.clone(),
                    replacements: count,
                    pattern: pattern.into(),
                    replacement: replacement.into(),
                    options,
                    language_tag,
                    accent_sensitive,
                    selected_file: true,
                    selected_matches,
                });
            }
        }
        if targets.is_empty() {
            self.find_replace_state.set_pending_targets(None);
            self.message = "Preview: no replacements found; manuscript unchanged".into();
        } else {
            let target_count = targets.len();
            self.find_replace_state.set_pending_targets(Some(targets));
            self.find_replace_state.set_target_index(0);
            self.find_replace_state.set_match_index(0);
            self.scroll = 0;
            self.update_replace_preview_scroll();
            self.message = format!(
                "Review changes: {total} replacement(s) in {target_count} scene(s) · Enter applies · Esc returns to Find and Replace"
            );
        }
        Ok(())
    }
    pub(super) fn replace_next_in_current_scene(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let panel = self
            .find_replace_state
            .panel()
            .filter(|panel| panel.replacing)
            .ok_or("open the Find and Replace panel first")?
            .clone();
        let scene = self
            .focused_scene_id()
            .ok_or("open a manuscript scene first")?;
        if panel.pattern.is_empty() {
            return Err("enter a search pattern first".into());
        }
        self.remember_find_panel_query()?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("open a loaded manuscript buffer first")?
            .to_owned();
        let source = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("open a loaded manuscript buffer first")?
            .lines()
            .join("\n");
        let options = story_core::FindOptions {
            mode: panel.mode,
            case_sensitive: panel.case_sensitive,
            whole_word: panel.whole_word,
        };
        let language_tag = self
            .app
            .get_scene(scene)?
            .scene
            .effective_language_code(&self.app.get_project()?)
            .to_owned();
        let all_matches = story_core::find_matches_with_locale(
            &source,
            &panel.pattern,
            options,
            &language_tag,
            panel.accent_sensitive,
        )?;
        let matches = panel.format_filter.map_or(all_matches.clone(), |format| {
            story_document::SemanticDocument::parse(source.clone())
                .filter_matches_by_format(&all_matches, format)
        });
        if matches.is_empty() {
            self.message = if panel.format_filter.is_some() {
                "No match with the selected formatting in the current scene".into()
            } else {
                "No match in the current scene".into()
            };
            return Ok(());
        }
        let cursor = editor_position_byte(
            self.editor
                .get_buffer(&buffer_id)
                .expect("focused manuscript buffer remains loaded")
                .lines(),
            self.cursor.0,
            self.cursor.1,
        );
        let index = matches
            .iter()
            .position(|matched| matched.start >= cursor)
            .unwrap_or(0);
        let source_index = all_matches
            .iter()
            .position(|candidate| candidate.start == matches[index].start)
            .ok_or("selected formatting match no longer maps to source text")?;
        let mut selected = vec![false; all_matches.len()];
        selected[source_index] = true;
        let (updated, count) = story_core::replace_selected_matches_with_locale(
            &source,
            &panel.pattern,
            &panel.replacement,
            options,
            &selected,
            &language_tag,
            panel.accent_sensitive,
        )?;
        if count == 0 {
            self.message = "No match selected; manuscript unchanged".into();
            return Ok(());
        }
        let matched = &matches[index];
        let inserted_length = updated
            .len()
            .checked_sub(source.len().saturating_sub(matched.end - matched.start))
            .ok_or("replacement cursor calculation underflowed")?;
        let cursor_byte = matched
            .start
            .checked_add(inserted_length)
            .ok_or("replacement cursor position overflowed")?;
        self.push_undo();
        let mut lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .expect("focused manuscript buffer remains loaded");
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(&updated, cursor_byte).unwrap_or((0, 0));
        self.editor_selection = None;
        self.search_locations.clear();
        self.search_result_rows.clear();
        self.message = format!("Replaced the next match in scene {scene}; Ctrl-S to save");
        Ok(())
    }
    pub(super) fn execute_ex_substitution(
        &mut self,
        substitution: ExSubstitution,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.focused_scene_id()
            .ok_or("open a manuscript scene first")?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("open a loaded manuscript buffer first")?
            .to_owned();
        let source = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("open a loaded manuscript buffer first")?
            .lines()
            .join("\n");
        let options = story_core::FindOptions {
            mode: story_core::FindMode::Regex,
            case_sensitive: substitution.case_sensitive,
            whole_word: false,
        };
        let matches =
            story_core::find_matches_with_options(&source, &substitution.pattern, options)?;
        let mut selected = vec![false; matches.len()];
        let mut line_numbers = BTreeSet::new();
        for (index, matched) in matches.iter().enumerate() {
            let line = source[..matched.start]
                .bytes()
                .filter(|byte| *byte == b'\n')
                .count();
            if substitution.current_line_only && line != self.cursor.0 {
                continue;
            }
            if substitution.global_per_line || line_numbers.insert(line) {
                selected[index] = true;
            }
        }
        let start = matches
            .iter()
            .zip(&selected)
            .find_map(|(matched, selected)| selected.then_some(matched.start));
        let Some(first_start) = start else {
            self.message = "Substitution found no matches in the addressed lines".into();
            return Ok(());
        };
        let (updated, count) = story_core::replace_selected_matches_with_options(
            &source,
            &substitution.pattern,
            &substitution.replacement,
            options,
            &selected,
        )?;
        self.push_undo();
        let mut lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .expect("focused manuscript buffer remains loaded");
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(&updated, first_start).unwrap_or((0, 0));
        self.editor_selection = None;
        self.search_locations.clear();
        self.search_result_rows.clear();
        self.message = format!(
            "Ex-style substitution replaced {count} match(es) in {} · Ctrl-S to save",
            if substitution.current_line_only {
                "the current line"
            } else if substitution.global_per_line {
                "the current scene (all matches per line)"
            } else {
                "the current scene (first match per line)"
            }
        );
        Ok(())
    }
    pub(super) fn undo_last_scoped_replace(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_manuscript_buffers() {
            return Err(
                "save all dirty manuscript buffers before undoing a scoped replacement".into(),
            );
        }
        let undo = load_replace_undo(self.app.project_root())?
            .ok_or("there is no saved scoped replacement to undo")?;
        for entry in &undo.entries {
            let (current, hash) = self.app.load_scene_text(entry.scene_id)?;
            if current != entry.after || hash != entry.after_hash {
                return Err(format!(
                    "cannot undo replacement because scene {} changed after the operation",
                    entry.title
                )
                .into());
            }
        }
        let recovery = ReplaceRecoveryFile {
            version: 1,
            operation_id: undo.operation_id.clone(),
            entries: undo
                .entries
                .iter()
                .map(|entry| ReplaceRecoveryEntry {
                    scene_id: entry.scene_id,
                    title: entry.title.clone(),
                    original: entry.after.clone(),
                    expected_hash: entry.after_hash.clone(),
                    proposed: entry.before.clone(),
                })
                .collect(),
        };
        let recovery_path = persist_replace_recovery(self.app.project_root(), &recovery)?;
        let mut applied = Vec::new();
        for entry in &undo.entries {
            match self
                .app
                .save_scene_text(entry.scene_id, Some(&entry.after_hash), &entry.before)
            {
                Ok(hash) => applied.push((entry, hash)),
                Err(error) => {
                    let mut rollback_errors = Vec::new();
                    match self.app.load_scene_text(entry.scene_id) {
                        Ok((current, hash))
                            if current == entry.after && hash == entry.after_hash => {}
                        Ok((current, hash)) if current == entry.before => {
                            if let Err(rollback) =
                                self.app
                                    .save_scene_text(entry.scene_id, Some(&hash), &entry.after)
                            {
                                rollback_errors.push(format!("{}: {rollback}", entry.title));
                            }
                        }
                        Ok(_) => rollback_errors.push(format!(
                            "{}: failed write changed unexpectedly",
                            entry.title
                        )),
                        Err(inspect) => rollback_errors.push(format!(
                            "{}: failed write state needs recovery: {inspect}",
                            entry.title
                        )),
                    }
                    for (previous, hash) in applied.iter().rev() {
                        if let Err(rollback) =
                            self.app
                                .save_scene_text(previous.scene_id, Some(hash), &previous.after)
                        {
                            rollback_errors.push(format!("{}: {rollback}", previous.title));
                        }
                    }
                    if rollback_errors.is_empty() {
                        return Err(format!(
                            "replacement undo failed; earlier text was restored, and recovery was retained for reopening: {error}"
                        )
                        .into());
                    }
                    return Err(format!(
                        "replacement undo needs recovery for {}; recovery was retained for reopening: {error}",
                        rollback_errors.join(", ")
                    )
                    .into());
                }
            }
        }
        for (entry, hash) in &applied {
            let buffer_id = format!("scene:{}", entry.scene_id);
            if let Some(buffer) = self.editor.get_buffer_mut(&buffer_id) {
                buffer.replace_lines(manuscript_editor_lines(&entry.before));
                buffer.saved_hash = hash.clone();
                buffer.dirty = false;
                buffer.undo_stack.clear();
                buffer.redo_stack.clear();
            }
            if self.focused_registered_buffer_identity() == Some(buffer_id.as_str()) {
                self.cursor = (0, 0);
                self.editor_selection = None;
            }
        }
        remove_replace_undo(self.app.project_root())?;
        remove_replace_recovery(&recovery_path)?;
        self.message = format!(
            "Undid scoped replacement across {} scene(s)",
            undo.entries.len()
        );
        Ok(())
    }
    pub(super) fn find_scope_text(
        &self,
        scene: SceneId,
        scope: &str,
    ) -> Result<(String, String), Box<dyn std::error::Error>> {
        if scope == "open"
            && let Some(draft_id) = self.focused_assembly_draft_id()
        {
            let draft = self.app.load_assembly_draft(draft_id)?;
            let buffer = self
                .editor
                .get_buffer(&format!("assembly-draft:{draft_id}"))
                .ok_or("open assembly buffer is not loaded")?;
            let item = draft
                .items
                .iter()
                .find(|item| item.scene_id == scene)
                .ok_or("open assembly buffer no longer contains this scene")?;
            let edited = parse_assembly_draft(&draft, &buffer.join("\n"))?
                .into_iter()
                .find(|(scene_id, _)| *scene_id == scene)
                .ok_or("open assembly buffer scene marker is missing")?
                .1;
            return Ok((edited, item.expected_hash.clone()));
        }
        if let Some(buffer) = self.editor.get_buffer(&format!("scene:{scene}")) {
            return Ok((buffer.join("\n"), buffer.saved_hash.clone()));
        }
        if self.focused_scene_id() == Some(scene) {
            return Ok(self.app.load_scene_text(scene)?);
        }
        Ok(self.app.load_scene_text(scene)?)
    }
    pub(super) fn find_navigation_text(
        &self,
        scene: SceneId,
        scope: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let text = self.find_scope_text(scene, scope)?.0;
        if self.editor.get_buffer(&format!("scene:{scene}")).is_some()
            || (scope == "open" && self.focused_assembly_draft_id().is_some())
        {
            Ok(text)
        } else {
            Ok(text.replace("\r\n", "\n"))
        }
    }
}

impl AppState {
    /// Dispatches the legacy search/navigation/replacement command family.
    pub(super) fn handle_find_replace_legacy_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let state = self;
        if cmd == "return-position" {
            state.return_to_previous_location()?;
        } else if cmd == "next-position" {
            state.return_to_next_location()?;
        } else if cmd == "replace-next" {
            state.replace_next_in_current_scene()?;
        } else if let Some(rest) = cmd.strip_prefix("find ") {
            let mut parts = rest.splitn(3, ' ');
            let mode = parse_find_mode(parts.next().ok_or("use find MODE current|all PATTERN")?)?;
            let scope = parts.next().ok_or("missing find scope")?;
            let pattern = parts.next().ok_or("missing search pattern")?;
            let scenes = state.scenes_for_scope(scope)?;
            let mut found = Vec::new();
            state.search_locations.clear();
            state.search_result_rows.clear();
            for record in scenes {
                let text = state.find_navigation_text(record.scene.id, scope)?;
                let matches = story_core::find_matches(&text, pattern, mode)?;
                if !matches.is_empty() {
                    let fingerprint = search_source_fingerprint(&text);
                    for matched in &matches {
                        state.search_locations.push((
                            record.scene.id,
                            matched.start,
                            matched.end,
                            fingerprint,
                        ));
                        state.search_result_rows.push(format_search_result_row(
                            &record.scene.title,
                            &text,
                            matched.start,
                        ));
                    }
                    found.push((record.scene.id, record.scene.title, matches.len()));
                }
            }
            state.search_location_index = state.search_locations.len().saturating_sub(1);
            if let Some((_, title, _)) = found.first() {
                state.navigate_search_match(true)?;
                state.message = format!(
                    "{} match(es) in {} scene(s); F3/Shift-F3 navigates · first in {title}",
                    state.search_locations.len(),
                    found.len()
                );
            } else {
                state.message = "No matches".into();
            }
        } else if let Some(rest) = cmd.strip_prefix("replace-preview ") {
            let (head, replacement) = rest
                .split_once(" => ")
                .ok_or("use replace-preview MODE current|all PATTERN => REPLACEMENT")?;
            let mut parts = head.splitn(3, ' ');
            let mode = parse_find_mode(parts.next().ok_or("missing replace mode")?)?;
            let scope = parts.next().ok_or("missing replace scope")?;
            let pattern = parts.next().ok_or("missing replace pattern")?;
            state.stage_replace_preview(
                scope,
                pattern,
                replacement,
                story_core::FindOptions {
                    mode,
                    case_sensitive: true,
                    whole_word: false,
                },
                false,
            )?;
        } else if cmd == "replace-cancel" {
            if state.find_replace_state.take_pending_targets().is_some() {
                state.message = "Replacement preview discarded; manuscript unchanged".into();
            } else {
                state.message = "There is no pending replacement preview".into();
            }
        } else if cmd == "replace-undo" {
            state.undo_last_scoped_replace()?;
        } else if cmd == "replace-apply" {
            let targets = state
                .find_replace_state
                .pending_targets_cloned()
                .ok_or("run replace-preview before replace-apply")?;
            if targets.len() > 1
                && targets.iter().any(|target| {
                    state
                        .editor
                        .get_buffer(&format!("scene:{}", target.scene))
                        .is_some_and(|buffer| buffer.dirty)
                })
            {
                return Err(
                    "save dirty manuscript buffers before applying a multi-scene replacement preview"
                        .into(),
                );
            }
            if state.focused_pane_buffer_is_dirty() && state.focused_assembly_draft_id().is_some() {
                return Err(
                    "save the dirty assembly buffer before applying a replacement preview".into(),
                );
            }
            if let Some(draft_id) = state.focused_assembly_draft_id() {
                let open_scenes = state
                    .app
                    .load_assembly_draft(draft_id)?
                    .items
                    .into_iter()
                    .map(|item| item.scene_id)
                    .collect::<BTreeSet<_>>();
                if targets
                    .iter()
                    .any(|target| open_scenes.contains(&target.scene))
                {
                    return Err(
                        "save and close the assembly buffer, then preview the replacement again"
                            .into(),
                    );
                }
            }
            let mut disk_originals = BTreeMap::new();
            for target in &targets {
                let buffer_key = format!("scene:{}", target.scene);
                let (disk_text, disk_hash) = state.app.load_scene_text(target.scene)?;
                let current = match state.editor.get_buffer(&buffer_key) {
                    Some(buffer) => buffer.join("\n"),
                    None => disk_text.clone(),
                };
                if current != target.original {
                    return Err(format!(
                        "replacement preview is stale for {}; preview again",
                        target.title
                    )
                    .into());
                }
                if disk_hash != target.expected_hash {
                    return Err(format!(
                        "saved manuscript changed after preview for {}; preview again",
                        target.title
                    )
                    .into());
                }
                disk_originals.insert(target.scene, disk_text);
            }
            let mut prepared = Vec::new();
            for target in targets.iter().filter(|target| {
                target.selected_file && target.selected_matches.iter().any(|selected| *selected)
            }) {
                let (proposed, replacement_count) =
                    story_core::replace_selected_matches_with_locale(
                        &target.original,
                        &target.pattern,
                        &target.replacement,
                        target.options,
                        &target.selected_matches,
                        &target.language_tag,
                        target.accent_sensitive,
                    )?;
                let mut applied_target = target.clone();
                let buffer = state.editor.get_buffer(&format!("scene:{}", target.scene));
                applied_target.original = if buffer.is_some_and(|buffer| buffer.dirty) {
                    manuscript_storage_text(&target.original, &state.editor_preferences.line_ending)
                } else {
                    disk_originals
                        .get(&target.scene)
                        .ok_or("replacement source snapshot is missing")?
                        .clone()
                };
                applied_target.proposed = if buffer.is_some() {
                    manuscript_storage_text(&proposed, &state.editor_preferences.line_ending)
                } else {
                    proposed
                };
                applied_target.replacements = replacement_count;
                prepared.push(applied_target);
            }
            if prepared.is_empty() {
                state.find_replace_state.set_pending_targets(None);
                state.message = "No replacements selected; manuscript unchanged".into();
                return Ok(true);
            }
            let operation_id = uuid::Uuid::new_v4().to_string();
            for target in &prepared {
                if state
                    .editor
                    .get_buffer(&format!("scene:{}", target.scene))
                    .is_some_and(|buffer| buffer.dirty)
                {
                    state.app.create_snapshot_from_text(
                        target.scene,
                        "Before scoped replacement (unsaved text)",
                        &target.original,
                        &target.expected_hash,
                    )?;
                }
            }
            if state.app.project_root().join(".git").exists() {
                state
                    .app
                    .git_snapshot(&format!("Before scoped replace {operation_id}"))?;
            }
            let recovery = ReplaceRecoveryFile {
                version: 1,
                operation_id: operation_id.clone(),
                entries: prepared
                    .iter()
                    .map(|target| ReplaceRecoveryEntry {
                        scene_id: target.scene,
                        title: target.title.clone(),
                        original: disk_originals
                            .get(&target.scene)
                            .expect("prepared replacement must have a disk snapshot")
                            .clone(),
                        expected_hash: target.expected_hash.clone(),
                        proposed: target.proposed.clone(),
                    })
                    .collect(),
            };
            let recovery_path = persist_replace_recovery(state.app.project_root(), &recovery)?;
            let mut applied: Vec<(ReplaceTarget, String)> = Vec::new();
            for applied_target in prepared.iter().cloned() {
                match state.app.save_scene_text(
                    applied_target.scene,
                    Some(&applied_target.expected_hash),
                    &applied_target.proposed,
                ) {
                    Ok(new_hash) => applied.push((applied_target, new_hash)),
                    Err(error) => {
                        let mut rollback_errors = Vec::new();
                        let original = disk_originals
                            .get(&applied_target.scene)
                            .expect("failed replacement must have a disk snapshot");
                        match state.app.load_scene_text(applied_target.scene) {
                            Ok((current, hash))
                                if current == *original && hash == applied_target.expected_hash => {
                            }
                            Ok((current, hash)) if current == applied_target.proposed => {
                                if let Err(rollback) = state.app.save_scene_text(
                                    applied_target.scene,
                                    Some(&hash),
                                    original,
                                ) {
                                    rollback_errors
                                        .push(format!("{}: {rollback}", applied_target.title));
                                }
                            }
                            Ok(_) => rollback_errors.push(format!(
                                "{}: failed write changed unexpectedly",
                                applied_target.title
                            )),
                            Err(inspect) => rollback_errors.push(format!(
                                "{}: failed write state needs recovery: {inspect}",
                                applied_target.title
                            )),
                        }
                        for (previous, new_hash) in applied.iter().rev() {
                            if let Err(rollback) = state.app.save_scene_text(
                                previous.scene,
                                Some(new_hash),
                                disk_originals
                                    .get(&previous.scene)
                                    .expect("applied replacement must have a disk snapshot"),
                            ) {
                                rollback_errors.push(format!("{}: {rollback}", previous.title));
                            }
                        }
                        state.find_replace_state.set_pending_targets(None);
                        if rollback_errors.is_empty() {
                            return Err(format!(
                                "replacement failed; earlier files were restored, and recovery was retained for reopening: {error}"
                            )
                            .into());
                        }
                        return Err(format!(
                            "replacement failed: {error}; rollback needs attention for {}; recovery was retained for reopening",
                            rollback_errors.join(", ")
                        )
                        .into());
                    }
                }
            }
            let replacements = prepared
                .iter()
                .map(|target| target.replacements)
                .sum::<usize>();
            let changed_files = prepared.len();
            let undo_entries = prepared
                .iter()
                .map(|target| {
                    let after_hash = applied
                        .iter()
                        .find(|(applied_target, _)| applied_target.scene == target.scene)
                        .map(|(_, hash)| hash.clone())
                        .ok_or("applied replacement is missing its new content hash")?;
                    Ok(ReplaceUndoEntry {
                        scene_id: target.scene,
                        title: target.title.clone(),
                        before: target.original.clone(),
                        after: target.proposed.clone(),
                        after_hash,
                    })
                })
                .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
            persist_replace_undo(
                state.app.project_root(),
                &ReplaceUndoFile {
                    version: 1,
                    operation_id: operation_id.clone(),
                    entries: undo_entries,
                },
            )?;
            remove_replace_recovery(&recovery_path)?;
            for (target, hash) in &applied {
                let buffer_key = format!("scene:{}", target.scene);
                if let Some(buffer) = state.editor.get_buffer_mut(&buffer_key) {
                    buffer.replace_lines(manuscript_editor_lines(&target.proposed));
                    buffer.saved_hash = hash.clone();
                    buffer.dirty = false;
                    buffer.undo_stack.clear();
                    buffer.redo_stack.clear();
                }
            }
            state.find_replace_state.set_pending_targets(None);
            state.message =
                format!("Applied {replacements} replacement(s) to {changed_files} scene(s)");
        } else if let Some(substitution) = parse_ex_substitution(cmd)? {
            state.execute_ex_substitution(substitution)?;
        } else if let Some(rest) = cmd.strip_prefix("replace ") {
            state.search_locations.clear();
            state.search_result_rows.clear();
            let (head, replacement) = rest
                .split_once(" => ")
                .ok_or("use replace MODE current|all PATTERN => REPLACEMENT")?;
            let mut parts = head.splitn(3, ' ');
            let mode = parse_find_mode(parts.next().ok_or("missing replace mode")?)?;
            let scope = parts.next().ok_or("missing replace scope")?;
            let pattern = parts.next().ok_or("missing replace pattern")?;
            if scope == "open" && state.focused_assembly_draft_id().is_some() {
                return Err(
                    "save and close the assembly buffer before replacing scene text".into(),
                );
            }
            let scenes = state.scenes_for_scope(scope)?;
            if scenes.len() > 1 {
                return Err(
                    "multi-scene replacement requires replace-preview followed by replace-apply; no files were changed"
                        .into(),
                );
            }
            let mut changed = 0usize;
            let mut replacements = 0usize;
            for record in scenes {
                let (text, hash) = state.find_scope_text(record.scene.id, scope)?;
                let (updated, count) =
                    story_core::replace_matches(&text, pattern, replacement, mode)?;
                if count != 0 {
                    let buffer_key = format!("scene:{}", record.scene.id);
                    let buffer = state.editor.get_buffer(&buffer_key);
                    let disk_text = if buffer.is_some() {
                        manuscript_storage_text(&updated, &state.editor_preferences.line_ending)
                    } else {
                        updated
                    };
                    if buffer.is_some_and(|buffer| buffer.dirty) {
                        let before =
                            manuscript_storage_text(&text, &state.editor_preferences.line_ending);
                        state.app.create_snapshot_from_text(
                            record.scene.id,
                            "Before replacement (unsaved text)",
                            &before,
                            &hash,
                        )?;
                    }
                    let saved_hash =
                        state
                            .app
                            .save_scene_text(record.scene.id, Some(&hash), &disk_text)?;
                    changed += 1;
                    replacements += count;
                    if state.editor.get_buffer(&buffer_key).is_some() {
                        state.editor.seed_loaded_buffer(
                            buffer_key.clone(),
                            manuscript_editor_lines(&disk_text),
                        );
                        state.editor.mark_saved(&buffer_key, saved_hash);
                    }
                }
            }
            state.message = format!("Replaced {replacements} occurrence(s) in {changed} scene(s)");
        } else {
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn navigate_search_match(
        &mut self,
        forward: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pane_id = self.pane_states.focused_id();
        let continuous = self
            .pane_states
            .get(pane_id)
            .and_then(|pane| pane.continuous_edit.as_ref())
            .cloned();
        if let Some(view) = continuous.filter(|view| !view.find_matches.is_empty()) {
            let index = if forward {
                (view.find_index + 1) % view.find_matches.len()
            } else {
                (view.find_index + view.find_matches.len() - 1) % view.find_matches.len()
            };
            let matched = view.find_matches[index].clone();
            let source = self
                .editor
                .get_buffer(&matched.source_key)
                .ok_or("continuous search source is no longer loaded")?;
            let text = source.lines().join("\n");
            if search_source_fingerprint(&text) != matched.fingerprint {
                return Err(
                    "Continuous search results are stale; run the search again before navigating"
                        .into(),
                );
            }
            editor_position_from_byte(&text, matched.start)
                .ok_or("continuous search start no longer aligns with manuscript UTF-8")?;
            let end = editor_position_from_byte(&text, matched.end)
                .ok_or("continuous search end no longer aligns with manuscript UTF-8")?;
            let scene_id = matched
                .source_key
                .strip_prefix("scene:")
                .and_then(|identity| uuid::Uuid::parse_str(identity).ok())
                .map(SceneId);
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.source_key = matched.source_key.clone();
                pane.scene_id = scene_id;
                pane.shared_scene = scene_id.is_some();
                pane.cursor = end;
                pane.editor_selection = None;
                if let Some(context) = pane.continuous_edit.as_mut() {
                    context.selection_anchor = Some(pane_registry::ContinuousSelectionAnchor {
                        source_key: matched.source_key.clone(),
                        byte_offset: matched.start,
                    });
                    context.find_index = index;
                }
            }
            self.cursor = end;
            self.editor_selection = None;
            self.search_result_rows.truncate(view.find_matches.len());
            self.ensure_editor_cursor_visible_for_buffer(&matched.source_key);
            let title = view
                .sources
                .iter()
                .find(|source| source.key == matched.source_key)
                .map(|source| source.title.as_str())
                .unwrap_or("manuscript document");
            self.message = format!(
                "Continuous match {}/{} · {title}",
                index + 1,
                view.find_matches.len()
            );
            return Ok(());
        }
        if self.search_locations.is_empty() {
            self.message = "No active find results".into();
            return Ok(());
        }
        let index = if forward {
            (self.search_location_index + 1) % self.search_locations.len()
        } else {
            (self.search_location_index + self.search_locations.len() - 1)
                % self.search_locations.len()
        };
        let (scene, start, end, fingerprint) = self.search_locations[index];
        if self
            .find_replace_state
            .panel()
            .is_some_and(|panel| panel.scope == "open")
            && let Some(draft_id) = self.focused_assembly_draft_id()
        {
            let buffer_id = format!("assembly-draft:{draft_id}");
            let assembled = self
                .editor
                .get_buffer(&buffer_id)
                .ok_or("open assembly buffer is not loaded")?
                .join("\n");
            let marker = assembly_scene_marker(draft_id, scene);
            let marker_start = assembled
                .find(&marker)
                .ok_or("search result scene marker is missing from the open assembly")?;
            let body_start = marker_start + marker.len() + 1;
            let body = self.find_scope_text(scene, "open")?.0;
            if search_source_fingerprint(&body) != fingerprint
                || assembled
                    .get(body_start..)
                    .is_none_or(|text| !text.starts_with(&body))
            {
                return Err(
                    "Search results are stale; run the search again before navigating".into(),
                );
            }
            let start_position = editor_position_from_byte(&assembled, body_start + start)
                .ok_or("assembly search start no longer aligns with manuscript UTF-8")?;
            let end_position = editor_position_from_byte(&assembled, body_start + end)
                .ok_or("assembly search end no longer aligns with manuscript UTF-8")?;
            self.cursor = end_position;
            self.editor_selection = Some(start_position);
            self.search_location_index = index;
            self.message = format!(
                "Search result in {}",
                self.app.get_scene(scene)?.scene.title
            );
            return Ok(());
        }
        let buffer_key = format!("scene:{scene}");
        let cached = self.editor.get_buffer(&buffer_key);
        let was_unloaded = cached.is_none();
        let source = if let Some(buffer) = cached {
            buffer.join("\n")
        } else {
            self.app.load_scene_text(scene)?.0.replace("\r\n", "\n")
        };
        if search_source_fingerprint(&source) != fingerprint {
            return Err("Search results are stale; run the search again before navigating".into());
        }
        if self.focused_scene_id() != Some(scene) || self.editor.get_buffer(&buffer_key).is_none() {
            self.open_scene(scene)?;
        }
        if was_unloaded {
            let opened = self
                .editor
                .get_buffer(&buffer_key)
                .ok_or("search result scene buffer is not loaded")?
                .join("\n");
            if search_source_fingerprint(&opened) != fingerprint {
                return Err(
                    "Search results are stale; run the search again before navigating".into(),
                );
            }
        }
        let (start_row, start_col) = editor_position_from_byte(&source, start)
            .ok_or("match no longer aligns with manuscript UTF-8")?;
        let (end_row, end_col) = editor_position_from_byte(&source, end)
            .ok_or("match no longer aligns with manuscript UTF-8")?;
        self.search_location_index = index;
        self.editor_selection = Some((start_row, start_col));
        self.move_cursor(end_row, end_col, true);
        self.switch(Workspace::Editor);
        self.message = format!(
            "Match {}/{}",
            self.search_location_index + 1,
            self.search_locations.len()
        );
        Ok(())
    }
}
