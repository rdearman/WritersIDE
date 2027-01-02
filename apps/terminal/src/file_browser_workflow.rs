//! File browser, project-copy, export and print workflows.
//!
//! This module coordinates the terminal dialogue while project persistence,
//! import, compilation, and printer process work remain in their existing
//! application and service layers.

use crate::diagnostics;
use crate::{
    AppState, FileBrowserPurpose, FileBrowserState, PaneOwnership, STAGED_PROJECT_MARKER,
    STAGED_PROMOTION_INTENT, StagedPromotionIntent, Workspace, grapheme_count, is_staged_project,
    staged_projects_root, write_json_atomically,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Instant,
};
use story_app::WriterApp;

#[cfg(test)]
pub(super) fn file_browser_entries(path: &Path) -> io::Result<Vec<(String, bool)>> {
    file_browser_entries_with_hidden(path, false)
}

pub(super) fn file_browser_entries_for_purpose(
    path: &Path,
    show_hidden: bool,
    purpose: FileBrowserPurpose,
) -> io::Result<Vec<(String, bool)>> {
    let mut entries = file_browser_entries_with_hidden(path, show_hidden)?;
    let extension_is_supported = |extension: &str| match purpose {
        // Open Text File creates a read-only UTF-8 reference buffer. Keep the
        // picker focused on supported plain-text and markup source files.
        FileBrowserPurpose::OpenTextFile => {
            story_import::text_document_format_for_extension(extension).is_some()
        }
        // Use the import service's actual extension mapping so the dialog
        // cannot drift from the handler. Legacy .doc has no parser.
        FileBrowserPurpose::ImportDocument => {
            story_import::manuscript_source_type_for_extension(extension).is_some()
        }
        FileBrowserPurpose::InspectDocxReview => extension.eq_ignore_ascii_case("docx"),
        _ => true,
    };
    if matches!(
        purpose,
        FileBrowserPurpose::OpenTextFile
            | FileBrowserPurpose::ImportDocument
            | FileBrowserPurpose::InspectDocxReview
    ) {
        entries.retain(|(name, is_dir)| {
            *is_dir
                || Path::new(name)
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(extension_is_supported)
        });
    }
    Ok(entries)
}

pub(super) fn file_browser_entries_with_hidden(
    path: &Path,
    show_hidden: bool,
) -> io::Result<Vec<(String, bool)>> {
    let mut entries = fs::read_dir(path)?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !show_hidden && name.starts_with('.') {
                return None;
            }
            // Follow directory symlinks so they remain navigable in the
            // browser; broken links and unreadable entries are omitted.
            let metadata = fs::metadata(entry.path()).ok()?;
            Some((name, metadata.is_dir()))
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| {
        right
            .1
            .cmp(&left.1)
            .then_with(|| left.0.to_lowercase().cmp(&right.0.to_lowercase()))
    });
    Ok(entries)
}

pub(super) fn set_file_browser_directory(
    browser: &mut FileBrowserState,
    path: PathBuf,
) -> io::Result<()> {
    let entries = file_browser_entries_for_purpose(&path, browser.show_hidden, browser.purpose)?;
    browser.current_dir = path;
    browser.path_input = browser.current_dir.display().to_string();
    browser.path_cursor = grapheme_count(&browser.path_input);
    browser.path_selection_anchor = None;
    browser.entries = entries;
    browser.selected = 0;
    browser.tree_selected = file_browser_ancestors(&browser.current_dir)
        .len()
        .saturating_sub(1);
    Ok(())
}

pub(super) fn file_browser_ancestors(path: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut cursor = Some(path);
    while let Some(item) = cursor {
        paths.push(item.to_owned());
        cursor = item.parent();
    }
    paths.reverse();
    paths
}

pub(super) fn safe_filename(value: &str) -> String {
    let cleaned = value
        .chars()
        .map(|character| {
            if character.is_control() || matches!(character, '/' | '\\') {
                '_'
            } else {
                character
            }
        })
        .collect::<String>();
    let cleaned = cleaned.trim().trim_matches('.');
    if cleaned.is_empty() {
        "Manuscript".into()
    } else {
        cleaned.to_owned()
    }
}

pub(super) fn file_browser_leaf_name_is_safe(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && Path::new(name)
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_)))
}

