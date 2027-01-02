//! Plugin command discovery, contextual projection and invocation setup.
//!
//! Execution requests still pass through the permission-aware plugin host.

use crate::{
    AppState, CommandAction, CommandSpec, HelpPanel, PluginCommandChoice, PluginParameterDialog,
    Workspace, focused_workspace, parse_shortcut, same_keycode,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl AppState {
    pub(super) fn available_plugin_command_choices(&self, query: &str) -> Vec<PluginCommandChoice> {
        let Some(host) = self.plugin_host.as_ref() else {
            return Vec::new();
        };
        let context = match self
            .focused_registered_pane()
            .map_or(self.workspace, |pane| pane.workspace)
        {
            Workspace::Editor => "manuscript",
            Workspace::Outline | Workspace::Cards => "outline",
            Workspace::Characters | Workspace::CharacterReference => "characters",
            Workspace::Research | Workspace::Reading => "research",
            _ => "project",
        };
        let query = query.trim().to_lowercase();
        host.plugins()
            .filter(|plugin| {
                host.settings(&plugin.manifest.plugin.id)
                    .is_some_and(|settings| settings.enabled)
            })
            .flat_map(|plugin| {
                let settings = host.settings(&plugin.manifest.plugin.id).cloned();
                plugin
                    .manifest
                    .commands
                    .iter()
                    .filter(move |command| {
                        command.contexts.is_empty()
                            || command.contexts.iter().any(|allowed| allowed == context)
                    })
                    .map(move |command| PluginCommandChoice {
                        plugin_id: plugin.manifest.plugin.id.clone(),
                        command_id: command.id.clone(),
                        label: format!("{} · {}", plugin.manifest.plugin.name, command.label),
                        context: context.into(),
                        menu: command.menu.clone(),
                        parameters: command.parameters.clone(),
                        requires: command.requires.clone(),
                        terminal_access: command.terminal_access,
                        shortcuts: settings
                            .as_ref()
                            .and_then(|settings| {
                                settings.command_shortcuts.get(&command.id).cloned()
                            })
                            .map(|shortcut| vec![shortcut])
                            .unwrap_or_else(|| command.default_shortcuts.clone()),
                    })
            })
            .filter(|choice| {
                let searchable = format!(
                    "{} {} {}",
                    choice.plugin_id, choice.command_id, choice.label
                )
                .to_lowercase();
                query
                    .split_whitespace()
                    .all(|token| searchable.contains(token))
            })
            .collect::<Vec<_>>()
    }
    pub(super) fn plugin_commands_for_menu(&self, location: &str) -> Vec<CommandSpec> {
        self.available_plugin_command_choices("")
            .iter()
            .enumerate()
            .filter(|(_, choice)| location == "plugins" || choice.menu.as_deref() == Some(location))
            .map(|(index, _)| CommandSpec {
                id: "plugin.dynamic-command",
                label: "Plugin Command",
                description: "Run this enabled external plugin command",
                category: "Plugins",
                default_shortcuts: &[],
                mnemonic: None,
                palette_aliases: &[],
                palette_prefix: None,
                takes_arguments: false,
                action: CommandAction::PluginCommandAt(index),
                task_group: "Plugins",
                menu_priority: index.saturating_add(1).min(u8::MAX as usize) as u8,
                advanced: false,
            })
            .collect()
    }
    pub(super) fn open_plugin_command_picker(&mut self) {
        self.plugin_command_ui.clear_parameter_dialog();
        self.plugin_command_ui
            .set_command_choices(self.available_plugin_command_choices(""));
        self.help_panel = Some(HelpPanel {
            title: "Plugin Commands".into(),
            lines: if self.plugin_command_ui.command_choices().is_empty() {
                vec!["No enabled plugin commands are available in this context".into()]
            } else {
                self.plugin_command_ui
                    .command_choices()
                    .iter()
                    .map(|choice| choice.label.clone())
                    .collect()
            },
            scroll: 0,
        });
        self.message = "Plugin Commands · ↑/↓ select · Enter runs · Esc returns".into();
    }
    pub(super) fn run_plugin_command_choice(
        &mut self,
        choice: PluginCommandChoice,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.command_palette_state.close();
        self.plugin_command_ui
            .set_command_choices(vec![choice.clone()]);
        self.help_panel = Some(HelpPanel {
            title: "Plugin Commands".into(),
            lines: vec![choice.label],
            scroll: 0,
        });
        self.handle_plugin_command_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
    }
    pub(super) fn plugin_command_for_shortcut(&self, key: KeyEvent) -> Option<PluginCommandChoice> {
        let host = self.plugin_host.as_ref()?;
        let context = match focused_workspace(self) {
            Workspace::Editor => "manuscript",
            Workspace::Outline | Workspace::Cards => "outline",
            Workspace::Characters | Workspace::CharacterReference => "characters",
            Workspace::Research | Workspace::Reading => "research",
            _ => "project",
        };
        for plugin in host.plugins() {
            let Some(settings) = host.settings(&plugin.manifest.plugin.id) else {
                continue;
            };
            if !settings.enabled {
                continue;
            }
            for command in &plugin.manifest.commands {
                if !command.contexts.is_empty()
                    && !command.contexts.iter().any(|allowed| allowed == context)
                {
                    continue;
                }
                let shortcuts = settings
                    .command_shortcuts
                    .get(&command.id)
                    .map(|shortcut| vec![shortcut.clone()])
                    .unwrap_or_else(|| command.default_shortcuts.clone());
                if shortcuts.iter().any(|shortcut| {
                    parse_shortcut(shortcut).is_ok_and(|event| {
                        same_keycode(event.code, key.code) && event.modifiers == key.modifiers
                    })
                }) {
                    return Some(PluginCommandChoice {
                        plugin_id: plugin.manifest.plugin.id.clone(),
                        command_id: command.id.clone(),
                        label: format!("{} · {}", plugin.manifest.plugin.name, command.label),
                        context: context.into(),
                        menu: command.menu.clone(),
                        parameters: command.parameters.clone(),
                        requires: command.requires.clone(),
                        terminal_access: command.terminal_access,
                        shortcuts: shortcuts.clone(),
                    });
                }
            }
        }
        None
    }
    pub(super) fn handle_plugin_command_picker_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let count = self.plugin_command_ui.command_choices().len();
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.plugin_command_ui.clear_command_choices();
                self.message =
                    "Plugin command selection cancelled · authoring focus restored".into();
            }
            KeyCode::Up | KeyCode::Down if count > 0 => {
                if let Some(panel) = self.help_panel.as_mut() {
                    panel.scroll = if key.code == KeyCode::Up {
                        panel.scroll.saturating_sub(1)
                    } else {
                        (panel.scroll + 1).min(count - 1)
                    };
                }
            }
            KeyCode::Enter if count > 0 => {
                let selected = self.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                let choice = self
                    .plugin_command_ui
                    .command_choices()
                    .get(selected)
                    .cloned()
                    .ok_or("selected plugin command is no longer available")?;
                let access = self.plugin_host.as_ref().and_then(|host| {
                    let plugin = host
                        .plugins()
                        .find(|plugin| plugin.manifest.plugin.id == choice.plugin_id)?;
                    let settings = host.settings(&choice.plugin_id);
                    let supported = choice.requires.iter().all(|capability| {
                        matches!(
                            capability.as_str(),
                            "manuscript.insert"
                                | "manuscript.replace"
                                | "selection.read"
                                | "character.read"
                                | "character.create"
                                | "character.update"
                                | "metadata.read"
                                | "metadata.write"
                                | "association.create"
                                | "outline.create"
                                | "outline.move"
                                | "outline.duplicate"
                                | "outline.convert"
                                | "character.relationship.read"
                                | "character.relationship.write"
                                | "scene.read"
                                | "outline.read"
                                | "plotline.read"
                                | "ai.generate"
                        )
                    });
                    let approved = choice.requires.iter().all(|capability| {
                        let expected_scope = match capability.as_str() {
                            "manuscript.insert" => "active_buffer",
                            "manuscript.replace" => "active_selection",
                            "selection.read" => "selection",
                            "character.read" => "current_project",
                            "character.create" => "current_project",
                            "character.update" => "current_project",
                            "metadata.read" => "active_entity",
                            "metadata.write" => "active_entity",
                            "association.create" => "active_scene",
                            "outline.create" => "selected_outline_parent",
                            "outline.move" => "selected_outline_item",
                            "outline.duplicate" => "selected_outline_item",
                            "outline.convert" => "selected_outline_item",
                            "character.relationship.read" => "current_project",
                            "character.relationship.write" => "current_project",
                            "scene.read" => "active_scene",
                            "outline.read" => "current_project",
                            "plotline.read" => "current_project",
                            "ai.generate" => "local_provider",
                            _ => return false,
                        };
                        plugin.manifest.permissions.iter().any(|permission| {
                            permission.capability == *capability
                                && permission.scope == expected_scope
                                && settings
                                    .is_some_and(|settings| settings.grants.contains(permission))
                        })
                    });
                    Some((supported, approved))
                });
                let (supported, approved) = access.unwrap_or((false, false));
                if !supported {
                    self.message = format!(
                        "{} requests capabilities not yet supported by the WIDE host",
                        choice.label
                    );
                    return Ok(());
                }
                if !approved {
                    self.message = plugin_permission_review_message(&choice);
                    return Ok(());
                }
                if choice.parameters.is_empty() {
                    self.start_plugin_command(choice, serde_json::Map::new());
                } else {
                    let values = choice
                        .parameters
                        .iter()
                        .map(|parameter| {
                            parameter
                                .default
                                .clone()
                                .unwrap_or_else(|| match parameter.kind {
                                    story_plugin_host::ParameterKind::Text
                                    | story_plugin_host::ParameterKind::Integer
                                    | story_plugin_host::ParameterKind::Number => {
                                        serde_json::Value::Null
                                    }
                                    story_plugin_host::ParameterKind::Boolean => {
                                        serde_json::Value::Bool(false)
                                    }
                                    story_plugin_host::ParameterKind::Choice => parameter
                                        .choices
                                        .first()
                                        .cloned()
                                        .map(serde_json::Value::String)
                                        .unwrap_or(serde_json::Value::Null),
                                })
                        })
                        .collect();
                    self.plugin_command_ui
                        .set_parameter_dialog(PluginParameterDialog {
                            choice,
                            values,
                            selected: 0,
                            edit_buffer: None,
                            configure: false,
                            local_ai_model: false,
                        });
                    self.refresh_plugin_parameter_panel();
                }
            }
            _ => {}
        }
        Ok(())
    }
}

