use super::*;

impl AppState {
    pub(super) fn run_find_panel_search(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let panel = self
            .find_panel
            .as_ref()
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
        if let Some(panel) = self.find_panel.as_mut() {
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
        if let Some(panel) = self.find_panel.as_mut() {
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
        self.find_panel = Some(FindPanel {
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
        let Some(targets) = self.pending_replace.as_ref() else {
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
                *target == self.replace_preview_target && *matched == self.replace_preview_match
            })
            .unwrap_or(0);
        let next = if forward {
            (current + 1) % positions.len()
        } else {
            (current + positions.len() - 1) % positions.len()
        };
        (self.replace_preview_target, self.replace_preview_match) = positions[next];
        self.update_replace_preview_scroll();
    }
    pub(super) fn update_replace_preview_scroll(&mut self) {
        let Some(target) = self
            .pending_replace
            .as_ref()
            .and_then(|targets| targets.get(self.replace_preview_target))
        else {
            return;
        };
        let ranges = replace_preview_match_ranges(target);
        let Some(active) = ranges.get(self.replace_preview_match) else {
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
        let Some(target) = self
            .pending_replace
            .as_mut()
            .and_then(|targets| targets.get_mut(self.replace_preview_target))
        else {
            return;
        };
        let Some(selected) = target.selected_matches.get_mut(self.replace_preview_match) else {
            return;
        };
        *selected = !*selected;
        let is_selected = *selected;
        target.selected_file = target.selected_matches.iter().any(|selected| *selected);
        self.message = format!(
            "Match {} {} in the review",
            self.replace_preview_match + 1,
            if is_selected { "selected" } else { "skipped" }
        );
    }
    pub(super) fn toggle_replace_preview_file(&mut self) {
        let Some(target) = self
            .pending_replace
            .as_mut()
            .and_then(|targets| targets.get_mut(self.replace_preview_target))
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
        if let Some(panel) = self.find_panel.as_ref()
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
            self.pending_replace = None;
            self.message = "Preview: no replacements found; manuscript unchanged".into();
        } else {
            let target_count = targets.len();
            self.pending_replace = Some(targets);
            self.replace_preview_target = 0;
            self.replace_preview_match = 0;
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
            .find_panel
            .as_ref()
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
            self.message = "No match with the selected formatting in the current scene".into();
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
