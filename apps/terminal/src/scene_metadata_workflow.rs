//! Scene metadata and selected outline-inspector editing workflows.
//!
//! The methods operate on the canonical AppState and reuse existing application services.

use super::*;

impl AppState {
    pub(super) fn open_scene_planning_field_picker(&mut self) {
        if selected_scene_for_workspace(self).is_none() {
            self.open_outline_item_custom_metadata_picker();
            return;
        }
        let Some(scene_id) = selected_scene_for_focused_pane(self) else {
            return;
        };
        let custom_fields = match self.app.scene_custom_field_values(scene_id) {
            Ok(fields) => fields
                .into_iter()
                .map(|(definition, _)| format!("Custom · {}", definition.name))
                .collect::<Vec<_>>(),
            Err(error) => {
                self.message = format!("Scene metadata could not be loaded: {error}");
                return;
            }
        };
        let mut lines = vec![
            "Synopsis".into(),
            "Purpose".into(),
            "Goal".into(),
            "Outcome".into(),
            "Target words".into(),
            "POV character".into(),
            "Start location".into(),
            "End location".into(),
            "Plotline associations…".into(),
            "Character participation…".into(),
        ];
        lines.extend(custom_fields);
        lines.push("Add Custom Field…".into());
        lines.push("Restore Deleted Custom Field…".into());
        self.help_panel = Some(HelpPanel {
            title: "Edit Scene Metadata".into(),
            lines,
            scroll: 0,
        });
        self.message = "Choose a metadata field · ↑/↓ select · Enter edit · Esc cancel".into();
    }

    pub(super) fn open_scene_plotline_association_picker(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = if self.selected_scenes.is_empty() {
            selected_scene_for_workspace(self)
                .into_iter()
                .collect::<Vec<_>>()
        } else {
            self.selected_scenes.iter().copied().collect::<Vec<_>>()
        };
        if scenes.is_empty() {
            self.message = "Select a scene in the Outline before editing its metadata".into();
            return Ok(());
        }
        let choices = self
            .app
            .list_plotlines()?
            .into_iter()
            .map(|plotline| (plotline.id, plotline.name))
            .collect::<Vec<_>>();
        let mut links_by_scene = Vec::with_capacity(scenes.len());
        for scene in &scenes {
            links_by_scene.push(self.app.scene_plotline_links(*scene)?);
        }
        let mut selected_plotline_ids = BTreeSet::new();
        let mut mixed_plotline_ids = BTreeSet::new();
        for (plotline, _) in &choices {
            let count = links_by_scene
                .iter()
                .filter(|links| links.iter().any(|link| link.plotline_id == *plotline))
                .count();
            if count == scenes.len() {
                selected_plotline_ids.insert(*plotline);
            } else if count > 0 {
                mixed_plotline_ids.insert(*plotline);
            }
        }
        self.scene_association_state
            .set_plotline_edit(Some(PendingScenePlotlineEdit {
                scenes: scenes.clone(),
                choices,
                original_selected_plotline_ids: selected_plotline_ids.clone(),
                original_mixed_plotline_ids: mixed_plotline_ids.clone(),
                selected_plotline_ids,
                mixed_plotline_ids,
                selected: 0,
                inline_created: false,
            }));
        self.restore_pending_scene_plotline_editor();
        Ok(())
    }

