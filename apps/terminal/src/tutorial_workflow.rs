//! Author onboarding and guided-tutorial lifecycle transitions.
//!
//! Tutorial progress, context restoration and welcome flows remain backed by
//! the existing tutorial content and persisted session state.

use super::*;

impl AppState {
    pub(super) fn record_tutorial_action(&mut self, action: &str) {
        // No active tutorial means there is no progress to record. In
        // particular, ordinary typing must not reopen and parse the tutorial
        // preferences file for every character.
        if self.tutorial_progress_label.is_none() {
            return;
        }
        let path = self.tutorial_preferences_path.clone();
        let Ok(mut preferences) = onboarding::load(&path) else {
            self.message =
                "Tutorial progress could not be loaded; your manuscript action was kept".into();
            return;
        };
        let Some(progress) = preferences.active_tutorial.as_mut() else {
            return;
        };
        let demo_path = PathBuf::from(&progress.demo_project).canonicalize().ok();
        let current_path = self.app.project_root().canonicalize().ok();
        let required = tutorial_required_actions(progress.track, progress.step);
        let Some((_, action_label)) = required.iter().find(|(candidate, _)| *candidate == action)
        else {
            return;
        };
        let state_verified = match action {
            "menu" => self.menu.is_some(),
            "navigate-menu" => self
                .menu
                .is_some_and(|menu| MENU_CATEGORIES[menu.top] == "Navigate"),
            "outline-select" => self.menu.is_some_and(|menu| {
                MENU_CATEGORIES[menu.top] == "Navigate"
                    && self
                        .menu_visible_entries()
                        .get(menu.selected)
                        .is_some_and(|command| command.id == "view.outline")
            }),
            "outline" => self.workspace == Workspace::Outline,
            "scene" => {
                self.workspace == Workspace::Editor
                    && self.focused_manuscript_document_ids().0.is_some()
            }
            "write" => self.workspace == Workspace::Editor && self.focused_pane_buffer_is_dirty(),
            "save" => self.workspace == Workspace::Editor && !self.editor.has_dirty_buffers(),
            "return" => self.workspace == Workspace::Outline,
            "resume" => self
                .help_panel
                .as_ref()
                .is_some_and(|panel| panel.title.starts_with("Tutorial ·")),
            "cards" => self.workspace == Workspace::Cards,
            "reference-open" => self.workspace == Workspace::Editor,
            "reference-focus" => self.pane_states.panes().len() > 1,
            "search" => self.has_active_search_results(),
            "compile" => {
                self.message.starts_with("Compiled ") || self.message.starts_with("Compiled to ")
            }
            _ => true,
        } && demo_path.is_some()
            && current_path == demo_path;
        if !state_verified {
            self.message = "That step is not complete yet · your tutorial progress is safe".into();
            return;
        }
        let next = required
            .iter()
            .find(|(required, _)| !progress.verified_actions.contains(*required));
        if let Some((expected, label)) = next
            && action != *expected
        {
            self.message = format!(
                "One step at a time: {label}. Your tutorial is available from Help > Resume Tutorial."
            );
            return;
        }
        let mut progress_saved = false;
        if progress.verified_actions.insert(action.to_owned()) {
            match onboarding::store(&path, &preferences) {
                Ok(()) => progress_saved = true,
                Err(error) => {
                    self.message = format!("Tutorial progress could not be saved: {error}")
                }
            }
        }
        if progress_saved && let Some(progress) = preferences.active_tutorial.as_ref() {
            if action == "reference-open" {
                // Leave the writing pane focused so the next tutorial task is
                // an explicit move into the reference pane.
                self.focus_editor_pane();
            }
            if self
                .help_panel
                .as_ref()
                .is_some_and(|panel| panel.title.starts_with("Tutorial ·"))
            {
                self.help_panel = Some(tutorial_panel_at(progress.track, progress.step, &path));
            }
            self.message = format!("Tutorial step verified · {action_label}");
        }
    }

    pub(super) fn refresh_tutorial_progress_label(&mut self) {
        self.tutorial_progress_label = onboarding::load(&self.tutorial_preferences_path)
            .ok()
            .and_then(|preferences| preferences.active_tutorial)
            .map(|progress| {
                let total = match progress.track {
                    onboarding::TutorialTrack::QuickStart => 3,
                    onboarding::TutorialTrack::GuidedTour => 6,
                };
                format!("Tutorial {}/{}", progress.step + 1, total)
            });
    }

