//! Plugin configuration, shortcut and parameter dialogues.
//!
//! Preference editing remains within the plugin host's validated settings API.

use crate::plugin_runtime::PendingPluginInvocation;
use crate::{
    AppState, HelpPanel, PluginCommandChoice, PluginParameterDialog, PluginShortcutDialog,
    command_for_effective_shortcut, format_key_event, is_reserved_command_shortcut, parse_shortcut,
    same_keycode,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::BTreeSet;
use story_plugin_host::PluginHost;

impl AppState {
    pub(super) fn open_plugin_configuration(&mut self, plugin_id: &str) {
        let Some(host) = self.plugin_host.as_ref() else {
            self.message = self
                .plugin_command_ui
                .host_error()
                .map(str::to_owned)
                .unwrap_or_else(|| "Plugin host is unavailable".into());
            return;
        };
        let Some(plugin) = host
            .plugins()
            .find(|plugin| plugin.manifest.plugin.id == plugin_id)
        else {
            self.message = "Selected plugin is no longer available; rescan the list".into();
            return;
        };
        let Some(properties) = plugin
            .manifest
            .configuration_schema
            .get("properties")
            .and_then(serde_json::Value::as_object)
        else {
            self.message = format!(
                "{} does not declare configurable fields",
                plugin.manifest.plugin.name
            );
            return;
        };
        if properties.is_empty() {
            self.message = format!(
                "{} does not declare configurable fields",
                plugin.manifest.plugin.name
            );
            return;
        }
        let required = plugin
            .manifest
            .configuration_schema
            .get("required")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .collect::<BTreeSet<_>>();
        let mut parameters = Vec::new();
        let mut values = Vec::new();
        let saved = host
            .settings(plugin_id)
            .map(|settings| settings.configuration.clone())
            .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new()));
        for (id, definition) in properties {
            let Some(definition) = definition.as_object() else {
                self.message = format!("Configuration schema for {id} is not an object");
                return;
            };
            let enum_choices = definition
                .get("enum")
                .and_then(serde_json::Value::as_array)
                .cloned()
                .unwrap_or_default();
            let (kind, choices) = if !enum_choices.is_empty() {
                let Some(choices) = enum_choices
                    .iter()
                    .map(|choice| choice.as_str().map(str::to_owned))
                    .collect::<Option<Vec<_>>>()
                else {
                    self.message = format!("Configuration choices for {id} must be text values");
                    return;
                };
                (story_plugin_host::ParameterKind::Choice, choices)
            } else {
                let kind = match definition
                    .get("type")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("string")
                {
                    "string" => story_plugin_host::ParameterKind::Text,
                    "integer" => story_plugin_host::ParameterKind::Integer,
                    "number" => story_plugin_host::ParameterKind::Number,
                    "boolean" => story_plugin_host::ParameterKind::Boolean,
                    other => {
                        self.message = format!(
                            "Configuration type ‘{other}’ is not supported by the terminal editor"
                        );
                        return;
                    }
                };
                (kind, Vec::new())
            };
            let default = saved
                .get(id)
                .cloned()
                .or_else(|| definition.get("default").cloned())
                .unwrap_or_else(|| match kind {
                    story_plugin_host::ParameterKind::Text
                    | story_plugin_host::ParameterKind::Integer
                    | story_plugin_host::ParameterKind::Number => serde_json::Value::Null,
                    story_plugin_host::ParameterKind::Boolean => serde_json::Value::Bool(false),
                    story_plugin_host::ParameterKind::Choice => choices
                        .first()
                        .cloned()
                        .map(serde_json::Value::String)
                        .unwrap_or(serde_json::Value::Null),
                });
            parameters.push(story_plugin_host::PluginParameter {
                id: id.clone(),
                label: definition
                    .get("title")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or(id)
                    .to_owned(),
                kind,
                required: required.contains(id.as_str()),
                default: None,
                choices,
            });
            values.push(default);
        }
        let name = plugin.manifest.plugin.name.clone();
        self.plugin_command_ui
            .set_parameter_dialog(PluginParameterDialog {
                choice: PluginCommandChoice {
                    plugin_id: plugin_id.to_owned(),
                    command_id: String::new(),
                    label: name,
                    context: String::new(),
                    menu: None,
                    parameters,
                    requires: Vec::new(),
                    terminal_access: false,
                    shortcuts: Vec::new(),
                },
                values,
                selected: 0,
                edit_buffer: None,
                configure: true,
                local_ai_model: false,
            });
        self.refresh_plugin_parameter_panel();
    }
    pub(super) fn open_plugin_shortcuts(&mut self, plugin_id: &str) {
        let Some(host) = self.plugin_host.as_ref() else {
            self.message = self
                .plugin_command_ui
                .host_error()
                .map(str::to_owned)
                .unwrap_or_else(|| "Plugin host is unavailable".into());
            return;
        };
        let Some(plugin) = host
            .plugins()
            .find(|plugin| plugin.manifest.plugin.id == plugin_id)
        else {
            self.message = "Selected plugin is no longer available; rescan the list".into();
            return;
        };
        let settings = host.settings(plugin_id).cloned().unwrap_or_default();
        let choices = plugin
            .manifest
            .commands
            .iter()
            .map(|command| PluginCommandChoice {
                plugin_id: plugin_id.to_owned(),
                command_id: command.id.clone(),
                label: command.label.clone(),
                context: command
                    .contexts
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "project".into()),
                menu: command.menu.clone(),
                parameters: command.parameters.clone(),
                requires: command.requires.clone(),
                terminal_access: command.terminal_access,
                shortcuts: settings
                    .command_shortcuts
                    .get(&command.id)
                    .map(|shortcut| vec![shortcut.clone()])
                    .unwrap_or_else(|| command.default_shortcuts.clone()),
            })
            .collect();
        self.plugin_command_ui
            .set_shortcut_dialog(PluginShortcutDialog {
                plugin_id: plugin_id.to_owned(),
                choices,
                selected: 0,
                capturing: false,
            });
        self.refresh_plugin_shortcut_panel();
    }
    pub(super) fn refresh_plugin_shortcut_panel(&mut self) {
        let Some(dialog) = self.plugin_command_ui.shortcut_dialog() else {
            return;
        };
        let shortcuts = self
            .plugin_host
            .as_ref()
            .and_then(|host| host.settings(&dialog.plugin_id));
        let lines = dialog
            .choices
            .iter()
            .map(|choice| {
                let shortcut = shortcuts
                    .and_then(|settings| settings.command_shortcuts.get(&choice.command_id))
                    .cloned()
                    .or_else(|| {
                        self.plugin_host
                            .as_ref()
                            .and_then(|host| {
                                host.plugins()
                                    .find(|plugin| plugin.manifest.plugin.id == dialog.plugin_id)
                            })
                            .and_then(|plugin| {
                                plugin
                                    .manifest
                                    .commands
                                    .iter()
                                    .find(|command| command.id == choice.command_id)
                            })
                            .and_then(|command| command.default_shortcuts.first().cloned())
                    })
                    .unwrap_or_else(|| "(unbound)".into());
                format!("{} · {}", choice.label, shortcut)
            })
            .collect();
        if let Some(panel) = self.help_panel.as_mut() {
            panel.title = "Plugin Shortcuts".into();
            panel.lines = lines;
            panel.scroll = dialog.selected;
        }
        self.message = if dialog.capturing {
            "Press a shortcut with Ctrl, Alt or Shift · Esc cancels · Backspace clears".into()
        } else {
            "Plugin Shortcuts · ↑/↓ select · Enter records shortcut · Backspace clears · Esc returns".into()
        };
    }
    pub(super) fn plugin_shortcut_conflict(
        &self,
        plugin_id: &str,
        command_id: &str,
        event: KeyEvent,
    ) -> Option<String> {
        if is_reserved_command_shortcut(event) {
            return Some("that key is reserved by the application".into());
        }
        if self.command_bindings.iter().any(|(bound, _)| {
            same_keycode(bound.code, event.code) && bound.modifiers == event.modifiers
        }) {
            return Some("that key is already assigned in the keybinding manager".into());
        }
        if self.context_command_bindings.iter().any(|binding| {
            binding.sequence.first().is_some_and(|bound| {
                same_keycode(bound.code, event.code) && bound.modifiers == event.modifiers
            })
        }) {
            return Some("that key is already assigned in a contextual keybinding".into());
        }
        if let Some(command) = command_for_effective_shortcut(self, event) {
            return Some(format!("that key is already used by {}", command.label));
        }
        let host = self.plugin_host.as_ref()?;
        for plugin in host.plugins() {
            if !host
                .settings(&plugin.manifest.plugin.id)
                .is_some_and(|settings| settings.enabled)
            {
                continue;
            }
            for command in &plugin.manifest.commands {
                if plugin.manifest.plugin.id == plugin_id && command.id == command_id {
                    continue;
                }
                let shortcut = host
                    .settings(&plugin.manifest.plugin.id)
                    .and_then(|settings| settings.command_shortcuts.get(&command.id).cloned())
                    .or_else(|| command.default_shortcuts.first().cloned());
                if shortcut.is_some_and(|shortcut| {
                    parse_shortcut(&shortcut).is_ok_and(|other| {
                        same_keycode(other.code, event.code) && other.modifiers == event.modifiers
                    })
                }) {
                    return Some(format!(
                        "that key is already used by {} · {}",
                        plugin.manifest.plugin.name, command.label
                    ));
                }
            }
        }
        None
    }
    pub(super) fn handle_plugin_shortcut_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut dialog) = self.plugin_command_ui.take_shortcut_dialog() else {
            return Ok(());
        };
        if dialog.capturing {
            let mut feedback = None;
            if key.code == KeyCode::Esc {
                dialog.capturing = false;
            } else if key.code == KeyCode::Backspace {
                if let Some(choice) = dialog.choices.get(dialog.selected) {
                    self.plugin_host
                        .as_mut()
                        .ok_or("Plugin host became unavailable")?
                        .set_command_shortcut(&dialog.plugin_id, &choice.command_id, None)?;
                }
                dialog.capturing = false;
            } else if key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT)
            {
                let choice = dialog
                    .choices
                    .get(dialog.selected)
                    .ok_or("plugin shortcut selection is invalid")?;
                if let Some(reason) =
                    self.plugin_shortcut_conflict(&dialog.plugin_id, &choice.command_id, key)
                {
                    feedback = Some(format!("Shortcut not saved: {reason}"));
                } else {
                    let shortcut = format_key_event(key);
                    self.plugin_host
                        .as_mut()
                        .ok_or("Plugin host became unavailable")?
                        .set_command_shortcut(
                            &dialog.plugin_id,
                            &choice.command_id,
                            Some(shortcut),
                        )?;
                    dialog.capturing = false;
                }
            }
            self.plugin_command_ui.set_shortcut_dialog(dialog);
            self.refresh_plugin_shortcut_panel();
            if let Some(message) = feedback {
                self.message = message;
            }
            return Ok(());
        }
        match key.code {
            KeyCode::Esc => {
                self.plugin_command_ui.clear_shortcut_dialog();
                self.open_plugin_manager();
            }
            KeyCode::Up => dialog.selected = dialog.selected.saturating_sub(1),
            KeyCode::Down if !dialog.choices.is_empty() => {
                dialog.selected = (dialog.selected + 1).min(dialog.choices.len() - 1)
            }
            KeyCode::Enter if !dialog.choices.is_empty() => dialog.capturing = true,
            KeyCode::Backspace if !dialog.choices.is_empty() => {
                let choice = &dialog.choices[dialog.selected];
                self.plugin_host
                    .as_mut()
                    .ok_or("Plugin host became unavailable")?
                    .set_command_shortcut(&dialog.plugin_id, &choice.command_id, None)?;
            }
            _ => {}
        }
        self.plugin_command_ui.set_shortcut_dialog(dialog);
        self.refresh_plugin_shortcut_panel();
        Ok(())
    }
    pub(super) fn start_plugin_command(
        &mut self,
        choice: PluginCommandChoice,
        parameters: serde_json::Map<String, serde_json::Value>,
    ) {
        self.plugin_invocation_state
            .set_pending(PendingPluginInvocation {
                plugin_id: choice.plugin_id,
                command_id: choice.command_id,
                context_name: choice.context,
                command_label: choice.label,
                parameters: serde_json::Value::Object(parameters),
                requires: choice.requires,
                terminal_access: choice.terminal_access,
            });
        self.help_panel = None;
        self.plugin_command_ui.clear_command_choices();
        self.plugin_command_ui.clear_parameter_dialog();
    }
    pub(super) fn refresh_plugin_parameter_panel(&mut self) {
        let Some(dialog) = self.plugin_command_ui.parameter_dialog() else {
            return;
        };
        let mut lines = dialog
            .choice
            .parameters
            .iter()
            .enumerate()
            .map(|(index, parameter)| {
                let value = &dialog.values[index];
                let display = match value {
                    serde_json::Value::Null => "(not set)".to_owned(),
                    serde_json::Value::String(value) if value.is_empty() => "(empty)".into(),
                    serde_json::Value::String(value) => value.clone(),
                    other => other.to_string(),
                };
                let display = if index == dialog.selected {
                    dialog.edit_buffer.as_ref().unwrap_or(&display)
                } else {
                    &display
                };
                format!(
                    "{}: {}{}",
                    parameter.label,
                    display,
                    if parameter.required {
                        " · required"
                    } else {
                        ""
                    }
                )
            })
            .collect::<Vec<_>>();
        lines.push(if dialog.local_ai_model {
            "Save local model preference · leave empty to clear".into()
        } else {
            "Run command".into()
        });
        if let Some(panel) = self.help_panel.as_mut() {
            panel.title = if dialog.local_ai_model {
                "Local AI Model".into()
            } else if dialog.configure {
                format!("Plugin Configuration · {}", dialog.choice.label)
            } else {
                format!("Plugin Parameters · {}", dialog.choice.label)
            };
            panel.lines = lines;
            panel.scroll = dialog.selected;
        }
        self.message = if dialog.edit_buffer.is_some() {
            "Type a value · Enter accepts · Esc cancels this field".into()
        } else if dialog.local_ai_model {
            "Local AI model · Enter edits · Down selects Save · empty clears · Esc cancels".into()
        } else {
            if dialog.configure {
                "Plugin configuration · ↑/↓ select · Enter edit/save · Esc cancel".into()
            } else {
                "Plugin parameters · ↑/↓ select · Enter edit/run · Esc back".into()
            }
        };
    }
    pub(super) fn handle_plugin_parameter_dialog_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(mut dialog) = self.plugin_command_ui.take_parameter_dialog() else {
            return Ok(());
        };
        if let Some(buffer) = dialog.edit_buffer.as_mut() {
            match key.code {
                KeyCode::Esc => dialog.edit_buffer = None,
                KeyCode::Enter => {
                    let index = dialog.selected;
                    let parameter = dialog
                        .choice
                        .parameters
                        .get(index)
                        .ok_or("plugin parameter selection is invalid")?;
                    let input = buffer.trim().to_owned();
                    let parsed = match parameter.kind {
                        story_plugin_host::ParameterKind::Text => {
                            Ok(serde_json::Value::String(buffer.clone()))
                        }
                        story_plugin_host::ParameterKind::Integer => input
                            .parse::<i64>()
                            .map(serde_json::Value::from)
                            .map_err(|_| "Enter a whole number"),
                        story_plugin_host::ParameterKind::Number => input
                            .parse::<f64>()
                            .ok()
                            .filter(|number| number.is_finite())
                            .map(serde_json::Value::from)
                            .ok_or("Enter a valid number"),
                        story_plugin_host::ParameterKind::Boolean => match input.as_str() {
                            "true" | "yes" | "1" => Ok(serde_json::Value::Bool(true)),
                            "false" | "no" | "0" => Ok(serde_json::Value::Bool(false)),
                            _ => Err("Enter true or false"),
                        },
                        story_plugin_host::ParameterKind::Choice => {
                            if parameter.choices.iter().any(|choice| choice == &input) {
                                Ok(serde_json::Value::String(input))
                            } else {
                                Err("Choose one of the declared options")
                            }
                        }
                    };
                    match parsed {
                        Ok(value) => {
                            dialog.values[index] = value;
                            dialog.edit_buffer = None;
                        }
                        Err(error) => self.message = error.into(),
                    }
                }
                KeyCode::Backspace => {
                    buffer.pop();
                }
                KeyCode::Char(character)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                {
                    buffer.push(character);
                }
                _ => {}
            }
            self.plugin_command_ui.set_parameter_dialog(dialog);
            self.refresh_plugin_parameter_panel();
            return Ok(());
        }
        let parameter_count = dialog.choice.parameters.len();
        match key.code {
            KeyCode::Esc => {
                self.plugin_command_ui.clear_command_choices();
                self.help_panel = None;
                self.message = "Plugin command cancelled · authoring focus restored".into();
                return Ok(());
            }
            KeyCode::Up => dialog.selected = dialog.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Tab => {
                dialog.selected = (dialog.selected + 1).min(parameter_count)
            }
            KeyCode::BackTab => dialog.selected = dialog.selected.saturating_sub(1),
            KeyCode::Left | KeyCode::Right if dialog.selected < parameter_count => {
                let parameter = &dialog.choice.parameters[dialog.selected];
                if parameter.kind == story_plugin_host::ParameterKind::Choice {
                    let current = dialog.values[dialog.selected]
                        .as_str()
                        .and_then(|value| {
                            parameter.choices.iter().position(|choice| choice == value)
                        })
                        .unwrap_or(0);
                    let next = if key.code == KeyCode::Right {
                        (current + 1) % parameter.choices.len()
                    } else {
                        current
                            .checked_sub(1)
                            .unwrap_or(parameter.choices.len() - 1)
                    };
                    dialog.values[dialog.selected] =
                        serde_json::Value::String(parameter.choices[next].clone());
                }
            }
            KeyCode::Char(' ') if dialog.selected < parameter_count => {
                let parameter = &dialog.choice.parameters[dialog.selected];
                if parameter.kind == story_plugin_host::ParameterKind::Boolean {
                    dialog.values[dialog.selected] = serde_json::Value::Bool(
                        !dialog.values[dialog.selected].as_bool().unwrap_or(false),
                    );
                }
            }
            KeyCode::Enter if dialog.selected < parameter_count => {
                let parameter = &dialog.choice.parameters[dialog.selected];
                match parameter.kind {
                    story_plugin_host::ParameterKind::Boolean => {
                        dialog.values[dialog.selected] = serde_json::Value::Bool(
                            !dialog.values[dialog.selected].as_bool().unwrap_or(false),
                        );
                    }
                    story_plugin_host::ParameterKind::Choice => {
                        let current = dialog.values[dialog.selected]
                            .as_str()
                            .and_then(|value| {
                                parameter.choices.iter().position(|choice| choice == value)
                            })
                            .unwrap_or(0);
                        dialog.values[dialog.selected] = serde_json::Value::String(
                            parameter.choices[(current + 1) % parameter.choices.len()].clone(),
                        );
                    }
                    _ => {
                        let value = &dialog.values[dialog.selected];
                        dialog.edit_buffer = Some(match value {
                            serde_json::Value::String(text) => text.clone(),
                            serde_json::Value::Null => String::new(),
                            other => other.to_string(),
                        });
                    }
                }
            }
            KeyCode::Enter => {
                let mut parameters = serde_json::Map::new();
                for (parameter, value) in dialog.choice.parameters.iter().zip(dialog.values.iter())
                {
                    if parameter.required
                        && (value.is_null() || value.as_str().is_some_and(str::is_empty))
                    {
                        self.message = format!("Enter a value for {}", parameter.label);
                        self.plugin_command_ui.set_parameter_dialog(dialog);
                        self.refresh_plugin_parameter_panel();
                        return Ok(());
                    }
                    if !value.is_null() {
                        parameters.insert(parameter.id.clone(), value.clone());
                    }
                }
                if dialog.local_ai_model {
                    let model = parameters
                        .get("model")
                        .and_then(serde_json::Value::as_str)
                        .filter(|model| !model.trim().is_empty())
                        .map(str::to_owned);
                    let result = self
                        .plugin_host
                        .as_mut()
                        .ok_or("Plugin host became unavailable")?
                        .set_local_ai_model(model);
                    self.help_panel = None;
                    self.plugin_command_ui.clear_parameter_dialog();
                    self.message = match result {
                        Ok(()) => "Saved WIDE local AI model preference".into(),
                        Err(error) => format!("Local AI model preference was not saved: {error}"),
                    };
                } else if dialog.configure {
                    let configuration = serde_json::Value::Object(parameters);
                    let result = self
                        .plugin_host
                        .as_mut()
                        .ok_or("Plugin host became unavailable")?
                        .set_configuration(&dialog.choice.plugin_id, configuration);
                    self.help_panel = None;
                    self.plugin_command_ui.clear_parameter_dialog();
                    self.message = match result {
                        Ok(()) => format!("Saved configuration for {}", dialog.choice.label),
                        Err(error) => format!("Plugin configuration was not saved: {error}"),
                    };
                } else {
                    self.start_plugin_command(dialog.choice, parameters);
                }
                return Ok(());
            }
            _ => {}
        }
        self.plugin_command_ui.set_parameter_dialog(dialog);
        self.refresh_plugin_parameter_panel();
        Ok(())
    }
    pub(super) fn open_local_ai_model_dialog(&mut self) {
        let current = self
            .plugin_host
            .as_ref()
            .and_then(PluginHost::local_ai_model)
            .map(str::to_owned);
        self.plugin_command_ui
            .set_parameter_dialog(PluginParameterDialog {
                choice: PluginCommandChoice {
                    plugin_id: String::new(),
                    command_id: String::new(),
                    label: "WIDE local AI model".into(),
                    context: String::new(),
                    menu: None,
                    parameters: vec![story_plugin_host::PluginParameter {
                        id: "model".into(),
                        label: "Local Ollama model".into(),
                        kind: story_plugin_host::ParameterKind::Text,
                        required: false,
                        default: None,
                        choices: Vec::new(),
                    }],
                    requires: Vec::new(),
                    terminal_access: false,
                    shortcuts: Vec::new(),
                },
                values: vec![current.map_or(serde_json::Value::Null, serde_json::Value::String)],
                selected: 0,
                edit_buffer: None,
                configure: true,
                local_ai_model: true,
            });
        self.help_panel = Some(HelpPanel {
            title: "Local AI Model".into(),
            lines: Vec::new(),
            scroll: 0,
        });
        self.refresh_plugin_parameter_panel();
    }
}