    pub(super) fn restore_pending_scene_plotline_editor(&mut self) {
        let Some(edit) = self.scene_association_state.plotline_edit() else {
            return;
        };
        let lines = if edit.choices.is_empty() {
            vec!["No plotlines are defined in this project.".into()]
        } else {
            edit.choices
                .iter()
                .map(|(id, name)| {
                    format!(
                        "[{}] {name}",
                        if edit.mixed_plotline_ids.contains(id) {
                            "~"
                        } else if edit.selected_plotline_ids.contains(id) {
                            "x"
                        } else {
                            " "
                        }
                    )
                })
                .collect()
        };
        let mut lines = lines;
        lines.push("Create new plotline…".into());
        let selected_scenes = edit.scenes.len();
        let has_plotlines = !edit.choices.is_empty();
        let selected = edit.selected.min(lines.len().saturating_sub(1));
        self.help_panel = Some(HelpPanel {
            title: "Edit Scene Plotlines".into(),
            lines,
            scroll: selected,
        });
        self.message = if has_plotlines {
            if selected_scenes > 1 {
                format!(
                    "{} selected scenes · ~ means mixed · Space applies the displayed membership to all · Enter saves · Esc cancels",
                    selected_scenes
                )
            } else {
                "Space toggles a plotline · Enter saves all associations · Esc cancels".into()
            }
        } else {
            "No plotline associations to edit · Esc returns to metadata".into()
        };
    }

    pub(super) fn toggle_pending_scene_plotline(&mut self, selected: usize) {
        let Some(edit) = self.scene_association_state.plotline_edit_mut() else {
            self.message = "Plotline editor expired · no associations changed".into();
            return;
        };
        let Some((plotline_id, _)) = edit.choices.get(selected) else {
            self.message = "No plotline is selected".into();
            return;
        };
        if !edit.selected_plotline_ids.remove(plotline_id) {
            edit.selected_plotline_ids.insert(*plotline_id);
        }
        edit.mixed_plotline_ids.remove(plotline_id);
        let is_selected = edit.selected_plotline_ids.contains(plotline_id);
        if let Some(panel) = self.help_panel.as_mut()
            && let Some((_, name)) = edit.choices.get(selected)
            && let Some(line) = panel.lines.get_mut(selected)
        {
            *line = format!("[{}] {name}", if is_selected { "x" } else { " " });
        }
    }

    pub(super) fn save_pending_scene_plotlines(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(edit) = self.scene_association_state.plotline_edit() else {
            self.message = "Plotline editor expired · no associations changed".into();
            return Ok(());
        };
        let plotlines = edit
            .choices
            .iter()
            .filter(|(id, _)| edit.selected_plotline_ids.contains(id))
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();
        let scenes = edit.scenes.clone();
        if let Err(error) = self.app.set_scene_plotline_membership(&scenes, &plotlines) {
            self.message = format!("Plotline associations were not saved: {error}");
            return Ok(());
        }
        self.scene_association_state.set_plotline_edit(None);
        self.help_panel = None;
        self.refresh()?;
        if let Some(scene_id) = scenes.first().copied() {
            self.select_scene_in_current_outliner(scene_id);
        }
        self.message = format!(
            "Saved {} plotline association{} for {} scene{}",
            plotlines.len(),
            if plotlines.len() == 1 { "" } else { "s" },
            scenes.len(),
            if scenes.len() == 1 { "" } else { "s" },
        );
        Ok(())
    }