pub(super) fn validate_scrivener_destination(
    inventory: &story_import::ScrivenerProjectInventory,
    parent: &Path,
    folder_name: &str,
) -> Result<(PathBuf, PathBuf), String> {
    if !file_browser_leaf_name_is_safe(folder_name) {
        return Err("Enter a valid project folder name without path separators".into());
    }
    let parent = fs::canonicalize(parent)
        .map_err(|error| format!("The selected destination folder cannot be opened: {error}"))?;
    if !parent.is_dir() {
        return Err("The selected destination must be an existing folder".into());
    }
    let source = PathBuf::from(&inventory.source_path);
    let source_root = if source
        .extension()
        .is_some_and(|extension| extension == "scrivx")
    {
        source
            .parent()
            .ok_or_else(|| "The Scrivener manifest has no project folder".to_owned())?
            .to_owned()
    } else {
        source
    };
    let source_root = fs::canonicalize(&source_root).map_err(|error| {
        format!("The selected Scrivener source is no longer available: {error}")
    })?;
    if parent.starts_with(&source_root) {
        return Err(
            "Choose a destination outside the Scrivener project; the original source is protected"
                .into(),
        );
    }
    let destination = parent.join(folder_name);
    if destination.exists() {
        return Err(format!(
            "A file or folder already exists at {}. Choose another name or destination.",
            destination.display()
        ));
    }
    tempfile::NamedTempFile::new_in(&parent).map_err(|error| {
        format!(
            "WIDE cannot write to {}: {error}. Choose another destination folder.",
            parent.display()
        )
    })?;
    Ok((parent, destination))
}

pub(super) fn manuscript_staging_from_text_preview(
    preview: story_import::TextDocumentPreview,
) -> story_import::ManuscriptStaging {
    let source_type = match preview.format {
        story_import::TextDocumentFormat::PlainText => story_import::SourceType::PlainText,
        story_import::TextDocumentFormat::Markdown => story_import::SourceType::Markdown,
        story_import::TextDocumentFormat::Org => story_import::SourceType::Org,
    };
    story_import::ManuscriptStaging {
        source_type,
        source_path: preview.source_path,
        source_fingerprint: preview.source_fingerprint,
        title: preview.title,
        units: preview
            .units
            .into_iter()
            .map(|unit| story_import::ManuscriptUnit {
                source_document_id: unit.source_document_id,
                title: unit.title,
                heading_level: unit.heading_level,
                body_markdown: unit.body_markdown,
                unsupported: Vec::new(),
            })
            .collect(),
        warnings: preview.warnings,
        unsupported: preview.unsupported,
    }
}

impl AppState {
    pub(super) fn start_current_scene_export(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(buffer_id) = self.focused_registered_buffer_identity() else {
            self.message =
                "Focus a manuscript Scene or structural document before exporting".into();
            return Ok(());
        };
        if !(buffer_id.starts_with("scene:") || buffer_id.starts_with("content-unit:")) {
            self.message =
                "Focus a manuscript Scene or structural document before exporting".into();
            return Ok(());
        }
        self.start_file_browser(FileBrowserPurpose::ExportCurrentScene)
    }

