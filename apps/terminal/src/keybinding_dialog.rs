//! Interactive keybinding management and shortcut capture.
//!
//! Parsing and persistence rules remain in `keymap`; this module owns the
//! terminal dialogue and its staged capture state.

use crate::command_registry::{CommandSpec, command_registry};
use crate::key_sequence::{
    format_key_event, is_reserved_command_shortcut, key_sequence_starts_with, key_sequences_equal,
    parse_key_sequence, parse_sequence_chord, parse_shortcut, same_keycode,
};
use crate::keymap::{
    KEYBINDING_CONTEXTS, effective_editor_keymap_profile, load_command_bindings_or_default,
    load_context_command_bindings, load_context_command_bindings_or_default, read_keymap,
    read_user_keymap, save_keymap, save_user_keymap, user_keymap_path,
};
use crate::{
    AppState, KeybindingManagerState, Workspace, focused_workspace, load_bindings_or_default,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::{collections::BTreeMap, fs, io};

pub(super) fn keybinding_manager_group(command: &CommandSpec) -> &str {
    if !command.task_group.is_empty() {
        command.task_group
    } else if command.id.starts_with("scene.") || command.id.starts_with("structure.") {
        "Manuscript Structure"
    } else if command.id.starts_with("document.") || command.id.starts_with("edit.") {
        "Manuscript Editing"
    } else if command.category.is_empty() {
        "Other Commands"
    } else {
        command.category
    }
}

pub(super) fn keybinding_manager_commands(manager: &KeybindingManagerState) -> Vec<CommandSpec> {
    let needle = manager.filter.to_ascii_lowercase();
    let mut commands = command_registry()
        .into_iter()
        .filter(|command| {
            needle.is_empty()
                || command.label.to_ascii_lowercase().contains(&needle)
                || command.id.to_ascii_lowercase().contains(&needle)
        })
        .collect::<Vec<_>>();
    commands.sort_by(|left, right| {
        keybinding_manager_group(left)
            .cmp(keybinding_manager_group(right))
            .then_with(|| left.label.cmp(right.label))
            .then_with(|| left.id.cmp(right.id))
    });
    commands
}

pub(super) fn active_keybinding_context(state: &AppState) -> &'static str {
    if state.menu.is_some() {
        "menu"
    } else if state.mode.is_some()
        || state.find_panel.is_some()
        || state.series_form.is_some()
        || state.recent_project_picker.is_some()
        || state.keybinding_manager.is_some()
    {
        "dialog"
    } else if focused_workspace(state) == Workspace::Editor {
        "editor"
    } else {
        "navigation"
    }
}

impl AppState {
    pub(super) fn bind_manager_capture(
        &mut self,
        manager: &KeybindingManagerState,
        sequence: &str,
        command_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let context = KEYBINDING_CONTEXTS[manager.context_index];
        let invocation = if context == "global" {
            if manager.user_scope {
                format!("keybinding-user-set {sequence} {command_id}")
            } else {
                format!("keybinding-set {sequence} {command_id}")
            }
        } else if manager.user_scope {
            format!("keybinding-user-context-set {context} {sequence} {command_id}")
        } else {
            format!("keybinding-context-set {context} {sequence} {command_id}")
        };
        self.execute_legacy_palette_command(&invocation)
    }

