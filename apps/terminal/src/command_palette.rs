//! Command-palette parsing, argument setup and keyboard dispatch.
//!
//! Command metadata and execution remain in the central registry and existing
//! dispatch services; this module owns palette-specific interaction only.

use super::*;

#[derive(Clone, Debug)]
pub(super) struct CommandPaletteState {
    pub(super) query: String,
    pub(super) selected: usize,
    pub(super) recent_commands: Vec<String>,
    pub(super) exclude_command_id: Option<&'static str>,
    pub(super) view_only: bool,
    pub(super) buffer_only: bool,
    pub(super) buffer_choices: Vec<BufferChoice>,
}

#[derive(Clone, Debug)]
pub(super) struct BufferChoice {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) kind: &'static str,
    pub(super) dirty: bool,
    pub(super) visible_panes: usize,
    pub(super) focused: bool,
}

#[derive(Default)]
pub(super) struct CommandPaletteSession {
    active: Option<CommandPaletteState>,
}

impl CommandPaletteSession {
    pub(super) fn current(&self) -> Option<&CommandPaletteState> {
        self.active.as_ref()
    }

    pub(super) fn current_mut(&mut self) -> Option<&mut CommandPaletteState> {
        self.active.as_mut()
    }

    pub(super) fn set(&mut self, palette: CommandPaletteState) {
        self.active = Some(palette);
    }

    pub(super) fn close(&mut self) {
        self.active = None;
    }

