//! Command macro persistence, recording and replay workflow.
//!
//! Recorded steps remain stable command-registry identities and replay through
//! the same registered dispatcher used for direct author actions.

use super::*;

impl AppState {
    pub(super) fn record_command_macro_step(
        &mut self,
        command: CommandSpec,
        invocation: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some((_, steps)) = self.recording_command_macro.as_mut() else {
            return Ok(());
        };
        if command.id.starts_with("command-macro.") {
            return Ok(());
        }
        if invocation.len() > 4096 {
            return Err("command macro invocation exceeds the 4096-byte limit".into());
        }
        if steps.len() >= 256 {
            return Err("command macro reached its 256-step limit".into());
        }
        steps.push(RecordedCommand {
            command_id: command.id.to_owned(),
            invocation: invocation.to_owned(),
        });
        self.persist_editor_tools()?;
        Ok(())
    }
    pub(super) fn replay_command_macro(
        &mut self,
        name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.recording_command_macro.is_some() {
            return Err("stop command recording before replaying a command macro".into());
        }
        let steps = self
            .command_macros
            .get(name)
            .ok_or("unknown saved command macro")?
            .clone();
        if steps.is_empty() {
            return Err("saved command macro contains no steps".into());
        }
        let mut resolved = Vec::with_capacity(steps.len());
        for (index, step) in steps.into_iter().enumerate() {
            let spec = command_by_id(&step.command_id).ok_or_else(|| {
                format!(
                    "command macro step {} uses unknown command ID {}",
                    index + 1,
                    step.command_id
                )
            })?;
            if spec.id.starts_with("command-macro.") {
                return Err(format!(
                    "command macro step {} recursively invokes command recording",
                    index + 1
                )
                .into());
            }
            let (invoked_spec, arguments) = command_palette_invocation(&step.invocation)
                .ok_or_else(|| {
                    format!("command macro step {} has an invalid invocation", index + 1)
                })?;
            if invoked_spec.id != spec.id {
                return Err(format!(
                    "command macro step {} no longer matches registry ID {}",
                    index + 1,
                    spec.id
                )
                .into());
            }
            if let Some(reason) = self.command_disabled_reason(spec) {
                return Err(
                    format!("command macro step {} is unavailable: {reason}", index + 1).into(),
                );
            }
            let dispatch_arguments = if spec.action == CommandAction::LegacyPalette {
                Some(step.invocation.clone())
            } else {
                arguments.map(str::to_owned)
            };
            resolved.push((spec.action, dispatch_arguments));
        }
        for (index, (action, arguments)) in resolved.into_iter().enumerate() {
            self.dispatch_registered_with_args(action, arguments.as_deref())
                .map_err(|error| {
                    format!(
                        "command macro {name} stopped at step {}: {error}",
                        index + 1
                    )
                })?;
        }
        self.message = format!(
            "Replayed command macro {name} ({} steps)",
            self.command_macros[name].len()
        );
        Ok(())
    }
    pub(super) fn handle_legacy_command_macro(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if let Some(name) = cmd.strip_prefix("command-macro-record ") {
            let name = name.trim();
            if name.is_empty() || name.chars().any(char::is_whitespace) {
                return Err("use command-macro-record NAME with a single-word name".into());
            }
            if self.recording_command_macro.is_some() {
                return Err("stop the current command macro recording first".into());
            }
            self.recording_command_macro = Some((name.to_owned(), Vec::new()));
            self.persist_editor_tools()?;
            self.message =
                format!("Recording command macro {name}; run commands, then command-macro-stop");
            return Ok(true);
        }
        if cmd == "command-macro-stop" {
            let (name, steps) = self
                .recording_command_macro
                .take()
                .ok_or("no command macro is being recorded")?;
            if steps.is_empty() {
                self.persist_editor_tools()?;
                self.message = format!("Discarded empty command macro {name}");
            } else {
                self.command_macros.insert(name.clone(), steps.clone());
                self.persist_editor_tools()?;
                self.message = format!("Saved command macro {name} ({} steps)", steps.len());
            }
            return Ok(true);
        }
        if cmd == "command-macro-list" {
            self.message = if self.command_macros.is_empty() {
                "No saved command macros".into()
            } else {
                self.command_macros
                    .iter()
                    .map(|(name, steps)| format!("{name} ({} steps)", steps.len()))
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            return Ok(true);
        }
        if let Some(name) = cmd.strip_prefix("command-macro-run ") {
            self.replay_command_macro(name.trim())?;
            return Ok(true);
        }
        Ok(false)
    }
}
