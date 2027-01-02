//! Execution of registered commands after UI/key routing has selected an action.
//!
//! This module preserves the registry's stable action vocabulary while keeping
//! action effects out of the event loop's composition code.

use crate::diagnostics;
use crate::{
    AnalyticsReportDialog, AppState, BulkSceneAssociationField, CommandAction, FileBrowserPurpose,
    HelpPanel, TableEdit, UnicodeInspectionScope, Workspace, command_by_id, focused_workspace,
    load_replace_undo, parse_processing_stages, report_filter_choices, report_scope_choices,
    report_scope_labels,
};
use std::time::Instant;

impl AppState {
    pub(super) fn dispatch_registered_with_args(
        &mut self,
        action: CommandAction,
        arguments: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        match action {
            CommandAction::PluginCommandAt(index) => {
                let choice = self
                    .available_plugin_command_choices("")
                    .get(index)
                    .cloned()
                    .ok_or("plugin command is no longer available in this context")?;
                self.menu_state.close();
                self.run_plugin_command_choice(choice)?;
            }
            CommandAction::Workspace(workspace) => {
                let workspace = if workspace == Workspace::Cards
                    && focused_workspace(self) == Workspace::Cards
                {
                    Workspace::Outline
                } else {
                    workspace
                };
                self.switch_view_in_focused_window(workspace)?;
            }
            CommandAction::OpenMainMenu => self.toggle_menu(),
            CommandAction::OpenCommandPalette => self.open_command_palette(false),
            CommandAction::OpenViewChooser => self.open_command_palette(true),
            CommandAction::OpenBufferChooser => self.open_buffer_chooser(),
            CommandAction::CycleBuffer(next) => self.cycle_loaded_buffer(next)?,
            CommandAction::OpenRecentProjects => self.open_recent_project_picker(),
            CommandAction::OpenMenuCategory(index) => self.open_menu_category(index),
            CommandAction::NewProject => {
                if let Err(error) =
                    self.request_project_replacement_browser(FileBrowserPurpose::NewProject)
                {
                    self.message = format!("Could not open the project browser: {error}");
                }
            }
            CommandAction::OpenProject => {
                if let Err(error) = self.start_file_browser(FileBrowserPurpose::OpenProject) {
                    self.message = format!("Could not open the project browser: {error}");
                }
            }
            CommandAction::OpenBookMetadata => {
                if let Err(error) = self.open_book_metadata() {
                    self.message = format!("Book metadata could not be opened: {error}");
                }
            }
            CommandAction::OpenCharacterReference => self.open_character_reference()?,
            CommandAction::OpenChallengeSetup => self.open_challenge_setup()?,
            CommandAction::ChangeProjectType => match self.app.get_project() {
                Ok(project) => {
                    self.project_action_dialogs.set_book_type(project.book_type);
                    self.menu_state.close();
                    self.command_palette_state.close();
                    self.message = "Book Type · ↑/↓ choose · Enter applies · Esc cancels".into();
                }
                Err(error) => self.message = format!("Could not read book type: {error}"),
            },
            CommandAction::CloseProject => self.request_close_project()?,
            CommandAction::OpenTextFile => {
                if let Err(error) = self.start_file_browser(FileBrowserPurpose::OpenTextFile) {
                    self.message = format!("Could not open the text file browser: {error}");
                }
            }
            CommandAction::CloseExternalReference => {
                if self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.source_key.starts_with("external-text:"))
                {
                    self.begin_close_buffer(false)?;
                } else {
                    self.message = "Focus a read-only external reference before closing it".into();
                }
            }
            CommandAction::ImportDocument => {
                if let Err(error) = self.start_file_browser(FileBrowserPurpose::ImportDocument) {
                    self.message = format!("Could not open the document import browser: {error}");
                }
            }
            CommandAction::InspectDocxReview => {
                if let Err(error) = self.start_file_browser(FileBrowserPurpose::InspectDocxReview) {
                    self.message = format!("Could not open the DOCX review browser: {error}");
                }
            }
            CommandAction::ImportScrivenerNew => {
                if let Err(error) = self
                    .request_project_replacement_browser(FileBrowserPurpose::ImportScrivenerSource)
                {
                    self.message = format!("Could not open the Scrivener browser: {error}");
                }
            }
            CommandAction::ImportScrivenerCurrent => {
                if let Err(error) =
                    self.start_file_browser(FileBrowserPurpose::ImportScrivenerCurrent)
                {
                    self.message = format!("Could not open the Scrivener browser: {error}");
                }
            }
            CommandAction::CompileWorkflow => {
                let format = self
                    .app
                    .get_project_setting("quick_compile_format")?
                    .as_deref()
                    .and_then(story_document::CompileFormat::parse)
                    .unwrap_or(story_document::CompileFormat::Epub);
                if let Err(error) = self.start_file_browser(FileBrowserPurpose::Compile(format)) {
                    self.message = format!("Could not open the Compile browser: {error}");
                }
            }
            CommandAction::QuickCompile => self.quick_compile()?,
            CommandAction::PrintWorkflow => {
                if let Err(error) = self.start_print_file_browser() {
                    self.message = format!("Could not open the Print dialogue: {error}");
                }
            }
            CommandAction::EditPublicationPresentation => {
                self.open_publication_profile_chooser(None)?;
            }
            CommandAction::EditSelectedItemPublication => {
                let Some(identity) = self.selected_publication_item_identity() else {
                    self.message =
                        "Select a Section, Chapter or Scene in the Outliner first".into();
                    return Ok(());
                };
                self.open_publication_profile_chooser(Some(identity))?;
            }
            CommandAction::CompileScrivenerLayout => {
                match self.app.list_scrivener_edition_profiles() {
                    Ok(profiles) if !profiles.is_empty() => {
                        self.help_panel = Some(HelpPanel {
                            title: "Choose Scrivener Layout".into(),
                            lines: profiles
                                .iter()
                                .map(|profile| {
                                    format!(
                                        "{} · imported publication layout",
                                        profile.display_name
                                    )
                                })
                                .collect(),
                            scroll: 0,
                        });
                        self.message =
                            "Choose an imported layout · Enter selects · Esc cancels".into();
                    }
                    Ok(_) => {
                        self.message = "No imported Scrivener layouts are available. Import a Scrivener project first.".into();
                    }
                    Err(error) => {
                        self.message = format!("Could not read imported layouts: {error}");
                    }
                }
            }
            CommandAction::ToggleFormattingMarks => {
                let pane = self
                    .focused_registered_pane_mut()
                    .ok_or("the focused pane is no longer available")?;
                pane.display.show_formatting_marks = !pane.display.show_formatting_marks;
                let shown = pane.display.show_formatting_marks;
                self.ensure_editor_cursor_visible();
                self.save_session()?;
                self.message = if shown {
                    "Formatting marks shown · manuscript text is unchanged".into()
                } else {
                    "Formatting marks hidden · manuscript text is unchanged".into()
                };
            }
            CommandAction::ToggleRenderedMarkdown => {
                let pane = self
                    .focused_registered_pane_mut()
                    .ok_or("the focused pane is no longer available")?;
                pane.display.rendered_markdown = !pane.display.rendered_markdown;
                let rendered = pane.display.rendered_markdown;
                self.ensure_editor_cursor_visible();
                self.save_session()?;
                self.message = if rendered {
                    "Rendered Markdown shown where source mapping is safe · manuscript source is unchanged".into()
                } else {
                    "Markdown source shown · manuscript source is unchanged".into()
                };
            }
            CommandAction::ToggleBoldSelection => self.toggle_inline_format("**", "bold")?,
            CommandAction::ToggleItalicSelection => self.toggle_inline_format("*", "italic")?,
            CommandAction::ToggleUnderlineSelection => {
                self.toggle_inline_format_with_delimiters("[", "]{.underline}", "underline")?
            }
            CommandAction::ToggleStrikethroughSelection => {
                self.toggle_inline_format("~~", "strikethrough")?
            }
            CommandAction::ToggleBlockQuoteSelection => self.toggle_block_quote_selection()?,
            CommandAction::IndentSelection => self.adjust_paragraph_indentation(true),
            CommandAction::UnindentSelection => self.adjust_paragraph_indentation(false),
            CommandAction::UnwrapParagraph => self.unwrap_selected_paragraphs(),
            CommandAction::UppercaseText => self.transform_text_case("upper"),
            CommandAction::LowercaseText => self.transform_text_case("lower"),
            CommandAction::TitleCaseText => self.transform_text_case("title"),
            CommandAction::InsertDate => self.insert_current_date(),
            CommandAction::InsertTime => self.insert_current_time(),
            CommandAction::InsertDateTime => self.insert_current_datetime(),
            CommandAction::InsertFootnote => self.insert_footnote_at_cursor()?,
            CommandAction::ManageNotes => self.open_manuscript_note_manager()?,
            CommandAction::TableInsertRowAbove => self.edit_table(TableEdit::InsertRowAbove),
            CommandAction::TableInsertColumnLeft => self.edit_table(TableEdit::InsertColumnLeft),
            CommandAction::MarkIndexEntry => self.begin_semantic_index_entry(),
            CommandAction::ManageIndexEntries => self.open_semantic_index_entry_manager()?,
            CommandAction::InsertTable => self.start_table_insertion()?,
            CommandAction::TableInsertRowBelow => self.edit_table(TableEdit::InsertRowBelow),
            CommandAction::TableInsertColumnRight => self.edit_table(TableEdit::InsertColumnRight),
            CommandAction::TableDeleteRow => self.edit_table(TableEdit::DeleteRow),
            CommandAction::TableDeleteColumn => self.edit_table(TableEdit::DeleteColumn),
            CommandAction::TableDelete => self.edit_table(TableEdit::DeleteTable),
            CommandAction::TableAlignColumnLeft => self.edit_table(TableEdit::AlignColumnLeft),
            CommandAction::TableAlignColumnCenter => self.edit_table(TableEdit::AlignColumnCenter),
            CommandAction::TableAlignColumnRight => self.edit_table(TableEdit::AlignColumnRight),
            CommandAction::InsertFile => self.start_file_browser(FileBrowserPurpose::InsertFile)?,
            CommandAction::InsertPicture => {
                self.start_file_browser(FileBrowserPurpose::InsertPicture)?
            }
            CommandAction::ReplacePicture => self.start_picture_replacement()?,
            CommandAction::EditPictureAltText => self.start_picture_alt_text_edit(),
            CommandAction::OpenSpecialCharacterPicker => self.open_special_character_picker(),
            CommandAction::UndoEdit => {
                let focused_outline_has_structural_undo = self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.workspace == Workspace::Outline)
                    && (self.app.latest_structural_batch_creation(false)?.is_some()
                        || self.app.latest_outline_group(false)?.is_some()
                        || self.app.latest_structural_reorder(false)?.is_some()
                        || self.app.latest_structural_conversion(false)?.is_some()
                        || self.app.latest_structural_removal(false)?.is_some()
                        || self.app.has_scene_merge_undo());
                if focused_outline_has_structural_undo {
                    self.undo_edit();
                } else if self.app.can_undo_plugin_custom_metadata() {
                    if self.app.undo_plugin_custom_metadata()? {
                        self.message = "Undid plugin metadata update · Redo available".into();
                    }
                } else if self.app.can_undo_plugin_character_update() {
                    if self.app.undo_plugin_character_update()? {
                        self.message = "Undid plugin Character update · Redo available".into();
                    }
                } else if self.app.can_undo_plugin_character_relationship() {
                    if self.app.undo_plugin_character_relationship()? {
                        self.message =
                            "Undid plugin Character relationship · Redo available".into();
                    }
                } else if self.workspace == Workspace::Editor
                    && self
                        .focused_undo_buffer()
                        .is_none_or(|buffer| buffer.undo_stack.is_empty())
                    && load_replace_undo(self.app.project_root())?.is_some()
                {
                    self.undo_last_scoped_replace()?;
                } else if self.app.can_undo_plugin_character_association() {
                    match self.app.undo_plugin_character_association()? {
                        Some(_) => {
                            self.message =
                                "Undid plugin Character association · Redo available".into()
                        }
                        None => self.undo_edit(),
                    }
                } else if self.app.can_undo_plugin_character_creation() {
                    match self.app.undo_plugin_character_creation()? {
                        Some(_) => {
                            self.message = "Undid plugin Character creation · Redo available".into()
                        }
                        None => self.undo_edit(),
                    }
                } else {
                    self.undo_edit();
                }
            }
            CommandAction::RedoEdit => {
                let focused_outline_has_structural_redo = self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.workspace == Workspace::Outline)
                    && (self.app.latest_structural_batch_creation(true)?.is_some()
                        || self.app.latest_outline_group(true)?.is_some()
                        || self.app.latest_structural_reorder(true)?.is_some()
                        || self.app.latest_structural_conversion(true)?.is_some()
                        || self.app.latest_structural_removal(true)?.is_some()
                        || self.app.has_scene_merge_redo());
                if focused_outline_has_structural_redo {
                    self.redo_edit();
                } else if self.app.can_redo_plugin_custom_metadata() {
                    if self.app.redo_plugin_custom_metadata()? {
                        self.message = "Redid plugin metadata update · Undo available".into();
                    }
                } else if self.app.can_redo_plugin_character_update() {
                    if self.app.redo_plugin_character_update()? {
                        self.message = "Redid plugin Character update · Undo available".into();
                    }
                } else if self.app.can_redo_plugin_character_relationship() {
                    if self.app.redo_plugin_character_relationship()? {
                        self.message =
                            "Redid plugin Character relationship · Undo available".into();
                    }
                } else if self.app.can_redo_plugin_character_association() {
                    match self.app.redo_plugin_character_association()? {
                        Some(_) => {
                            self.message =
                                "Redid plugin Character association · Undo available".into()
                        }
                        None => self.redo_edit(),
                    }
                } else if self.app.can_redo_plugin_character_creation() {
                    match self.app.redo_plugin_character_creation()? {
                        Some(_) => {
                            self.message = "Redid plugin Character creation · Undo available".into()
                        }
                        None => self.redo_edit(),
                    }
                } else {
                    self.redo_edit();
                }
            }
            CommandAction::CutSelection => self.cut_selected_text()?,
            CommandAction::CopySelection => self.copy_selected_text()?,
            CommandAction::PasteClipboard => self.paste_clipboard(),
            CommandAction::CopyFormatting => self.copy_formatting()?,
            CommandAction::PasteFormatting => self.paste_formatting()?,
            CommandAction::DeleteSelection => self.delete_selected_text(),
            CommandAction::DeleteWord => self.delete_word_at_cursor(),
            CommandAction::DeleteSentence => self.delete_sentence_at_cursor(),
            CommandAction::DeleteParagraph => self.delete_paragraph_at_cursor(),
            CommandAction::JoinParagraphs => self.join_adjacent_paragraphs(),
            CommandAction::SelectAllText => self.select_all_text(),
            CommandAction::MoveDocumentStart => self.move_to_document_edge(false, false),
            CommandAction::MoveDocumentEnd => self.move_to_document_edge(true, false),
            CommandAction::DuplicateSelection => self.duplicate_selection_or_paragraph(),
            CommandAction::SelectWord => self.select_word_at_cursor(),
            CommandAction::SelectSentence => self.select_sentence_at_cursor(),
            CommandAction::SelectParagraph => self.select_paragraph_at_cursor(),
            CommandAction::FindNextMatch => self.navigate_search_match(true)?,
            CommandAction::FindPreviousMatch => self.navigate_search_match(false)?,
            CommandAction::ToggleSceneInclusion => {
                if self.workspace == Workspace::Outline {
                    self.toggle_outline_inclusion()?;
                } else {
                    self.toggle_scene_card_inclusion()?;
                }
            }
            CommandAction::WindowSplit(orientation) => self.split_focused_window(orientation)?,
            CommandAction::WindowPrefix => {
                self.pane_navigation.set_prefix_active(true);
                self.menu_state.close();
                self.command_palette_state.close();
                self.message = r"Pane prefix · 1–4 focus · Tab next · Shift+Tab previous · H/V split · G/R resize · X close · M maximise · P layouts · ? help · Esc cancels".into();
            }
            CommandAction::WindowResize(grow) => self.resize_focused_window(grow)?,
            CommandAction::WindowFocusNext(reverse) => self.focus_window_next(reverse)?,
            CommandAction::WindowClose => self.close_focused_window()?,
            CommandAction::WindowCloseBuffer(close_pane) => self.begin_close_buffer(close_pane)?,
            CommandAction::NewScratchBuffer => {
                let id = self.editor.create_scratch_buffer();
                let choice = self
                    .loaded_buffer_choices()
                    .into_iter()
                    .find(|choice| choice.id == id)
                    .ok_or("new scratch buffer is unavailable")?;
                self.switch_to_buffer(&choice)?;
            }
            CommandAction::NewExternalTextFile => {
                let id = self.editor.create_scratch_buffer();
                let choice = self
                    .loaded_buffer_choices()
                    .into_iter()
                    .find(|choice| choice.id == id)
                    .ok_or("new external text buffer is unavailable")?;
                self.switch_to_buffer(&choice)?;
                self.start_file_browser(FileBrowserPurpose::SaveBufferAs)?;
            }
            CommandAction::SaveBuffer => self.save_buffer(false)?,
            CommandAction::SaveBufferAs => self.save_buffer(true)?,
            CommandAction::ExportCurrentScene => self.start_current_scene_export()?,
            CommandAction::ExportManuscriptMarkdown => {
                if let Err(error) = self.start_file_browser(FileBrowserPurpose::Compile(
                    story_document::CompileFormat::Markdown,
                )) {
                    self.message = format!("Could not open the manuscript export browser: {error}");
                }
            }
            CommandAction::SplitCurrentDocument => {
                if let Err(error) = self.start_split_current_document() {
                    self.message = format!("Document was not split: {error}");
                }
            }
            CommandAction::MergeSelectedScenes => {
                if let Err(error) = self.start_merge_selected_scenes() {
                    self.message = format!("Scenes were not merged: {error}");
                }
            }
            CommandAction::WindowOnly => self.keep_only_focused_window()?,
            CommandAction::WriteSelectedChapter => self.write_selected_chapter()?,
            CommandAction::CreateSection => {
                let Some(title) = arguments.map(str::trim).filter(|title| !title.is_empty()) else {
                    self.prompt_for_registered_command(
                        command_by_id("structure.section").unwrap(),
                    )?;
                    return Ok(());
                };
                self.create_section_at_selection(title)?;
            }
            CommandAction::CreateChapter => {
                let Some(title) = arguments.map(str::trim).filter(|title| !title.is_empty()) else {
                    self.prompt_for_registered_command(
                        command_by_id("structure.chapter").unwrap(),
                    )?;
                    return Ok(());
                };
                self.create_empty_chapter_at_selection(title)?;
            }
            CommandAction::ConfigureOutlinerColumns => self.open_outliner_columns_dialog(),
            CommandAction::SortOutlineSceneRows => self.open_scene_presentation_sort_dialog(),
            CommandAction::FilterOutlineByQuery => self.open_outline_filter_dialog(),
            CommandAction::SaveSceneQuery => self.start_save_scene_query(),
            CommandAction::SaveOutlinerView => self.start_save_outliner_view(),
            CommandAction::ApplyOutlinerView => self.open_outliner_view_picker(),
            CommandAction::SetSelectedScenePlannedWords => {
                self.start_selected_outline_target_words_edit()?
            }
            CommandAction::SetSelectedScenePovCharacter => {
                self.open_selected_scenes_pov_picker()?
            }
            CommandAction::SetSelectedSceneStartLocation => {
                self.open_selected_scenes_location_picker(BulkSceneAssociationField::StartLocation)?
            }
            CommandAction::SetSelectedSceneEndLocation => {
                self.open_selected_scenes_location_picker(BulkSceneAssociationField::EndLocation)?
            }
            CommandAction::EditSelectedSceneCharacters => self.open_scene_character_picker()?,
            CommandAction::RenameSelectedStructuralNode => self.start_selected_outline_rename()?,
            CommandAction::ConvertSelectedStructuralNode => {
                self.open_structural_conversion_dialog()?
            }
            CommandAction::InsertMultipleStructuralNodes => self.open_bulk_node_insert()?,
            CommandAction::ChooseSelectedSceneStatus => self.open_scene_status_picker()?,
            CommandAction::ConfigureManuscriptStatuses => self.open_manuscript_status_settings()?,
            CommandAction::MoveOutlineUp => self.move_selected_outline_entry(false)?,
            CommandAction::MoveOutlineDown => self.move_selected_outline_entry(true)?,
            CommandAction::PromoteOutlineItem => self.move_selected_outline_depth(false)?,
            CommandAction::DemoteOutlineItem => self.move_selected_outline_depth(true)?,
            CommandAction::GroupOutlineSelection => self.start_group_outline_items()?,
            CommandAction::UngroupOutlineItem => self.ungroup_selected_outline_group()?,
            CommandAction::DeleteSelectedOutlineItem => self.delete_selected_outline_item()?,
            CommandAction::DuplicateSelectedOutlineItem => {
                self.duplicate_selected_outline_item()?
            }
            CommandAction::MoveSceneEarlier => self.move_scene_card(-1)?,
            CommandAction::MoveSceneLater => self.move_scene_card(1)?,
            CommandAction::ArchiveSelectedScene => self.begin_scene_removal(false)?,
            CommandAction::ShowRemovedScenes => self.toggle_removed_scenes()?,
            CommandAction::RestoreSelectedScene => self.begin_scene_removal(true)?,
            CommandAction::ArchiveSelectedContentUnit => self.begin_content_unit_removal(false)?,
            CommandAction::ShowRemovedContentUnits => self.toggle_removed_content_units()?,
            CommandAction::RestoreSelectedContentUnit => self.begin_content_unit_removal(true)?,
            CommandAction::ArchiveSelectedStructuralNode => {
                self.begin_structural_node_removal(false)?
            }
            CommandAction::ShowRemovedStructuralNodes => self.toggle_removed_structural_nodes()?,
            CommandAction::RestoreSelectedStructuralNode => {
                self.begin_structural_node_removal(true)?
            }
            CommandAction::Save => {
                if self.writing_challenge.is_active() {
                    self.save()?;
                } else if self
                    .focused_registered_buffer_identity()
                    .and_then(|id| self.editor.get_buffer(id).map(|buffer| (id, buffer)))
                    .is_some_and(|(id, buffer)| {
                        id.starts_with("scratch-buffer:") && buffer.named_path.is_some()
                    })
                {
                    self.save_buffer(false)?;
                } else if self.project_session.is_temporary() {
                    if let Err(error) = self.start_save_project_as()
                        && !self.message.starts_with("Save conflict/error:")
                    {
                        self.message = format!("Choose a project location to save: {error}");
                    }
                } else {
                    let diagnostic_started = diagnostics::enabled().then(Instant::now);
                    let result = diagnostics::observe("explicit-save", || self.save_project());
                    if let Some(started) = diagnostic_started {
                        diagnostics::persistence(
                            "explicit-save",
                            started,
                            &result,
                            self.editor.has_dirty_manuscript_buffers(),
                        );
                    }
                    result?;
                }
            }
            CommandAction::SaveProjectAs => {
                if let Err(error) = self.start_save_project_as()
                    && !self.message.starts_with("Save conflict/error:")
                {
                    self.message = format!("Project was not saved as: {error}");
                }
            }
            CommandAction::BackupProjectArchive => {
                if let Err(error) =
                    self.start_file_browser(FileBrowserPurpose::BackupProjectArchive)
                {
                    self.message =
                        format!("Could not open the backup destination browser: {error}");
                }
            }
            CommandAction::OpenBackupPreferences => self.open_backup_preferences_dialog(),
            CommandAction::ShowBackupStatus => self.open_backup_status()?,
            CommandAction::RestoreProjectBackup => {
                if let Err(error) =
                    self.start_file_browser(FileBrowserPurpose::RestoreProjectBackupSource)
                {
                    self.message = format!("Could not open the backup selection browser: {error}");
                }
            }
            CommandAction::RequestQuit => self.request_quit(),
            CommandAction::Help => {
                if self.help_panel.is_some() {
                    self.close_context_help();
                } else {
                    self.show_context_help();
                }
            }
            CommandAction::ShowWelcome => self.show_welcome()?,
            CommandAction::ResumeTutorial => {
                self.menu_state.close();
                self.command_palette_state.close();
                self.resume_tutorial()?;
            }
            CommandAction::RestartTutorial => self.restart_tutorial()?,
            CommandAction::ResolveSaveConflict => {
                self.mode = Some('R');
                self.prompt = "Review Versions (v) · Save Recovery Copy (r) · Use Saved Version (u) · Keep My Changes (k) · Cancel (Esc)".into();
                self.message = format!(
                    "Your manuscript remains open and unsaved. Each choice preserves the on-disk copy unless you explicitly confirm Keep My Changes. {}",
                    self.save_conflict_context()
                );
            }
            CommandAction::RestoreRevisionHunk => self.request_revision_hunk_restore()?,
            CommandAction::RestoreRevisionDocument => self.request_revision_document_restore()?,
            CommandAction::Process {
                expand_transclusions,
            } => {
                let reports = if expand_transclusions {
                    self.app.run_processing_with_transclusions()?
                } else {
                    self.app.run_processing()?
                };
                self.message = reports
                    .into_iter()
                    .map(|report| format!("{:?}:{:?}", report.stage, report.status))
                    .collect::<Vec<_>>()
                    .join(" · ");
            }
            CommandAction::ProcessSelected {
                expand_transclusions,
            } => {
                let stages = parse_processing_stages(
                    arguments.ok_or("selected Compile command needs stage names")?,
                )?;
                let reports = self
                    .app
                    .run_processing_stages(&stages, expand_transclusions)?;
                self.message = reports
                    .into_iter()
                    .map(|report| format!("{:?}:{:?}", report.stage, report.status))
                    .collect::<Vec<_>>()
                    .join(" · ");
            }
            CommandAction::LegacyPalette => {
                self.execute_legacy_palette_command(
                    arguments.ok_or("legacy palette action requires its command text")?,
                )?;
            }
        }
        Ok(())
    }
    pub(super) fn dispatch_registered_command_id(
        &mut self,
        command_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.dispatch_registered_command_id_with_args(command_id, None)
    }
    pub(super) fn dispatch_registered_command_id_with_args(
        &mut self,
        command_id: &str,
        arguments: Option<&str>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::command(
            command_id,
            "command-id",
            "dispatch_registered_command_id_with_args",
        );
        if command_id == "plugin.manager" {
            self.open_plugin_manager();
            self.record_recent_command(command_id);
            return Ok(());
        }
        if command_id == "plugin.run-command" {
            self.open_plugin_command_picker();
            self.record_recent_command(command_id);
            return Ok(());
        }
        if matches!(
            command_id,
            "chronology.story-start"
                | "chronology.deadline"
                | "chronology.active-deadline"
                | "writing.goal-create"
                | "event.create-timed"
                | "event.edit-time"
        ) && arguments.is_none()
        {
            self.start_series_form(command_id)?;
            self.record_recent_command(command_id);
            return Ok(());
        }
        if command_id == "analysis.spellcheck" {
            let scope = match arguments.unwrap_or("current").trim() {
                "" | "current" => UnicodeInspectionScope::CurrentDocument,
                "branch" => UnicodeInspectionScope::SelectedBranch,
                "manuscript" => UnicodeInspectionScope::EntireManuscript,
                _ => return Err("Choose spelling scope: current, branch, or manuscript".into()),
            };
            self.start_spelling_review(scope)?;
            self.record_recent_command(command_id);
            return Ok(());
        }
        if command_id == "edit.preferences" && arguments.is_none() {
            self.open_editor_preferences_dialog();
            return Ok(());
        }
        if command_id == "analysis.report-builder" && arguments.is_none() {
            self.analytics_dialog_state
                .set_report_dialog(AnalyticsReportDialog::Builder {
                    name: String::new(),
                    previous_name: None,
                    dimension: story_analysis::report_builder::ReportDimension::Plotline,
                    cross_tab_by: None,
                    measure: story_analysis::report_builder::ReportMeasure::SceneCount,
                    scope_choices: report_scope_choices(&self.app)?,
                    scope_node_id: None,
                    publication_profile_name: None,
                    scope_index: 0,
                    filters: report_filter_choices(&self.app)?,
                    selected_filters: Vec::new(),
                    filter_index: 0,
                    focus: 0,
                });
            self.message =
                "Report Builder · group, optional cross-tab and filters · Ctrl+S saves and runs"
                    .into();
            return Ok(());
        }
        if command_id == "analysis.saved-reports" && arguments.is_none() {
            let reports = self.app.list_analysis_report_definitions()?;
            if reports.is_empty() {
                self.message = "No saved reports · use Analysis → Report Builder first".into();
            } else {
                self.analytics_dialog_state
                    .set_report_dialog(AnalyticsReportDialog::Saved {
                        scope_labels: report_scope_labels(&self.app, &reports)?,
                        reports,
                        selected: 0,
                        confirm_delete: false,
                    });
            }
            return Ok(());
        }
        if command_id == "scene.create" && arguments.is_none() {
            return self.start_scene_creation();
        }
        if command_id == "scene.move" && arguments.is_none() {
            return self.start_scene_move();
        }
        if command_id == "scene.open" && arguments.is_none() {
            return self.open_selected_outline_item();
        }
        if command_id == "document.open-selected-continuous" && arguments.is_none() {
            return self.open_selected_continuous_items();
        }
        if command_id == "scene.rename" && arguments.is_none() {
            self.start_scene_rename();
            return Ok(());
        }
        if command_id == "document.delete-selected" && arguments.is_none() {
            return self.delete_selected_outline_item();
        }
        if command_id == "scene.field" && arguments.is_none() {
            self.open_scene_planning_field_picker();
            return Ok(());
        }
        if self.workspace == Workspace::Cards
            && matches!(command_id, "outline.move-up" | "outline.move-down")
        {
            return self.move_selected_outline_entry(command_id == "outline.move-down");
        }
        if command_id == "edit.snippet-insert" && arguments.is_none() {
            self.open_snippet_chooser();
            return Ok(());
        }
        if command_id == "edit.snippet-list" && arguments.is_none() {
            self.dispatch_registered(CommandAction::OpenCommandPalette)?;
            if let Some(palette) = self.command_palette_state.current_mut() {
                palette.query = "snippet".into();
                palette.selected = 0;
                palette.exclude_command_id = Some("edit.snippet-list");
            }
            self.message = "Manage snippets · choose a project or personal snippet command".into();
            return Ok(());
        }
        let command = command_by_id(command_id)
            .ok_or_else(|| format!("registered command disappeared: {command_id}"))?;
        if let Some(reason) = self.command_disabled_reason(command) {
            diagnostics::rejected(reason);
            self.message = format!("{} unavailable: {reason}", command.label);
            return Ok(());
        }
        if command_id == "analysis.thesaurus" && arguments.is_none() {
            if let Some(selection) = self.selected_text().filter(|text| !text.trim().is_empty()) {
                self.execute_legacy_palette_command(&format!("thesaurus {}", selection.trim()))?;
            } else if let Some(word) = self.word_at_cursor() {
                self.execute_legacy_palette_command(&format!("thesaurus {word}"))?;
            } else {
                self.prompt_for_registered_command(command)?;
            }
        } else if command.takes_arguments && arguments.is_none() {
            self.prompt_for_registered_command(command)?;
        } else if command.action == CommandAction::LegacyPalette {
            self.dispatch_registered_with_args(
                command.action,
                arguments.or(command.palette_prefix),
            )?;
        } else {
            self.dispatch_registered_with_args(command.action, arguments)?;
        }
        if command_id == "view.cards" {
            self.record_tutorial_action("cards");
        }
        self.record_recent_command(command.id);
        Ok(())
    }
}
