//! Plugin inventory and permission management interactions.
//!
//! Plugin installation and execution remain owned by the plugin host; this
//! module owns terminal-facing management and review flows.

use crate::{AppState, HelpPanel, plugin_command_ui_state::PluginPermissionReview};
use crossterm::event::{KeyCode, KeyEvent};
use std::collections::BTreeSet;

impl AppState {
    pub(super) fn open_plugin_manager(&mut self) {
        let Some(host) = self.plugin_host.as_ref() else {
            self.message = self
                .plugin_command_ui
                .host_error()
                .map(str::to_owned)
                .unwrap_or_else(|| "Plugin host is unavailable".into());
            return;
        };
        let mut lines = host
            .plugins()
            .map(|plugin| {
                let plugin_id = &plugin.manifest.plugin.id;
                let enabled = host
                    .settings(plugin_id)
                    .is_some_and(|settings| settings.enabled);
                let status = if host.is_uninstalled(plugin_id) {
                    "Removed from WIDE · files/data preserved"
                } else if enabled {
                    "Enabled"
                } else {
                    "Disabled"
                };
                format!(
                    "{} {} · {} · {} command(s) · {} permission request(s)",
                    plugin.manifest.plugin.name,
                    plugin.manifest.plugin.version,
                    status,
                    plugin.manifest.commands.len(),
                    plugin.manifest.permissions.len()
                )
            })
            .collect::<Vec<_>>();
        for error in host.discovery_errors() {
            lines.push(format!(
                "Discovery warning · {} · {}",
                error.path.display(),
                error.message
            ));
        }
        if lines.is_empty() {
            lines.push("No compatible plugins discovered".into());
            lines.push("Install a plugin directory under the documented plugin roots".into());
        }
        lines.extend([
            "Enter installs/reviews permissions or toggles enablement.".into(),
            "U removes from WIDE; plugin files, configuration and data stay.".into(),
            "V revokes grants/trust · C configure · S shortcuts · A AI model · R rescan".into(),
        ]);
        lines.push(format!(
            "WIDE local AI model · {}",
            host.local_ai_model().unwrap_or("use plugin request")
        ));
        self.help_panel = Some(HelpPanel {
            title: "Plugin Manager".into(),
            lines,
            scroll: 0,
        });
        self.plugin_command_ui.clear_permission_review();
        self.message =
            "Plugin Manager · ↑/↓ · Enter enable/review · U remove · V revoke · Esc close".into();
    }
    pub(super) fn handle_plugin_manager_key(
        &mut self,
        key: KeyEvent,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(review) = self.plugin_command_ui.permission_review_mut() {
            match key.code {
                KeyCode::Esc => {
                    self.plugin_command_ui.clear_permission_review();
                    self.open_plugin_manager();
                }
                KeyCode::Up => {
                    review.selected = review.selected.saturating_sub(1);
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.scroll = review.selected;
                    }
                }
                KeyCode::Down => {
                    review.selected = (review.selected + 1).min(review.permissions.len());
                    if let Some(panel) = self.help_panel.as_mut() {
                        panel.scroll = review.selected;
                    }
                }
                KeyCode::Char(' ') => {
                    if review.selected == review.permissions.len() {
                        review.trust_unsandboxed = !review.trust_unsandboxed;
                    } else if let Some(permission) =
                        review.permissions.get(review.selected).cloned()
                        && !review.approved.remove(&permission)
                    {
                        review.approved.insert(permission);
                    }
                    self.refresh_plugin_permission_panel();
                }
                KeyCode::Enter => {
                    let review = self
                        .plugin_command_ui
                        .take_permission_review()
                        .ok_or("permission review closed")?;
                    let Some(host) = self.plugin_host.as_mut() else {
                        self.message = self
                            .plugin_command_ui
                            .host_error()
                            .map(str::to_owned)
                            .unwrap_or_else(|| "Plugin host is unavailable".into());
                        self.help_panel = None;
                        return Ok(());
                    };
                    match host.review_permissions(
                        &review.plugin_id,
                        &review.approved,
                        review.trust_unsandboxed,
                    ) {
                        Ok(()) => {
                            self.message = format!(
                                "Enabled plugin {} with {} granted capability(ies)",
                                review.plugin_id,
                                review.approved.len()
                            )
                        }
                        Err(error) => {
                            self.message =
                                format!("Plugin permission review was not saved: {error}")
                        }
                    }
                    let review_result = self.message.clone();
                    self.open_plugin_manager();
                    self.message = review_result;
                }
                _ => {}
            }
            return Ok(());
        }
        let plugin_count = self
            .plugin_host
            .as_ref()
            .map_or(0, |host| host.plugins().count());
        match key.code {
            KeyCode::Esc => {
                self.help_panel = None;
                self.message = "Plugin Manager closed · authoring focus restored".into();
            }
            KeyCode::Char('r' | 'R') => {
                if let Some(host) = self.plugin_host.as_mut()
                    && let Err(error) = host.refresh()
                {
                    self.message = format!("Plugin rescan failed: {error}");
                }
                self.open_plugin_manager();
            }
            KeyCode::Char('a' | 'A') => self.open_local_ai_model_dialog(),
            KeyCode::Up | KeyCode::Down if plugin_count > 0 => {
                if let Some(panel) = self.help_panel.as_mut() {
                    panel.scroll = if key.code == KeyCode::Up {
                        panel.scroll.saturating_sub(1)
                    } else {
                        (panel.scroll + 1).min(plugin_count - 1)
                    };
                }
            }
            KeyCode::Char('c' | 'C') if plugin_count > 0 => {
                let selected = self.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                let plugin_id = self
                    .plugin_host
                    .as_ref()
                    .and_then(|host| host.plugins().nth(selected))
                    .map(|plugin| plugin.manifest.plugin.id.clone());
                if let Some(plugin_id) = plugin_id {
                    self.open_plugin_configuration(&plugin_id);
                }
            }
            KeyCode::Char('s' | 'S') if plugin_count > 0 => {
                let selected = self.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                let plugin_id = self
                    .plugin_host
                    .as_ref()
                    .and_then(|host| host.plugins().nth(selected))
                    .map(|plugin| plugin.manifest.plugin.id.clone());
                if let Some(plugin_id) = plugin_id {
                    self.open_plugin_shortcuts(&plugin_id);
                }
            }
            KeyCode::Char('v' | 'V') if plugin_count > 0 => {
                let selected = self.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                let plugin_id = self
                    .plugin_host
                    .as_ref()
                    .and_then(|host| host.plugins().nth(selected))
                    .map(|plugin| plugin.manifest.plugin.id.clone());
                if let Some(plugin_id) = plugin_id {
                    if let Some(host) = self.plugin_host.as_mut() {
                        match host.revoke_permissions(&plugin_id) {
                            Ok(()) => {
                                self.message = format!(
                                    "Revoked every capability and unsandboxed trust grant for {plugin_id}"
                                )
                            }
                            Err(error) => {
                                self.message =
                                    format!("Plugin grants could not be revoked: {error}")
                            }
                        }
                    }
                    let result = self.message.clone();
                    self.open_plugin_manager();
                    self.message = result;
                }
            }
            KeyCode::Char('u' | 'U') if plugin_count > 0 => {
                let selected = self.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                let plugin_id = self
                    .plugin_host
                    .as_ref()
                    .and_then(|host| host.plugins().nth(selected))
                    .map(|plugin| plugin.manifest.plugin.id.clone());
                if let Some(plugin_id) = plugin_id {
                    if let Some(host) = self.plugin_host.as_mut() {
                        match host.uninstall(&plugin_id) {
                            Ok(()) => {
                                self.message = format!(
                                    "Removed {plugin_id} from WIDE · plugin files, configuration and data preserved"
                                )
                            }
                            Err(error) => {
                                self.message =
                                    format!("Plugin could not be removed from WIDE: {error}")
                            }
                        }
                    }
                    let result = self.message.clone();
                    self.open_plugin_manager();
                    self.message = result;
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') if plugin_count > 0 => {
                let selected = self.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                let Some((plugin_id, permissions, enabled)) =
                    self.plugin_host.as_ref().and_then(|host| {
                        host.plugins().nth(selected).map(|plugin| {
                            let plugin_id = plugin.manifest.plugin.id.clone();
                            let permissions = plugin.manifest.permissions.clone();
                            let enabled = host
                                .settings(&plugin_id)
                                .is_some_and(|settings| settings.enabled);
                            (plugin_id, permissions, enabled)
                        })
                    })
                else {
                    self.message = "Selected plugin is no longer available; rescan the list".into();
                    return Ok(());
                };
                if enabled {
                    if let Some(host) = self.plugin_host.as_mut() {
                        match host.disable(&plugin_id) {
                            Ok(()) => {
                                self.message =
                                    format!("Disabled {plugin_id}; its commands are unavailable")
                            }
                            Err(error) => {
                                self.message = format!("Plugin could not be disabled: {error}")
                            }
                        }
                    }
                    self.open_plugin_manager();
                } else {
                    self.plugin_command_ui
                        .set_permission_review(PluginPermissionReview {
                            plugin_id: plugin_id.clone(),
                            permissions,
                            approved: BTreeSet::new(),
                            trust_unsandboxed: false,
                            selected: 0,
                        });
                    self.refresh_plugin_permission_panel();
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn refresh_plugin_permission_panel(&mut self) {
        let Some(review) = self.plugin_command_ui.permission_review() else {
            return;
        };
        let mut lines = review
            .permissions
            .iter()
            .map(|permission| {
                format!(
                    "[{}] {} ({}) · {}",
                    if review.approved.contains(permission) {
                        'x'
                    } else {
                        ' '
                    },
                    permission.capability,
                    permission.scope,
                    permission.reason
                )
            })
            .collect::<Vec<_>>();
        lines.push(format!(
            "[{}] Trust unsandboxed execution · plugin code may use normal OS permissions",
            if review.trust_unsandboxed { 'x' } else { ' ' }
        ));
        if let Some(panel) = self.help_panel.as_mut() {
            panel.title = format!("Review Plugin Permissions · {}", review.plugin_id);
            panel.lines = lines;
            panel.scroll = review.selected;
        }
        self.message =
            "Permission review · ↑/↓ select · Space toggle · Enter enables · Esc cancels".into();
    }
}
