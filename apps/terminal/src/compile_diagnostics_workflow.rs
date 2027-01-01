//! Navigation from compile results and diagnostics to canonical source ranges.

use super::*;

impl AppState {
    pub(super) fn open_compile_results_reference(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.open_temporary_activity_buffer(
            "compile-results",
            "compile-results:project:all".into(),
            None,
            "Compile Results".into(),
            compile_results_reference_text(&self.app, "")?,
        );
        self.focus_other_pane();
        Ok(())
    }
    pub(super) fn navigate_compile_result_source_at_scroll(
        &mut self,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let Some(pane) = self.focused_registered_pane() else {
            return Ok(false);
        };
        if !pane.source_key.starts_with("compile-results:project:") {
            return Ok(false);
        }
        let Some(line) = pane.content.lines().nth(pane.scroll) else {
            self.message = "Compile Results has no selected line".into();
            return Ok(true);
        };
        if line.contains("STALE ") {
            self.message = "Compile finding is stale; rerun Compile before navigating".into();
            return Ok(true);
        }
        let Some(id) = line
            .split(" · source ")
            .nth(1)
            .and_then(|value| value.split(" · ").next())
            .and_then(|value| value.split(':').next())
            .and_then(|value| value.parse::<uuid::Uuid>().ok())
        else {
            self.message = "Selected Compile result has no source entity".into();
            return Ok(true);
        };
        let source_range = parse_compile_range(line);
        let scene = SceneId(id);
        if self.app.get_scene(scene).is_ok() {
            // A compile result is an application-owned view. Reuse the
            // manuscript pane before opening its source so the target buffer
            // and selection are installed in the pane that will receive
            // editing focus.
            self.focus_editor_pane();
            self.open_scene(scene)?;
            if self.focused_scene_id() == Some(scene) {
                self.message = format!("Opened Compile source scene {scene}");
                if let Some(range) = source_range {
                    self.select_compile_source_range(range);
                }
            }
            return Ok(true);
        }
        let content = story_core::ContentUnitId(id);
        if self.app.get_content_unit(content).is_ok() {
            self.focus_editor_pane();
            self.open_content_unit(content)?;
            self.message = format!("Opened Compile source chapter content {content}");
            if let Some(range) = source_range {
                self.select_compile_source_range(range);
            }
            return Ok(true);
        }
        self.message = "Compile source entity no longer exists".into();
        Ok(true)
    }
    pub(super) fn select_compile_source_range(&mut self, range: story_document::SourceRange) {
        let Some(buffer) = self.focused_registered_buffer() else {
            self.message
                .push_str(" · focused source buffer is unavailable");
            return;
        };
        let text = buffer.lines().join("\n");
        if range.start > range.end || range.end > text.len() {
            self.message.push_str(" · source range is no longer valid");
            return;
        }
        let Some(start) = editor_position_from_byte(&text, range.start) else {
            self.message
                .push_str(" · source range start is no longer valid");
            return;
        };
        let Some(end) = editor_position_from_byte(&text, range.end) else {
            self.message
                .push_str(" · source range end is no longer valid");
            return;
        };
        self.editor_selection = Some(start);
        self.cursor = end;
    }
    pub(super) fn navigate_to_compile_diagnostic(
        &mut self,
        diagnostic: story_document::CompileDiagnostic,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(source) = diagnostic.source_entity_id else {
            self.message = format!("{} has no canonical source entity", diagnostic.code);
            return Ok(());
        };
        let uuid = source.parse::<uuid::Uuid>()?;
        let source_range = diagnostic.source_range;
        let scene = SceneId(uuid);
        if self.app.get_scene(scene).is_ok() {
            let dirty = self
                .editor
                .get_buffer(&format!("scene:{scene}"))
                .is_some_and(|buffer| buffer.dirty);
            self.focus_editor_pane();
            self.open_scene(scene)?;
            if dirty {
                self.message =
                    "Opened Compile source scene; its unsaved edits may invalidate this diagnostic location"
                        .into();
                return Ok(());
            }
            if let Some(range) = source_range {
                self.select_compile_source_range(range);
            }
            self.message = format!("Opened Compile source scene {scene}");
            return Ok(());
        }
        let content = story_core::ContentUnitId(uuid);
        if self.app.get_content_unit(content).is_ok() {
            let dirty = self
                .editor
                .get_buffer(&format!("content-unit:{content}"))
                .is_some_and(|buffer| buffer.dirty);
            self.focus_editor_pane();
            self.open_content_unit(content)?;
            if dirty {
                self.message =
                    "Opened Compile source chapter content; its unsaved edits may invalidate this diagnostic location"
                        .into();
                return Ok(());
            }
            if let Some(range) = source_range {
                self.select_compile_source_range(range);
            }
            self.message = format!("Opened Compile source chapter content {content}");
            return Ok(());
        }
        self.message = "Compile source entity no longer exists".into();
        Ok(())
    }
    pub(super) fn navigate_compile_diagnostic(
        &mut self,
        forward: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let diagnostics = self.app.compile_diagnostics()?;
        if diagnostics.is_empty() {
            self.message = "No current Compile diagnostics".into();
            return Ok(());
        }
        // The navigation cursor belongs to the diagnostics view, not whichever
        // manuscript pane is opened to inspect a finding. Keep it attached to
        // the stable diagnostics pane identity across focus changes.
        let cursor_pane_id = self
            .pane_states
            .panes()
            .iter()
            .find(|pane| pane.source_key == "diagnostics:project")
            .map_or(self.focused_pane_id(), |pane| pane.pane_id);
        let current = self
            .pane_states
            .get(cursor_pane_id)
            .and_then(|pane| pane.last_compile_diagnostic);
        let next = match current {
            Some(current) if forward => (current + 1) % diagnostics.len(),
            Some(current) => (current + diagnostics.len() - 1) % diagnostics.len(),
            None if forward => 0,
            None => diagnostics.len() - 1,
        };
        if let Some(pane) = self.pane_states.get_mut(cursor_pane_id) {
            pane.last_compile_diagnostic = Some(next);
        }
        self.navigate_to_compile_diagnostic(diagnostics[next].clone())
    }
}
