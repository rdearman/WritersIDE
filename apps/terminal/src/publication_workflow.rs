//! Book metadata, publication profiles, compilation setup and presentation workflows.

use crate::{
    AppState, HelpPanel, OutlineRow, PendingPublicationReplacement,
    PublicationReplacementInputStage, Workspace, grapheme_count, outline_rows,
    outline_rows_for_pane, publication_item_presentation_lines,
    publication_profile_presentation_lines, publication_replacement_lines, safe_filename,
};
use crossterm::event::{KeyCode, KeyEvent};
use std::{collections::BTreeSet, fs, path::Path};

impl AppState {
    pub(super) fn open_book_metadata(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.switch_view_in_focused_window(Workspace::Outline)?;
        let book = self.app.get_project()?.id;
        let publication_fields = self.app.ensure_standard_book_publication_fields();
        let focused = self.pane_states.focused_id();
        let selected = self
            .pane_states
            .get(focused)
            .and_then(|pane| {
                outline_rows_for_pane(self, pane)
                    .iter()
                    .position(|row| *row == OutlineRow::Book(book))
            })
            .ok_or("the Book root is not available in the focused Outline pane")?;
        let pane = self
            .pane_states
            .get_mut(focused)
            .ok_or("the focused pane is no longer available")?;
        pane.selected = selected;
        pane.outline_detail_focused = true;
        pane.outline_detail_field = 0;
        self.selected = selected;
        self.message = match publication_fields {
            Ok(created) if !created.is_empty() => format!(
                "Book metadata · added standard publication fields: {} · edit them in Custom metadata · Esc returns to the Outline",
                created.join(", ")
            ),
            Ok(_) => "Book metadata · edit publication details and standard/custom fields · Esc returns to the Outline".into(),
            Err(error) => format!(
                "Book metadata opened · standard fields could not be prepared: {error} · existing custom fields remain available"
            ),
        };
        self.save_session()?;
        Ok(())
    }

    pub(super) fn quick_compile(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Err(error) = self.save_all_before_transition("Quick Compile") {
            self.message = format!("Quick Compile not started; resolve unsaved changes: {error}");
            return Ok(());
        }
        let format_text = self
            .app
            .get_project_setting("quick_compile_format")?
            .unwrap_or_else(|| "epub".into());
        let Some(format) = story_document::CompileFormat::parse(&format_text) else {
            self.message = format!(
                "Quick Compile format ‘{format_text}’ is invalid · edit it in the Book metadata inspector"
            );
            return Ok(());
        };
        let project = self.app.get_project()?;
        let destination = self.app.project_root().join(format!(
            "{}.{}",
            safe_filename(&project.title),
            format.extension()
        ));
        let last_output = self.app.get_project_setting("quick_compile_last_output")?;
        let overwrite = if destination.exists() {
            let recorded = last_output
                .as_deref()
                .and_then(|value| value.split_once('\n'));
            let current_hash = story_storage::sha256_bytes(&fs::read(&destination)?);
            match recorded {
                Some((recorded_path, recorded_hash))
                    if Path::new(recorded_path) == destination && recorded_hash == current_hash =>
                {
                    true
                }
                _ => {
                    self.message = format!(
                        "Quick Compile left the existing file untouched: {} is not the last verified Quick Compile output · move it or use Compile / Export…",
                        destination.display()
                    );
                    return Ok(());
                }
            }
        } else {
            false
        };
        let artifact = match self.app.compile_artifact_recording_failure(
            format,
            false,
            story_document::BookDesign::default().profile(),
        ) {
            Ok(artifact) => artifact,
            Err(error) => {
                self.message = format!("Quick Compile failed: {error}");
                return Ok(());
            }
        };
        let files = match self
            .app
            .publish_compile_artifact(&destination, &artifact, overwrite)
        {
            Ok(files) => files,
            Err(error) => {
                self.message = format!("Quick Compile failed; manuscript unchanged: {error}");
                return Ok(());
            }
        };
        if !destination.is_file() {
            self.message = format!(
                "Quick Compile did not create the requested output file: {}",
                destination.display()
            );
            return Ok(());
        }
        let hash = story_storage::sha256_bytes(&fs::read(&destination)?);
        let record = format!("{}\n{hash}", destination.display());
        if let Err(error) = self
            .app
            .set_project_setting("quick_compile_last_output", &record)
        {
            self.message = format!(
                "Compiled {} · output tracking could not be saved: {error} · subsequent Quick Compile will not overwrite it automatically",
                destination.display()
            );
            return Ok(());
        }
        self.message = format!(
            "Quick Compile succeeded · {} · {} output file(s)",
            destination.display(),
            files.len()
        );
        if format == story_document::CompileFormat::Epub {
            self.record_tutorial_action("compile");
        }
        self.save_session()?;
        Ok(())
    }