    pub(super) fn start_scene_planning_edit(&mut self, mode: char, field: &str) {
        if matches!(field, "synopsis" | "purpose" | "goal" | "outcome")
            && self.workspace == Workspace::Outline
            && !self.selected_scenes.is_empty()
        {
            let selected = self.selected_scenes.iter().copied().collect::<Vec<_>>();
            let records = match selected
                .iter()
                .map(|scene| self.app.get_scene(*scene))
                .collect::<Result<Vec<_>, _>>()
            {
                Ok(records) => records,
                Err(error) => {
                    self.message = format!("Selected scene synopses could not be loaded: {error}");
                    return;
                }
            };
            let common_value = records
                .first()
                .map(|record| match field {
                    "synopsis" => record.scene.synopsis.clone(),
                    "purpose" => record.scene.purpose.clone(),
                    "goal" => record.scene.goal.clone(),
                    "outcome" => record.scene.outcome.clone(),
                    _ => String::new(),
                })
                .filter(|value| {
                    records.iter().all(|record| {
                        let record_value = match field {
                            "synopsis" => &record.scene.synopsis,
                            "purpose" => &record.scene.purpose,
                            "goal" => &record.scene.goal,
                            "outcome" => &record.scene.outcome,
                            _ => unreachable!(),
                        };
                        record_value == value
                    })
                })
                .unwrap_or_default();
            self.mode = Some(mode);
            self.prompt = common_value;
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.prompt_selection_anchor = None;
            self.message = if field == "synopsis" {
                format!(
                    "Synopsis for {} selected scenes · differing values start blank · Enter adds a paragraph · Ctrl+S saves all · Esc cancels",
                    selected.len()
                )
            } else {
                format!(
                    "Edit {field} for {} selected scenes · differing values start blank · Enter saves all · Esc cancels",
                    selected.len()
                )
            };
            return;
        }
        let Some(scene_id) = selected_scene_for_focused_pane(self) else {
            self.message = "Select a scene in the Outline before editing its metadata".into();
            return;
        };
        let Ok(record) = self.app.get_scene(scene_id) else {
            self.message =
                "The selected scene could not be loaded · no planning field changed".into();
            return;
        };
        self.mode = Some(mode);
        self.prompt = match field {
            "synopsis" => record.scene.synopsis,
            "purpose" => record.scene.purpose,
            "goal" => record.scene.goal,
            "outcome" => record.scene.outcome,
            "target_words" => record
                .scene
                .target_words
                .map(|words| words.to_string())
                .unwrap_or_default(),
            _ => String::new(),
        };
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        let label = match field {
            "target_words" => "word target",
            "synopsis" | "purpose" | "goal" | "outcome" => field,
            _ => "metadata",
        };
        self.message = if field == "synopsis" {
            format!(
                "Edit synopsis for ‘{}’ · Enter new paragraph · Ctrl+S saves · Esc cancels",
                record.scene.title
            )
        } else {
            format!(
                "Edit {} for ‘{}’ · leave blank to clear · Enter saves · Esc cancels",
                label, record.scene.title
            )
        };
    }

    pub(super) fn start_scene_chronology_edit(&mut self) {
        let Some(scene_id) = selected_scene_for_focused_pane(self) else {
            self.message = "Select a scene before editing chronology".into();
            return;
        };
        let Ok(record) = self.app.get_scene(scene_id) else {
            self.message = "The selected scene could not be loaded · chronology unchanged".into();
            return;
        };
        self.mode = Some('I');
        self.prompt = format!(
            "{} | {}",
            calendar_story_time(&self.app, record.scene.start_time),
            calendar_story_time(&self.app, record.scene.end_time)
        );
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = "Scene start | end · ISO YYYY-MM-DD or YYYY-MM-DD HH:MM · ? for unknown · Enter saves · Esc cancels".into();
    }

