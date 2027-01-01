//! Project selection, recovery, session restoration and terminal startup.

use crate::{
    AppState, WriterApp, cleanup_incomplete_staged_projects, cleanup_staged_project_discards,
    default_authoring_workspace, is_staged_project, load_bindings_or_default,
    load_command_bindings_or_default, load_context_command_bindings_or_default,
    load_recent_projects, onboarding, open_default_manuscript_if_unrestored,
    reconcile_staged_promotions, recoverable_staged_projects, remember_recent_project,
    show_recovered_manuscript_notice, tutorial_panel_at, user_recent_projects_path,
    user_tutorial_preferences_path, welcome_panel,
};
use crate::{
    diagnostics,
    terminal_runtime::{RawModeGuard, restore, run, setup},
};
use std::{env, path::PathBuf};

pub(super) fn run_application() -> Result<(), Box<dyn std::error::Error>> {
    // Enter raw mode before project recovery/opening. ASCII 0x1C is the
    // configured VQUIT byte in cooked mode; cfmakeraw clears ISIG so it is
    // buffered as input rather than terminating WIDE while a project opens.
    let mut _raw_mode = RawModeGuard::enable()?;
    let arguments = env::args().skip(1);
    let incomplete_cleanup_failures = cleanup_incomplete_staged_projects();
    let discard_cleanup_failures = cleanup_staged_project_discards();
    let (completed_promotions, promotion_conflicts) = reconcile_staged_promotions();
    let recoverable_stages = recoverable_staged_projects();
    let arguments = arguments.collect::<Vec<_>>();
    let explicit_project = arguments
        .into_iter()
        .find(|argument| !matches!(argument.as_str(), "--debug" | "--diagnose-input"))
        .map(Into::into);
    let onboarding_path = user_tutorial_preferences_path();
    let startup_preferences = onboarding::load(&onboarding_path).unwrap_or_default();
    let recent_projects_path = user_recent_projects_path();
    let recent_last_project = load_recent_projects(&recent_projects_path)
        .unwrap_or_default()
        .into_iter()
        .find(|path| path.join("project.toml").is_file() && path.join("story.db").is_file());
    let mut show_startup_chooser = startup_preferences.startup_chooser_enabled();
    if explicit_project.is_none()
        && !startup_preferences.startup_chooser_enabled()
        && recent_last_project.is_none()
        && recoverable_stages.is_empty()
        && completed_promotions.is_empty()
    {
        // Without an existing project there is nothing safe to auto-resume.
        // Fall back to the project chooser instead of opening disposable work.
        show_startup_chooser = true;
    }
    let (project_path, startup_scratch) = if explicit_project.is_none() {
        if let Some(path) = completed_promotions.last() {
            (path.clone(), None)
        } else if recoverable_stages.is_empty()
            && !show_startup_chooser
            && let Some(path) = recent_last_project.as_ref()
        {
            (path.clone(), None)
        } else {
            prepare_startup_project(None)?
        }
    } else {
        prepare_startup_project(explicit_project)?
    };
    let (function_bindings, function_warning) = load_bindings_or_default(&project_path);
    let (command_bindings, command_warning) = load_command_bindings_or_default(&project_path);
    let (context_command_bindings, context_command_warning) =
        load_context_command_bindings_or_default(&project_path);
    let mut app = match diagnostics::observe("project-open-and-recovery", || {
        WriterApp::open_project(&project_path)
    }) {
        Ok(app) => app,
        Err(error) => {
            drop(_raw_mode);
            eprintln!(
                "WIDE could not open the project at {}: {error}",
                project_path.display()
            );
            eprintln!(
                "If another WIDE session is using this project, close that session and try again."
            );
            return Err(error.into());
        }
    };
    diagnostics::observe("writing-challenge-recovery", || {
        app.recover_interrupted_writing_challenges()
    })?;
    let mut state = AppState::new(app, function_bindings);
    state.workspace = default_authoring_workspace(state.app.get_project()?.book_type);
    state
        .project_session
        .set_temporary(startup_scratch.is_some() || is_staged_project(&project_path));
    state
        .recent_projects
        .set_path(Some(recent_projects_path.clone()));
    state.command_bindings = command_bindings;
    state.context_command_bindings = context_command_bindings;
    state.message = [function_warning, command_warning, context_command_warning]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    if startup_scratch.is_none()
        && let Err(error) = remember_recent_project(&recent_projects_path, &project_path)
    {
        state.message = [
            state.message.clone(),
            format!("Recent-project history was not saved: {error}"),
        ]
        .into_iter()
        .filter(|message| !message.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    }
    if startup_scratch.is_none() && is_staged_project(&project_path) {
        for staged in recoverable_stages.iter().rev() {
            if let Err(error) = remember_recent_project(&recent_projects_path, staged) {
                state.message = format!(
                    "Recovered work is open; another staged project could not be added to Recent Projects: {error}"
                );
                break;
            }
        }
        if state.message.is_empty() {
            state.message = "Recovered your temporary working project · it is saved locally and can be continued or saved to a permanent location".into();
        } else {
            state.message = format!(
                "Recovered your temporary working project · {}",
                state.message
            );
        }
    }
    if !discard_cleanup_failures.is_empty() {
        state.message = format!(
            "{} · A previously discarded temporary project could not be removed: {}",
            state.message,
            discard_cleanup_failures.join("; ")
        );
    }
    if !incomplete_cleanup_failures.is_empty() {
        state.message = format!(
            "{} · Incomplete temporary work could not be cleaned up: {}",
            state.message,
            incomplete_cleanup_failures.join("; ")
        )
        .trim_start_matches(" · ")
        .to_owned();
    }
    if !completed_promotions.is_empty() {
        let path = completed_promotions.last().expect("non-empty above");
        state.message = format!(
            "Recovered a completed Save As at {} · the permanent copy is open",
            path.display()
        );
    }
    if !promotion_conflicts.is_empty() {
        state.message = format!("{} · {}", state.message, promotion_conflicts.join(" · "))
            .trim_start_matches(" · ")
            .to_owned();
    }
    let has_saved_session = state.session_path().exists();
    state.restore_session()?;
    state.refresh()?;
    open_default_manuscript_if_unrestored(&mut state, has_saved_session)?;
    match onboarding::load(&onboarding_path) {
        Ok(preferences) if show_startup_chooser => {
            state.help_panel = Some(welcome_panel(preferences.active_tutorial.is_some()));
            state.message =
                "Start screen · choose Resume, New, Open, Recent, Import, or a tutorial".into();
        }
        Ok(preferences) if is_staged_project(&project_path) => {
            if let Some(progress) = preferences.active_tutorial.as_ref() {
                state.help_panel = Some(tutorial_panel_at(
                    progress.track,
                    progress.step,
                    &onboarding_path,
                ));
            }
        }
        Ok(preferences) if !preferences.welcome_seen || preferences.active_tutorial.is_some() => {
            state.help_panel = Some(welcome_panel(preferences.active_tutorial.is_some()));
        }
        Ok(_) => {}
        Err(error) => {
            state.message = format!("{} · Tutorial progress unavailable: {error}", state.message)
                .trim_start_matches(" · ")
                .to_owned();
        }
    }
    show_recovered_manuscript_notice(&mut state);
    state.project_session.set_scratch_guard(startup_scratch);
    diagnostics::refresh(&state);
    let mut terminal = setup()?;
    let result = run(&mut terminal, &mut state, &mut _raw_mode);
    restore(&mut terminal)?;
    drop(state);
    for failure in cleanup_staged_project_discards() {
        eprintln!("Could not remove discarded temporary project: {failure}");
    }
    result
}

pub(super) fn prepare_startup_project(
    explicit_path: Option<PathBuf>,
) -> Result<(PathBuf, Option<tempfile::TempDir>), Box<dyn std::error::Error>> {
    if let Some(path) = explicit_path {
        return Ok((path, None));
    }
    if let Some(path) = recoverable_staged_projects().into_iter().next() {
        return Ok((path, None));
    }
    let scratch = tempfile::Builder::new()
        .prefix("writers-ide-startup-")
        .tempdir()?;
    let path = scratch.path().join("Temporary Start Project");
    WriterApp::create_project(&path, "Temporary Start Project")?;
    Ok((path, Some(scratch)))
}