    pub(super) fn is_open(&self) -> bool {
        self.active.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{CommandPaletteSession, CommandPaletteState};

    #[test]
    fn palette_session_owns_open_search_state_and_close() {
        let mut session = CommandPaletteSession::default();
        assert!(!session.is_open());
        session.set(CommandPaletteState {
            query: "timeline".into(),
            selected: 0,
            recent_commands: Vec::new(),
            exclude_command_id: None,
            view_only: false,
            buffer_only: false,
            buffer_choices: Vec::new(),
        });
        assert_eq!(
            session.current().map(|palette| palette.query.as_str()),
            Some("timeline")
        );
        session.current_mut().unwrap().selected = 2;
        assert_eq!(session.current().map(|palette| palette.selected), Some(2));
        session.close();
        assert!(!session.is_open());
    }
}

pub(super) fn command_palette_invocation(text: &str) -> Option<(CommandSpec, Option<&str>)> {
    for command in command_registry() {
        for alias in command
            .palette_aliases
            .iter()
            .copied()
            .chain(command.palette_prefix)
        {
            if text == alias {
                return Some((command, None));
            }
            if command.takes_arguments
                && let Some(arguments) = text
                    .strip_prefix(alias)
                    .and_then(|remaining| remaining.strip_prefix(' '))
            {
                return Some((command, Some(arguments)));
            }
        }
    }
    None
}

pub(super) fn begin_command_arguments(
    s: &mut AppState,
    command: CommandSpec,
) -> Result<(), Box<dyn std::error::Error>> {
    if command.id == "edit.snippet-insert" {
        s.command_palette_state.close();
        s.open_snippet_chooser();
        return Ok(());
    }
    if command.category == "Series"
        || matches!(command.id, "link.create" | "link.delete" | "xref.create")
    {
        s.command_palette_state.close();
        return s.start_series_form(command.id);
    }
    if let Some(reason) = s.command_disabled_reason(command) {
        s.command_palette_state.close();
        s.message = format!("{} unavailable: {reason}", command.label);
        return Ok(());
    }
    if matches!(
        command.action,
        CommandAction::CreateSection | CommandAction::CreateChapter
    ) {
        s.command_palette_state.close();
        return s.prompt_for_registered_command(command);
    }
    s.command_palette_state.close();
    if command.id == "scene.move" {
        return s.start_scene_move();
    }
    if command.id == "scene.field" {
        s.open_scene_planning_field_picker();
        return Ok(());
    }
    s.prompt_for_registered_command(command)
}

pub(super) fn invoke_palette_command(
    s: &mut AppState,
    command: CommandSpec,
    arguments: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(reason) = s.command_disabled_reason(command) {
        s.command_palette_state.close();
        s.message = format!("{} unavailable: {reason}", command.label);
        return Ok(());
    }
    s.command_palette_state.close();
    s.prompt.clear();
    s.dispatch_registered_command_id_with_args(command.id, arguments)
}

pub(super) fn handle_command_palette_key(
    s: &mut AppState,
    key: KeyEvent,
) -> Result<(), Box<dyn std::error::Error>> {
    let palette = s
        .command_palette_state
        .current()
        .ok_or("command palette is closed")?;
    let query = palette.query.clone();
    let recent_commands = palette.recent_commands.clone();
    let exclude_command_id = palette.exclude_command_id;
    let view_only = palette.view_only;
    let buffer_only = palette.buffer_only;
    let candidates = scoped_palette_candidates(palette);
    let plugin_candidates = if view_only || buffer_only {
        Vec::new()
    } else {
        s.available_plugin_command_choices(&query)
    };
    let command_count = candidates.len() + plugin_candidates.len();
    let buffer_choices = if buffer_only {
        AppState::filtered_buffer_choices(&palette.buffer_choices, &query)
    } else {
        Vec::new()
    };
    let selected = if buffer_only {
        palette.selected.min(buffer_choices.len().saturating_sub(1))
    } else {
        palette.selected.min(command_count.saturating_sub(1))
    };
    match key.code {
        KeyCode::Esc => {
            s.command_palette_state.close();
            s.message = "Command palette closed".into();
        }
        KeyCode::Up if buffer_only && !buffer_choices.is_empty() => {
            let palette = s.command_palette_state.current_mut().unwrap();
            palette.selected = if palette.selected == 0 {
                buffer_choices.len() - 1
            } else {
                palette.selected - 1
            };
        }
        KeyCode::Down if buffer_only && !buffer_choices.is_empty() => {
            let palette = s.command_palette_state.current_mut().unwrap();
            palette.selected = (palette.selected + 1) % buffer_choices.len();
        }
        KeyCode::Up if command_count > 0 => {
            let palette = s.command_palette_state.current_mut().unwrap();
            palette.selected = if palette.selected == 0 {
                command_count - 1
            } else {
                palette.selected - 1
            };
        }
        KeyCode::Down if command_count > 0 => {
            let palette = s.command_palette_state.current_mut().unwrap();
            palette.selected = (palette.selected + 1) % command_count;
        }
        KeyCode::Tab | KeyCode::BackTab if buffer_only => {}
        KeyCode::Tab => {
            if let Some(command) = candidates.get(selected).copied() {
                if command.takes_arguments {
                    begin_command_arguments(s, command)?;
                } else if let Some(palette) = s.command_palette_state.current_mut() {
                    palette.query = command.label.to_owned();
                    palette.selected = 0;
                }
            }
        }
        KeyCode::Enter => {
            if buffer_only {
                if let Some(choice) = buffer_choices.get(selected).cloned() {
                    s.command_palette_state.close();
                    s.switch_to_buffer(&choice)?;
                } else {
                    s.message = "No loaded buffer matches this search".into();
                }
                return Ok(());
            }
            let query = query.trim();
            if let Some((command, arguments)) = command_palette_invocation(query) {
                if view_only
                    && !scoped_palette_candidates(&CommandPaletteState {
                        query: query.to_owned(),
                        selected: 0,
                        recent_commands: recent_commands.clone(),
                        exclude_command_id,
                        view_only: true,
                        buffer_only: false,
                        buffer_choices: Vec::new(),
                    })
                    .iter()
                    .any(|candidate| candidate.id == command.id)
                {
                    s.message = "Choose a view from the list or press Esc to return".into();
                    return Ok(());
                }
                if command.takes_arguments && arguments.is_none() {
                    begin_command_arguments(s, command)?;
                } else if view_only && let Some(workspace) = switch_view_palette_target(command.id)
                {
                    s.command_palette_state.close();
                    s.switch_view_in_focused_window(workspace)?;
                } else {
                    let raw = (command.action == CommandAction::LegacyPalette).then_some(query);
                    invoke_palette_command(s, command, raw.or(arguments))?;
                }
            } else if let Some(command) = candidates.get(selected).copied() {
                if command.takes_arguments {
                    begin_command_arguments(s, command)?;
                } else if view_only && let Some(workspace) = switch_view_palette_target(command.id)
                {
                    s.command_palette_state.close();
                    s.switch_view_in_focused_window(workspace)?;
                } else {
                    invoke_palette_command(s, command, None)?;
                }
            } else if let Some(choice) = plugin_candidates
                .get(selected.saturating_sub(candidates.len()))
                .cloned()
            {
                s.command_palette_state.close();
                s.plugin_command_ui
                    .set_command_choices(vec![choice.clone()]);
                s.help_panel = Some(HelpPanel {
                    title: "Plugin Commands".into(),
                    lines: vec![choice.label],
                    scroll: 0,
                });
                s.handle_plugin_command_picker_key(KeyEvent::new(
                    KeyCode::Enter,
                    KeyModifiers::NONE,
                ))?;
            } else if !query.is_empty() {
                s.command_palette_state.close();
                match s.execute_legacy_palette_command(query) {
                    Ok(()) => s.message = format!("Ran command: {query}"),
                    Err(error) => s.message = format!("No matching command: {error}"),
                }
            }
        }
        KeyCode::Backspace => {
            if let Some(palette) = s.command_palette_state.current_mut() {
                palette.query.pop();
                palette.selected = 0;
            }
        }
        KeyCode::Char(character)
            if key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT =>
        {
            if let Some(palette) = s.command_palette_state.current_mut() {
                palette.query.push(character);
                palette.selected = 0;
            }
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn switch_view_palette_target(command_id: &str) -> Option<Workspace> {
    match command_id {
        "view.editor" => Some(Workspace::Editor),
        "view.outline" | "view.reference-outline" => Some(Workspace::Outline),
        "view.cards" => Some(Workspace::Cards),
        "view.plot-grid" => Some(Workspace::PlotGrid),
        "view.characters" => Some(Workspace::Characters),
        "view.story-bible" => Some(Workspace::StoryBible),
        "view.timeline" | "view.reference-timeline" => Some(Workspace::Timeline),
        "view.analytics" => Some(Workspace::Analytics),
        "view.research" => Some(Workspace::Research),
        "view.issues" | "view.reference-diagnostics" => Some(Workspace::Issues),
        "view.search" | "view.reference-search" => Some(Workspace::Search),
        "view.reading" => Some(Workspace::Reading),
        "view.revisions" => Some(Workspace::Revisions),
        "view.planning-boards" => Some(Workspace::PlanningBoards),
        "view.assemblies" => Some(Workspace::Assemblies),
        "view.series" => Some(Workspace::Series),
        _ => None,
    }
}

pub(super) fn command_history_path(project_root: &Path) -> PathBuf {
    project_root
        .join(".writers-ide")
        .join("command-history.json")
}

pub(super) fn load_command_history(
    project_root: &Path,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let project_root = project_root.canonicalize()?;
    let directory = project_root.join(".writers-ide");
    if fs::symlink_metadata(&directory).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    {
        return Ok(Vec::new());
    }
    ensure_project_managed_directory(&project_root, &directory)?;
    let path = command_history_path(&project_root);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("command history must be a regular project file".into());
    }
    let history: CommandHistoryFile = serde_json::from_slice(&fs::read(path)?)?;
    if history.version != 1 {
        return Err(format!("unsupported command history version {}", history.version).into());
    }
    let mut commands = Vec::new();
    for id in history.commands {
        if command_by_id(&id).is_some()
            && id != "command.palette-open"
            && id != "menu.main"
            && !id.starts_with("menu.")
            && !commands.contains(&id)
            && commands.len() < 12
        {
            commands.push(id);
        }
    }
    Ok(commands)
}

pub(super) fn save_command_history(
    project_root: &Path,
    commands: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let project_root = project_root.canonicalize()?;
    let directory = project_root.join(".writers-ide");
    ensure_project_managed_directory(&project_root, &directory)?;
    let history = CommandHistoryFile {
        version: 1,
        commands: commands.to_vec(),
    };
    write_json_atomically(
        &command_history_path(&project_root),
        &serde_json::to_value(history)?,
    )
}
