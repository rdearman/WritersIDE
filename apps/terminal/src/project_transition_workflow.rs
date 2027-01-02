//! Project switching and Scrivener import terminal workflows.

use crate::{
    AppState, CommandBindings, ContextCommandBinding, FileBrowserPurpose, FileBrowserState,
    OutlineRow, RecentProjectPicker, RecentProjectsFile, ScrivenerImportTarget,
    ScrivenerImportWizard, Workspace, allocate_staged_project_path, default_authoring_workspace,
    imported_unicode_feedback, is_manuscript_outliner, is_staged_project, load_bindings_or_default,
    load_command_bindings_or_default, load_context_command_bindings_or_default, outline_rows,
    read_session_snapshot, remember_recent_project, safe_filename, scrivener_binder_path,
    set_private_directory_permissions, staged_projects_root, write_json_atomically,
    write_staged_project_marker,
};
use crossterm::event::{KeyCode, KeyEvent};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use story_app::WriterApp;

impl AppState {
    pub(super) fn switch_to_project(
        &mut self,
        path: PathBuf,
        notice: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_project_buffers()
            && !self.project_transition.discarding_project_changes()
        {
            return Err(
                "save or discard all project document buffers before changing books".into(),
            );
        }
        if self.writing_challenge.is_active() {
            return Err("finish or quit the active writing challenge before changing books".into());
        }
        if !self.project_transition.discarding_project_changes() {
            self.save_session()?;
        }
        let (function_bindings, function_warning) = load_bindings_or_default(&path);
        let (command_bindings, command_warning) = load_command_bindings_or_default(&path);
        let context_command_bindings = load_context_command_bindings_or_default(&path).0;
        let mut app = WriterApp::open_project(&path)?;
        app.recover_interrupted_writing_challenges()?;
        self.finish_project_switch(
            path,
            app,
            function_bindings,
            command_bindings,
            context_command_bindings,
            [function_warning, command_warning]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · "),
            notice,
        )
    }
    pub(super) fn request_open_project(
        &mut self,
        path: PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Validate the selected project before prompting to leave the current
        // one. An invalid target must not disturb the active workspace.
        let target = WriterApp::open_project(&path)?;
        read_session_snapshot(
            &target.project_root().join(".writers-ide/session.json"),
            target.get_project()?.id,
        )?;
        drop(target);
        let needs_confirmation = self.project_replacement_requires_confirmation()?;
        self.project_transition
            .set_pending_project_open(Some(path.clone()));
        if needs_confirmation {
            self.mode = Some('X');
            self.prompt = if self.project_session.is_temporary() {
                "Save Project and Open Selected (s) · Discard and Open Selected (d) · Cancel (Esc)"
                    .into()
            } else {
                "Save and Open Selected (s) · Discard Changes and Open Selected (d) · Cancel (Esc)"
                    .into()
            };
            let target = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("the selected project");
            self.message = if self.project_session.is_temporary() {
                format!("Discard removes this temporary project. Open {target}?")
            } else {
                format!("Discard may erase outside changes. Open {target}?")
            };
            return Ok(());
        }
        self.request_project_close_after_confirmation()
    }
    pub(super) fn switch_to_open_project(
        &mut self,
        path: PathBuf,
        app: WriterApp,
        notice: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_project_buffers() {
            return Err(
                "save or discard all project document buffers before changing books".into(),
            );
        }
        if self.writing_challenge.is_active() {
            return Err("finish or quit the active writing challenge before changing books".into());
        }
        self.save_session()?;
        let (function_bindings, function_warning) = load_bindings_or_default(&path);
        let (command_bindings, command_warning) = load_command_bindings_or_default(&path);
        let context_command_bindings = load_context_command_bindings_or_default(&path).0;
        self.finish_project_switch(
            path,
            app,
            function_bindings,
            command_bindings,
            context_command_bindings,
            [function_warning, command_warning]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" · "),
            notice,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn finish_project_switch(
        &mut self,
        path: PathBuf,
        app: WriterApp,
        function_bindings: Vec<(u8, Workspace)>,
        command_bindings: CommandBindings,
        context_command_bindings: Vec<ContextCommandBinding>,
        binding_warning: String,
        notice: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let recent_projects_path = self.recent_projects.copied_path();
        let last_file_browser_directory = self
            .file_browser_location
            .last_directory()
            .map(Path::to_path_buf);
        let same_project = self.app.get_project()?.id == app.get_project()?.id;
        let manuscript_return_view = same_project
            .then(|| self.history.get(self.history_index).copied())
            .flatten()
            .filter(|workspace| is_manuscript_outliner(*workspace));
        let mut next = Self::new(app, function_bindings);
        next.workspace = manuscript_return_view.unwrap_or(default_authoring_workspace(
            next.app.get_project()?.book_type,
        ));
        next.project_session.set_temporary(is_staged_project(&path));
        next.recent_projects.set_path(recent_projects_path.clone());
        next.file_browser_location
            .remember(last_file_browser_directory);
        next.command_bindings = command_bindings;
        next.context_command_bindings = context_command_bindings;
        next.message = binding_warning;
        next.selected_series_root = story_series::SeriesStore::open_for_book(&path)
            .ok()
            .map(|(series, _)| series.root().to_owned());
        next.restore_session()?;
        next.refresh()?;
        next.message = notice;
        if let Some(recent_path) = recent_projects_path
            && let Err(error) = remember_recent_project(&recent_path, &path)
        {
            next.message = format!(
                "{} · Recent-project history was not saved: {error}",
                next.message
            );
        }
        *self = next;
        Ok(())
    }
    pub(super) fn start_scrivener_import(
        &mut self,
        source: PathBuf,
        folder_name: String,
        book_title: String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let series_root = self.series_root()?;
        super::series_workflow::validate_series_folder_name(&folder_name)?;
        let destination = series_root.join(&folder_name);
        if destination.exists() {
            return Err("book folder already exists in this series".into());
        }
        let inventory = story_import::inspect_scrivener_project(&source)?;
        let plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        let item_count = inventory.items.len();
        self.scrivener_import_state.start(ScrivenerImportWizard {
            series_root,
            folder_name,
            destination_selected: true,
            book_title,
            target: ScrivenerImportTarget::Series,
            inventory,
            plan,
        });
        self.series_reference_view = false;
        self.selected = 0;
        self.workspace = Workspace::Series;
        self.message = format!(
            "Scrivener preview: {item_count} binder items · ←/→ map selected item · Space include/skip · Ctrl-Enter import · Esc cancel"
        );
        Ok(())
    }
    pub(super) fn start_scrivener_import_standalone(
        &mut self,
        source: PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let inventory = story_import::inspect_scrivener_project(&source)?;
        let folder_name = safe_filename(&inventory.title);
        let series_root = staged_projects_root();
        fs::create_dir_all(&series_root)?;
        let plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        let book_title = inventory
            .project_title()
            .unwrap_or(&inventory.title)
            .to_owned();
        self.scrivener_import_state.start(ScrivenerImportWizard {
            series_root,
            folder_name,
            destination_selected: true,
            book_title,
            target: ScrivenerImportTarget::Standalone,
            inventory,
            plan,
        });
        self.series_reference_view = false;
        self.selected = 0;
        self.message = "Importing Scrivener project into WIDE's temporary workspace…".into();
        // The ordinary Import command is safe to run directly into persistent
        // WIDE staging. Keep mapping review available to advanced workflows,
        // but do not force authors through a second confirmation screen for
        // a non-destructive import into a temporary project.
        self.commit_scrivener_import()
    }
    pub(super) fn start_scrivener_import_current(
        &mut self,
        source: PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let inventory = story_import::inspect_scrivener_project(&source)?;
        let plan = story_import::ScrivenerImportPlan::proposed(&inventory);
        let item_count = inventory.items.len();
        let project_title = self
            .app
            .get_project()
            .map(|project| project.title)
            .unwrap_or_else(|_| "current project".into());
        self.scrivener_import_state.start(ScrivenerImportWizard {
            series_root: self.app.project_root().to_owned(),
            folder_name: String::new(),
            destination_selected: true,
            book_title: project_title,
            target: ScrivenerImportTarget::CurrentProject,
            inventory,
            plan,
        });
        self.series_reference_view = false;
        self.selected = 0;
        self.workspace = Workspace::Series;
        self.message = format!(
            "Add to current project preview: {item_count} binder items · no existing content is replaced · ←/→ map · Space include/skip · Ctrl-Enter confirm import · Esc cancel"
        );
        Ok(())
    }
    pub(super) fn start_scrivener_import_from_browser(
        &mut self,
        browser: &FileBrowserState,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let source = browser
            .entries
            .get(browser.selected)
            .map(|(item, _)| browser.current_dir.join(item))
            .filter(|path| {
                (path.is_dir() && path.extension().is_some_and(|ext| ext == "scriv"))
                    || (path.is_file() && path.extension().is_some_and(|ext| ext == "scrivx"))
            })
            .ok_or("Select a readable .scriv project folder or .scrivx manifest")?;
        match browser.purpose {
            FileBrowserPurpose::ImportScrivenerSource => {
                self.start_scrivener_import_standalone(source)
            }
            FileBrowserPurpose::ImportScrivenerCurrent => {
                self.start_scrivener_import_current(source)
            }
            FileBrowserPurpose::ImportScrivenerSeries => {
                let inventory = story_import::inspect_scrivener_project(&source)?;
                let title = inventory
                    .project_title()
                    .unwrap_or(&inventory.title)
                    .to_owned();
                let folder = safe_filename(&title);
                self.start_scrivener_import(source, folder, title)
            }
            _ => Err("the active file browser is not selecting a Scrivener source".into()),
        }
    }
    pub(super) fn cycle_scrivener_mapping(
        &mut self,
        direction: i8,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use story_import::ScrivenerDestinationKind as Kind;
        let kinds = [
            Kind::Unmapped,
            Kind::Section,
            Kind::Chapter,
            Kind::Scene,
            Kind::FrontMatter,
            Kind::BackMatter,
            Kind::Research,
            Kind::Skip,
        ];
        let selected = self.selected;
        let Some(wizard) = self.scrivener_import_state.current_mut() else {
            return Ok(());
        };
        let Some(item) = wizard.inventory.items.get(selected) else {
            return Ok(());
        };
        let decision = wizard
            .plan
            .decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == item.source_document_id)
            .ok_or("selected binder item has no mapping decision")?;
        let index = kinds
            .iter()
            .position(|kind| *kind == decision.destination_kind)
            .ok_or("unknown Scrivener destination mapping")? as i8;
        let next = (index + direction).rem_euclid(kinds.len() as i8) as usize;
        decision.destination_kind = kinds[next];
        decision.include_in_import = kinds[next] != Kind::Skip;
        self.message = format!(
            "Mapped selected binder item to {:?}; review the preview and any parent/child mapping warnings",
            kinds[next]
        );
        Ok(())
    }
    pub(super) fn toggle_scrivener_inclusion(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let selected = self.selected;
        let Some(wizard) = self.scrivener_import_state.current_mut() else {
            return Ok(());
        };
        let Some(item) = wizard.inventory.items.get(selected) else {
            return Ok(());
        };
        let decision = wizard
            .plan
            .decisions
            .iter_mut()
            .find(|decision| decision.source_document_id == item.source_document_id)
            .ok_or("selected binder item has no mapping decision")?;
        decision.include_in_import = !decision.include_in_import;
        self.message = if decision.include_in_import {
            "Selected binder item will be imported; its destination mapping still applies".into()
        } else {
            "Selected binder item will be excluded from the editable import; Both mode retains the source".into()
        };
        Ok(())
    }
    pub(super) fn commit_scrivener_import(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_buffers() {
            return Err(
                "save the current manuscript buffer before importing or opening another book"
                    .into(),
            );
        }
        if self.writing_challenge.is_active() {
            return Err(
                "finish or quit the active writing challenge before importing a book".into(),
            );
        }
        let wizard = self
            .scrivener_import_state
            .current()
            .ok_or("no Scrivener import preview is open")?;
        wizard
            .plan
            .validate_for_import(&wizard.inventory)
            .map_err(|error| scrivener_mapping_error(&wizard.inventory, error.to_string()))?;
        let preview = wizard.plan.preview(&wizard.inventory)?;
        if !preview.unresolved_source_ids.is_empty() {
            return Err(format!(
                "{} binder item(s) remain unmapped; adjust the preview before importing",
                preview.unresolved_source_ids.len()
            )
            .into());
        }
        let series_root = wizard.series_root.clone();
        let target = wizard.target;
        let source_fingerprint = wizard.inventory.source_fingerprint.clone();
        let folder_name = wizard.folder_name.clone();
        let title = wizard.book_title.clone();
        let inventory = wizard.inventory.clone();
        let plan = wizard.plan.clone();
        if target == ScrivenerImportTarget::CurrentProject {
            let (run, scenes) = self.app.import_scrivener_inventory(
                &inventory,
                &plan,
                story_import::ScrivenerImportMode::Both,
            )?;
            self.app.validate_project()?;
            let imported_scene_count = scenes.len();
            let import_summary = self.app.get_import_run_summary(run)?;
            let unicode_feedback = imported_unicode_feedback(&import_summary.warnings);
            let report = serde_json::json!({
                "inventory": inventory,
                "plan": plan,
                "import_run": import_summary,
                "imported_scene_ids": scenes,
                "reference_mode": "both",
                "destination": "current-project"
            });
            let report_path = self
                .app
                .project_root()
                .join(format!("exports/scrivener-import-report-{run}.json"));
            write_json_atomically(&report_path, &report)?;
            self.scrivener_import_state.clear();
            self.refresh()?;
            self.message = format!(
                "Added Scrivener material to the current project · {} scene(s) · existing prose retained",
                imported_scene_count
            );
            if let Some(feedback) = unicode_feedback {
                self.message.push_str(" · ");
                self.message.push_str(&feedback);
            }
            return Ok(());
        }
        let destination = if target == ScrivenerImportTarget::Standalone {
            allocate_staged_project_path(&title)?
        } else {
            series_root.join(&folder_name)
        };
        if destination.exists() {
            return Err(
                "book folder appeared after preview; import cancelled without overwriting it"
                    .into(),
            );
        }
        let staging_parent = if target == ScrivenerImportTarget::Standalone {
            let root = staged_projects_root();
            fs::create_dir_all(&root)?;
            set_private_directory_permissions(&root)?;
            root
        } else {
            series_root.clone()
        };
        let staging = tempfile::tempdir_in(&staging_parent)?;
        let staging_project = staging.path().join("book");
        let mut app = WriterApp::create_project_from_scrivener_inventory(
            &staging_project,
            &title,
            story_core::BookType::Fiction,
            &inventory,
        )?;
        let (run, scenes) = app.import_scrivener_inventory(
            &inventory,
            &plan,
            story_import::ScrivenerImportMode::Both,
        )?;
        app.validate_project()?;
        let import_summary = app.get_import_run_summary(run)?;
        let unicode_feedback = imported_unicode_feedback(&import_summary.warnings);
        let report = serde_json::json!({
            "inventory": inventory,
            "plan": plan,
            "import_run": import_summary,
            "imported_scene_ids": scenes,
            "reference_mode": "both"
        });
        write_json_atomically(
            &staging_project.join("exports/scrivener-import-report.json"),
            &report,
        )?;
        if target == ScrivenerImportTarget::Standalone {
            write_staged_project_marker(&staging_project)?;
        }
        let project_id = app.get_project()?.id;
        drop(app);
        fs::rename(&staging_project, &destination)?;
        if target == ScrivenerImportTarget::Series {
            let mut series = story_series::SeriesStore::open(&series_root)?;
            if let Err(error) =
                series.add_book(project_id, &destination, &title, Some(&source_fingerprint))
            {
                if series.book_for_project(project_id)?.is_none() {
                    let _ = fs::remove_dir_all(&destination);
                }
                return Err(error.into());
            }
        }
        if target == ScrivenerImportTarget::Standalone {
            // The source browser's current directory is often the inside of
            // the `.scriv` package. Preserve the convenient first-Save flow,
            // but direct it to the package's parent so a WIDE project cannot
            // be created inside (and thereby modify) the external source.
            self.file_browser_location.remember(
                Path::new(&inventory.source_path)
                    .parent()
                    .map(Path::to_path_buf),
            );
        }
        self.scrivener_import_state.clear();
        self.selected_series_root =
            (target == ScrivenerImportTarget::Series).then_some(series_root);
        let status_message = if let Some(feedback) = unicode_feedback {
            format!("Imported · {feedback}")
        } else if target == ScrivenerImportTarget::Standalone {
            format!(
                "Imported {title} into WIDE's temporary workspace · edit now, then Save to choose a permanent location"
            )
        } else if target == ScrivenerImportTarget::Series {
            format!("Imported {title} into the selected series")
        } else {
            format!("Imported {title} as a new Writer's IDE project")
        };
        self.switch_to_project(destination, status_message)?;
        self.workspace = Workspace::Outline;
        self.selected = 0;
        self.refresh()?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| matches!(row, OutlineRow::Scene(_)))
            .unwrap_or(0);
        Ok(())
    }
    pub(super) fn open_recent_project_picker(&mut self) {
        let Some(path) = self.recent_projects.path() else {
            self.message = "Recent projects are unavailable in this session".into();
            return;
        };
        match load_recent_projects(path) {
            Ok(paths) if paths.is_empty() => {
                self.recent_project_picker = None;
                self.message = "No recent projects yet · use File > Open Project".into();
            }
            Ok(paths) => {
                self.recent_project_picker = Some(RecentProjectPicker { paths, selected: 0 });
                self.message = "↑/↓ choose a project · Enter opens · Esc returns".into();
            }
            Err(error) => {
                self.recent_project_picker = None;
                self.message = format!("Recent projects could not be read: {error}");
            }
        }
    }

    pub(super) fn handle_recent_project_picker_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(picker) = self.recent_project_picker.as_mut() else {
            return Ok(());
        };
        match key.code {
            KeyCode::Esc => {
                self.recent_project_picker = None;
                self.message = "Recent projects closed".into();
            }
            KeyCode::Up if !picker.paths.is_empty() => {
                picker.selected = if picker.selected == 0 {
                    picker.paths.len() - 1
                } else {
                    picker.selected - 1
                };
            }
            KeyCode::Down if !picker.paths.is_empty() => {
                picker.selected = (picker.selected + 1) % picker.paths.len();
            }
            KeyCode::Enter | KeyCode::Char(' ') if !picker.paths.is_empty() => {
                let path = picker.paths[picker.selected].clone();
                if !path.join("project.toml").is_file() {
                    self.message = format!(
                        "Recent project is unavailable at {}; remove or relocate it before opening",
                        path.display()
                    );
                    return Ok(());
                }
                match self.request_open_project(path.clone()) {
                    Ok(()) => self.recent_project_picker = None,
                    Err(error) => self.message = format!("Project was not opened: {error}"),
                }
            }
            _ => {}
        }
        Ok(())
    }
}

pub(super) fn load_recent_projects(
    path: &Path,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let file = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice::<RecentProjectsFile>(&bytes)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    if file.version != 1 {
        return Err(format!("unsupported recent-projects version {}", file.version).into());
    }
    let mut paths = Vec::new();
    for path in file.paths {
        if !paths.contains(&path) && paths.len() < 12 {
            paths.push(path);
        }
    }
    Ok(paths)
}

pub(super) fn scrivener_mapping_error(
    inventory: &story_import::ScrivenerProjectInventory,
    error: String,
) -> String {
    let mut explanation = error;
    for item in &inventory.items {
        explanation = explanation.replace(
            &item.source_document_id,
            &scrivener_binder_path(&inventory.items, item),
        );
    }
    format!(
        "Some imported items need a compatible parent mapping. Review the named binder paths in Import Details. {explanation}"
    )
}