    pub(super) fn start_selected_outline_synopsis_edit(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(scene_id) = selected_scene_for_workspace(self) {
            let scene = self.app.get_scene(scene_id)?.scene;
            self.mode = Some('Y');
            self.prompt = scene.synopsis;
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.prompt_selection_anchor = None;
            self.message = format!(
                "Synopsis for ‘{}’ · Enter new paragraph · Ctrl+S saves · Esc cancels",
                scene.title
            );
            return Ok(());
        }
        let row = outline_rows(self).get(self.selected).cloned();
        let Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) = row else {
            self.message = "Select a scene, section or chapter to edit its synopsis".into();
            return Ok(());
        };
        let node = self
            .app
            .list_structural_nodes()?
            .into_iter()
            .find(|node| node.id == id)
            .ok_or("selected outline item is no longer available")?;
        self.mode = Some('Y');
        self.prompt = node.synopsis;
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = format!(
            "Synopsis for ‘{}’ · Enter new paragraph · Ctrl+S saves · Esc cancels",
            node.title
        );
        Ok(())
    }

    pub(super) fn edit_focused_outline_detail_field(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pane) = self.focused_registered_pane() else {
            self.message = "The focused Outline pane is no longer available".into();
            return Ok(());
        };
        let field = pane.outline_detail_field;
        let row = outline_rows_for_pane(self, pane)
            .get(pane.selected)
            .cloned();
        match row {
            Some(OutlineRow::Scene(_)) => match field {
                0 => self.start_scene_rename(),
                1 => self.open_scene_status_picker()?,
                2 => self.start_scene_planning_edit('Q', "target_words"),
                3 => self.open_scene_metadata_entity_picker("pov_character")?,
                4 => self.open_scene_metadata_entity_picker("start_location")?,
                5 => self.start_scene_planning_edit('Y', "synopsis"),
                6 => self.start_scene_planning_edit('A', "purpose"),
                7 => self.start_scene_planning_edit('G', "goal"),
                8 => self.start_scene_planning_edit('O', "outcome"),
                9 => self.open_scene_character_picker()?,
                10 => self.open_scene_plotline_association_picker()?,
                11 => self.start_scene_chronology_edit(),
                12 => self.open_scene_custom_metadata_picker(),
                _ => self.message = "Select a scene metadata field".into(),
            },
            Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => match field {
                0 => self.start_selected_outline_rename()?,
                1 => self.start_selected_outline_target_words_edit()?,
                2 => self.start_selected_outline_synopsis_edit()?,
                3 => self.open_outline_item_custom_metadata_picker(),
                _ => self.message = "Select Title, Planned words or Synopsis".into(),
            },
            Some(OutlineRow::ContentUnit(_)) => {
                self.message = "Prose documents do not have a planning synopsis".into();
            }
            Some(OutlineRow::Book(_)) => {
                if field <= 2 {
                    let project = self.app.get_project()?;
                    let (field, value) = match field {
                        0 => (BookPublicationField::Title, project.title),
                        1 => (BookPublicationField::Author, project.author),
                        _ => (BookPublicationField::Genre, project.genre),
                    };
                    self.start_book_publication_field_edit(field, value);
                } else if field == 3 {
                    let project = self.app.get_project()?;
                    self.mode = Some('Q');
                    self.prompt = project
                        .target_words
                        .map_or_else(String::new, |words| words.to_string());
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.message = "Book word target · enter a whole number or leave blank to clear · Enter saves · Esc cancels".into();
                } else if field == 4 {
                    let format = self
                        .app
                        .get_project_setting("quick_compile_format")?
                        .unwrap_or_else(|| "epub".into());
                    self.start_book_publication_field_edit(
                        BookPublicationField::QuickCompileFormat,
                        format,
                    );
                } else if field == 5 {
                    self.open_outline_item_custom_metadata_picker();
                } else {
                    self.message = "Select a Book metadata field".into();
                }
            }
            None => self.message = "Select an outline item first".into(),
        }
        Ok(())
    }

    pub(super) fn start_book_publication_field_edit(
        &mut self,
        field: BookPublicationField,
        value: String,
    ) {
        let label = match field {
            BookPublicationField::Title => "Book title",
            BookPublicationField::Author => "Book author",
            BookPublicationField::Genre => "Book genre",
            BookPublicationField::QuickCompileFormat => "Quick Compile format",
        };
        self.document_insertion_state
            .set_book_publication_field(field);
        self.mode = Some('E');
        self.prompt = value;
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = if field == BookPublicationField::QuickCompileFormat {
            format!(
                "Edit {label} · enter EPUB, DOCX, Markdown, or another supported format · Enter saves · Esc cancels"
            )
        } else {
            format!("Edit {label} · Enter saves · Esc cancels")
        };
    }

    pub(super) fn start_selected_outline_target_words_edit(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !self.selected_scenes.is_empty() && self.workspace == Workspace::Outline {
            let selected = self.selected_scenes.iter().copied().collect::<Vec<_>>();
            let records = selected
                .iter()
                .map(|scene| self.app.get_scene(*scene))
                .collect::<Result<Vec<_>, _>>()?;
            let common_target = records
                .first()
                .map(|record| record.scene.target_words)
                .filter(|target| {
                    records
                        .iter()
                        .all(|record| record.scene.target_words == *target)
                });
            self.mode = Some('Q');
            self.prompt = common_target
                .flatten()
                .map_or_else(String::new, |words| words.to_string());
            self.prompt_cursor = grapheme_count(&self.prompt);
            self.prompt_selection_anchor = None;
            self.message = format!(
                "Planned words for {} selected scenes · enter a non-negative whole number or leave blank to clear all · Enter saves · Esc cancels",
                selected.len()
            );
            return Ok(());
        }
        if selected_scene_for_focused_pane(self).is_some() {
            self.start_scene_planning_edit('Q', "target_words");
            return Ok(());
        }
        let selected_row = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Outline)
            .and_then(|pane| {
                outline_rows_for_pane(self, pane)
                    .get(pane.selected)
                    .cloned()
            })
            .or_else(|| outline_rows(self).get(self.selected).cloned());
        let (title, target) = match selected_row {
            Some(OutlineRow::Book(id)) => {
                let project = self.app.get_project()?;
                if project.id != id {
                    self.message = "The selected Book is no longer available".into();
                    return Ok(());
                }
                ("Book".to_owned(), project.target_words)
            }
            Some(OutlineRow::Section { id, title, .. })
            | Some(OutlineRow::Chapter { id, title, .. }) => {
                let node = self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == id)
                    .ok_or("selected outline item is no longer available")?;
                (title, node.target_words)
            }
            _ => {
                self.message =
                    "Select the Book, a chapter or a section to edit its planned words".into();
                return Ok(());
            }
        };
        self.mode = Some('Q');
        self.prompt = target.map_or_else(String::new, |value| value.to_string());
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = if title == "Book" {
            "Book word target · enter a whole number or leave blank to clear · Enter saves · Esc cancels".into()
        } else {
            format!(
                "Planned words for ‘{title}’ · enter a whole number or leave blank to clear · Enter saves · Esc cancels"
            )
        };
        Ok(())
    }

    pub(super) fn open_selected_scenes_pov_picker(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.open_selected_scenes_association_picker(BulkSceneAssociationField::PovCharacter)
    }

    pub(super) fn open_selected_scenes_location_picker(
        &mut self,
        field: BulkSceneAssociationField,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.open_selected_scenes_association_picker(field)
    }

    pub(super) fn open_selected_scenes_association_picker(
        &mut self,
        field: BulkSceneAssociationField,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = if self.selected_scenes.is_empty() {
            selected_scene_for_workspace(self)
                .into_iter()
                .collect::<Vec<_>>()
        } else {
            self.selected_scenes.iter().copied().collect::<Vec<_>>()
        };
        if scenes.is_empty() {
            self.message = "Select one or more scenes in the Outline first".into();
            return Ok(());
        }
        let (title, empty_label, options, empty_guidance) = match field {
            BulkSceneAssociationField::PovCharacter => {
                let mut choices = self
                    .app
                    .list_characters()?
                    .into_iter()
                    .map(|character| {
                        (
                            BulkSceneAssociationChoice::Character(character.id),
                            character.name,
                        )
                    })
                    .collect::<Vec<_>>();
                choices.sort_by(|first, second| first.1.cmp(&second.1));
                (
                    "Set POV Character",
                    "No POV character",
                    choices,
                    "No characters are defined · create one in the POV inspector",
                )
            }
            BulkSceneAssociationField::StartLocation | BulkSceneAssociationField::EndLocation => {
                let mut choices = self
                    .app
                    .list_locations()?
                    .into_iter()
                    .map(|location| {
                        (
                            BulkSceneAssociationChoice::Location(location.id),
                            location.name,
                        )
                    })
                    .collect::<Vec<_>>();
                choices.sort_by(|first, second| first.1.cmp(&second.1));
                let (title, empty_label) = if field == BulkSceneAssociationField::StartLocation {
                    ("Set Start Location", "No start location")
                } else {
                    ("Set End Location", "No end location")
                };
                (
                    title,
                    empty_label,
                    choices,
                    "No locations are defined · create one in the scene inspector",
                )
            }
        };
        let mut choices = vec![None];
        let mut lines = vec![empty_label.into()];
        choices.extend(options.iter().map(|(id, _)| Some(*id)));
        lines.extend(options.into_iter().map(|(_, name)| name));
        if choices.len() == 1 {
            lines.push(empty_guidance.into());
        }
        self.scene_association_state
            .set_bulk_edit(Some(PendingBulkSceneAssociationEdit {
                scenes,
                field,
                choices,
            }));
        self.help_panel = Some(HelpPanel {
            title: title.into(),
            lines,
            scroll: 0,
        });
        let item = match field {
            BulkSceneAssociationField::PovCharacter => "POV character",
            BulkSceneAssociationField::StartLocation => "start location",
            BulkSceneAssociationField::EndLocation => "end location",
        };
        self.message =
            format!("Choose the {item} for the selected scene(s) · Enter applies · Esc cancels");
        Ok(())
    }

    pub(super) fn apply_selected_scenes_pov(
        &mut self,
        selected: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(pending) = self.scene_association_state.bulk_edit() else {
            self.message = "POV selection expired · no scenes changed".into();
            return Ok(());
        };
        let Some(choice) = pending.choices.get(selected).copied() else {
            self.message = "Choose a listed association".into();
            return Ok(());
        };
        let scenes = pending.scenes.clone();
        let field = pending.field;
        let result = match (field, choice) {
            (BulkSceneAssociationField::PovCharacter, None) => {
                self.app.update_scene_pov_characters(&scenes, None)
            }
            (
                BulkSceneAssociationField::PovCharacter,
                Some(BulkSceneAssociationChoice::Character(id)),
            ) => self.app.update_scene_pov_characters(&scenes, Some(id)),
            (BulkSceneAssociationField::StartLocation, None) => {
                self.app.update_scene_start_locations(&scenes, None)
            }
            (
                BulkSceneAssociationField::StartLocation,
                Some(BulkSceneAssociationChoice::Location(id)),
            ) => self.app.update_scene_start_locations(&scenes, Some(id)),
            (BulkSceneAssociationField::EndLocation, None) => {
                self.app.update_scene_end_locations(&scenes, None)
            }
            (
                BulkSceneAssociationField::EndLocation,
                Some(BulkSceneAssociationChoice::Location(id)),
            ) => self.app.update_scene_end_locations(&scenes, Some(id)),
            _ => {
                self.message = "The selected association type does not match this field".into();
                return Ok(());
            }
        };
        match result {
            Ok(()) => {
                self.scene_association_state.set_bulk_edit(None);
                self.help_panel = None;
                self.refresh()?;
                let label = match field {
                    BulkSceneAssociationField::PovCharacter => "POV",
                    BulkSceneAssociationField::StartLocation => "start location",
                    BulkSceneAssociationField::EndLocation => "end location",
                };
                self.message = format!(
                    "Updated {label} for {} selected scene{}",
                    scenes.len(),
                    if scenes.len() == 1 { "" } else { "s" }
                );
            }
            Err(error) => {
                self.message = format!("The selected scene associations were not changed: {error}");
            }
        }
        Ok(())
    }

    pub(super) fn open_scene_metadata_entity_picker(
        &mut self,
        field: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let (title, empty_label, names) = match field {
            "pov_character" => (
                "Choose POV Character",
                "No POV character",
                self.app
                    .list_characters()?
                    .into_iter()
                    .map(|character| character.name)
                    .collect::<Vec<_>>(),
            ),
            "start_location" => (
                "Choose Start Location",
                "No start location",
                self.app
                    .list_locations()?
                    .into_iter()
                    .map(|location| location.name)
                    .collect::<Vec<_>>(),
            ),
            "end_location" => (
                "Choose End Location",
                "No end location",
                self.app
                    .list_locations()?
                    .into_iter()
                    .map(|location| location.name)
                    .collect::<Vec<_>>(),
            ),
            _ => return Err(format!("unsupported scene metadata field: {field}").into()),
        };
        let mut lines = vec![empty_label.to_owned()];
        lines.extend(names);
        lines.push("Create new…".into());
        self.help_panel = Some(HelpPanel {
            title: title.into(),
            lines,
            scroll: 0,
        });
        let label = match field {
            "pov_character" => "POV character",
            "start_location" => "start location",
            _ => "end location",
        };
        self.message =
            format!("Choose {label} · Create new… is last · Enter selects · Esc cancels");
        Ok(())
    }

    pub(super) fn begin_scene_association_creation(&mut self, creation: SceneAssociationCreation) {
        self.scene_association_state.set_creation(Some(creation));
        self.help_panel = None;
        self.mode = Some('E');
        self.prompt.clear();
        self.prompt_cursor = 0;
        self.prompt_selection_anchor = None;
        self.message = "Create and associate · enter a name · Enter creates · Esc cancels".into();
    }

    pub(super) fn finish_scene_association_creation(
        &mut self,
        name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(creation) = self.scene_association_state.take_creation() else {
            self.message = "Association editor expired · no entity was created".into();
            return Ok(());
        };
        let name = name.trim();
        if name.is_empty() {
            self.message = "Name is required · no entity was created".into();
            return Ok(());
        }
        let scene_ids = match &creation {
            SceneAssociationCreation::Participant(ids)
            | SceneAssociationCreation::Plotline(ids) => ids.clone(),
            SceneAssociationCreation::PovCharacter(id)
            | SceneAssociationCreation::StartLocation(id)
            | SceneAssociationCreation::EndLocation(id) => vec![*id],
        };
        let Some(scene_id) = scene_ids.first().copied() else {
            self.message = "No scene is selected · no entity was created".into();
            return Ok(());
        };
        let detail_field = match &creation {
            SceneAssociationCreation::PovCharacter(_) => 3,
            SceneAssociationCreation::StartLocation(_)
            | SceneAssociationCreation::EndLocation(_) => 4,
            SceneAssociationCreation::Participant(_) => 9,
            SceneAssociationCreation::Plotline(_) => 10,
        };
        let start_location = matches!(&creation, SceneAssociationCreation::StartLocation(_));
        let mut created_character = None;
        let mut created_plotline = None;
        match creation {
            SceneAssociationCreation::PovCharacter(_) => {
                let id = self.app.create_character(name)?;
                let mut scene = self.app.get_scene(scene_id)?.scene;
                scene.pov_character = Some(id);
                self.app.update_scene_metadata(&scene)?;
            }
            SceneAssociationCreation::Participant(scenes) => {
                let id = self.app.create_character(name)?;
                self.app.link_character_to_scenes(
                    &scenes,
                    id,
                    story_core::ParticipationRole::Major,
                )?;
                created_character = Some(id);
            }
            SceneAssociationCreation::StartLocation(_)
            | SceneAssociationCreation::EndLocation(_) => {
                let id = self.app.create_location(name)?;
                let mut scene = self.app.get_scene(scene_id)?.scene;
                if start_location {
                    scene.start_location = Some(id);
                } else {
                    scene.end_location = Some(id);
                }
                self.app.update_scene_metadata(&scene)?;
            }
            SceneAssociationCreation::Plotline(scenes) => {
                let id = self.app.create_plotline(name)?;
                self.app.link_plotline_to_scenes(&scenes, id)?;
                created_plotline = Some(id);
            }
        }
        self.refresh()?;
        self.select_scene_in_current_outliner(scene_id);
        if let Some(character_id) = created_character
            && let Some(edit) = self.scene_association_state.character_edit_mut()
        {
            let has_pending_changes =
                edit.roles != edit.original_roles || edit.mixed != edit.original_mixed;
            if has_pending_changes {
                edit.choices.push((character_id, name.to_owned()));
                edit.roles.push(Some(story_core::ParticipationRole::Major));
                edit.mixed.push(false);
                edit.original_roles
                    .push(Some(story_core::ParticipationRole::Major));
                edit.original_mixed.push(false);
                edit.selected = edit.choices.len().saturating_sub(1);
                edit.inline_created = true;
                self.restore_pending_scene_character_editor();
                self.message = format!(
                    "Created and associated ‘{name}’ · pending character edits retained · Enter saves · Esc cancels pending edits"
                );
                return Ok(());
            }
            self.scene_association_state.set_character_edit(None);
        }
        if let Some(plotline_id) = created_plotline
            && let Some(edit) = self.scene_association_state.plotline_edit_mut()
        {
            let has_pending_changes = edit.selected_plotline_ids
                != edit.original_selected_plotline_ids
                || edit.mixed_plotline_ids != edit.original_mixed_plotline_ids;
            if has_pending_changes {
                edit.choices.push((plotline_id, name.to_owned()));
                edit.selected_plotline_ids.insert(plotline_id);
                edit.mixed_plotline_ids.remove(&plotline_id);
                edit.original_selected_plotline_ids.insert(plotline_id);
                edit.original_mixed_plotline_ids.remove(&plotline_id);
                edit.selected = edit.choices.len().saturating_sub(1);
                edit.inline_created = true;
                self.restore_pending_scene_plotline_editor();
                self.message = format!(
                    "Created and associated ‘{name}’ · pending plotline edits retained · Enter saves · Esc cancels pending edits"
                );
                return Ok(());
            }
            self.scene_association_state.set_plotline_edit(None);
        }
        if let Some(pane) = self
            .focused_registered_pane_mut()
            .filter(|pane| pane.workspace == Workspace::Outline)
        {
            pane.outline_detail_focused = true;
            pane.outline_detail_field = detail_field;
        }
        self.message = if scene_ids.len() == 1 {
            format!("Created and associated ‘{name}’ with the selected scene")
        } else {
            format!(
                "Created and associated ‘{name}’ with {} selected scenes",
                scene_ids.len()
            )
        };
        Ok(())
    }

    pub(super) fn save_scene_metadata_entity_choice(
        &mut self,
        picker: &str,
        selected: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene_id) = selected_scene_for_workspace(self) else {
            self.message = "Select a scene in the Outline first · metadata unchanged".into();
            return Ok(());
        };
        let mut scene = self.app.get_scene(scene_id)?.scene;
        let (label, value) = match picker {
            "Choose POV Character" => {
                let characters = self.app.list_characters()?;
                if selected == 0 {
                    scene.pov_character = None;
                    ("POV character", "cleared".to_owned())
                } else if let Some(character) = characters.get(selected - 1) {
                    scene.pov_character = Some(character.id);
                    ("POV character", character.name.clone())
                } else {
                    self.message =
                        "That character is no longer available · metadata unchanged".into();
                    return Ok(());
                }
            }
            "Choose Start Location" | "Choose End Location" => {
                let locations = self.app.list_locations()?;
                let choice = if selected == 0 {
                    None
                } else {
                    let Some(location) = locations.get(selected - 1) else {
                        self.message =
                            "That location is no longer available · metadata unchanged".into();
                        return Ok(());
                    };
                    Some(location.id)
                };
                let name = choice
                    .and_then(|id| locations.iter().find(|location| location.id == id))
                    .map(|location| location.name.clone())
                    .unwrap_or_else(|| "cleared".into());
                if picker == "Choose Start Location" {
                    scene.start_location = choice;
                    ("start location", name)
                } else {
                    scene.end_location = choice;
                    ("end location", name)
                }
            }
            _ => return Err(format!("unsupported scene metadata picker: {picker}").into()),
        };
        self.app.update_scene_metadata(&scene)?;
        self.refresh()?;
        self.select_scene_in_current_outliner(scene_id);
        self.message = format!("Scene {label} set to {value}");
        Ok(())
    }
}