pub(super) fn plugin_permission_review_message(choice: &PluginCommandChoice) -> String {
    let requested = choice
        .requires
        .iter()
        .map(|capability| match capability.as_str() {
            "manuscript.insert" => "active manuscript insertion",
            "manuscript.replace" => "selected manuscript replacement",
            "selection.read" => "selected-text read",
            "character.read" => "current-project character read",
            "character.create" => "create one Character through WIDE's validated project service",
            "character.update" => "update selected Character dossier fields through WIDE's conflict-checked service",
            "metadata.read" => "read the selected item's typed custom fields and values",
            "metadata.write" => "propose a typed selected-item custom metadata update through WIDE",
            "association.create" => "associate one existing Character with the active Scene through WIDE's project service",
            "outline.create" => "create one Section or Chapter beneath the captured Outline selection through WIDE's project service",
            "outline.move" => "move the captured Outline selection one position earlier or later through WIDE's undoable structural service",
            "outline.duplicate" => "copy the selected Section or Chapter and its complete subtree through WIDE with Undo/Redo",
            "outline.convert" => "convert the selected Section or Chapter subtree to the other structural type through WIDE with Undo/Redo",
            "character.relationship.read" => "current-project directional relationship read",
            "scene.read" => "active-scene metadata read",
            "outline.read" => "current-project outline and planning metadata read",
            "plotline.read" => "current-project plotline names, stable IDs and scene counts",
            "ai.generate" => "send an author-approved prompt to WIDE's local Ollama provider",
            _ => capability.as_str(),
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "Review requested plugin permissions ({requested}) for {} in Tools → Plugin Manager",
        choice.label
    )
}
