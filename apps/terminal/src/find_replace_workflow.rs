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
}