    pub(super) fn start_file_browser(
        &mut self,
        purpose: FileBrowserPurpose,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let fallback = std::env::current_dir()?;
        let default_dir = match purpose {
            FileBrowserPurpose::Compile(_) => self.app.project_root().to_owned(),
            FileBrowserPurpose::NewProject => staged_projects_root(),
            FileBrowserPurpose::SaveProjectAs
            | FileBrowserPurpose::SaveBufferAs
            | FileBrowserPurpose::ExportCurrentScene => std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .unwrap_or(fallback),
            FileBrowserPurpose::BackupProjectArchive => std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .unwrap_or(fallback),
            FileBrowserPurpose::RestoreProjectBackupSource
            | FileBrowserPurpose::RestoreProjectBackupDestination => std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .unwrap_or(fallback),
            FileBrowserPurpose::OpenTextFile => std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .unwrap_or(fallback),
            FileBrowserPurpose::OpenProject
            | FileBrowserPurpose::InsertFile
            | FileBrowserPurpose::InsertPicture
            | FileBrowserPurpose::ImportDocument
            | FileBrowserPurpose::InspectDocxReview
            | FileBrowserPurpose::ImportScrivenerSource
            | FileBrowserPurpose::ImportScrivenerCurrent
            | FileBrowserPurpose::ImportScrivenerSeries => std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .unwrap_or(fallback),
            FileBrowserPurpose::ImportScrivenerDestination => std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_dir())
                .unwrap_or(fallback),
        };
        let current_dir = self
            .file_browser_location
            .last_directory()
            .filter(|path| path.is_dir())
            .map(Path::to_path_buf)
            .unwrap_or(default_dir);
        if purpose == FileBrowserPurpose::NewProject {
            fs::create_dir_all(&current_dir)?;
        }
        let name = match purpose {
            FileBrowserPurpose::NewProject => "My Novel".to_owned(),
            FileBrowserPurpose::SaveProjectAs => self
                .app
                .get_project()
                .map(|project| safe_filename(&project.title))
                .unwrap_or_else(|_| "My Book".to_owned()),
            FileBrowserPurpose::SaveBufferAs => "Untitled.txt".into(),
            FileBrowserPurpose::ExportCurrentScene => self
                .focused_registered_pane()
                .map(|pane| format!("{}.md", safe_filename(&pane.title)))
                .unwrap_or_else(|| "Scene.md".into()),
            FileBrowserPurpose::BackupProjectArchive => self
                .app
                .get_project()
                .map(|project| format!("{}-backup.wide.zip", safe_filename(&project.title)))
                .unwrap_or_else(|_| "My-Book-backup.wide.zip".to_owned()),
            FileBrowserPurpose::RestoreProjectBackupDestination => "Restored Project".into(),
            FileBrowserPurpose::OpenProject
            | FileBrowserPurpose::OpenTextFile
            | FileBrowserPurpose::InsertFile
            | FileBrowserPurpose::InsertPicture
            | FileBrowserPurpose::ImportDocument
            | FileBrowserPurpose::InspectDocxReview
            | FileBrowserPurpose::ImportScrivenerSource
            | FileBrowserPurpose::ImportScrivenerCurrent
            | FileBrowserPurpose::ImportScrivenerSeries
            | FileBrowserPurpose::RestoreProjectBackupSource => String::new(),
            FileBrowserPurpose::ImportScrivenerDestination => self
                .scrivener_import_state
                .current()
                .map(|wizard| wizard.folder_name.clone())
                .unwrap_or_default(),
            FileBrowserPurpose::Compile(format) => {
                let title = self
                    .app
                    .get_project()
                    .map(|project| project.title)
                    .unwrap_or_else(|_| "Manuscript".into());
                format!("{}.{}", safe_filename(&title), format.extension())
            }
        };
        let entries = file_browser_entries_for_purpose(&current_dir, false, purpose)?;
        let tree_selected = file_browser_ancestors(&current_dir).len().saturating_sub(1);
        let folder_name = if purpose == FileBrowserPurpose::NewProject {
            name.clone()
        } else {
            String::new()
        };
        let name_cursor = grapheme_count(&name);
        let path_input = current_dir.display().to_string();
        self.menu_state.close();
        self.command_palette_state.close();
        self.file_browser = Some(FileBrowserState {
            close_buffer_after_save: None,
            save_buffer_id: matches!(
                purpose,
                FileBrowserPurpose::SaveBufferAs | FileBrowserPurpose::ExportCurrentScene
            )
            .then(|| self.focused_registered_buffer_identity().map(str::to_owned))
            .flatten(),
            target_pane_id: (purpose == FileBrowserPurpose::OpenTextFile)
                .then_some(self.pane_states.focused_id()),
            picture_replacement: None,
            restore_archive: None,
            purpose,
            print_scope: None,
            print_context: None,
            current_dir,
            entries,
            selected: 0,
            tree_selected,
            focus: if matches!(
                purpose,
                FileBrowserPurpose::NewProject
                    | FileBrowserPurpose::SaveProjectAs
                    | FileBrowserPurpose::SaveBufferAs
                    | FileBrowserPurpose::ExportCurrentScene
                    | FileBrowserPurpose::BackupProjectArchive
                    | FileBrowserPurpose::RestoreProjectBackupDestination
                    | FileBrowserPurpose::ImportScrivenerDestination
                    | FileBrowserPurpose::Compile(_)
            ) {
                // These dialogs open with a usable name/action already
                // selected. The user can press Enter immediately or Tab
                // into the tree and contents to change the destination.
                2
            } else {
                0
            },
            name,
            name_cursor,
            name_selection_anchor: None,
            new_folder_dialog: None,
            folder_name,
            folder_name_overridden: false,
            new_project_book_type: (purpose == FileBrowserPurpose::NewProject)
                .then_some(story_core::BookType::Fiction),
            overwrite_confirmed: false,
            compile_profile: None,
            org_import_mode: story_import::OrgImportMode::SingleDocument,
            text_import_preview: None,
            preview_scroll: 0,
            show_hidden: false,
            path_editing: false,
            path_cursor: grapheme_count(&path_input),
            path_selection_anchor: None,
            path_input,
        });
        self.file_browser_location.remember(
            self.file_browser
                .as_ref()
                .map(|browser| browser.current_dir.clone()),
        );
        self.message = if purpose == FileBrowserPurpose::NewProject {
            "Temporary workspace is stored privately by WIDE · enter a title and choose Fiction or Non-fiction · Save later to choose a permanent location".into()
        } else if purpose == FileBrowserPurpose::SaveProjectAs {
            "Choose a parent folder and new project folder name · existing projects are never overwritten".into()
        } else if purpose == FileBrowserPurpose::ExportCurrentScene {
            "Export the focused manuscript document as a new Markdown file outside the project · existing files are never overwritten".into()
        } else if purpose == FileBrowserPurpose::BackupProjectArchive {
            "Choose a separate destination for a checksummed whole-project archive · existing files are never overwritten".into()
        } else if purpose == FileBrowserPurpose::RestoreProjectBackupSource {
            "Choose a checksummed WIDE backup archive · restore creates a separate project copy"
                .into()
        } else if purpose == FileBrowserPurpose::RestoreProjectBackupDestination {
            "Choose a new project folder · the archive and current project remain unchanged".into()
        } else if matches!(
            purpose,
            FileBrowserPurpose::ImportScrivenerSource
                | FileBrowserPurpose::ImportScrivenerCurrent
                | FileBrowserPurpose::ImportScrivenerSeries
        ) {
            "Directory tree focused · Tab moves to folder contents · Enter opens a folder or imports a Scrivener project · Esc cancels".into()
        } else if purpose == FileBrowserPurpose::OpenTextFile {
            "Choose a TXT, Markdown, or Org file · Enter opens a read-only reference · Esc cancels"
                .into()
        } else if purpose == FileBrowserPurpose::InsertPicture {
            "Choose a PNG/JPEG · Enter selects it · edit Alternative text · Enter inserts · Esc cancels".into()
        } else if purpose == FileBrowserPurpose::ImportScrivenerDestination {
            "Choose a writable parent · Tab to the folder name · Enter selects this destination"
                .into()
        } else if purpose == FileBrowserPurpose::ImportDocument {
            "Import supports TXT/Markdown/Org, DOCX, RTF, ODT, HTML/HTM and EPUB · legacy DOC unavailable".into()
        } else if purpose == FileBrowserPurpose::OpenProject {
            "Choose a Writer's IDE project · Enter opens a project or browses a folder · Esc cancels".into()
        } else {
            "Choose a folder or filename · Enter confirms · Alt+N opens New Folder · Esc cancels"
                .into()
        };
        Ok(())
    }

    pub(super) fn start_save_project_as(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.writing_challenge.is_active() {
            return Err(
                "finish or quit the active writing challenge before saving the project".into(),
            );
        }
        let result = self.persist_project_buffers();
        self.project_session.set_persistence_failed(result.is_err());
        result?;
        self.start_file_browser(FileBrowserPurpose::SaveProjectAs)
    }

    pub(super) fn save_project_copy(
        &mut self,
        destination: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let started = diagnostics::enabled().then(Instant::now);
        let result = diagnostics::observe("project-save-as", || {
            self.save_project_copy_impl(destination)
        });
        if let Some(started) = started {
            diagnostics::persistence(
                "explicit-save",
                started,
                &result,
                self.editor.has_dirty_manuscript_buffers(),
            );
        }
        result
    }
    pub(super) fn save_project_copy_impl(
        &mut self,
        destination: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_project_buffers() {
            return Err(
                "save all manuscript and assembly buffers before copying the project".into(),
            );
        }
        if self.writing_challenge.is_active() {
            return Err(
                "finish or quit the active writing challenge before copying the project".into(),
            );
        }
        if fs::symlink_metadata(destination).is_ok() {
            return Err(
                "the destination already exists; Writer's IDE never overwrites a project".into(),
            );
        }
        let source = self.app.project_root().to_owned();
        let resume_scene = self.focused_scene_id();
        let resume_content_unit = self.focused_content_unit_id();
        let resume_workspace = self.workspace;
        let resume_cursor = self.cursor;
        let parent = destination
            .parent()
            .ok_or("choose a destination inside a parent folder")?;
        fs::create_dir_all(parent)?;
        let source_canonical = source.canonicalize()?;
        let parent_canonical = parent.canonicalize()?;
        let destination_leaf = destination
            .file_name()
            .ok_or("choose a valid project folder name")?;
        let resolved_destination = parent_canonical.join(destination_leaf);
        if resolved_destination.starts_with(&source_canonical) {
            return Err("choose a permanent location outside the current working project".into());
        }
        let promoting_staged_project = is_staged_project(&source);
        if promoting_staged_project {
            let intent = serde_json::to_value(StagedPromotionIntent {
                version: 1,
                destination: resolved_destination.clone(),
                project_id: self.app.get_project()?.id.to_string(),
            })?;
            write_json_atomically(&source.join(STAGED_PROMOTION_INTENT), &intent)?;
        }
        let staging = tempfile::tempdir_in(parent)?;
        let archive = staging.path().join("project.writers-ide.zip");
        self.save_session()?;
        self.app.backup_project_archive(&archive)?;
        let prepared = staging.path().join("project");
        WriterApp::restore_project_archive(&archive, &prepared)?;
        if promoting_staged_project {
            for path in [STAGED_PROJECT_MARKER, STAGED_PROMOTION_INTENT] {
                match fs::remove_file(prepared.join(path)) {
                    Ok(()) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }
        let mut copied = WriterApp::open_project(&prepared)?;
        copied.validate_project()?;
        copied.save_project_state()?;
        // Release the prepared copy's exclusive project lock before opening
        // it again at its permanent path. The subsequent rename preserves the
        // lock file inode, so keeping this handle alive would make the reopen
        // look like a competing WIDE writer.
        drop(copied);
        story_storage::publish_project_directory(&prepared, destination)?;
        fs::File::open(parent)?.sync_all()?;
        let copied = WriterApp::open_project(destination)?;
        copied.validate_project()?;
        self.switch_to_open_project(
            destination.to_path_buf(),
            copied,
            format!(
                "Saved independent project copy at {}",
                destination.display()
            ),
        )?;
        if let Some(scene) = resume_scene {
            self.open_scene(scene)?;
        } else if let Some(content_unit) = resume_content_unit {
            self.open_content_unit(content_unit)?;
        } else {
            self.switch(resume_workspace);
        }
        let lines = self
            .focused_registered_buffer()
            .ok_or("saved project did not restore its focused editor buffer")?
            .lines()
            .to_vec();
        self.cursor.0 = resume_cursor.0.min(lines.len().saturating_sub(1));
        self.cursor.1 = resume_cursor.1.min(grapheme_count(&lines[self.cursor.0]));
        self.message = format!("Saved project at {}", destination.display());
        if is_staged_project(&source)
            && let Err(error) = fs::remove_dir_all(&source)
        {
            self.message = format!(
                "Project saved permanently; temporary recovery data remains at {} and can be removed later: {error}",
                source.display()
            );
        }
        Ok(())
    }

    pub(super) fn retain_file_browser(&mut self, browser: FileBrowserState) {
        if browser.current_dir.is_dir() {
            let directory = browser.current_dir.clone();
            if self.file_browser_location.last_directory() != Some(directory.as_path()) {
                self.file_browser_location.remember(Some(directory));
                if let Err(error) = self.save_session() {
                    self.message = format!(
                        "File dialog location could not be remembered for the next session: {error}"
                    );
                }
            }
        }
        self.file_browser = Some(browser);
    }

    pub(super) fn open_external_text_file(
        &mut self,
        path: &Path,
        target_pane_id: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let canonical_path = path.canonicalize()?;
        let text = fs::read_to_string(&canonical_path)
            .map_err(|error| format!("{} is not readable UTF-8 text: {error}", path.display()))?;
        if self.pane_states.get(target_pane_id).is_none()
            || !self
                .pane_layout
                .as_ref()
                .is_some_and(|layout| layout.contains(target_pane_id))
            || !self
                .pane_states
                .layouts_reference_registered_panes(&self.pane_layout, &self.restore_pane_layout)
        {
            return Err("the pane that opened the file browser is no longer available".into());
        }
        if self.focused_pane_id() != target_pane_id && !self.focus_manual_pane(target_pane_id) {
            return Err("the pane that opened the file browser could not be restored".into());
        }
        let title = canonical_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("External text")
            .to_owned();
        self.workspace = Workspace::Editor;
        self.open_pane_buffer(
            format!("external-text:{}", canonical_path.display()),
            None,
            format!("External · {title} · read-only"),
            text,
            PaneOwnership::Author,
            true,
        );
        self.file_browser_location.remember(
            canonical_path
                .parent()
                .filter(|directory| directory.is_dir())
                .map(Path::to_path_buf),
        );
        self.message = r"Read-only reference · arrows move · Shift+arrows select · Ctrl+A selects all · Ctrl+C copies · Ctrl+\ then Tab changes pane".into();
        Ok(())
    }
}