    pub(super) fn manager_capture_conflict(
        &self,
        manager: &KeybindingManagerState,
        sequence_text: &str,
        command_id: &str,
    ) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let context = KEYBINDING_CONTEXTS[manager.context_index];
        let candidate = parse_key_sequence(sequence_text)?;
        let conflict = if context == "global" {
            let event = candidate.first().copied().ok_or("empty key sequence")?;
            if candidate.len() != 1 {
                return Err(
                    "global shortcuts accept one chord; use a context for sequences".into(),
                );
            }
            let project = read_keymap(self.app.project_root())?;
            let user = read_user_keymap()?;
            if manager.user_scope
                && project.commands.keys().any(|existing| {
                    parse_shortcut(existing).is_ok_and(|existing_event| {
                        same_keycode(existing_event.code, event.code)
                            && existing_event.modifiers == event.modifiers
                    })
                })
            {
                return Err("this chord is assigned in the project keymap, which takes precedence; edit the project scope".into());
            }
            let mut effective = BTreeMap::<String, String>::new();
            for config in [user, project] {
                for (existing, id) in config.commands {
                    if let Ok(existing_event) = parse_shortcut(&existing) {
                        effective.insert(format_key_event(existing_event), id);
                    }
                }
            }
            effective
                .into_iter()
                .find(|(existing, id)| {
                    parse_shortcut(existing).is_ok_and(|existing_event| {
                        same_keycode(existing_event.code, event.code)
                            && existing_event.modifiers == event.modifiers
                    }) && id != command_id
                })
                .map(|(_, id)| id)
        } else {
            let project = read_keymap(self.app.project_root())?;
            if manager.user_scope {
                for (source, id) in project.contexts.get(context).into_iter().flatten() {
                    let existing = parse_key_sequence(source)?;
                    if key_sequences_equal(&existing, &candidate)
                        || key_sequence_starts_with(&existing, &candidate)
                        || key_sequence_starts_with(&candidate, &existing)
                    {
                        return Err(format!(
                            "project context binding for {id} takes precedence; edit the project scope"
                        )
                        .into());
                    }
                }
            }
            let effective = load_context_command_bindings(self.app.project_root())?;
            for existing in effective
                .iter()
                .filter(|binding| binding.context == context)
            {
                if existing.command_id == command_id {
                    continue;
                }
                if key_sequences_equal(&existing.sequence, &candidate) {
                    return Ok(Some(existing.command_id.clone()));
                }
                if key_sequence_starts_with(&existing.sequence, &candidate)
                    || key_sequence_starts_with(&candidate, &existing.sequence)
                {
                    return Err(format!(
                        "sequence prefix conflicts with {} in the effective {context} keymap; remove that binding first",
                        existing.command_id
                    )
                    .into());
                }
            }
            None
        };
        Ok(conflict)
    }

    pub(super) fn remove_manager_binding(
        &mut self,
        manager: &KeybindingManagerState,
        command_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let context = KEYBINDING_CONTEXTS[manager.context_index];
        let mut config = if manager.user_scope {
            read_user_keymap()?
        } else {
            read_keymap(self.app.project_root())?
        };
        if context == "global" {
            config.commands.retain(|_, id| id != command_id);
        } else if let Some(bindings) = config.contexts.get_mut(context) {
            bindings.retain(|_, id| id != command_id);
        }
        if manager.user_scope {
            save_user_keymap(&config)?;
        } else {
            save_keymap(self.app.project_root(), &config)?;
        }
        self.function_bindings = load_bindings_or_default(self.app.project_root()).0;
        self.command_bindings = load_command_bindings_or_default(self.app.project_root()).0;
        self.context_command_bindings =
            load_context_command_bindings_or_default(self.app.project_root()).0;
        Ok(())
    }

    pub(super) fn handle_keybinding_manager_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut manager = self
            .keybinding_manager
            .take()
            .ok_or("keybinding manager is closed")?;
        if let Some((chord, command_id)) = manager.pending_capture.clone() {
            match key.code {
                KeyCode::Esc => {
                    manager.pending_capture = None;
                    self.message = "Shortcut replacement cancelled".into();
                }
                KeyCode::Enter => match self.bind_manager_capture(&manager, &chord, &command_id) {
                    Ok(()) => {
                        manager.pending_capture = None;
                        self.message = format!("Bound {chord} to {command_id}");
                    }
                    Err(error) => {
                        self.message = error.to_string();
                    }
                },
                _ => {
                    self.message =
                        "Press Enter to replace the conflicting binding, or Esc to cancel".into();
                }
            }
            self.keybinding_manager = Some(manager);
            return Ok(());
        }
        if let Some(command_id) = manager.capture_command_id.take() {
            if key.code == KeyCode::Esc {
                self.message = "Shortcut capture cancelled".into();
                manager.capture_sequence.clear();
            } else if key.code == KeyCode::Enter {
                let sequence = manager
                    .capture_sequence
                    .iter()
                    .map(|event| format_key_event(*event))
                    .collect::<Vec<_>>()
                    .join(", ");
                if sequence.is_empty() {
                    manager.capture_command_id = Some(command_id);
                    self.message = "Capture at least one modified chord before Enter".into();
                } else {
                    match self.manager_capture_conflict(&manager, &sequence, &command_id) {
                        Ok(Some(existing)) => {
                            manager.pending_capture = Some((sequence.clone(), command_id));
                            self.message = format!(
                                "{sequence} conflicts with {existing}; Enter replaces it, Esc cancels"
                            );
                        }
                        Ok(None) => {
                            match self.bind_manager_capture(&manager, &sequence, &command_id) {
                                Ok(()) => {
                                    self.message = format!("Bound {sequence} to {command_id}")
                                }
                                Err(error) => self.message = error.to_string(),
                            }
                        }
                        Err(error) => {
                            self.message = error.to_string();
                            manager.capture_command_id = Some(command_id);
                        }
                    }
                    manager.capture_sequence.clear();
                }
            } else {
                if KEYBINDING_CONTEXTS[manager.context_index] == "global"
                    && !manager.capture_sequence.is_empty()
                {
                    self.message = "Global shortcuts use one chord; press Enter to finish".into();
                    manager.capture_command_id = Some(command_id);
                    self.keybinding_manager = Some(manager);
                    return Ok(());
                }
                let chord = format_key_event(key);
                match if manager.capture_sequence.is_empty() {
                    parse_shortcut(&chord)
                } else {
                    parse_sequence_chord(&chord)
                } {
                    Err(error) => self.message = format!("Use a modified chord: {error}"),
                    Ok(event)
                        if manager.capture_sequence.is_empty()
                            && is_reserved_command_shortcut(event) =>
                    {
                        self.message = format!("{chord} is reserved by Writer's IDE")
                    }
                    Ok(_) if manager.capture_sequence.len() == 4 => {
                        self.message = "A sequence can contain at most four chords".into();
                    }
                    Ok(event) => {
                        manager.capture_sequence.push(event);
                        let sequence = manager
                            .capture_sequence
                            .iter()
                            .map(|event| format_key_event(*event))
                            .collect::<Vec<_>>()
                            .join(", ");
                        self.message =
                            format!("Captured {sequence}; press another chord or Enter to finish")
                    }
                }
                manager.capture_command_id = Some(command_id);
            }
            self.keybinding_manager = Some(manager);
            return Ok(());
        }
        if manager.confirm_reset_all {
            match key.code {
                KeyCode::Enter => {
                    let path = if manager.user_scope {
                        user_keymap_path()
                    } else {
                        self.app
                            .project_root()
                            .join(".writers-ide/keybindings.toml")
                    };
                    match fs::remove_file(path) {
                        Ok(()) => {}
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error.into()),
                    }
                    self.function_bindings = load_bindings_or_default(self.app.project_root()).0;
                    self.command_bindings =
                        load_command_bindings_or_default(self.app.project_root()).0;
                    self.context_command_bindings =
                        load_context_command_bindings_or_default(self.app.project_root()).0;
                    self.message = if manager.user_scope {
                        "User keymap reset; project overrides remain active".into()
                    } else {
                        "Project keymap reset; user bindings remain active".into()
                    };
                }
                KeyCode::Esc => self.message = "Reset cancelled".into(),
                _ => {
                    self.message = "Press Enter to reset this scope, or Esc to cancel".into();
                }
            }
            manager.confirm_reset_all = false;
            self.keybinding_manager = Some(manager);
            return Ok(());
        }
        if manager.filtering {
            match key.code {
                KeyCode::Esc | KeyCode::Enter => manager.filtering = false,
                KeyCode::Backspace => {
                    manager.filter.pop();
                }
                KeyCode::Char(character)
                    if !key.modifiers.intersects(
                        KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER,
                    ) =>
                {
                    manager.filter.push(character);
                }
                _ => {}
            }
            manager.selected = manager.selected.min(
                keybinding_manager_commands(&manager)
                    .len()
                    .saturating_sub(1),
            );
            self.keybinding_manager = Some(manager);
            return Ok(());
        }
        match key.code {
            KeyCode::Esc => {
                self.message = "Keybinding Manager closed".into();
                return Ok(());
            }
            KeyCode::Up => manager.selected = manager.selected.saturating_sub(1),
            KeyCode::Down => {
                let length = keybinding_manager_commands(&manager).len();
                manager.selected = manager
                    .selected
                    .saturating_add(1)
                    .min(length.saturating_sub(1));
            }
            KeyCode::Tab => {
                manager.context_index = (manager.context_index + 1) % KEYBINDING_CONTEXTS.len()
            }
            KeyCode::BackTab => {
                manager.context_index = (manager.context_index + KEYBINDING_CONTEXTS.len() - 1)
                    % KEYBINDING_CONTEXTS.len()
            }
            KeyCode::Char('u') if key.modifiers.is_empty() => {
                manager.user_scope = !manager.user_scope
            }
            KeyCode::Char('p') if key.modifiers.is_empty() => {
                let mut config = if manager.user_scope {
                    read_user_keymap()?
                } else {
                    read_keymap(self.app.project_root())?
                };
                let profile = config
                    .profile
                    .unwrap_or_else(|| effective_editor_keymap_profile(self.app.project_root()))
                    .next();
                config.profile = Some(profile);
                if manager.user_scope {
                    save_user_keymap(&config)?;
                } else {
                    save_keymap(self.app.project_root(), &config)?;
                }
                self.message = format!("Manuscript keymap profile set to {profile:?}");
            }
            KeyCode::Char('/') if key.modifiers.is_empty() => manager.filtering = true,
            KeyCode::Enter | KeyCode::Right => {
                if let Some(command) = keybinding_manager_commands(&manager).get(manager.selected) {
                    manager.capture_command_id = Some(command.id.to_owned());
                    self.message = format!(
                        "Assign shortcut to {} · press the shortcut, then Enter to save · Esc cancels",
                        command.label
                    );
                }
            }
            KeyCode::Char('b') if key.modifiers.is_empty() => {
                if let Some(command) = keybinding_manager_commands(&manager).get(manager.selected) {
                    manager.capture_command_id = Some(command.id.to_owned());
                    self.message = format!(
                        "Assign shortcut to {} · press the shortcut, then Enter to save · Esc cancels",
                        command.label
                    );
                }
            }
            KeyCode::Char('r') if key.modifiers.is_empty() => {
                if let Some(command) = keybinding_manager_commands(&manager).get(manager.selected) {
                    self.remove_manager_binding(&manager, command.id)?;
                    self.message =
                        format!("Removed custom binding for {} in this scope", command.label);
                }
            }
            KeyCode::Char('R') if key.modifiers.contains(KeyModifiers::SHIFT) => {
                manager.confirm_reset_all = true;
                self.message = "Press Enter to reset this keymap scope, or Esc to cancel".into();
            }
            _ => {}
        }
        self.keybinding_manager = Some(manager);
        Ok(())
    }
}
