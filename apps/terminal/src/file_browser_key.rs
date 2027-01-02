//! Keyboard handling for the shared file browser dialogue.

use crate::diagnostics;
use crate::{
    AppState, FileBrowserPurpose, HelpPanel, NewFolderDialog, PrintScope, PrintScopeContext,
    SingleLineEditResult, Workspace, create_staged_project_directory, default_authoring_workspace,
    edit_single_line, file_browser_ancestors, file_browser_entries_with_hidden,
    file_browser_leaf_name_is_safe, grapheme_count, imported_unicode_feedback,
    manuscript_staging_from_text_preview, safe_filename, set_file_browser_directory,
    single_line_replace_selection, validate_scrivener_destination, write_staged_project_marker,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use story_app::WriterApp;

impl AppState {
    pub(super) fn handle_file_browser_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        diagnostics::handler("modal", "handle_file_browser_key");
        let Some(mut browser) = self.file_browser.take() else {
            return Ok(());
        };
        if let Some(mut dialog) = browser.new_folder_dialog.take() {
            match key.code {
                KeyCode::Esc => {
                    self.message = "New folder cancelled; no directory was created".into()
                }
                KeyCode::Tab => dialog.focus = (dialog.focus + 1) % 3,
                KeyCode::BackTab => dialog.focus = (dialog.focus + 2) % 3,
                KeyCode::Enter | KeyCode::Char(' ') if dialog.focus == 2 => {
                    self.message = "New folder cancelled; no directory was created".into()
                }
                KeyCode::Enter | KeyCode::Char(' ')
                    if dialog.focus == 1 || (key.code == KeyCode::Enter && dialog.focus == 0) =>
                {
                    let name = dialog.name.trim();
                    if !file_browser_leaf_name_is_safe(name) {
                        self.message = "Enter a valid folder name without path separators".into();
                        browser.new_folder_dialog = Some(dialog);
                    } else {
                        let path = browser.current_dir.join(name);
                        match fs::create_dir(&path) {
                            Ok(()) => {
                                let current_dir = browser.current_dir.clone();
                                match set_file_browser_directory(&mut browser, current_dir) {
                                    Ok(()) => {
                                        self.message = format!(
                                            "Created folder {}",
                                            path.file_name().unwrap_or_default().to_string_lossy()
                                        )
                                    }
                                    Err(error) => {
                                        self.message = format!(
                                            "Created folder, but could not refresh the browser: {error}"
                                        )
                                    }
                                }
                            }
                            Err(error) => {
                                self.message = format!("Could not create folder: {error}");
                                browser.new_folder_dialog = Some(dialog);
                            }
                        }
                    }
                }
                KeyCode::Char(_)
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::Backspace
                | KeyCode::Delete
                    if dialog.focus == 0 =>
                {
                    match edit_single_line(
                        &mut dialog.name,
                        &mut dialog.cursor,
                        &mut dialog.selection_anchor,
                        key,
                        self.clipboard_state.text_mut(),
                    ) {
                        SingleLineEditResult::Copied => {
                            self.message = "Folder name copied to WIDE's clipboard".into()
                        }
                        SingleLineEditResult::Cut => {
                            self.message = "Folder name cut to WIDE's clipboard".into()
                        }
                        SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
                    }
                    browser.new_folder_dialog = Some(dialog);
                }
                _ => browser.new_folder_dialog = Some(dialog),
            }
            self.retain_file_browser(browser);
            return Ok(());
        }
        if browser.path_editing {
            match key.code {
                KeyCode::Esc => {
                    browser.path_editing = false;
                    browser.path_selection_anchor = None;
                    self.message = "Path entry cancelled".into();
                }
                KeyCode::Enter => {
                    let entered = browser.path_input.trim();
                    let path = if entered == "~" {
                        std::env::var_os("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_default()
                    } else if let Some(rest) = entered.strip_prefix("~/") {
                        std::env::var_os("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_default()
                            .join(rest)
                    } else {
                        PathBuf::from(entered)
                    };
                    if browser.purpose == FileBrowserPurpose::OpenProject
                        && path.join("project.toml").is_file()
                    {
                        self.request_open_project(path)?;
                        return Ok(());
                    }
                    match set_file_browser_directory(&mut browser, path.clone()) {
                        Ok(()) => {
                            browser.path_editing = false;
                            browser.overwrite_confirmed = false;
                            browser.path_selection_anchor = None;
                            self.message = format!("Showing {}", browser.current_dir.display());
                        }
                        Err(error) => {
                            self.message = format!("Could not open {}: {error}", path.display());
                        }
                    }
                }
                KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    browser.path_selection_anchor = Some(0);
                    browser.path_cursor = grapheme_count(&browser.path_input);
                    single_line_replace_selection(
                        &mut browser.path_input,
                        &mut browser.path_cursor,
                        &mut browser.path_selection_anchor,
                        "",
                    );
                }
                KeyCode::Char(_)
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Home
                | KeyCode::End
                | KeyCode::Backspace
                | KeyCode::Delete => {
                    match edit_single_line(
                        &mut browser.path_input,
                        &mut browser.path_cursor,
                        &mut browser.path_selection_anchor,
                        key,
                        self.clipboard_state.text_mut(),
                    ) {
                        SingleLineEditResult::Copied => {
                            self.message = "Selected path text copied to WIDE's clipboard".into()
                        }
                        SingleLineEditResult::Cut => {
                            self.message = "Selected path text cut to WIDE's clipboard".into()
                        }
                        SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
                    }
                }
                _ => {}
            }
            self.retain_file_browser(browser);
            return Ok(());
        }
        // New Project exposes its book type and actions as focusable controls.
        // Enter activates the focused action; Space toggles the book-type choice.
        let key = if (matches!(browser.purpose, FileBrowserPurpose::Compile(_))
            && key.code == KeyCode::Char('f')
            && key.modifiers == KeyModifiers::ALT)
            || (browser.purpose == FileBrowserPurpose::NewProject
                && browser.focus == 4
                && matches!(key.code, KeyCode::Left | KeyCode::Right))
        {
            KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)
        } else if browser.purpose == FileBrowserPurpose::NewProject
            && (key.code == KeyCode::Enter
                || (key.code == KeyCode::Char(' ') && matches!(browser.focus, 4..=6)))
        {
            match browser.focus {
                2 => {
                    browser.focus = 4;
                    self.message =
                        "Choose Fiction or Non-fiction · Enter selects the book type".into();
                    self.retain_file_browser(browser);
                    return Ok(());
                }
                4 if key.code == KeyCode::Enter => {
                    browser.focus = 5;
                    let selected_type = match browser.new_project_book_type {
                        Some(story_core::BookType::Nonfiction) => "Non-fiction",
                        _ => "Fiction",
                    };
                    self.message = format!(
                        "{selected_type} selected · Enter creates the project · Space changes book type"
                    );
                    self.retain_file_browser(browser);
                    return Ok(());
                }
                4 if key.code == KeyCode::Char(' ') => {
                    KeyEvent::new(KeyCode::F(2), KeyModifiers::NONE)
                }
                5 => KeyEvent::new(KeyCode::F(5), KeyModifiers::NONE),
                6 => KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
                _ => key,
            }
        } else {
            key
        };
        if let Some(preview) = browser.text_import_preview.as_ref() {
            match key.code {
                KeyCode::Esc => {
                    browser.text_import_preview = None;
                    browser.preview_scroll = 0;
                    self.message = "Import preview closed · source file remains unchanged".into();
                }
                KeyCode::Up => browser.preview_scroll = browser.preview_scroll.saturating_sub(1),
                KeyCode::Down => browser.preview_scroll = browser.preview_scroll.saturating_add(1),
                KeyCode::PageUp => {
                    browser.preview_scroll = browser.preview_scroll.saturating_sub(10)
                }
                KeyCode::PageDown => {
                    browser.preview_scroll = browser.preview_scroll.saturating_add(10)
                }
                KeyCode::F(2) | KeyCode::Char('o')
                    if preview.source_type == story_import::SourceType::Org
                        && (key.code == KeyCode::F(2) || key.modifiers == KeyModifiers::ALT) =>
                {
                    browser.org_import_mode = match browser.org_import_mode {
                        story_import::OrgImportMode::SingleDocument => {
                            story_import::OrgImportMode::HeadingHierarchy
                        }
                        story_import::OrgImportMode::HeadingHierarchy => {
                            story_import::OrgImportMode::SingleDocument
                        }
                    };
                    let source = browser
                        .entries
                        .get(browser.selected)
                        .map(|(name, _)| browser.current_dir.join(name));
                    match source {
                        Some(source) => match story_import::inspect_text_document(
                            source,
                            browser.org_import_mode,
                        ) {
                            Ok(next) => {
                                browser.text_import_preview =
                                    Some(manuscript_staging_from_text_preview(next));
                                browser.preview_scroll = 0;
                            }
                            Err(error) => {
                                self.message = format!("Could not rebuild preview: {error}")
                            }
                        },
                        None => self.message = "Import source is no longer selected".into(),
                    }
                }
                KeyCode::F(5) | KeyCode::Enter => {
                    let original_preview = browser
                        .text_import_preview
                        .as_ref()
                        .cloned()
                        .ok_or("import preview disappeared")?;
                    let preview = browser
                        .text_import_preview
                        .take()
                        .ok_or("import preview disappeared")?;
                    match self.app.import_staged_manuscript(&preview) {
                        Ok((run, scenes)) => {
                            self.refresh()?;
                            self.file_browser = None;
                            self.workspace = Workspace::Outline;
                            self.selected = scenes
                                .first()
                                .and_then(|scene| {
                                    self.scene_projection
                                        .scenes()
                                        .iter()
                                        .position(|row| row.0 == *scene)
                                })
                                .unwrap_or(0);
                            let unicode_feedback = self
                                .app
                                .get_import_run_summary(run)
                                .ok()
                                .and_then(|summary| imported_unicode_feedback(&summary.warnings));
                            self.message = if let Some(feedback) = unicode_feedback {
                                format!("Imported · {feedback}")
                            } else {
                                format!(
                                    "Imported {} unit(s) · {} scene(s) · run {run} · source unchanged",
                                    preview.units.len(),
                                    scenes.len()
                                )
                            };
                            return Ok(());
                        }
                        Err(error) => {
                            browser.text_import_preview = Some(original_preview);
                            self.message = format!("Document import failed: {error}");
                        }
                    }
                }
                _ => {}
            }
            self.retain_file_browser(browser);
            return Ok(());
        }
        let mut close = false;
        match key.code {
            KeyCode::F(3) | KeyCode::Char('p')
                if key.code == KeyCode::F(3) || key.modifiers == KeyModifiers::ALT =>
            {
                browser.path_editing = true;
                browser.path_input = browser.current_dir.display().to_string();
                browser.path_cursor = grapheme_count(&browser.path_input);
                browser.path_selection_anchor = None;
                self.message = "Enter an absolute path or use ~ for your home folder · Enter opens · Esc cancels".into();
            }
            KeyCode::F(6) | KeyCode::Char('h')
                if key.code == KeyCode::F(6) || key.modifiers == KeyModifiers::ALT =>
            {
                let selected = browser
                    .entries
                    .get(browser.selected)
                    .map(|(name, _)| name.clone());
                browser.show_hidden = !browser.show_hidden;
                browser.entries =
                    file_browser_entries_with_hidden(&browser.current_dir, browser.show_hidden)?;
                browser.selected = selected
                    .and_then(|name| browser.entries.iter().position(|(entry, _)| *entry == name))
                    .unwrap_or(0);
                self.message = if browser.show_hidden {
                    "Hidden files shown"
                } else {
                    "Hidden files hidden"
                }
                .into();
            }
            KeyCode::Esc => {
                close = true;
                if browser.purpose == FileBrowserPurpose::SaveProjectAs
                    && self.project_transition.quit_after_save()
                {
                    self.project_transition.set_quit_after_save(false);
                    self.mode = Some('q');
                    self.prompt =
                        "Save Project and Quit (s) · Keep Work (k) · Quit Without Saving (d) · Cancel (Esc)".into();
                    self.message = "Project copy cancelled; no permanent copy was created. Your temporary project remains open.".into();
                } else if browser.purpose == FileBrowserPurpose::SaveProjectAs
                    && self.project_transition.close_after_save()
                {
                    self.project_transition.set_close_after_save(false);
                    self.mode = Some('X');
                    if self.project_transition.has_pending_project_open() {
                        self.prompt = "Save Project and Open Selected (s) · Discard and Open Selected (d) · Cancel (Esc)".into();
                        self.message = "Save As cancelled; your current project remains open and the selected project has not been opened.".into();
                    } else {
                        self.prompt =
                            "Save Project and Close (s) · Discard and Close (d) · Cancel (Esc)"
                                .into();
                        self.message =
                            "Project copy cancelled; your temporary project remains open.".into();
                    }
                } else {
                    self.message = "File selection cancelled".into();
                }
            }
            KeyCode::Tab if browser.purpose == FileBrowserPurpose::NewProject => {
                browser.focus = match browser.focus {
                    2 => 4,
                    4 => 5,
                    5 => 6,
                    _ => 2,
                };
            }
            KeyCode::BackTab if browser.purpose == FileBrowserPurpose::NewProject => {
                browser.focus = match browser.focus {
                    2 => 6,
                    4 => 2,
                    5 => 4,
                    _ => 5,
                };
            }
            KeyCode::Tab if browser.purpose == FileBrowserPurpose::OpenProject => {
                browser.focus = (browser.focus + 1) % 2;
            }
            KeyCode::BackTab if browser.purpose == FileBrowserPurpose::OpenProject => {
                browser.focus = (browser.focus + 1) % 2;
            }
            KeyCode::Tab => browser.focus = (browser.focus + 1) % 3,
            KeyCode::BackTab => browser.focus = (browser.focus + 2) % 3,
            KeyCode::Up => {
                if browser.focus == 0 && browser.purpose != FileBrowserPurpose::NewProject {
                    browser.tree_selected = browser.tree_selected.saturating_sub(1);
                    browser.overwrite_confirmed = false;
                } else if browser.focus == 1 && !browser.entries.is_empty() {
                    browser.selected = browser.selected.saturating_sub(1);
                    browser.overwrite_confirmed = false;
                }
            }
            KeyCode::Down => {
                if browser.focus == 0 && browser.purpose != FileBrowserPurpose::NewProject {
                    browser.tree_selected = (browser.tree_selected + 1).min(
                        file_browser_ancestors(&browser.current_dir)
                            .len()
                            .saturating_sub(1),
                    );
                    browser.overwrite_confirmed = false;
                } else if browser.focus == 1 && !browser.entries.is_empty() {
                    browser.selected = (browser.selected + 1).min(browser.entries.len() - 1);
                    browser.overwrite_confirmed = false;
                }
            }
            KeyCode::Home
                if browser.focus == 0 && browser.purpose != FileBrowserPurpose::NewProject =>
            {
                if let Some(home) = std::env::var_os("HOME").map(PathBuf::from)
                    && home.is_dir()
                {
                    match set_file_browser_directory(&mut browser, home) {
                        Ok(()) => browser.overwrite_confirmed = false,
                        Err(error) => self.message = format!("Could not open folder: {error}"),
                    }
                }
            }
            KeyCode::Char('s')
                if browser.print_scope.is_some() && key.modifiers.contains(KeyModifiers::ALT) =>
            {
                let choices = browser
                    .print_context
                    .as_ref()
                    .map(PrintScopeContext::available_scopes)
                    .unwrap_or_else(|| vec![PrintScope::EntireManuscript]);
                let current = browser.print_scope.unwrap_or(PrintScope::EntireManuscript);
                let next_index = choices
                    .iter()
                    .position(|scope| *scope == current)
                    .map_or(0, |index| (index + 1) % choices.len());
                browser.print_scope = choices.get(next_index).copied();
                browser.overwrite_confirmed = false;
                let label = browser
                    .print_context
                    .as_ref()
                    .zip(browser.print_scope)
                    .map(|(context, scope)| context.label(scope))
                    .unwrap_or("Entire Manuscript");
                self.message = format!("Print scope: {label}");
            }
            KeyCode::F(5) if browser.print_scope.is_some() => {
                match self.start_system_print(&browser) {
                    Ok(()) => close = true,
                    Err(error) => {
                        self.message = error;
                        self.retain_file_browser(browser);
                        return Ok(());
                    }
                }
            }
            KeyCode::F(2) => {
                if browser.purpose == FileBrowserPurpose::NewProject {
                    let selected_type = match browser.new_project_book_type {
                        None => story_core::BookType::Fiction,
                        Some(story_core::BookType::Fiction) => story_core::BookType::Nonfiction,
                        Some(story_core::BookType::Nonfiction | story_core::BookType::Custom) => {
                            story_core::BookType::Fiction
                        }
                    };
                    if browser.name == "My Novel" || browser.name == "My Book" {
                        browser.name = match selected_type {
                            story_core::BookType::Nonfiction => "My Book",
                            story_core::BookType::Fiction | story_core::BookType::Custom => {
                                "My Novel"
                            }
                        }
                        .to_owned();
                        browser.name_cursor = grapheme_count(&browser.name);
                        browser.name_selection_anchor = None;
                        if !browser.folder_name_overridden {
                            browser.folder_name = browser.name.clone();
                        }
                    }
                    browser.new_project_book_type = Some(selected_type);
                    browser.overwrite_confirmed = false;
                    self.message = format!(
                        "Book type: {} · press Space or ←/→ to change",
                        match browser.new_project_book_type {
                            Some(story_core::BookType::Fiction) => "Fiction",
                            Some(story_core::BookType::Nonfiction) => "Non-fiction",
                            Some(story_core::BookType::Custom) | None => "Custom",
                        }
                    );
                } else if let FileBrowserPurpose::Compile(current) = browser.purpose {
                    let formats = [
                        story_document::CompileFormat::PlainText,
                        story_document::CompileFormat::Markdown,
                        story_document::CompileFormat::Html,
                        story_document::CompileFormat::Epub,
                        story_document::CompileFormat::Docx,
                        story_document::CompileFormat::Pdf,
                        story_document::CompileFormat::TypstPdf,
                        story_document::CompileFormat::Odt,
                        story_document::CompileFormat::Rtf,
                        story_document::CompileFormat::Latex,
                    ];
                    let next = formats[(formats
                        .iter()
                        .position(|format| *format == current)
                        .unwrap_or(0)
                        + 1)
                        % formats.len()];
                    let stem = Path::new(&browser.name)
                        .file_stem()
                        .and_then(|stem| stem.to_str())
                        .unwrap_or("Manuscript");
                    browser.name = format!("{stem}.{}", next.extension());
                    browser.name_cursor = grapheme_count(&browser.name);
                    browser.name_selection_anchor = None;
                    browser.purpose = FileBrowserPurpose::Compile(next);
                    browser.overwrite_confirmed = false;
                }
            }
            KeyCode::F(4) | KeyCode::Enter
                if browser.purpose == FileBrowserPurpose::ImportScrivenerDestination
                    && (key.code == KeyCode::F(4) || browser.focus == 2) =>
            {
                let folder_name = browser.name.trim().to_owned();
                let wizard = self
                    .scrivener_import_state
                    .current_mut()
                    .ok_or("Scrivener import preview is no longer available")?;
                match validate_scrivener_destination(
                    &wizard.inventory,
                    &browser.current_dir,
                    &folder_name,
                ) {
                    Ok((parent, destination)) => {
                        wizard.series_root = parent;
                        wizard.folder_name = folder_name;
                        wizard.destination_selected = true;
                        self.message = format!(
                            "Destination selected: {} · Enter imports · Esc returns to the outline",
                            destination.display()
                        );
                        close = true;
                    }
                    Err(error) => {
                        self.message = error;
                        self.retain_file_browser(browser);
                        return Ok(());
                    }
                }
            }
            KeyCode::F(4)
                if matches!(
                    browser.purpose,
                    FileBrowserPurpose::NewProject | FileBrowserPurpose::SaveProjectAs
                ) =>
            {
                browser.focus = 2;
                browser.overwrite_confirmed = false;
                self.message = if browser.purpose == FileBrowserPurpose::NewProject {
                    "Enter the book title · WIDE chooses temporary storage automatically".into()
                } else {
                    format!(
                        "Selected parent folder {} · enter a project name",
                        browser.current_dir.display()
                    )
                };
            }
            KeyCode::Char('/')
                if browser.focus == 0 && browser.purpose != FileBrowserPurpose::NewProject =>
            {
                let root = PathBuf::from(std::path::MAIN_SEPARATOR.to_string());
                match set_file_browser_directory(&mut browser, root) {
                    Ok(()) => browser.overwrite_confirmed = false,
                    Err(error) => self.message = format!("Could not open filesystem root: {error}"),
                }
            }
            KeyCode::Enter
                if browser.focus == 0 && browser.purpose != FileBrowserPurpose::NewProject =>
            {
                let ancestors = file_browser_ancestors(&browser.current_dir);
                if let Some(path) = ancestors.get(browser.tree_selected).cloned() {
                    if browser.purpose == FileBrowserPurpose::OpenProject
                        && path.join("project.toml").is_file()
                    {
                        match self.request_open_project(path) {
                            Ok(()) => close = self.file_browser.is_none(),
                            Err(error) => {
                                self.message = format!(
                                    "That Writer's IDE project could not be opened: {error}. The current project is unchanged."
                                );
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    } else {
                        match set_file_browser_directory(&mut browser, path) {
                            Ok(()) => browser.overwrite_confirmed = false,
                            Err(error) => self.message = format!("Could not open folder: {error}"),
                        }
                    }
                }
            }
            KeyCode::Enter
                if browser.purpose == FileBrowserPurpose::NewProject && browser.focus == 2 =>
            {
                browser.focus = 4;
            }
            KeyCode::Left | KeyCode::Right
                if browser.purpose == FileBrowserPurpose::NewProject && browser.focus == 4 =>
            {
                let selected_type = match browser.new_project_book_type {
                    Some(story_core::BookType::Nonfiction) => story_core::BookType::Fiction,
                    _ => story_core::BookType::Nonfiction,
                };
                if browser.name == "My Novel" || browser.name == "My Book" {
                    browser.name = match selected_type {
                        story_core::BookType::Nonfiction => "My Book",
                        _ => "My Novel",
                    }
                    .to_owned();
                    browser.name_cursor = grapheme_count(&browser.name);
                    browser.name_selection_anchor = None;
                    if !browser.folder_name_overridden {
                        browser.folder_name = browser.name.clone();
                    }
                }
                browser.new_project_book_type = Some(selected_type);
            }
            KeyCode::Enter
                if browser.focus == 2
                    && matches!(
                        browser.purpose,
                        FileBrowserPurpose::ImportScrivenerSource
                            | FileBrowserPurpose::ImportScrivenerCurrent
                            | FileBrowserPurpose::ImportScrivenerSeries
                    ) =>
            {
                match self.start_scrivener_import_from_browser(&browser) {
                    Ok(()) => close = true,
                    Err(error) => {
                        self.message = format!("Scrivener import was not started: {error}");
                    }
                }
            }
            KeyCode::F(5) if browser.purpose == FileBrowserPurpose::RestoreProjectBackupSource => {
                self.message =
                    "Choose a .wide.zip backup in Folder Contents, then press Enter".into();
                self.retain_file_browser(browser);
                return Ok(());
            }
            KeyCode::Backspace | KeyCode::Left
                if browser.focus != 2 && browser.purpose != FileBrowserPurpose::NewProject =>
            {
                if let Some(parent) = browser.current_dir.parent().map(Path::to_owned) {
                    match set_file_browser_directory(&mut browser, parent) {
                        Ok(()) => browser.overwrite_confirmed = false,
                        Err(error) => {
                            self.message = format!("Could not open parent folder: {error}")
                        }
                    }
                }
            }
            KeyCode::Enter
                if browser.focus == 1 && browser.purpose != FileBrowserPurpose::NewProject =>
            {
                if let Some((name, is_dir)) = browser.entries.get(browser.selected).cloned() {
                    if is_dir {
                        let path = browser.current_dir.join(name);
                        if matches!(
                            browser.purpose,
                            FileBrowserPurpose::ImportScrivenerSource
                                | FileBrowserPurpose::ImportScrivenerCurrent
                                | FileBrowserPurpose::ImportScrivenerSeries
                        ) && path
                            .extension()
                            .is_some_and(|extension| extension == "scriv")
                        {
                            match self.start_scrivener_import_from_browser(&browser) {
                                Ok(()) => close = true,
                                Err(error) => {
                                    self.message = format!(
                                        "Scrivener import could not start: {error}. The source project was not changed."
                                    );
                                    self.retain_file_browser(browser);
                                    return Ok(());
                                }
                            }
                        } else if browser.purpose == FileBrowserPurpose::OpenProject
                            && path.join("project.toml").is_file()
                        {
                            match self.request_open_project(path) {
                                Ok(()) => close = self.file_browser.is_none(),
                                Err(error) => {
                                    self.message = format!(
                                        "That Writer's IDE project could not be opened: {error}. The current project is unchanged."
                                    );
                                    self.retain_file_browser(browser);
                                    return Ok(());
                                }
                            }
                        } else {
                            match set_file_browser_directory(&mut browser, path) {
                                Ok(()) => browser.overwrite_confirmed = false,
                                Err(error) => {
                                    self.message = format!("Could not open folder: {error}")
                                }
                            }
                        }
                    } else if matches!(
                        browser.purpose,
                        FileBrowserPurpose::ImportScrivenerSource
                            | FileBrowserPurpose::ImportScrivenerCurrent
                            | FileBrowserPurpose::ImportScrivenerSeries
                    ) {
                        if !name.ends_with(".scrivx") {
                            self.message = "Select a Scrivener project or .scrivx manifest and press Enter to import into temporary workspace".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        } else {
                            match self.start_scrivener_import_from_browser(&browser) {
                                Ok(()) => close = true,
                                Err(error) => {
                                    self.message =
                                        format!("Scrivener import was not started: {error}");
                                    self.retain_file_browser(browser);
                                    return Ok(());
                                }
                            }
                        }
                    } else {
                        if browser.purpose == FileBrowserPurpose::RestoreProjectBackupSource {
                            let source = browser.current_dir.join(&name);
                            match fs::symlink_metadata(&source) {
                                Ok(metadata) if metadata.file_type().is_file() => {}
                                _ => {
                                    self.message = "Choose a regular backup archive; symbolic links are not accepted".into();
                                    self.retain_file_browser(browser);
                                    return Ok(());
                                }
                            }
                            if !name.ends_with(".wide.zip") {
                                self.message = "Choose a WIDE .wide.zip backup archive".into();
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                            browser.restore_archive = Some(source.canonicalize()?);
                            browser.purpose = FileBrowserPurpose::RestoreProjectBackupDestination;
                            browser.name = "Restored Project".into();
                            browser.name_cursor = grapheme_count(&browser.name);
                            browser.name_selection_anchor = None;
                            browser.focus = 2;
                            browser.overwrite_confirmed = false;
                            self.message = "Choose a new folder name and parent · restore verifies the archive and never replaces the current project or backup".into();
                        } else if browser.purpose == FileBrowserPurpose::InsertPicture {
                            let extension = Path::new(&name)
                                .extension()
                                .and_then(|value| value.to_str())
                                .unwrap_or_default()
                                .to_ascii_lowercase();
                            if !matches!(extension.as_str(), "png" | "jpg" | "jpeg") {
                                self.message = "Choose a PNG or JPEG image file".into();
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                            browser.name = browser
                                .picture_replacement
                                .as_ref()
                                .map(|target| target.alt_text.clone())
                                .unwrap_or_else(|| {
                                    Path::new(&name)
                                        .file_stem()
                                        .and_then(|value| value.to_str())
                                        .unwrap_or("Illustration")
                                        .to_owned()
                                });
                            self.message = "Edit Alternative text · Enter inserts the image at the manuscript cursor".into();
                        } else {
                            browser.name = name;
                        }
                        browser.name_cursor = grapheme_count(&browser.name);
                        browser.name_selection_anchor = None;
                        browser.focus = 2;
                        browser.overwrite_confirmed = false;
                    }
                }
            }
            KeyCode::F(7) if browser.purpose == FileBrowserPurpose::OpenProject => {
                self.message =
                    "Open Project only opens existing WIDE projects; select a project folder"
                        .into();
            }
            KeyCode::F(7) | KeyCode::Char('n')
                if browser.purpose != FileBrowserPurpose::NewProject
                    && (key.code == KeyCode::F(7) || key.modifiers == KeyModifiers::ALT) =>
            {
                browser.new_folder_dialog = Some(NewFolderDialog::default());
                self.message =
                    "Enter a folder name · Enter creates it · Esc cancels without changes".into();
            }
            KeyCode::F(5) | KeyCode::Enter if browser.focus == 2 || key.code == KeyCode::F(5) => {
                let name = browser.name.trim();
                if (browser.purpose == FileBrowserPurpose::NewProject && name.is_empty())
                    || (browser.purpose != FileBrowserPurpose::NewProject
                        && !matches!(
                            browser.purpose,
                            FileBrowserPurpose::OpenProject
                                | FileBrowserPurpose::OpenTextFile
                                | FileBrowserPurpose::InsertFile
                                | FileBrowserPurpose::InsertPicture
                                | FileBrowserPurpose::ImportDocument
                                | FileBrowserPurpose::ImportScrivenerSource
                                | FileBrowserPurpose::ImportScrivenerCurrent
                                | FileBrowserPurpose::ImportScrivenerSeries
                        )
                        && !file_browser_leaf_name_is_safe(name))
                {
                    self.message = if browser.purpose == FileBrowserPurpose::NewProject {
                        "Enter a book title before continuing".into()
                    } else {
                        "Enter a valid name".into()
                    };
                    self.retain_file_browser(browser);
                    return Ok(());
                }
                let destination = browser.current_dir.join(name);
                match browser.purpose {
                    FileBrowserPurpose::OpenProject => {
                        let tree_project = file_browser_ancestors(&browser.current_dir)
                            .get(browser.tree_selected)
                            .filter(|path| path.join("project.toml").is_file())
                            .cloned();
                        let listed_project = browser
                            .entries
                            .get(browser.selected)
                            .map(|entry| browser.current_dir.join(&entry.0))
                            .filter(|path| path.is_dir() && path.join("project.toml").is_file());
                        let project_path = if browser.focus == 0 {
                            tree_project.or(listed_project)
                        } else {
                            listed_project.or(tree_project)
                        };
                        let Some(project_path) = project_path else {
                            self.message = "Select a Writer's IDE project folder and press Enter. Ordinary folders open for browsing.".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        match self.request_open_project(project_path) {
                            Ok(()) => close = self.file_browser.is_none(),
                            Err(error) => {
                                self.message = format!(
                                    "That Writer's IDE project could not be opened: {error}. The current project is unchanged."
                                );
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::OpenTextFile => {
                        let Some(source) =
                            browser
                                .entries
                                .get(browser.selected)
                                .and_then(|(item, is_dir)| {
                                    (!is_dir).then(|| browser.current_dir.join(item))
                                })
                        else {
                            self.message = "Select a text file, then press Enter to open it".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        let target_pane_id = browser.target_pane_id.ok_or_else(|| {
                            io::Error::other("Open Text File has no originating pane identity")
                        })?;
                        match self.open_external_text_file(&source, target_pane_id) {
                            Ok(()) => close = true,
                            Err(error) => {
                                self.message = format!("Could not open text file: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::InsertFile => {
                        let Some(source) =
                            browser
                                .entries
                                .get(browser.selected)
                                .and_then(|(item, is_dir)| {
                                    (!is_dir).then(|| browser.current_dir.join(item))
                                })
                        else {
                            self.message =
                                "Select a text file, then press Enter to insert it".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        match fs::read_to_string(&source) {
                            Ok(text) => {
                                let label = source
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or("file");
                                if self.insert_text_undoably(&text, &format!("Inserted {label}")) {
                                    close = true;
                                } else {
                                    self.retain_file_browser(browser);
                                    return Ok(());
                                }
                            }
                            Err(error) => {
                                self.message =
                                    format!("Could not insert {}: {error}", source.display());
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::InsertPicture => {
                        let Some(source) =
                            browser
                                .entries
                                .get(browser.selected)
                                .and_then(|(item, is_dir)| {
                                    (!is_dir).then(|| browser.current_dir.join(item))
                                })
                        else {
                            self.message = "Select a PNG or JPEG image, then press Enter".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        let selected_name = source
                            .file_stem()
                            .and_then(|stem| stem.to_str())
                            .unwrap_or("Illustration");
                        let alt_text = if browser.name.trim().is_empty() {
                            selected_name
                        } else {
                            browser.name.trim()
                        };
                        let imported = if let Some(target) = browser.picture_replacement.as_ref() {
                            self.import_and_replace_picture(&source, alt_text, target)
                        } else {
                            self.import_and_insert_picture(&source, alt_text, None)
                        };
                        if imported {
                            close = true;
                        } else {
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                    }
                    FileBrowserPurpose::ImportDocument => {
                        let Some(source) =
                            browser
                                .entries
                                .get(browser.selected)
                                .and_then(|(item, is_dir)| {
                                    (!is_dir).then(|| browser.current_dir.join(item))
                                })
                        else {
                            self.message =
                                "Select a supported document (TXT, Markdown, Org, DOCX, RTF, ODT, HTML/HTM, or EPUB) to preview import; legacy DOC is unsupported".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        match story_import::inspect_manuscript(&source) {
                            Ok(preview) => {
                                let words = preview
                                    .units
                                    .iter()
                                    .map(|unit| unit.body_markdown.split_whitespace().count())
                                    .sum::<usize>();
                                self.message = format!(
                                    "Import preview: {} unit(s), about {words} words, {} item(s) need review · Enter imports · Esc returns",
                                    preview.units.len(),
                                    preview.unsupported.len()
                                );
                                browser.text_import_preview = Some(preview);
                                browser.preview_scroll = 0;
                            }
                            Err(error) => {
                                self.message = format!("Could not preview document: {error}");
                            }
                        }
                    }
                    FileBrowserPurpose::InspectDocxReview => {
                        let Some(source) =
                            browser
                                .entries
                                .get(browser.selected)
                                .and_then(|(item, is_dir)| {
                                    (!is_dir).then(|| browser.current_dir.join(item))
                                })
                        else {
                            self.message = "Select a DOCX file, then press Enter".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        match self.app.inspect_docx_review(&source) {
                            Ok(items) if items.is_empty() => {
                                self.message = format!(
                                    "No tracked changes or comments were found in {}",
                                    source.display()
                                );
                                close = true;
                            }
                            Ok(items) => {
                                let lines = items
                                    .into_iter()
                                    .map(|item| {
                                        let paragraph = item
                                            .paragraph_index
                                            .map(|index| format!("paragraph {}", index + 1))
                                            .unwrap_or_else(|| "paragraph unknown".into());
                                        let author =
                                            item.author.unwrap_or_else(|| "unknown author".into());
                                        let date = item
                                            .date
                                            .map(|date| format!(" · {date}"))
                                            .unwrap_or_default();
                                        let anchor = item
                                            .anchor_text
                                            .map(|text| format!(" · on: {text}"))
                                            .unwrap_or_default();
                                        format!(
                                            "{} · {paragraph} · {author}{date}: {}{anchor}",
                                            item.kind, item.text
                                        )
                                    })
                                    .collect::<Vec<_>>();
                                self.help_panel = Some(HelpPanel {
                                    title: format!("DOCX Review · {}", source.display()),
                                    lines,
                                    scroll: 0,
                                });
                                self.message = "DOCX review inspection · Esc returns to the originating workspace".into();
                                close = true;
                            }
                            Err(error) => {
                                self.message = format!("Could not inspect DOCX review: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::ImportScrivenerSource => {
                        let source = browser
                            .entries
                            .get(browser.selected)
                            .map(|(item, _)| browser.current_dir.join(item))
                            .filter(|path| {
                                (path.is_dir()
                                    && path.extension().is_some_and(|ext| ext == "scriv"))
                                    || (path.is_file()
                                        && path.extension().is_some_and(|ext| ext == "scrivx"))
                            });
                        let Some(source) = source else {
                            self.message =
                                "Select a .scriv project folder or .scrivx manifest, then press Enter"
                                    .into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        match self.start_scrivener_import_standalone(source) {
                            Ok(()) => close = true,
                            Err(error) => {
                                self.message =
                                    format!("Could not inspect Scrivener project: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::ImportScrivenerCurrent => {
                        let source = browser
                            .entries
                            .get(browser.selected)
                            .map(|(item, _)| browser.current_dir.join(item))
                            .filter(|path| {
                                (path.is_dir()
                                    && path.extension().is_some_and(|ext| ext == "scriv"))
                                    || (path.is_file()
                                        && path.extension().is_some_and(|ext| ext == "scrivx"))
                            });
                        let Some(source) = source else {
                            self.message =
                                "Select a .scriv project folder or .scrivx manifest, then press Enter"
                                    .into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        match self.start_scrivener_import_current(source) {
                            Ok(()) => close = true,
                            Err(error) => {
                                self.message =
                                    format!("Could not inspect Scrivener project: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::ImportScrivenerSeries => {
                        let source = browser
                            .entries
                            .get(browser.selected)
                            .map(|(item, _)| browser.current_dir.join(item))
                            .filter(|path| {
                                (path.is_dir()
                                    && path.extension().is_some_and(|ext| ext == "scriv"))
                                    || (path.is_file()
                                        && path.extension().is_some_and(|ext| ext == "scrivx"))
                            });
                        let Some(source) = source else {
                            self.message =
                                "Select a .scriv project folder or .scrivx manifest, then press Enter"
                                    .into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        let inventory = match story_import::inspect_scrivener_project(&source) {
                            Ok(inventory) => inventory,
                            Err(error) => {
                                self.message =
                                    format!("Could not inspect Scrivener project: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        };
                        let folder = safe_filename(&inventory.title);
                        match self.start_scrivener_import(source, folder, inventory.title) {
                            Ok(()) => close = true,
                            Err(error) => {
                                self.message =
                                    format!("Could not prepare Scrivener import: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::ImportScrivenerDestination => {
                        let folder_name = browser.name.trim().to_owned();
                        let wizard = self
                            .scrivener_import_state
                            .current_mut()
                            .ok_or("Scrivener import preview is no longer available")?;
                        match validate_scrivener_destination(
                            &wizard.inventory,
                            &browser.current_dir,
                            &folder_name,
                        ) {
                            Ok((parent, destination)) => {
                                wizard.series_root = parent;
                                wizard.folder_name = folder_name;
                                wizard.destination_selected = true;
                                self.message = format!(
                                    "Destination selected: {} · Enter imports · Esc returns to the outline",
                                    destination.display()
                                );
                                close = true;
                            }
                            Err(error) => {
                                self.message = error;
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::NewProject => {
                        if self.project_has_unsaved_changes() || self.writing_challenge.is_active()
                        {
                            self.message = "Save all manuscript buffers or finish the active writing session before creating a project".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        let Some(book_type) = browser.new_project_book_type else {
                            self.message =
                                "Choose Fiction or Non-fiction first · use Space or ←/→".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        let destination = create_staged_project_directory(name)?;
                        if let Err(error) =
                            WriterApp::create_project_with_type(&destination, name, book_type)
                        {
                            let _ = fs::remove_dir_all(&destination);
                            self.message = format!("Project creation failed: {error}");
                            return Ok(());
                        }
                        if let Err(error) = write_staged_project_marker(&destination) {
                            let _ = fs::remove_dir_all(&destination);
                            self.message =
                                format!("Could not mark the working project for recovery: {error}");
                            return Ok(());
                        }
                        let created_message = format!(
                            "Created {name} in WIDE's temporary workspace · edit now, then Save to choose a permanent location"
                        );
                        self.switch_to_project(destination, created_message)?;
                        self.switch(default_authoring_workspace(book_type));
                        close = true;
                    }
                    FileBrowserPurpose::SaveProjectAs => {
                        if fs::symlink_metadata(&destination).is_ok() {
                            self.message = "That folder already exists; choose a new name. Projects are never overwritten".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        if !browser.overwrite_confirmed {
                            browser.overwrite_confirmed = true;
                            self.message = format!(
                                "Create an independent project copy at {}? Press Enter again to confirm",
                                destination.display()
                            );
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        let quit_after_save = self.project_transition.quit_after_save();
                        let close_after_save = self.project_transition.close_after_save();
                        let pending_browser = self.project_transition.pending_project_browser();
                        let pending_open = self.project_transition.pending_project_open_cloned();
                        match self.save_project_copy(&destination) {
                            Ok(()) => {
                                close = true;
                                if quit_after_save {
                                    self.project_transition.set_quit_after_save(false);
                                    if self.editor.dirty_scratch_buffer_count() > 0 {
                                        self.enter_quit_scratch_resolution(false);
                                    } else {
                                        self.mode = None;
                                        self.project_transition.set_quit_requested(true);
                                    }
                                }
                                if close_after_save {
                                    self.project_transition.set_close_after_save(false);
                                    if let Some(purpose) = pending_browser {
                                        self.mode = None;
                                        self.prompt.clear();
                                        self.start_file_browser(purpose)?;
                                        return Ok(());
                                    } else if pending_open.is_some() {
                                        self.mode = None;
                                        self.prompt.clear();
                                        self.request_project_close_after_confirmation()?;
                                    } else {
                                        self.request_project_close_after_confirmation()?;
                                    }
                                }
                            }
                            Err(error) => {
                                self.message = format!(
                                    "Project copy failed; the current project remains open: {error}"
                                );
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::ExportCurrentScene => {
                        let buffer_id = browser
                            .save_buffer_id
                            .as_deref()
                            .ok_or("manuscript export lost its source buffer identity")?;
                        let Some(buffer) = self.editor.get_buffer(buffer_id) else {
                            self.message = "The manuscript buffer is no longer available; nothing was exported".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        let text = buffer.join("\n");
                        match self.write_new_external_text_file(&destination, &text) {
                            Ok(path) => {
                                self.message =
                                    format!("Manuscript document exported to {}", path.display());
                                close = true;
                            }
                            Err(error) => {
                                self.message = format!(
                                    "Manuscript was not exported; the open document is unchanged: {error}"
                                );
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::SaveBufferAs => {
                        let buffer_id = browser
                            .save_buffer_id
                            .as_deref()
                            .ok_or("buffer save destination lost its source identity")?;
                        match self.save_named_buffer(buffer_id, &destination, true) {
                            Ok(()) => {
                                if let Some(close_pane) = browser.close_buffer_after_save {
                                    self.finish_close_buffer(close_pane, false)?;
                                }
                                close = true;
                                if matches!(self.mode, Some('w' | 'j' | 'k'))
                                    && self.editor.dirty_scratch_buffer_count() == 0
                                {
                                    if self.mode == Some('k') {
                                        self.finish_close_after_scratch_resolution()?;
                                    } else {
                                        self.finish_quit_after_scratch_resolution()?;
                                    }
                                }
                            }
                            Err(error) => {
                                self.message =
                                    format!("Buffer was not saved; its text is unchanged: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::BackupProjectArchive => {
                        if let Err(error) = self.save_all_before_transition("Project backup") {
                            self.message = format!("Backup not created: {error}");
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        match self.app.backup_project_archive(&destination) {
                            Ok(()) => {
                                self.message = format!(
                                    "Project backup archive created at {}",
                                    destination.display()
                                );
                                close = true;
                            }
                            Err(error) => {
                                self.message = format!(
                                    "Project backup was not created: {error}. Choose another destination or cancel."
                                );
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::RestoreProjectBackupSource => {
                        self.message =
                            "Choose a .wide.zip backup in Folder Contents, then press Enter".into();
                        self.retain_file_browser(browser);
                        return Ok(());
                    }
                    FileBrowserPurpose::RestoreProjectBackupDestination => {
                        let Some(archive) = browser.restore_archive.as_ref() else {
                            self.message =
                                "Backup selection was lost; choose the archive again".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        };
                        if !archive
                            .file_name()
                            .and_then(|name| name.to_str())
                            .is_some_and(|name| name.ends_with(".wide.zip"))
                            || !fs::symlink_metadata(archive)
                                .is_ok_and(|metadata| metadata.file_type().is_file())
                        {
                            self.message =
                                "The selected backup is no longer a regular WIDE archive".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        let parent = match browser.current_dir.canonicalize() {
                            Ok(parent) => parent,
                            Err(error) => {
                                self.message =
                                    format!("Could not verify the restore folder: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        };
                        let destination = parent.join(name);
                        let active_project = self.app.project_root().canonicalize()?;
                        if !file_browser_leaf_name_is_safe(name)
                            || destination.starts_with(&active_project)
                        {
                            self.message = "Choose a restore folder outside the currently open project; neither project will be changed".into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        match fs::symlink_metadata(&destination) {
                            Ok(_) => {
                                self.message = "That destination already exists; choose a new folder name. Restore never overwrites a project".into();
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                            Err(error) => {
                                self.message =
                                    format!("Could not verify the restore destination: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                        match WriterApp::restore_project_archive(archive, &destination) {
                            Ok(()) => match WriterApp::open_project(&destination) {
                                Ok(restored) => match restored.validate_project() {
                                    Ok(()) => {
                                        drop(restored);
                                        self.message = format!(
                                            "Backup restored and verified at {} · the current project is unchanged · use File > Open Project to continue there",
                                            destination.display()
                                        );
                                        close = true;
                                    }
                                    Err(error) => {
                                        self.message = format!(
                                            "Backup was restored at {} but validation failed: {error}. The current project and archive remain unchanged",
                                            destination.display()
                                        );
                                        close = true;
                                    }
                                },
                                Err(error) => {
                                    self.message = format!(
                                        "Backup was restored at {} but could not be opened for verification: {error}. The current project and archive remain unchanged",
                                        destination.display()
                                    );
                                    close = true;
                                }
                            },
                            Err(error) => {
                                self.message = format!(
                                    "Backup restore failed; the current project and archive are unchanged: {error}"
                                );
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                    FileBrowserPurpose::Compile(format) => {
                        if destination.exists() && !browser.overwrite_confirmed {
                            browser.overwrite_confirmed = true;
                            self.message =
                                "Output exists. Press Enter again to replace it, or edit the filename"
                                    .into();
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        if let Err(error) = self.save_all_before_transition("Compile") {
                            self.message =
                                format!("Compile not started; resolve unsaved changes: {error}");
                            self.retain_file_browser(browser);
                            return Ok(());
                        }
                        let artifact = if let Some(scope) = browser.print_scope {
                            let context = browser
                                .print_context
                                .as_ref()
                                .ok_or("print scope context was not captured")?;
                            let design = story_document::BookDesign::default().profile();
                            match scope {
                                PrintScope::Selection => {
                                    let source_id = context
                                        .current_source_id
                                        .as_deref()
                                        .ok_or("selection printing needs a manuscript document")?;
                                    let selection = context
                                        .selected_text
                                        .as_deref()
                                        .ok_or("selection is no longer available")?;
                                    self.app.compile_artifact_from_selection(
                                        format,
                                        source_id,
                                        &context.current_title,
                                        selection,
                                        design,
                                    )
                                }
                                PrintScope::CurrentDocument => {
                                    let source_id = context
                                        .current_source_id
                                        .as_ref()
                                        .ok_or("the focused pane has no manuscript document")?;
                                    self.app.compile_artifact_for_source_ids(
                                        format,
                                        false,
                                        design,
                                        &std::collections::BTreeSet::from([source_id.clone()]),
                                    )
                                }
                                PrintScope::CurrentContinuousView => {
                                    self.app.compile_artifact_for_source_ids(
                                        format,
                                        false,
                                        design,
                                        &context.continuous_source_ids.iter().cloned().collect(),
                                    )
                                }
                                PrintScope::EntireManuscript => self
                                    .app
                                    .compile_artifact_recording_failure(format, false, design),
                            }
                        } else if let Some(profile) = browser.compile_profile.as_ref() {
                            self.app
                                .compile_scrivener_edition_profile_artifact(profile, format)
                        } else {
                            self.app.compile_artifact_recording_failure(
                                format,
                                false,
                                story_document::BookDesign::default().profile(),
                            )
                        };
                        let artifact = match artifact {
                            Ok(artifact) => artifact,
                            Err(error) => {
                                self.message = format!("Compile failed: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        };
                        match self.app.publish_compile_artifact(
                            &destination,
                            &artifact,
                            browser.overwrite_confirmed,
                        ) {
                            Ok(files) => {
                                self.message = if browser.print_scope.is_some() {
                                    format!(
                                        "{}: {}",
                                        format.extension().to_ascii_uppercase(),
                                        destination.display()
                                    )
                                } else if let Some(profile) = browser.compile_profile.as_ref() {
                                    format!(
                                        "Compiled with {} to {} · {} output file(s)",
                                        profile.display_name,
                                        destination.display(),
                                        files.len()
                                    )
                                } else {
                                    format!(
                                        "Compiled {} · {} output file(s)",
                                        destination.display(),
                                        files.len()
                                    )
                                };
                                if format == story_document::CompileFormat::Epub {
                                    self.record_tutorial_action("compile");
                                }
                                close = true;
                            }
                            Err(error) => {
                                self.message = format!("Compile failed: {error}");
                                self.retain_file_browser(browser);
                                return Ok(());
                            }
                        }
                    }
                }
            }
            KeyCode::Char(_)
            | KeyCode::Left
            | KeyCode::Right
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::Backspace
            | KeyCode::Delete
                if browser.focus == 2 =>
            {
                let edit = edit_single_line(
                    &mut browser.name,
                    &mut browser.name_cursor,
                    &mut browser.name_selection_anchor,
                    key,
                    self.clipboard_state.text_mut(),
                );
                match edit {
                    SingleLineEditResult::Copied => {
                        self.message = "Selected name copied to WIDE's clipboard".into()
                    }
                    SingleLineEditResult::Cut => {
                        self.message = "Selected name cut to WIDE's clipboard".into()
                    }
                    SingleLineEditResult::Unhandled | SingleLineEditResult::Handled => {}
                }
                if browser.purpose == FileBrowserPurpose::NewProject
                    && !browser.folder_name_overridden
                {
                    browser.folder_name = safe_filename(&browser.name);
                }
                browser.overwrite_confirmed = false;
            }
            KeyCode::Char(character)
                if browser.purpose == FileBrowserPurpose::NewProject
                    && browser.focus == 3
                    && (key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT) =>
            {
                browser.folder_name.push(character);
                browser.folder_name_overridden = true;
            }
            KeyCode::Backspace
                if browser.purpose == FileBrowserPurpose::NewProject && browser.focus == 3 =>
            {
                browser.folder_name.pop();
                browser.folder_name_overridden = true;
            }
            _ => {}
        }
        if !close {
            self.retain_file_browser(browser);
        }
        Ok(())
    }
}