    pub(super) fn show_context_help(&mut self) {
        self.help_panel = Some(context_help_panel(self));
    }
    pub(super) fn show_welcome(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.tutorial_preferences_path.clone();
        let mut preferences = onboarding::load(&path)?;
        preferences.show_startup_chooser = Some(true);
        onboarding::store(&path, &preferences)?;
        self.help_panel = Some(welcome_panel(preferences.active_tutorial.is_some()));
        Ok(())
    }
    pub(super) fn mark_welcome_seen(
        &self,
        dismiss_tutorial: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut preferences = onboarding::load(&self.tutorial_preferences_path)?;
        preferences.welcome_seen = true;
        preferences.show_startup_chooser.get_or_insert(true);
        if dismiss_tutorial {
            preferences.tutorial_dismissed = true;
        }
        onboarding::store(&self.tutorial_preferences_path, &preferences)?;
        Ok(())
    }
    pub(super) fn dismiss_startup_chooser_and_resume(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut preferences = onboarding::load(&self.tutorial_preferences_path)?;
        preferences.welcome_seen = true;
        preferences.show_startup_chooser = Some(false);
        onboarding::store(&self.tutorial_preferences_path, &preferences)?;
        self.help_panel = None;
        let recent = self
            .recent_projects_path
            .as_deref()
            .map(load_recent_projects)
            .transpose()?
            .unwrap_or_default();
        if let Some(path) = recent
            .into_iter()
            .find(|path| path.join("project.toml").is_file() && path.join("story.db").is_file())
        {
            self.switch_to_project(
                path,
                "Startup chooser disabled · resumed the last project".into(),
            )?;
        } else {
            self.message = "Startup chooser disabled · create or open a project to begin".into();
            self.dispatch_registered_command_id("file.new-project")?;
        }
        Ok(())
    }
    pub(super) fn restart_tutorial(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let preferences = onboarding::load(&user_tutorial_preferences_path())?;
        let progress = preferences.active_tutorial;
        let track = progress
            .as_ref()
            .map_or(onboarding::TutorialTrack::GuidedTour, |progress| {
                progress.track
            });
        if let Some(progress) = progress {
            if self.editor.has_dirty_buffers() {
                self.save_all_before_transition("Tutorial restart")?;
            }
            let original = PathBuf::from(progress.return_project);
            if self.app.project_root().canonicalize()? != original.canonicalize()? {
                let recent_projects_path = self.recent_projects_path.take();
                let switched =
                    self.switch_to_project(original, "Restarting tutorial from step one".into());
                self.recent_projects_path = recent_projects_path;
                switched?;
            }
        }
        self.begin_tutorial(track)
    }
    pub(super) fn begin_tutorial(
        &mut self,
        track: onboarding::TutorialTrack,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.begin_tutorial_at(
            track,
            user_tutorial_project_path(),
            user_tutorial_preferences_path(),
        )
    }
    pub(super) fn begin_tutorial_at(
        &mut self,
        track: onboarding::TutorialTrack,
        demo_path: PathBuf,
        preferences_path: PathBuf,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.editor.has_dirty_buffers() {
            return Err(
                "save or resolve all manuscript buffers before starting the tutorial".into(),
            );
        }
        if self.active_challenge.is_some() {
            return Err(
                "finish or quit the active writing challenge before starting the tutorial".into(),
            );
        }
        if self.project_session.is_temporary() && self.project_session.has_scratch_guard() {
            self.save_session()?;
            let staged = allocate_staged_project_path(&self.app.get_project()?.title)?;
            self.app.backup_project(&staged)?;
            write_staged_project_marker(&staged)?;
            let staged_app = WriterApp::open_project(&staged)?;
            self.switch_to_open_project(
                staged,
                staged_app,
                "Temporary project preserved for tutorial return".into(),
            )?;
        }
        let return_project = self.app.project_root().canonicalize()?;
        self.tutorial_preferences_path = preferences_path.clone();
        let demo_title = "Writer's IDE Tutorial Sample";
        let mut demo = if demo_path.exists() {
            let app = WriterApp::open_project(&demo_path)?;
            if app.get_project()?.title != demo_title {
                return Err(
                    "the reserved tutorial project path contains an unrelated project".into(),
                );
            }
            app
        } else {
            WriterApp::create_project(&demo_path, demo_title)?
        };
        if demo.list_scenes(false)?.is_empty() {
            let chapter = demo.create_chapter(None, "A Sample Chapter", 0)?;
            let scene = demo.create_scene(chapter, "The First Page", 0)?;
            let (text, hash) = demo.load_scene_text(scene)?;
            if text.is_empty() {
                demo.save_scene_text(
                    scene,
                    Some(&hash),
                    "Mara opened the old book and found a note inside.\n\nThis is a disposable tutorial scene. Try editing it, then save with the shortcut shown below.",
                )?;
            }
        }
        let demo_scene_id = demo
            .list_scenes(false)?
            .first()
            .map(|record| record.scene.id.to_string());
        demo.recover_interrupted_writing_challenges()?;
        let mut preferences = onboarding::load(&preferences_path)?;
        preferences.version = onboarding::PREFERENCES_VERSION;
        preferences.welcome_seen = true;
        preferences.tutorial_dismissed = false;
        preferences.tutorial_completed = false;
        preferences.active_tutorial = Some(onboarding::TutorialProgress {
            track,
            step: 0,
            demo_project: demo_path.canonicalize()?.to_string_lossy().into_owned(),
            return_project: return_project.to_string_lossy().into_owned(),
            demo_scene: demo_scene_id,
            verified_actions: BTreeSet::new(),
        });
        onboarding::store(&preferences_path, &preferences)?;
        let recent_projects_path = self.recent_projects_path.take();
        let switched =
            self.switch_to_open_project(demo_path, demo, "Tutorial sample opened".into());
        self.recent_projects_path = recent_projects_path;
        switched?;
        // The first tutorial lesson explicitly teaches navigation from the
        // dashboard; project-type defaults apply to normal project opening,
        // while the lesson must begin in its documented practice context.
        self.workspace = Workspace::Dashboard;
        self.selected = 0;
        self.tutorial_preferences_path = preferences_path.clone();
        self.refresh_tutorial_progress_label();
        self.help_panel = Some(tutorial_panel_at(track, 0, &self.tutorial_preferences_path));
        Ok(())
    }
    pub(super) fn exit_tutorial(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let preferences = onboarding::load(&self.tutorial_preferences_path)?;
        let Some(progress) = preferences.active_tutorial else {
            self.help_panel = None;
            return Ok(());
        };
        if self.editor.has_dirty_buffers() {
            self.save_all_before_transition("Leaving the tutorial")?;
        }
        let recent_projects_path = self.recent_projects_path.take();
        let switched = self.switch_to_project(
            PathBuf::from(progress.return_project),
            "Tutorial paused · Help > Resume Tutorial returns to this step".into(),
        );
        self.recent_projects_path = recent_projects_path;
        switched?;
        self.refresh_tutorial_progress_label();
        self.help_panel = None;
        Ok(())
    }
    pub(super) fn retry_tutorial_step(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.tutorial_preferences_path.clone();
        let mut preferences = onboarding::load(&path)?;
        let Some(progress) = preferences.active_tutorial.as_mut() else {
            self.help_panel = None;
            self.message = "There is no active tutorial to retry".into();
            return Ok(());
        };
        progress.verified_actions.clear();
        let (track, step) = (progress.track, progress.step);
        onboarding::store(&path, &preferences)?;
        self.help_panel = Some(tutorial_panel_at(track, step, &path));
        self.message = "Restarted this tutorial step · your manuscript is unchanged".into();
        self.refresh_tutorial_progress_label();
        Ok(())
    }
    pub(super) fn resume_tutorial(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let preferences_path = self.tutorial_preferences_path.clone();
        self.resume_tutorial_at(&preferences_path)
    }
    pub(super) fn restore_tutorial_context(
        &mut self,
        next_action: Option<&str>,
        demo_scene: Option<&str>,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        self.menu = None;
        match next_action {
            Some("menu") => self.switch(Workspace::Dashboard),
            Some("navigate-menu") => {
                self.open_menu_category(0);
            }
            Some("outline-select") | Some("outline") => {
                let navigate = MENU_CATEGORIES
                    .iter()
                    .position(|category| *category == "Navigate")
                    .unwrap_or(3);
                self.open_menu_category(navigate);
                if next_action == Some("outline") {
                    let selected = self
                        .menu_visible_entries()
                        .iter()
                        .position(|command| command.id == "view.outline")
                        .unwrap_or(0);
                    self.menu.as_mut().unwrap().selected = selected;
                }
            }
            Some("scene") => {
                self.switch(Workspace::Outline);
                self.refresh()?;
                if let Some(scene) = demo_scene
                    && let Some(row) =
                        scene
                            .parse::<uuid::Uuid>()
                            .ok()
                            .map(SceneId)
                            .and_then(|id| {
                                outline_rows(self)
                                    .iter()
                                    .position(|row| *row == OutlineRow::Scene(id))
                            })
                {
                    self.selected = row;
                }
            }
            Some("write") | Some("save") | Some("show-outline") | Some("search") => {
                let scenes = self.app.list_scenes(false)?;
                let target = demo_scene
                    .and_then(|expected| {
                        scenes
                            .iter()
                            .find(|record| record.scene.id.to_string() == expected)
                    })
                    .or_else(|| scenes.first());
                let Some(target) = target else {
                    self.message =
                        "Tutorial sample scene is missing · restart the tutorial to restore it"
                            .into();
                    return Ok(false);
                };
                if self.focused_scene_id() != Some(target.scene.id) {
                    self.open_scene(target.scene.id)?;
                } else {
                    self.switch(Workspace::Editor);
                }
            }
            Some("resume") => self.switch(Workspace::Outline),
            Some("cards") => {
                self.switch(Workspace::Dashboard);
            }
            Some("reference-open") | Some("compile") => {
                self.switch(Workspace::Editor);
            }
            Some("reference-focus") => {
                self.switch(Workspace::Editor);
                if let Some(scene) = demo_scene
                    .and_then(|id| id.parse::<uuid::Uuid>().ok())
                    .map(SceneId)
                    && self.focused_scene_id() != Some(scene)
                {
                    self.open_scene(scene)?;
                }
                if !self
                    .pane_states
                    .panes()
                    .iter()
                    .any(|pane| pane.source_key == "outline:project")
                {
                    self.open_reference_buffer(
                        "outline:project".into(),
                        None,
                        "Outline".into(),
                        outline_reference_text(&self.app)?,
                    );
                }
                self.focus_editor_pane();
            }
            _ => {}
        }
        Ok(true)
    }
    pub(super) fn resume_tutorial_at(
        &mut self,
        preferences_path: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let preferences_path = preferences_path.to_owned();
        self.tutorial_preferences_path = preferences_path.clone();
        let preferences = onboarding::load(&preferences_path)?;
        let should_record_resume = preferences
            .active_tutorial
            .as_ref()
            .is_some_and(|progress| {
                progress.step == 0
                    && TUTORIAL_NAVIGATION_ACTIONS
                        .iter()
                        .find(|(required, _)| !progress.verified_actions.contains(*required))
                        .is_some_and(|(action, _)| *action == "resume")
            });
        let Some(progress) = preferences.active_tutorial else {
            return self.begin_tutorial_at(
                onboarding::TutorialTrack::GuidedTour,
                user_tutorial_project_path(),
                preferences_path,
            );
        };
        let demo_path = PathBuf::from(&progress.demo_project);
        let next_action = tutorial_next_action_for_progress(&progress);
        let demo_scene = progress.demo_scene.clone();
        let current_path = self.app.project_root().canonicalize().ok();
        let target_path = demo_path.canonicalize()?;
        if current_path.as_ref() != Some(&target_path) {
            let recent_projects_path = self.recent_projects_path.take();
            let switched =
                self.switch_to_project(demo_path, "Resumed the disposable tutorial project".into());
            self.recent_projects_path = recent_projects_path;
            switched?;
        }
        if !self.restore_tutorial_context(next_action, demo_scene.as_deref())? {
            return Ok(());
        }
        self.tutorial_preferences_path = preferences_path.clone();
        self.help_panel = Some(tutorial_panel_at(
            progress.track,
            progress.step,
            &self.tutorial_preferences_path,
        ));
        if should_record_resume {
            self.record_tutorial_action("resume");
        }
        self.refresh_tutorial_progress_label();
        Ok(())
    }
    pub(super) fn advance_tutorial(
        &mut self,
        direction: isize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let path = self.tutorial_preferences_path.clone();
        let mut preferences = onboarding::load(&path)?;
        let Some(progress) = preferences.active_tutorial.as_mut() else {
            self.help_panel = None;
            return Ok(());
        };
        if direction == 1 {
            let required = tutorial_required_actions(progress.track, progress.step);
            let missing: Vec<_> = required
                .iter()
                .filter(|(action, _)| !progress.verified_actions.contains(*action))
                .collect();
            if !missing.is_empty() {
                let labels = missing
                    .iter()
                    .map(|(_, label)| *label)
                    .collect::<Vec<_>>()
                    .join(", ");
                self.message = format!("Complete the current practice first: {labels}");
                self.help_panel = Some(tutorial_panel_at(
                    progress.track,
                    progress.step,
                    &self.tutorial_preferences_path,
                ));
                return Ok(());
            }
        }
        let previous_step = progress.step;
        let last = match progress.track {
            onboarding::TutorialTrack::QuickStart => 2,
            onboarding::TutorialTrack::GuidedTour => 5,
        };
        if direction < 0 {
            if progress.step == 0 {
                self.message = "You are at the first tutorial step".into();
            } else {
                progress.step -= 1;
            }
        } else if progress.step >= last {
            if self.editor.has_dirty_buffers() {
                self.save_all_dirty_buffers()?;
            }
            let original = PathBuf::from(&progress.return_project);
            preferences.active_tutorial = None;
            preferences.tutorial_completed = true;
            preferences.tutorial_dismissed = false;
            onboarding::store(&path, &preferences)?;
            self.tutorial_progress_label = None;
            self.help_panel = None;
            self.message = "Tutorial complete · your original project is unchanged".into();
            let recent_projects_path = self.recent_projects_path.take();
            let switched = self.switch_to_project(original, "Returned from tutorial".into());
            self.recent_projects_path = recent_projects_path;
            switched?;
            return Ok(());
        } else {
            progress.step += 1;
        }
        if progress.step != previous_step {
            progress.verified_actions.clear();
        }
        let track = progress.track;
        let step = progress.step;
        onboarding::store(&path, &preferences)?;
        self.help_panel = Some(tutorial_panel_at(
            track,
            step,
            &self.tutorial_preferences_path,
        ));
        if direction == 2 {
            self.message =
                "Skipped this tutorial step · choose Help > Resume Tutorial to return".into();
        }
        self.refresh_tutorial_progress_label();
        Ok(())
    }
    pub(super) fn close_context_help(&mut self) {
        self.help_panel = None;
    }
}

