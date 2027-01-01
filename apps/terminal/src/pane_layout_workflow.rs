//! Named pane-layout persistence and selection workflows.
//!
//! Stable pane identities and document associations are stored through the
//! existing session format; layout validation remains in `pane_layout`.

use super::*;

impl AppState {
    pub(super) fn session_path(&self) -> std::path::PathBuf {
        self.app.project_root().join(".writers-ide/session.json")
    }
    pub(super) fn save_named_window_layout(
        &self,
        requested_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let name = validate_window_layout_name(requested_name)?;
        let layout = self
            .restore_pane_layout
            .as_ref()
            .or(self.pane_layout.as_ref())
            .cloned()
            .unwrap_or_default();
        let mut panes = Vec::new();
        for pane_id in layout.panes() {
            let pane = self
                .pane_states
                .get(pane_id)
                .ok_or_else(|| format!("Window {pane_id} has no open view to save"))?;
            let pane_index = self
                .pane_states
                .panes()
                .iter()
                .position(|candidate| candidate.pane_id == pane.pane_id)
                .ok_or_else(|| format!("Window {pane_id} has no registered view to save"))?;
            let source_key = pane.source_key.clone();
            let source_occurrence = self
                .pane_states
                .panes()
                .iter()
                .take(pane_index)
                .filter(|candidate| candidate.source_key == source_key)
                .count();
            panes.push(NamedWindowPane {
                pane_id,
                source_key,
                source_occurrence,
            });
        }
        let root = self.app.project_root().canonicalize()?;
        let metadata = root.join(".writers-ide");
        ensure_project_managed_directory(&root, &metadata)?;
        let path = metadata.join("window-layouts.json");
        let mut layouts = read_named_window_layouts(&path)?;
        let focused_pane_id = Some(self.pane_states.focused_id());
        if let Some(existing) = layouts
            .layouts
            .iter_mut()
            .find(|layout| layout.name.eq_ignore_ascii_case(&name))
        {
            *existing = NamedWindowLayout {
                name: name.clone(),
                layout,
                focused_pane_id,
                panes,
            };
        } else {
            layouts.layouts.push(NamedWindowLayout {
                name: name.clone(),
                layout,
                focused_pane_id,
                panes,
            });
        }
        layouts
            .layouts
            .sort_by_key(|layout| layout.name.to_lowercase());
        write_json_atomically(&path, &serde_json::to_value(layouts)?)?;
        Ok(())
    }

    pub(super) fn named_window_layout_names(
        &self,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let root = self.app.project_root().canonicalize()?;
        let metadata = root.join(".writers-ide");
        if fs::symlink_metadata(&metadata)
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        {
            return Ok(Vec::new());
        }
        ensure_project_managed_directory(&root, &metadata)?;
        let layouts = read_named_window_layouts(&metadata.join("window-layouts.json"))?;
        Ok(layouts
            .layouts
            .into_iter()
            .map(|layout| layout.name)
            .collect())
    }

    pub(super) fn open_window_layout_picker(&mut self) {
        match self.named_window_layout_names() {
            Ok(names) if names.is_empty() => {
                self.message = "No saved workspace layouts · View → Save Layout creates one".into();
            }
            Ok(names) => {
                self.pane_navigation
                    .set_layout_picker(Some(WindowLayoutPickerState::new(names)));
                self.message = "Choose a saved workspace layout · Enter loads · Esc cancels".into();
            }
            Err(error) => {
                self.message = format!("Saved workspace layouts could not be listed: {error}");
            }
        }
    }

    pub(super) fn load_named_window_layout(
        &mut self,
        requested_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let name = validate_window_layout_name(requested_name)?;
        let root = self.app.project_root().canonicalize()?;
        let metadata = root.join(".writers-ide");
        ensure_project_managed_directory(&root, &metadata)?;
        let mut saved = read_named_window_layouts(&metadata.join("window-layouts.json"))?
            .layouts
            .into_iter()
            .find(|layout| layout.name.eq_ignore_ascii_case(&name))
            .ok_or_else(|| format!("No saved window layout named “{name}”"))?;
        let source_focus = saved
            .focused_pane_id
            .take()
            .or_else(|| saved.layout.take_legacy_focus());

        let mut mapping = Vec::with_capacity(saved.panes.len());
        let reserved = self
            .pane_states
            .panes()
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<BTreeSet<_>>();
        for source in &saved.panes {
            let pane_id = self
                .pane_states
                .panes()
                .iter()
                .filter(|pane| pane.source_key == source.source_key)
                .nth(source.source_occurrence)
                .map(|pane| pane.pane_id)
                .or_else(|| {
                    if source.source_key != "manuscript-editor" {
                        return None;
                    }
                    self.pane_states
                        .panes()
                        .iter()
                        .find(|pane| {
                            pane.workspace == Workspace::Editor
                                && (pane.source_key.starts_with("scene:")
                                    || pane.source_key.starts_with("content-unit:")
                                    || pane.source_key.starts_with("assembly-draft:")
                                    || pane.source_key.starts_with("scratch-buffer:"))
                        })
                        .or_else(|| {
                            self.focused_registered_pane().filter(|pane| {
                                pane.workspace == Workspace::Editor
                                    && (pane.source_key.starts_with("scene:")
                                        || pane.source_key.starts_with("content-unit:")
                                        || pane.source_key.starts_with("assembly-draft:")
                                        || pane.source_key.starts_with("scratch-buffer:"))
                            })
                        })
                        .map(|pane| pane.pane_id)
                })
                .ok_or_else(|| {
                    format!(
                        "Open the “{}” view before loading this layout",
                        source.source_key
                    )
                })?;
            if !reserved.contains(&pane_id) {
                return Err(format!("Pane {pane_id} is no longer registered").into());
            }
            mapping.push((source.pane_id, pane_id));
        }
        let focused = source_focus
            .and_then(|source| {
                mapping
                    .iter()
                    .find(|(from, _)| *from == source)
                    .map(|(_, to)| *to)
            })
            .or_else(|| mapping.first().map(|(_, to)| *to))
            .ok_or("the saved layout has no registered panes")?;
        saved.layout.remap_panes(&mapping)?;
        if !saved.layout.is_valid_subset_of_panes(
            &self
                .pane_states
                .panes()
                .iter()
                .map(|pane| pane.pane_id)
                .collect::<Vec<_>>(),
        ) {
            return Err("The saved window layout contains invalid or unavailable panes".into());
        }
        self.pane_layout = Some(saved.layout);
        self.restore_pane_layout = None;
        self.editor_focus_mode = false;
        self.pane_states.focus(focused)?;
        if !self.focus_manual_pane(focused) {
            return Err(format!("the saved layout could not focus pane {focused}").into());
        }
        self.save_session()?;
        self.message = format!("Loaded window layout “{}”", saved.name);
        Ok(())
    }
}
