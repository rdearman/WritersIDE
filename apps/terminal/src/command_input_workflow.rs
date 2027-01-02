use super::*;

impl AppState {
    pub(super) fn command(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let outline_detail_context = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Outline)
            .map(|pane| (pane.outline_detail_focused, pane.outline_detail_field));
        let mode = self.mode.take();
        if mode == Some('Y') {
            self.command_input.finish_edit();
        }
        let prompt = std::mem::take(&mut self.prompt);
        let cmd = if mode == Some('Y') {
            prompt
        } else {
            prompt.trim().to_owned()
        };
        self.command_input.clear_hidden_command_prefix();
        if mode == Some('E')
            && let Some(mut pending) = self.document_insertion_state.take_publication_replacement()
        {
            match pending.stage {
                PublicationReplacementInputStage::Pattern => {
                    if cmd.trim().is_empty() {
                        self.document_insertion_state
                            .set_publication_replacement(pending);
                        self.mode = Some('E');
                        self.message =
                            "Find pattern cannot be empty · enter a pattern or Esc cancels".into();
                        return Ok(());
                    }
                    pending.rule.pattern = cmd;
                    pending.stage = PublicationReplacementInputStage::Replacement;
                    self.prompt = pending.rule.replacement.clone();
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.mode = Some('E');
                    self.message =
                        "Enter replacement text · Enter saves this rule · Esc cancels".into();
                    self.document_insertion_state
                        .set_publication_replacement(pending);
                    return Ok(());
                }
                PublicationReplacementInputStage::Replacement => {
                    pending.rule.replacement = cmd;
                    let mut recipe = self.app.get_compile_configuration(&pending.profile)?;
                    if let Some(index) = pending.existing_index {
                        if index >= recipe.presentation.replacement_rules.len() {
                            self.message =
                                "Publication rule changed elsewhere · no update was saved".into();
                            return Ok(());
                        }
                        recipe.presentation.replacement_rules[index] = pending.rule;
                    } else {
                        recipe.presentation.replacement_rules.push(pending.rule);
                    }
                    if let Err(error) = self
                        .app
                        .update_compile_configuration(&pending.profile, &recipe)
                    {
                        self.message = format!("Publication replacement was not saved: {error}");
                        self.open_publication_replacement_manager(&pending.profile)?;
                        return Ok(());
                    }
                    self.open_publication_replacement_manager(&pending.profile)?;
                    self.message = format!(
                        "Publication replacement saved in {} · source manuscript unchanged",
                        pending.profile
                    );
                    return Ok(());
                }
            }
        }
        if mode == Some('i') {
            self.set_picture_alt_text(&cmd);
            return Ok(());
        }
        if mode == Some('t') {
            match parse_table_dimensions(&cmd) {
                Ok((rows, columns)) => self.insert_table_with_dimensions(rows, columns)?,
                Err(error) => {
                    self.mode = Some('t');
                    self.prompt = cmd;
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.message = format!("{error} · table unchanged");
                }
            }
            return Ok(());
        }
        if mode == Some('G') {
            self.finish_group_outline_items(&cmd)?;
            return Ok(());
        }
        if mode == Some('#') {
            match cmd.to_ascii_uppercase().as_str() {
                "MERGE" => self.confirm_merge_selected_scenes(false)?,
                "KEEP FIRST" => self.confirm_merge_selected_scenes(true)?,
                _ => {
                    self.mode = Some('#');
                    self.prompt = cmd;
                    self.prompt_cursor = self.prompt.len();
                    self.message =
                        "Merge cancelled · enter MERGE or KEEP FIRST to confirm, or press Esc"
                            .into();
                }
            }
            return Ok(());
        }
        if mode == Some('S') {
            if cmd.trim().is_empty() {
                self.mode = Some('S');
                self.prompt = cmd;
                self.prompt_cursor = self.prompt.len();
                self.message =
                    "Scene not split · enter a title for the new Scene or press Esc to cancel"
                        .into();
                return Ok(());
            }
            let Some(pending) = self.scene_split.take() else {
                self.message = "Scene split cancelled · no pending document operation".into();
                return Ok(());
            };
            let result = self.app.split_scene_document(
                pending.scene_id,
                &pending.expected_hash,
                pending.split_byte,
                &cmd,
                &pending.prefix,
                &pending.suffix,
            );
            let (created, prefix_hash, _suffix_hash) = match result {
                Ok(result) => result,
                Err(error) => {
                    self.scene_split.start(pending);
                    self.mode = Some('S');
                    self.prompt = cmd;
                    self.prompt_cursor = self.prompt.len();
                    self.message =
                        format!("Scene was not split: {error} · correct the title or cancel");
                    return Ok(());
                }
            };
            let source_buffer_id = format!("scene:{}", pending.scene_id);
            let prefix_lines = manuscript_editor_lines(&pending.prefix);
            if let Some(buffer) = self.editor.get_buffer_mut(&source_buffer_id) {
                buffer.replace_lines(prefix_lines.clone());
                buffer.undo_stack.clear();
                buffer.redo_stack.clear();
            }
            self.editor.mark_saved(&source_buffer_id, prefix_hash);
            let final_row = prefix_lines.len().saturating_sub(1);
            let final_column = prefix_lines
                .last()
                .map(|line| line.graphemes(true).count())
                .unwrap_or(0);
            for pane in self.pane_states.panes_mut() {
                if pane.source_key == source_buffer_id {
                    pane.cursor = (final_row, final_column);
                    pane.editor_selection = None;
                    pane.selection_anchor = None;
                    pane.text_selection_anchor = None;
                    pane.scroll = pane.scroll.min(final_row);
                }
            }
            self.refresh()?;
            self.open_scene(created)?;
            self.mode = None;
            self.prompt.clear();
            self.prompt_selection_anchor = None;
            self.message = format!(
                "Split Scene into two adjacent documents · created “{}”",
                cmd.trim()
            );
            return Ok(());
        }
        if mode == Some('Y') {
            if self.workspace == Workspace::Characters
                && self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused)
            {
                return self.save_focused_character_detail_text(&cmd);
            }
            if self.custom_metadata_state.pending_scene_value().is_some() {
                return self.save_pending_long_custom_field(&cmd);
            }
            let synopsis = if cmd.trim().is_empty() {
                String::new()
            } else {
                cmd
            };
            if self.workspace == Workspace::Outline && !self.selected_scenes.is_empty() {
                let scenes = self.selected_scenes.iter().copied().collect::<Vec<_>>();
                self.app.update_scene_synopses(&scenes, &synopsis)?;
                self.refresh()?;
                if let Some(scene_id) = scenes.first().copied() {
                    self.select_scene_in_current_outliner(scene_id);
                }
                self.message = format!("Saved synopsis for {} selected scenes", scenes.len());
                self.prompt_selection_anchor = None;
                return Ok(());
            }
            if let Some(scene_id) = selected_scene_for_focused_pane(self) {
                let mut scene = self.app.get_scene(scene_id)?.scene;
                scene.synopsis = synopsis;
                self.app.update_scene_metadata(&scene)?;
                self.refresh()?;
                self.select_scene_in_current_outliner(scene_id);
                if let Some(pane) = self
                    .focused_registered_pane_mut()
                    .filter(|pane| pane.workspace == Workspace::Outline)
                {
                    pane.outline_detail_focused = true;
                    pane.outline_detail_field =
                        outline_detail_context.map(|(_, field)| field).unwrap_or(5);
                }
                self.message = format!("Saved synopsis for ‘{}’", scene.title);
            } else if let Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) =
                outline_rows(self).get(self.selected).cloned()
            {
                let node = self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == id)
                    .ok_or("selected outline item is no longer available")?;
                self.app.update_structural_node_synopsis(id, &synopsis)?;
                self.refresh()?;
                if let Some(pane) = self
                    .focused_registered_pane_mut()
                    .filter(|pane| pane.workspace == Workspace::Outline)
                {
                    pane.outline_detail_focused = true;
                    pane.outline_detail_field =
                        outline_detail_context.map(|(_, field)| field).unwrap_or(2);
                }
                self.message = format!("Saved synopsis for ‘{}’", node.title);
            } else {
                self.message =
                    "Synopsis was not saved because its outline item is unavailable".into();
            }
            self.prompt_selection_anchor = None;
            return Ok(());
        }
        if matches!(mode, Some('A' | 'G' | 'O'))
            && self.workspace == Workspace::Outline
            && !self.selected_scenes.is_empty()
        {
            let scenes = self.selected_scenes.iter().copied().collect::<Vec<_>>();
            let field = match mode {
                Some('A') => "purpose",
                Some('G') => "goal",
                Some('O') => "outcome",
                _ => unreachable!(),
            };
            let result = match field {
                "purpose" => self.app.update_scene_purposes(&scenes, &cmd),
                "goal" => self.app.update_scene_goals(&scenes, &cmd),
                "outcome" => self.app.update_scene_outcomes(&scenes, &cmd),
                _ => unreachable!(),
            };
            match result {
                Ok(()) => {
                    self.refresh()?;
                    self.message = format!("Saved {field} for {} selected scenes", scenes.len());
                }
                Err(error) => {
                    self.message = format!("{field} was not changed for selected scenes: {error}");
                }
            }
            return Ok(());
        }
        if mode == Some('Q')
            && !self.selected_scenes.is_empty()
            && self.workspace == Workspace::Outline
        {
            let target = match cmd.trim() {
                "" => None,
                value => match value.parse::<u64>() {
                    Ok(words) => Some(words),
                    Err(_) => {
                        self.mode = Some('Q');
                        self.prompt = cmd;
                        self.prompt_cursor = grapheme_count(&self.prompt);
                        self.message =
                            "Planned words must be a non-negative whole number; unchanged".into();
                        return Ok(());
                    }
                },
            };
            let scenes = self.selected_scenes.iter().copied().collect::<Vec<_>>();
            match self.app.update_scene_target_words(&scenes, target) {
                Ok(()) => {
                    self.refresh()?;
                    self.message = target.map_or_else(
                        || format!("Cleared planned words for {} selected scenes", scenes.len()),
                        |words| {
                            format!(
                                "Set planned words to {words} for {} selected scenes",
                                scenes.len()
                            )
                        },
                    );
                }
                Err(error) => {
                    self.message =
                        format!("Planned words were not changed for the selected scenes: {error}");
                }
            }
            return Ok(());
        }
        if mode == Some('Q')
            && self.workspace == Workspace::Outline
            && self
                .focused_registered_pane()
                .filter(|pane| pane.workspace == Workspace::Outline)
                .and_then(|pane| {
                    outline_rows_for_pane(self, pane)
                        .get(pane.selected)
                        .cloned()
                })
                .or_else(|| outline_rows(self).get(self.selected).cloned())
                .is_some_and(|row| !matches!(row, OutlineRow::Scene(_)))
        {
            let target = match cmd.trim() {
                "" => None,
                value => match value.parse::<u64>() {
                    Ok(words) => Some(words),
                    Err(_) => {
                        self.mode = Some('Q');
                        self.prompt = cmd;
                        self.prompt_cursor = grapheme_count(&self.prompt);
                        self.message =
                            "Planned words must be a non-negative whole number; unchanged".into();
                        return Ok(());
                    }
                },
            };
            let selected_row = self
                .focused_registered_pane()
                .filter(|pane| pane.workspace == Workspace::Outline)
                .and_then(|pane| {
                    outline_rows_for_pane(self, pane)
                        .get(pane.selected)
                        .cloned()
                })
                .or_else(|| outline_rows(self).get(self.selected).cloned());
            if let Some(OutlineRow::Book(id)) = selected_row.clone() {
                self.app
                    .set_word_budget_target(story_core::WordBudgetOwner::Book(id), target)?;
                self.refresh()?;
                self.message = target.map_or_else(
                    || "Cleared Book word target".into(),
                    |words| format!("Book word target set to {words}"),
                );
                return Ok(());
            }
            let Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) =
                selected_row
            else {
                self.message =
                    "Planned words were not saved because the outline item is unavailable".into();
                return Ok(());
            };
            let title = self
                .app
                .list_structural_nodes()?
                .into_iter()
                .find(|node| node.id == id)
                .map(|node| node.title)
                .unwrap_or_else(|| "selected item".into());
            self.app.update_structural_node_target_words(id, target)?;
            self.refresh()?;
            self.message = target.map_or_else(
                || format!("Cleared planned words for ‘{title}’"),
                |words| format!("Planned words for ‘{title}’ set to {words}"),
            );
            return Ok(());
        }
        if mode == Some('v') {
            let result = if cmd.is_empty() {
                Err("enter a view name, or press Esc to cancel".into())
            } else {
                self.save_named_outliner_view(&cmd)
                    .map(|()| format!("Saved Outliner view “{}”", cmd.trim()))
            };
            self.message = match result {
                Ok(message) => message,
                Err(error) => format!("Outliner view was not saved: {error}"),
            };
            return Ok(());
        }
        if mode == Some('g') {
            if cmd.is_empty() {
                self.message = "Enter a name for the scene query; no query was saved".into();
            } else {
                self.open_save_scene_query_filter_picker(&cmd)?;
            }
            return Ok(());
        }
        if mode == Some('a') {
            if self.scene_query_builder.name().is_none() {
                self.message = "Scene-query creation expired · no query was saved".into();
                return Ok(());
            }
            if cmd.trim().is_empty() {
                self.mode = Some('a');
                self.message = if self.scene_query_builder.custom_field().is_some() {
                    "Enter a value for the selected custom metadata field · no query was saved"
                        .into()
                } else {
                    "Enter non-empty text to find in scenes · no query was saved".into()
                };
            } else {
                let filter = if let Some(field_id) = self.scene_query_builder.custom_field() {
                    let Some(definition) = self
                        .app
                        .list_custom_field_definitions()?
                        .into_iter()
                        .find(|field| field.id == field_id)
                    else {
                        self.scene_query_builder.clear_custom_field();
                        self.message =
                            "The selected metadata field no longer exists · no query was saved"
                                .into();
                        return Ok(());
                    };
                    match definition.field_type {
                        story_core::FieldType::Text
                        | story_core::FieldType::LongText
                        | story_core::FieldType::DateTime => {
                            story_core::SceneQueryFilter::CustomMetadataTextContains {
                                field_id,
                                text: cmd.trim().to_owned(),
                            }
                        }
                        story_core::FieldType::Enum => {
                            let value = match custom_field_value_from_input(
                                self,
                                &definition,
                                cmd.trim(),
                            ) {
                                Ok(value) => value,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid choice for ‘{}’: {error} · try again or Esc to cancel",
                                        definition.name
                                    );
                                    return Ok(());
                                }
                            };
                            story_core::SceneQueryFilter::CustomMetadataEquals { field_id, value }
                        }
                        story_core::FieldType::Integer | story_core::FieldType::Decimal => {
                            let (comparison, operand) = match parse_custom_numeric_query_operand(
                                cmd.trim(),
                            ) {
                                Ok(parsed) => parsed,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid numeric query: {error} · try again or Esc to cancel"
                                    );
                                    return Ok(());
                                }
                            };
                            let value = match custom_field_value_from_input(
                                self,
                                &definition,
                                operand,
                            ) {
                                Ok(value) => value,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid value for ‘{}’: {error} · try again or Esc to cancel",
                                        definition.name
                                    );
                                    return Ok(());
                                }
                            };
                            story_core::SceneQueryFilter::CustomMetadataNumberCompare {
                                field_id,
                                comparison,
                                value,
                            }
                        }
                        _ => {
                            let value = match custom_field_value_from_input(
                                self,
                                &definition,
                                cmd.trim(),
                            ) {
                                Ok(value) => value,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid value for ‘{}’: {error} · try again or Esc to cancel",
                                        definition.name
                                    );
                                    return Ok(());
                                }
                            };
                            story_core::SceneQueryFilter::CustomMetadataEquals { field_id, value }
                        }
                    }
                } else {
                    story_core::SceneQueryFilter::TextContains(cmd.trim().to_owned())
                };
                self.finish_save_scene_query(filter)?;
            }
            return Ok(());
        }
        if matches!(mode, Some('L' | 'l')) {
            let result = if cmd.is_empty() {
                Err("Enter a layout name, or press Esc to cancel".into())
            } else if mode == Some('L') {
                self.save_named_window_layout(&cmd)
                    .map(|()| format!("Saved window layout “{}”", cmd.trim()))
            } else {
                self.load_named_window_layout(&cmd)
                    .map(|()| format!("Loaded window layout “{}”", cmd.trim()))
            };
            self.message = match result {
                Ok(message) => message,
                Err(error) => format!("Window layout was not changed: {error}"),
            };
            return Ok(());
        }
        if mode == Some('Z') {
            return self.apply_selected_spelling_replacement(&cmd);
        }
        if mode == Some('D') {
            return self.handle_scene_custom_field_definition_input(&cmd);
        }
        if mode == Some('E') {
            if self
                .document_insertion_state
                .semantic_index_entry()
                .is_some()
            {
                return self.save_semantic_index_entry(&cmd);
            }
            if self.scene_association_state.creation().is_some() {
                return self.finish_scene_association_creation(&cmd);
            }
            if let Some(field) = self.document_insertion_state.take_book_publication_field() {
                if field == BookPublicationField::QuickCompileFormat {
                    let Some(format) = story_document::CompileFormat::parse(cmd.trim()) else {
                        self.document_insertion_state
                            .set_book_publication_field(field);
                        self.mode = Some('E');
                        self.prompt = cmd;
                        self.message = "Unsupported Compile format · enter EPUB, DOCX, Markdown, or another supported format; no setting changed".into();
                        return Ok(());
                    };
                    self.app
                        .set_project_setting("quick_compile_format", format.extension())?;
                    if let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id()) {
                        pane.outline_detail_focused = true;
                        pane.outline_detail_field = 4;
                    }
                    self.refresh()?;
                    self.message = format!("Quick Compile format set to {}", format.extension());
                    self.save_session()?;
                    return Ok(());
                }
                let mut project = self.app.get_project()?;
                match field {
                    BookPublicationField::Title if cmd.trim().is_empty() => {
                        self.document_insertion_state
                            .set_book_publication_field(field);
                        self.mode = Some('E');
                        self.prompt = cmd;
                        self.message =
                            "Book title cannot be empty · enter a title or Esc to cancel".into();
                        return Ok(());
                    }
                    BookPublicationField::Title => project.title = cmd.trim().to_owned(),
                    BookPublicationField::Author => project.author = cmd.trim().to_owned(),
                    BookPublicationField::Genre => project.genre = cmd.trim().to_owned(),
                    BookPublicationField::QuickCompileFormat => unreachable!("handled above"),
                }
                if let Err(error) = self.app.update_project_publication_details(
                    &project.title,
                    &project.author,
                    &project.genre,
                ) {
                    self.document_insertion_state
                        .set_book_publication_field(field);
                    self.mode = Some('E');
                    self.prompt = cmd;
                    self.message =
                        format!("Book details were not saved: {error} · correct and retry");
                    return Ok(());
                }
                let (detail_field, label) = match field {
                    BookPublicationField::Title => (0, "title"),
                    BookPublicationField::Author => (1, "author"),
                    BookPublicationField::Genre => (2, "genre"),
                    BookPublicationField::QuickCompileFormat => unreachable!("handled above"),
                };
                let focused_id = self.pane_states.focused_id();
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.outline_detail_focused = true;
                    pane.outline_detail_field = detail_field;
                }
                self.refresh()?;
                self.message = format!("Book {label} saved");
                self.save_session()?;
                return Ok(());
            }
            if let Some((owner, field_id)) = self.custom_metadata_state.pending_owner_value() {
                let definition = self
                    .app
                    .custom_field_values_for_owner(owner)?
                    .into_iter()
                    .find(|(definition, _)| definition.id == field_id)
                    .map(|(definition, _)| definition);
                let Some(definition) = definition else {
                    self.custom_metadata_state.set_owner_value(None);
                    self.message =
                        "Custom metadata field is no longer available · unchanged".into();
                    return Ok(());
                };
                let value = match custom_field_value_from_input(self, &definition, &cmd) {
                    Ok(value) => value,
                    Err(error) => {
                        self.custom_metadata_state
                            .set_owner_value(Some((owner, field_id)));
                        self.mode = Some('E');
                        self.prompt = cmd;
                        self.message = format!("{} · correct the value and press Enter", error);
                        return Ok(());
                    }
                };
                if let Err(error) = self.app.set_custom_field_for_owner(owner, field_id, &value) {
                    self.custom_metadata_state
                        .set_owner_value(Some((owner, field_id)));
                    self.mode = Some('E');
                    self.prompt = cmd;
                    self.message = format!("Value was not saved: {error} · correct it and retry");
                    return Ok(());
                }
                self.custom_metadata_state.set_owner_value(None);
                self.refresh()?;
                self.message = format!("{} saved", definition.name);
                return Ok(());
            }
            let Some((scene_id, field_id)) = self.custom_metadata_state.pending_scene_value()
            else {
                self.message = "Custom metadata editor expired · no value changed".into();
                return Ok(());
            };
            let definition = match self.app.scene_custom_field_values(scene_id).map(|fields| {
                fields
                    .into_iter()
                    .find(|(definition, _)| definition.id == field_id)
                    .map(|(definition, _)| definition)
            }) {
                Ok(Some(definition)) => definition,
                Ok(None) => {
                    self.custom_metadata_state.clear_scene_value();
                    self.message =
                        "Custom metadata field is no longer available · no value changed".into();
                    return Ok(());
                }
                Err(error) => {
                    self.custom_metadata_state.clear_scene_value();
                    self.message = format!("Custom metadata was not saved: {error}");
                    return Ok(());
                }
            };
            let value = match custom_field_value_from_input(self, &definition, &cmd) {
                Ok(value) => value,
                Err(error) => {
                    self.custom_metadata_state
                        .set_scene_value(Some((scene_id, field_id)));
                    self.mode = Some('E');
                    self.prompt = cmd;
                    self.message = format!("{} · correct the value and press Enter", error);
                    return Ok(());
                }
            };
            let targets = if self.custom_metadata_state.scene_value_targets().is_empty() {
                vec![scene_id]
            } else {
                self.custom_metadata_state.scene_value_targets().to_vec()
            };
            if let Err(error) = self
                .app
                .set_custom_field_for_scenes(&targets, field_id, &value)
            {
                self.custom_metadata_state
                    .set_scene_value(Some((scene_id, field_id)));
                self.mode = Some('E');
                self.prompt = cmd;
                self.message = format!("Value was not saved: {error} · correct it and retry");
                return Ok(());
            }
            self.custom_metadata_state.clear_scene_value();
            self.custom_metadata_state.clear_scene_value_targets();
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.message = if targets.len() == 1 {
                format!("{} saved", definition.name)
            } else {
                format!(
                    "{} saved for {} selected scenes",
                    definition.name,
                    targets.len()
                )
            };
            return Ok(());
        }
        if mode == Some('H') {
            if cmd.is_empty() {
                self.message = "Chapter not created · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            self.create_empty_chapter_at_selection(&cmd)?;
            return Ok(());
        }
        if mode == Some('P') {
            let title = cmd.trim();
            if title.is_empty() {
                self.message = "Section not created · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            self.create_section_at_selection(title)?;
            return Ok(());
        }
        if mode == Some('h') {
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                if cmd.is_empty() {
                    return Err("Chapter not created · enter a title or press Esc to cancel".into());
                }
                if focused_outline_row(self)
                    .or_else(|| outline_rows(self).get(self.selected).cloned())
                    .is_none()
                {
                    return Err("Select an outline item before adding a chapter".into());
                }
                self.create_empty_chapter_at_selection(&cmd)?;
                Ok(())
            })();
            if let Err(error) = result {
                self.message = error.to_string();
            }
            return Ok(());
        }
        if mode == Some('N') {
            if cmd.is_empty() {
                self.message = "Scene not created · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let (return_workspace, selected_card_chapter, selected_outline_row) = self
                .focused_registered_pane()
                .map(|pane| {
                    (
                        pane.workspace,
                        pane.selected_card_chapter,
                        (pane.workspace == Workspace::Outline)
                            .then(|| {
                                outline_rows_for_pane(self, pane)
                                    .get(pane.selected)
                                    .cloned()
                            })
                            .flatten(),
                    )
                })
                .unwrap_or((self.workspace, self.selected_card_chapter, None));
            let selected_scene = match (return_workspace, selected_outline_row.as_ref()) {
                (Workspace::Outline, Some(OutlineRow::Scene(id))) => Some(*id),
                (Workspace::Cards, _) => None,
                _ => selected_scene_for_focused_pane(self),
            };
            let mut selected_scene_anchor = selected_scene;
            if let Some(mut scene_id) = selected_scene_anchor {
                let mut scene = self.app.get_scene(scene_id)?;
                let mut visited = BTreeSet::new();
                while let Some(parent_scene) = scene.parent_scene_id {
                    if !visited.insert(scene_id) {
                        return Err("cannot insert a Scene from a cyclic Scene hierarchy".into());
                    }
                    scene_id = parent_scene;
                    scene = self.app.get_scene(scene_id)?;
                }
                selected_scene_anchor = Some(scene_id);
            }
            let selected_parent = match return_workspace {
                Workspace::Cards => selected_card_chapter.map(|(chapter, _)| chapter),
                Workspace::Outline => match selected_outline_row.as_ref() {
                    Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => {
                        Some(*id)
                    }
                    Some(OutlineRow::Scene(_)) => {
                        selected_scene_anchor.and_then(|id| self.app.get_scene(id).ok()?.chapter_id)
                    }
                    _ => None,
                },
                _ => selected_scene_anchor
                    .and_then(|scene| self.app.get_scene(scene).ok()?.chapter_id),
            };
            let selected_root_position = if let Some(id) = selected_scene_anchor {
                let scene = self.app.get_scene(id)?;
                if scene.chapter_id.is_none() && scene.position.is_some() {
                    Some(self.mixed_outline_position_after(
                        OutlineDestination::Book,
                        MixedOutlineSibling::Scene(id),
                    )?)
                } else {
                    None
                }
            } else if matches!(selected_outline_row, Some(OutlineRow::Book(_))) {
                Some(
                    self.app
                        .next_outline_item_position(story_storage::OutlineParent::Book)?,
                )
            } else {
                None
            };
            let created = if let Some(parent_scene) = selected_scene {
                let position =
                    self.next_mixed_outline_position(OutlineDestination::Scene(parent_scene))?;
                self.app
                    .create_scene_under_scene(parent_scene, &cmd, position)
            } else if let Some(parent) = selected_parent {
                let position = if let Some(anchor) = selected_scene_anchor.filter(|anchor| {
                    self.app
                        .get_scene(*anchor)
                        .is_ok_and(|scene| scene.chapter_id == Some(parent))
                }) {
                    self.mixed_outline_position_after(
                        OutlineDestination::Structural(parent),
                        MixedOutlineSibling::Scene(anchor),
                    )?
                } else {
                    self.app.next_outline_item_position(
                        story_storage::OutlineParent::Structural(parent),
                    )?
                };
                self.app.create_scene(parent, &cmd, position)
            } else if let Some(position) = selected_root_position {
                self.app.create_book_scene(&cmd, position)
            } else {
                self.app.create_unplaced_scene(&cmd)
            };
            match created {
                Ok(scene) => {
                    self.selected_card_chapter = None;
                    self.refresh()?;
                    self.workspace = if return_workspace == Workspace::Outline {
                        Workspace::Outline
                    } else {
                        Workspace::Cards
                    };
                    if return_workspace == Workspace::Outline
                        && let Some(parent) = selected_parent
                    {
                        self.reveal_outline_destination(OutlineDestination::Structural(parent))?;
                    }
                    self.select_scene_in_current_outliner(scene);
                    self.message = if let Some(parent) = selected_parent {
                        let parent_title = self
                            .app
                            .list_structural_nodes()?
                            .into_iter()
                            .find(|node| node.id == parent)
                            .map(|node| node.title)
                            .unwrap_or_else(|| "selected outline item".into());
                        format!("Created “{cmd}” in {parent_title}")
                    } else if selected_scene.is_some() {
                        let parent_title = selected_scene
                            .and_then(|parent| self.app.get_scene(parent).ok())
                            .map(|scene| scene.scene.title)
                            .unwrap_or_else(|| "selected Scene".into());
                        format!("Created “{cmd}” beneath Scene “{parent_title}”")
                    } else if selected_root_position.is_some() {
                        format!("Created “{cmd}” directly in the Book outline")
                    } else {
                        format!("Created “{cmd}” as Included · unplaced")
                    };
                }
                Err(error) => self.message = format!("Could not create scene: {error}"),
            }
            return Ok(());
        }
        if mode == Some('J') {
            if cmd.trim().is_empty() {
                self.message =
                    "Heading title unchanged · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let card_chapter = (self.workspace == Workspace::Cards)
                .then_some(self.selected_card_chapter)
                .flatten();
            let node_id = match card_chapter {
                Some((id, _)) => id,
                None => match outline_rows(self).get(self.selected) {
                    Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => *id,
                    _ => {
                        self.message = "Select a section or chapter in Outline first".into();
                        return Ok(());
                    }
                },
            };
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                self.app.rename_structural_node(node_id, &cmd)?;
                self.refresh()?;
                if self.workspace == Workspace::Cards {
                    self.selected_card_chapter = Some((node_id, card_chapter.unwrap().1));
                    self.message = format!("Renamed chapter to “{cmd}”");
                } else {
                    self.selected = outline_rows(self)
                        .iter()
                        .position(|row| {
                            matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == node_id)
                        })
                        .unwrap_or(0);
                    self.message = format!("Renamed heading to “{cmd}”");
                }
                Ok(())
            })();
            if let Err(error) = result {
                self.message = format!("Heading was not renamed: {error}");
            }
            return Ok(());
        }
        if mode == Some('U') {
            if cmd.trim().is_empty() {
                self.message =
                    "Document title unchanged · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let Some(OutlineRow::ContentUnit(id)) = outline_rows(self).get(self.selected).cloned()
            else {
                self.message =
                    "Selected document is no longer available · nothing was renamed".into();
                return Ok(());
            };
            self.app.rename_content_unit(id, cmd.trim())?;
            self.refresh()?;
            self.selected = outline_rows(self)
                .iter()
                .position(|row| *row == OutlineRow::ContentUnit(id))
                .unwrap_or(0);
            self.message = format!("Renamed document to ‘{}’", cmd.trim());
            return Ok(());
        }
        if mode == Some('I') {
            let Some(scene_id) = selected_scene_for_workspace(self) else {
                self.message = "Select a scene in the Outline first · chronology unchanged".into();
                return Ok(());
            };
            let Some((start, end)) = cmd.split_once('|') else {
                self.message = "Enter start | end; chronology unchanged".into();
                return Ok(());
            };
            let origin = self.app.chronology_preferences()?.calendar_origin;
            let (start, end) = match (
                parse_book_story_time(start.trim(), origin),
                parse_book_story_time(end.trim(), origin),
            ) {
                (Ok(start), Ok(end)) => (start, end),
                (Err(error), _) | (_, Err(error)) => {
                    self.message = format!("Chronology unchanged: {error}");
                    return Ok(());
                }
            };
            self.app.update_scene_story_time(scene_id, start, end)?;
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.mode = None;
            self.prompt.clear();
            self.message = "Scene chronology saved; Timeline and story clock recalculated".into();
            return Ok(());
        }
        if matches!(mode, Some('T' | 'Y' | 'A' | 'G' | 'O' | 'Q')) {
            let Some(scene_id) = selected_scene_for_workspace(self) else {
                self.message = "Select a scene in the Outline first · no scene was changed".into();
                return Ok(());
            };
            let target_words = if mode == Some('Q') {
                match cmd.trim() {
                    "" => None,
                    value => match value.parse::<u64>() {
                        Ok(words) => Some(words),
                        Err(_) => {
                            self.message =
                                "Word target must be a non-negative whole number; metadata unchanged"
                                    .into();
                            return Ok(());
                        }
                    },
                }
            } else {
                None
            };
            if mode == Some('T') && cmd.trim().is_empty() {
                self.message =
                    "Scene title unchanged · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                let mut scene = self.app.get_scene(scene_id)?.scene;
                let planning_field = match mode {
                    Some('A') => "purpose",
                    Some('G') => "goal",
                    Some('O') => "outcome",
                    Some('Q') => "target_words",
                    _ => "synopsis",
                };
                if mode == Some('T') {
                    scene.title = cmd.clone();
                } else if mode == Some('Q') {
                    scene.target_words = target_words;
                } else {
                    match planning_field {
                        "synopsis" => scene.synopsis = cmd.clone(),
                        "purpose" => scene.purpose = cmd.clone(),
                        "goal" => scene.goal = cmd.clone(),
                        "outcome" => scene.outcome = cmd.clone(),
                        _ => unreachable!(),
                    }
                }
                self.app.update_scene_metadata(&scene)?;
                self.refresh()?;
                self.select_scene_in_current_outliner(scene_id);
                self.message = if mode == Some('T') {
                    format!("Renamed scene to “{cmd}”")
                } else if mode == Some('Q') {
                    if let Some(words) = target_words {
                        format!("Scene word target set to {words}")
                    } else {
                        "Scene word target cleared".into()
                    }
                } else {
                    format!("Scene {planning_field} saved")
                };
                Ok(())
            })();
            if let Err(error) = result {
                self.message = format!("Scene was not changed: {error}");
            }
            return Ok(());
        }
        if mode == Some('n') {
            self.create_reading_selection("note", &cmd)?;
            return Ok(());
        }
        if mode == Some('/') {
            if self.workspace == Workspace::Characters {
                let selected_character = self
                    .focused_registered_pane()
                    .and_then(|pane| pane.character_search_restore_id.as_deref())
                    .and_then(|id| uuid::Uuid::parse_str(id).ok())
                    .map(story_core::CharacterId);
                if let Some(pane) = self.focused_registered_pane_mut() {
                    pane.character_search_query = cmd.trim().to_owned();
                    pane.selected = 0;
                }
                self.selected = 0;
                if let Some(character) = selected_character {
                    self.restore_character_selection(character);
                }
                self.mode = None;
                self.prompt.clear();
                self.message = if cmd.trim().is_empty() {
                    "Character name search cleared".into()
                } else {
                    let count = self
                        .focused_registered_pane()
                        .map(|pane| character_workspace_rows_for_pane(self, pane))
                        .unwrap_or_default()
                        .iter()
                        .filter(|row| row.character.is_some())
                        .count();
                    format!("Character search · {count} result(s)")
                };
                return Ok(());
            }
            if self.workspace == Workspace::Reading {
                let matches = self.app.search_reading(&cmd)?;
                self.message = matches
                    .into_iter()
                    .map(|(_, title, snippet)| format!("{title}: {snippet}"))
                    .collect::<Vec<_>>()
                    .join(" · ");
                return Ok(());
            }
            let active_ids = self
                .scene_projection
                .scenes()
                .iter()
                .map(|row| row.0)
                .collect::<BTreeSet<_>>();
            let results = self
                .app
                .search_scenes(&cmd)?
                .into_iter()
                .filter(|id| active_ids.contains(id))
                .collect::<Vec<_>>();
            let result_count = results.len();
            self.focused_registered_pane_mut()
                .ok_or("the focused Search pane is unavailable")?
                .scene_search_ids = Some(results);
            self.query_view = None;
            self.search_hits.clear();
            self.search_locations.clear();
            self.search_result_rows.clear();
            self.selected = 0;
            self.workspace = Workspace::Search;
            self.message = format!("{result_count} search results");
            return Ok(());
        }
        if let Some((spec, arguments)) = command_palette_invocation(&cmd) {
            let dispatch_arguments = if spec.action == CommandAction::LegacyPalette {
                Some(cmd.as_str())
            } else {
                arguments
            };
            self.dispatch_registered_with_args(spec.action, dispatch_arguments)?;
            self.record_command_macro_step(spec, &cmd)?;
        } else {
            self.execute_legacy_palette_command(&cmd)?;
        }
        Ok(())
    }
}