pub(super) fn handle_tutorial_key(
    s: &mut AppState,
    k: KeyEvent,
) -> Result<Option<bool>, Box<dyn std::error::Error>> {
    let tutorial_has_focus = s
        .help_panel
        .as_ref()
        .is_some_and(|panel| panel.title.starts_with("Tutorial ·"));
    if tutorial_has_focus && s.file_browser.is_none() && s.find_panel.is_none() {
        match k.code {
            KeyCode::F(4) => {
                s.advance_tutorial(-1)?;
                return Ok(Some(false));
            }
            KeyCode::Char('p') if k.modifiers == KeyModifiers::ALT => {
                s.advance_tutorial(-1)?;
                return Ok(Some(false));
            }
            KeyCode::F(5) => {
                s.retry_tutorial_step()?;
                return Ok(Some(false));
            }
            KeyCode::Char('r') if k.modifiers == KeyModifiers::ALT => {
                s.retry_tutorial_step()?;
                return Ok(Some(false));
            }
            KeyCode::F(7) => {
                s.advance_tutorial(2)?;
                return Ok(Some(false));
            }
            KeyCode::Char('s') if k.modifiers == KeyModifiers::ALT => {
                s.advance_tutorial(2)?;
                return Ok(Some(false));
            }
            KeyCode::F(8) => {
                s.exit_tutorial()?;
                return Ok(Some(false));
            }
            KeyCode::Char('q') if k.modifiers == KeyModifiers::ALT => {
                s.exit_tutorial()?;
                return Ok(Some(false));
            }
            _ => {}
        }
    }
    let tutorial_non_function_control =
        matches!(k.code, KeyCode::Char('p' | 'r' | 's' | 'q')) && k.modifiers == KeyModifiers::ALT;
    if tutorial_has_focus
        && tutorial_lesson_complete(s)
        && !matches!(
            k.code,
            KeyCode::Enter | KeyCode::Esc | KeyCode::F(4 | 5 | 7 | 8)
        )
        && !tutorial_non_function_control
    {
        s.message = "Lesson complete · press Enter to continue".into();
        return Ok(Some(false));
    }
    if tutorial_has_focus && k.code == KeyCode::Enter {
        if tutorial_next_action(s).is_none() {
            s.advance_tutorial(1)?;
            return Ok(Some(false));
        }
        if !tutorial_key_is_expected(s, k) {
            s.message = format!("Next: {}", tutorial_expected_action_hint(s));
            return Ok(Some(false));
        }
    } else if tutorial_has_focus
        && k.code != KeyCode::Esc
        && !matches!(k.code, KeyCode::F(4 | 5 | 7 | 8))
        && !tutorial_non_function_control
        && !tutorial_key_is_expected(s, k)
    {
        s.message = format!("Next: {}", tutorial_expected_action_hint(s));
        return Ok(Some(false));
    }
    if tutorial_has_focus && s.menu.is_none() && k.code == KeyCode::Esc {
        s.help_panel = None;
        s.message = "Tutorial paused · Help > Resume Tutorial returns to this step".into();
        return Ok(Some(false));
    }
    Ok(None)
}
