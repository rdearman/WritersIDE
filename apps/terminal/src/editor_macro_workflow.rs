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
        let Some((_, steps)) = self.editor_automation.recording_command_macro_mut() else {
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
        if self.editor_automation.recording_command_macro().is_some() {
            return Err("stop command recording before replaying a command macro".into());
        }
        let steps = self
            .editor_automation
            .command_macros()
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
            self.editor_automation.command_macros()[name].len()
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
            if self.editor_automation.recording_command_macro().is_some() {
                return Err("stop the current command macro recording first".into());
            }
            self.editor_automation
                .set_recording_command_macro(Some((name.to_owned(), Vec::new())));
            self.persist_editor_tools()?;
            self.message =
                format!("Recording command macro {name}; run commands, then command-macro-stop");
            return Ok(true);
        }
        if cmd == "command-macro-stop" {
            let (name, steps) = self
                .editor_automation
                .take_recording_command_macro()
                .ok_or("no command macro is being recorded")?;
            if steps.is_empty() {
                self.persist_editor_tools()?;
                self.message = format!("Discarded empty command macro {name}");
            } else {
                self.editor_automation
                    .command_macros_mut()
                    .insert(name.clone(), steps.clone());
                self.persist_editor_tools()?;
                self.message = format!("Saved command macro {name} ({} steps)", steps.len());
            }
            return Ok(true);
        }
        if cmd == "command-macro-list" {
            self.message = if self.editor_automation.command_macros().is_empty() {
                "No saved command macros".into()
            } else {
                self.editor_automation
                    .command_macros()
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
    pub(super) fn apply_edit_macro(
        &mut self,
        operations: &[story_core::EditMacroOp],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("focused document buffer is unavailable")?
            .to_owned();
        let source = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused document buffer is unavailable")?
            .lines()
            .join("\n");
        let selection = self.macro_selection();
        self.push_undo();
        let (updated, selection) = story_core::run_edit_macro(&source, selection, operations)?;
        let mut lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .ok_or("focused document buffer is unavailable")?;
        buffer.replace_lines(lines);
        buffer.dirty = true;
        if let Some((row, column)) = editor_position_from_byte(&updated, selection.end) {
            self.cursor = (row, column);
        }
        Ok(())
    }
    pub(super) fn macro_selection(&self) -> std::ops::Range<usize> {
        let Some(buffer) = self.focused_registered_buffer() else {
            return 0..0;
        };
        let lines = buffer.lines();
        self.editor_selection
            .map(|anchor| {
                let a = editor_position_byte(lines, anchor.0, anchor.1);
                let b = editor_position_byte(lines, self.cursor.0, self.cursor.1);
                a.min(b)..a.max(b)
            })
            .unwrap_or_else(|| {
                let start = editor_position_byte(lines, self.cursor.0, 0);
                start
                    ..editor_position_byte(
                        lines,
                        self.cursor.0,
                        grapheme_count(&lines[self.cursor.0]),
                    )
            })
    }
    pub(super) fn preview_edit_macro(
        &self,
        operations: &[story_core::EditMacroOp],
    ) -> Result<String, Box<dyn std::error::Error>> {
        let source = self
            .focused_registered_buffer()
            .ok_or("focused document buffer is unavailable")?
            .lines()
            .join("\n");
        let (updated, _) = story_core::run_edit_macro(&source, self.macro_selection(), operations)?;
        Ok(updated)
    }
    pub(super) fn record_macro_op(&mut self, operation: story_core::EditMacroOp) {
        if let Some((_, operations)) = self.editor_automation.recording_macro_mut() {
            match operation {
                story_core::EditMacroOp::Insert(text) => {
                    if let Some(story_core::EditMacroOp::Insert(previous)) = operations.last_mut() {
                        previous.push_str(&text);
                    } else {
                        operations.push(story_core::EditMacroOp::Insert(text));
                    }
                }
                other => operations.push(other),
            }
        }
    }
}