    pub(super) fn selected_publication_item_identity(&self) -> Option<String> {
        match outline_rows(self).get(self.selected)? {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                Some(format!("group:{id}"))
            }
            OutlineRow::Scene(id) => Some(format!("unit:{id}")),
            OutlineRow::ContentUnit(id) => Some(format!("unit:{id}")),
            OutlineRow::Book(_) => None,
        }
    }

    pub(super) fn open_publication_profile_chooser(
        &mut self,
        item_identity: Option<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let names = self.app.list_compile_configurations()?;
        if names.is_empty() {
            self.help_panel = None;
            self.message =
                "Create a named publication profile before configuring its headings and contents"
                    .into();
            return Ok(());
        }
        self.help_panel = Some(HelpPanel {
            title: item_identity.map_or_else(
                || "Publication Profiles".into(),
                |identity| format!("Publication Profiles · Item {identity}"),
            ),
            lines: names
                .into_iter()
                .map(|name| format!("Edit · {name}"))
                .collect(),
            scroll: 0,
        });
        self.message =
            "Choose a named publication profile · Enter opens settings · Esc cancels".into();
        Ok(())
    }

    pub(super) fn open_publication_profile_editor(
        &mut self,
        name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let recipe = self.app.get_compile_configuration(name)?;
        self.help_panel = Some(HelpPanel {
            title: format!("Edit Publication Profile · {name}"),
            lines: publication_profile_presentation_lines(&recipe),
            scroll: 0,
        });
        self.message =
            "↑/↓ select · Enter changes a setting or opens replacement rules · Esc returns to profiles".into();
        Ok(())
    }

    pub(super) fn open_publication_replacement_manager(
        &mut self,
        name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let recipe = self.app.get_compile_configuration(name)?;
        self.help_panel = Some(HelpPanel {
            title: format!("Publication Replacement Rules · {name}"),
            lines: publication_replacement_lines(&recipe),
            scroll: 0,
        });
        self.message = "Enter adds, edits or toggles the selected rule · Remove requires confirmation · rules affect this profile's output only".into();
        Ok(())
    }

    pub(super) fn begin_publication_replacement_edit(
        &mut self,
        profile: &str,
        existing_index: Option<usize>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let recipe = self.app.get_compile_configuration(profile)?;
        let rule = existing_index
            .and_then(|index| recipe.presentation.replacement_rules.get(index).cloned())
            .unwrap_or_default();
        self.document_insertion_state
            .set_publication_replacement(PendingPublicationReplacement {
                profile: profile.to_owned(),
                existing_index,
                stage: PublicationReplacementInputStage::Pattern,
                rule: rule.clone(),
            });
        self.help_panel = None;
        self.mode = Some('E');
        self.prompt = rule.pattern;
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message = if existing_index.is_some() {
            "Edit the find pattern · Enter continues to replacement text · Esc cancels".into()
        } else {
            "Add a find pattern · Enter continues to replacement text · Esc cancels".into()
        };
        Ok(())
    }

    pub(super) fn open_publication_item_editor(
        &mut self,
        name: &str,
        identity: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let recipe = self.app.get_compile_configuration(name)?;
        self.help_panel = Some(HelpPanel {
            title: format!("Edit Item Publication · {name} · {identity}"),
            lines: publication_item_presentation_lines(&recipe, identity),
            scroll: 0,
        });
        self.message = "↑/↓ choose · Enter cycles heading, TOC or profile inclusion · structural choices inherit to descendants · saved immediately · Esc returns".into();
        Ok(())
    }

    pub(super) fn open_compile_configurations(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut lines = vec!["Create a configuration from a built-in preset…".into()];
        lines.extend(
            self.app
                .list_compile_configurations()?
                .into_iter()
                .map(|name| format!("Run · {name}")),
        );
        self.help_panel = Some(HelpPanel {
            title: "Compile Configurations".into(),
            lines,
            scroll: 0,
        });
        self.message =
            "Choose a configuration to compile, or create one · Enter selects · Esc cancels".into();
        Ok(())
    }

    pub(super) fn handle_publication_presentation_dialog_key(
        &mut self,
        key: KeyEvent,
        title: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if !(title == "Publication Profiles"
            || title.starts_with("Publication Profiles · Item ")
            || title.starts_with("Edit Publication Profile · ")
            || title.starts_with("Edit Item Publication · ")
            || title.starts_with("Publication Replacement Rules · ")
            || title.starts_with("Confirm Publication Replacement Removal · "))
        {
            return Ok(false);
        }
        let Some(panel) = self.help_panel.as_ref() else {
            return Ok(true);
        };
        match key.code {
            KeyCode::Esc => {
                if let Some(rest) = title.strip_prefix("Edit Item Publication · ") {
                    if let Some((name, identity)) = rest.split_once(" · ") {
                        self.open_publication_profile_chooser(Some(identity.into()))?;
                        self.message = format!(
                            "Editing profile {name} · choose another profile or Esc to close"
                        );
                    }
                } else if title.starts_with("Edit Publication Profile · ") {
                    self.open_publication_profile_chooser(None)?;
                } else if let Some(name) = title.strip_prefix("Publication Replacement Rules · ") {
                    self.open_publication_profile_editor(name)?;
                } else if let Some(rest) =
                    title.strip_prefix("Confirm Publication Replacement Removal · ")
                    && let Some((name, _)) = rest.rsplit_once(" · ")
                {
                    self.open_publication_replacement_manager(name)?;
                } else {
                    self.help_panel = None;
                    self.message = "Publication presentation settings closed".into();
                }
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End => {
                if let Some(panel) = self.help_panel.as_mut() {
                    panel.scroll = match key.code {
                        KeyCode::Up => panel.scroll.saturating_sub(1),
                        KeyCode::Down => panel
                            .scroll
                            .saturating_add(1)
                            .min(panel.lines.len().saturating_sub(1)),
                        KeyCode::Home => 0,
                        KeyCode::End => panel.lines.len().saturating_sub(1),
                        _ => unreachable!(),
                    };
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                let selected = panel.scroll;
                if title.starts_with("Publication Profiles") {
                    let Some(name) = panel
                        .lines
                        .get(selected)
                        .and_then(|line| line.strip_prefix("Edit · "))
                    else {
                        return Ok(true);
                    };
                    let name = name.to_owned();
                    if let Some(rest) = title.strip_prefix("Publication Profiles · Item ") {
                        self.open_publication_item_editor(&name, rest)?;
                    } else {
                        self.open_publication_profile_editor(&name)?;
                    }
                    return Ok(true);
                }
                if let Some(name) = title.strip_prefix("Edit Publication Profile · ") {
                    let mut recipe = self.app.get_compile_configuration(name)?;
                    match selected {
                        0 => {
                            recipe.presentation.include_section_titles =
                                !recipe.presentation.include_section_titles
                        }
                        1 => {
                            recipe.presentation.include_chapter_titles =
                                !recipe.presentation.include_chapter_titles
                        }
                        2 => {
                            recipe.presentation.include_scene_titles =
                                !recipe.presentation.include_scene_titles
                        }
                        3 => {
                            recipe.presentation.include_table_of_contents =
                                !recipe.presentation.include_table_of_contents
                        }
                        4 => {
                            recipe.presentation.include_cross_references =
                                !recipe.presentation.include_cross_references
                        }
                        5 => {
                            recipe.presentation.include_group_titles =
                                !recipe.presentation.include_group_titles
                        }
                        6 => {
                            recipe.presentation.include_matter_titles =
                                !recipe.presentation.include_matter_titles
                        }
                        7 => {
                            self.open_publication_replacement_manager(name)?;
                            return Ok(true);
                        }
                        8 => {
                            if !matches!(
                                recipe.format,
                                story_document::CompileFormat::Html
                                    | story_document::CompileFormat::Epub
                                    | story_document::CompileFormat::Docx
                                    | story_document::CompileFormat::Latex
                            ) {
                                self.message = "Endnotes are available for HTML, EPUB, DOCX, and LaTeX publication profiles; this profile remains unchanged".into();
                                return Ok(true);
                            }
                            recipe.presentation.endnotes = !recipe.presentation.endnotes;
                        }
                        _ => return Ok(true),
                    }
                    self.app.update_compile_configuration(name, &recipe)?;
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.lines = publication_profile_presentation_lines(&recipe);
                    }
                    self.message = format!(
                        "Publication profile {name} saved · setting applies to future compiles"
                    );
                } else if let Some(rest) = title.strip_prefix("Edit Item Publication · ")
                    && let Some((name, identity)) = rest.split_once(" · ")
                {
                    let mut recipe = self.app.get_compile_configuration(name)?;
                    if selected == 0 {
                        let current = recipe
                            .presentation
                            .heading_overrides
                            .get(identity)
                            .copied()
                            .unwrap_or_default();
                        let next = match current {
                            story_document::HeadingVisibility::Inherit => {
                                story_document::HeadingVisibility::Show
                            }
                            story_document::HeadingVisibility::Show => {
                                story_document::HeadingVisibility::Hide
                            }
                            story_document::HeadingVisibility::Hide => {
                                story_document::HeadingVisibility::Inherit
                            }
                        };
                        recipe
                            .presentation
                            .heading_overrides
                            .insert(identity.into(), next);
                    } else if selected == 1 {
                        let included = recipe
                            .presentation
                            .toc_overrides
                            .get(identity)
                            .copied()
                            .unwrap_or(true);
                        recipe
                            .presentation
                            .toc_overrides
                            .insert(identity.into(), !included);
                    } else if selected == 2 {
                        if !identity.starts_with("unit:") {
                            self.message = "Profile-specific content inclusion currently applies to Scenes and front/back matter documents".into();
                            return Ok(true);
                        }
                        match recipe
                            .presentation
                            .item_inclusion_overrides
                            .get(identity)
                            .copied()
                        {
                            None => {
                                recipe
                                    .presentation
                                    .item_inclusion_overrides
                                    .insert(identity.into(), false);
                            }
                            Some(false) => {
                                recipe
                                    .presentation
                                    .item_inclusion_overrides
                                    .insert(identity.into(), true);
                            }
                            Some(true) => {
                                recipe
                                    .presentation
                                    .item_inclusion_overrides
                                    .remove(identity);
                            }
                        }
                    } else {
                        return Ok(true);
                    }
                    self.app.update_compile_configuration(name, &recipe)?;
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.lines = publication_item_presentation_lines(&recipe, identity);
                    }
                    self.message = format!(
                        "Publication settings for {identity} saved · manuscript source unchanged"
                    );
                }
                if let Some(name) = title.strip_prefix("Publication Replacement Rules · ") {
                    let recipe = self.app.get_compile_configuration(name)?;
                    if selected == 0 {
                        self.begin_publication_replacement_edit(name, None)?;
                        return Ok(true);
                    }
                    let offset = selected.saturating_sub(1);
                    let rule_index = offset / 6;
                    let field = offset % 6;
                    let Some(mut rule) = recipe
                        .presentation
                        .replacement_rules
                        .get(rule_index)
                        .cloned()
                    else {
                        return Ok(true);
                    };
                    if field == 0 {
                        self.begin_publication_replacement_edit(name, Some(rule_index))?;
                        return Ok(true);
                    }
                    if field == 5 {
                        self.help_panel = Some(HelpPanel {
                            title: format!(
                                "Confirm Publication Replacement Removal · {name} · {rule_index}"
                            ),
                            lines: vec![
                                format!("Remove rule ‘{}’?", rule.pattern),
                                "Confirm removal".into(),
                                "Cancel".into(),
                            ],
                            scroll: 2,
                        });
                        self.message = "Removing this publication-only rule does not change manuscript text · choose Confirm removal or Cancel".into();
                        return Ok(true);
                    }
                    match field {
                        1 => rule.regular_expression = !rule.regular_expression,
                        2 => rule.case_sensitive = !rule.case_sensitive,
                        3 => rule.whole_word = !rule.whole_word,
                        4 => {
                            const FORMATS: [story_document::CompileFormat; 12] = [
                                story_document::CompileFormat::PlainText,
                                story_document::CompileFormat::Markdown,
                                story_document::CompileFormat::Latex,
                                story_document::CompileFormat::Html,
                                story_document::CompileFormat::Epub,
                                story_document::CompileFormat::Docx,
                                story_document::CompileFormat::Pdf,
                                story_document::CompileFormat::TypstPdf,
                                story_document::CompileFormat::Odt,
                                story_document::CompileFormat::Rtf,
                                story_document::CompileFormat::Azw3,
                                story_document::CompileFormat::Mobi,
                            ];
                            rule.target_format =
                                rule.target_format.map_or(Some(FORMATS[0]), |current| {
                                    let next = FORMATS
                                        .iter()
                                        .position(|format| *format == current)
                                        .map_or(0, |index| index + 1);
                                    FORMATS.get(next).copied()
                                });
                        }
                        _ => unreachable!(),
                    }
                    let mut recipe = recipe;
                    recipe.presentation.replacement_rules[rule_index] = rule;
                    if let Err(error) = self.app.update_compile_configuration(name, &recipe) {
                        self.open_publication_replacement_manager(name)?;
                        self.message = format!(
                            "Replacement setting was not saved: {error} · existing rule retained"
                        );
                        return Ok(true);
                    }
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.lines = publication_replacement_lines(&recipe);
                    }
                    self.message = format!(
                        "Publication replacement rule saved in profile {name} · manuscript unchanged"
                    );
                    return Ok(true);
                }
                if let Some(rest) = title.strip_prefix("Confirm Publication Replacement Removal · ")
                    && let Some((name, index)) = rest.rsplit_once(" · ")
                    && (selected == 1 || selected == 2)
                {
                    if selected == 1
                        && let Ok(index) = index.parse::<usize>()
                    {
                        let mut recipe = self.app.get_compile_configuration(name)?;
                        if index < recipe.presentation.replacement_rules.len() {
                            recipe.presentation.replacement_rules.remove(index);
                            self.app.update_compile_configuration(name, &recipe)?;
                            self.message = format!(
                                "Publication replacement removed from {name} · manuscript unchanged"
                            );
                        }
                    }
                    self.open_publication_replacement_manager(name)?;
                    return Ok(true);
                }
            }
            _ => {}
        }
        Ok(true)
    }

    pub(super) fn toggle_outline_inclusion(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let selected_structural_nodes = self
            .focused_registered_pane()
            .filter(|pane| {
                !pane.removed_structural_nodes_list
                    && !pane.removed_content_units_list
                    && !pane.removed_scenes_list
            })
            .map(|pane| pane.selected_structural_nodes.clone())
            .unwrap_or_default();
        let has_structural_selection = !selected_structural_nodes.is_empty();
        if !self.selected_scenes.is_empty() || !selected_structural_nodes.is_empty() {
            let mut scene_ids = self.selected_scenes.clone();
            let mut content_unit_ids = BTreeSet::new();
            if !selected_structural_nodes.is_empty() {
                let nodes = self.app.list_structural_nodes()?;
                let active_node_ids = nodes.iter().map(|node| node.id).collect::<BTreeSet<_>>();
                if let Some(missing) = selected_structural_nodes
                    .iter()
                    .find(|id| !active_node_ids.contains(id))
                {
                    self.message = format!(
                        "Selected outline item {missing} is no longer active · no inclusion changes made"
                    );
                    return Ok(());
                }
                let mut descendants = selected_structural_nodes;
                loop {
                    let before = descendants.len();
                    for node in &nodes {
                        if node
                            .parent_id
                            .is_some_and(|parent| descendants.contains(&parent))
                        {
                            descendants.insert(node.id);
                        }
                    }
                    if descendants.len() == before {
                        break;
                    }
                }
                content_unit_ids.extend(
                    self.app
                        .list_content_units(false)?
                        .into_iter()
                        .filter(|unit| {
                            unit.parent_id
                                .is_some_and(|parent| descendants.contains(&parent))
                        })
                        .map(|unit| unit.id),
                );
                scene_ids.extend(
                    self.app
                        .list_scenes(false)?
                        .into_iter()
                        .filter(|scene| {
                            scene
                                .chapter_id
                                .is_some_and(|parent| descendants.contains(&parent))
                        })
                        .map(|scene| scene.scene.id),
                );
            }
            let scenes = scene_ids.into_iter().collect::<Vec<_>>();
            let units = content_unit_ids.into_iter().collect::<Vec<_>>();
            if scenes.is_empty() && units.is_empty() {
                self.message = "Selected outline items contain no manuscript content".into();
                return Ok(());
            }
            let mut states = Vec::with_capacity(scenes.len() + units.len());
            for scene in &scenes {
                states.push(self.app.scene_is_included(*scene)?);
            }
            for unit in &units {
                states.push(self.app.content_unit_is_included(*unit)?);
            }
            let include = !states.iter().all(|included| *included);
            self.app
                .set_manuscript_inclusions(&units, &scenes, include)?;
            self.refresh()?;
            self.message = if !has_structural_selection && units.is_empty() {
                format!(
                    "{} {} selected scene{} · text and planning metadata retained",
                    if include { "Included" } else { "Excluded" },
                    scenes.len(),
                    if scenes.len() == 1 { "" } else { "s" }
                )
            } else {
                format!(
                    "{} selected outline content · {} Scene(s), {} prose document(s); manuscript text retained",
                    if include { "Included" } else { "Excluded" },
                    scenes.len(),
                    units.len()
                )
            };
            return Ok(());
        }
        let Some(row) = outline_rows(self).get(self.selected).cloned() else {
            self.message = "Select manuscript content to change publication inclusion".into();
            return Ok(());
        };
        match row {
            OutlineRow::Scene(scene) => {
                let included = self.app.scene_is_included(scene)?;
                self.app.set_scene_included(scene, !included)?;
                let title = self.app.get_scene(scene)?.scene.title;
                self.refresh()?;
                self.selected = outline_rows(self)
                    .iter()
                    .position(|row| *row == OutlineRow::Scene(scene))
                    .unwrap_or(self.selected);
                self.message = if included {
                    format!("Moved ‘{title}’ to Excluded · its text is retained")
                } else {
                    format!("Moved ‘{title}’ to Included")
                };
            }
            OutlineRow::ContentUnit(unit) => self.toggle_content_unit_inclusion(unit)?,
            OutlineRow::Book(_) => {
                self.message = "Select manuscript content to change publication inclusion".into();
            }
            OutlineRow::Chapter { id, .. } | OutlineRow::Section { id, .. } => {
                let nodes = self.app.list_structural_nodes()?;
                let mut descendants = BTreeSet::from([id]);
                loop {
                    let before = descendants.len();
                    for node in &nodes {
                        if node
                            .parent_id
                            .is_some_and(|parent| descendants.contains(&parent))
                        {
                            descendants.insert(node.id);
                        }
                    }
                    if before == descendants.len() {
                        break;
                    }
                }
                let units = self
                    .app
                    .list_content_units(false)?
                    .into_iter()
                    .filter(|unit| {
                        unit.parent_id
                            .is_some_and(|parent| descendants.contains(&parent))
                    })
                    .collect::<Vec<_>>();
                let scenes = self
                    .app
                    .list_scenes(false)?
                    .into_iter()
                    .filter(|scene| {
                        scene
                            .chapter_id
                            .is_some_and(|parent| descendants.contains(&parent))
                    })
                    .collect::<Vec<_>>();
                if units.is_empty() && scenes.is_empty() {
                    self.message = "This outline item has no manuscript content to include".into();
                    return Ok(());
                }
                let mut states = Vec::new();
                for unit in &units {
                    states.push(self.app.content_unit_is_included(unit.id)?);
                }
                for scene in &scenes {
                    states.push(self.app.scene_is_included(scene.scene.id)?);
                }
                let include = !states.iter().all(|included| *included);
                let sole_unit_title =
                    (units.len() == 1 && scenes.is_empty()).then(|| units[0].title.clone());
                self.app.set_manuscript_inclusions(
                    &units.iter().map(|unit| unit.id).collect::<Vec<_>>(),
                    &scenes
                        .iter()
                        .map(|scene| scene.scene.id)
                        .collect::<Vec<_>>(),
                    include,
                )?;
                self.refresh()?;
                self.message = match (include, sole_unit_title) {
                    (false, Some(title)) => {
                        format!("Moved ‘{title}’ to Excluded · its prose and metadata are retained")
                    }
                    (true, _) => {
                        "Included selected outline branch and its manuscript content".into()
                    }
                    (false, _) => {
                        "Excluded selected outline branch; all content is retained".into()
                    }
                };
            }
        }
        Ok(())
    }
    pub(super) fn toggle_content_unit_inclusion(
        &mut self,
        unit: story_core::ContentUnitId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let included = self.app.content_unit_is_included(unit)?;
        self.app.set_content_unit_included(unit, !included)?;
        let title = self.app.get_content_unit(unit)?.title;
        self.refresh()?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| *row == OutlineRow::ContentUnit(unit))
            .unwrap_or(self.selected);
        self.message = if included {
            format!("Moved ‘{title}’ to Excluded · its prose is retained")
        } else {
            format!("Moved ‘{title}’ to Included")
        };
        Ok(())
    }
}
