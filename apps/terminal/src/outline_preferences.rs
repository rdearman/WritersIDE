//! Outliner column, sort and saved-view configuration workflows.
//!
//! This module owns preference state transitions; outline data and hierarchy
//! semantics remain in the existing projection and application services.

use super::*;

impl AppState {
    pub(super) fn outliner_column_picker_order(&self) -> Vec<OutlinerColumn> {
        let visible = self
            .focused_registered_pane()
            .filter(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
            .map(|pane| pane.outliner_columns.clone())
            .unwrap_or_default();
        let mut order = visible.clone();
        order.extend(
            outliner_column_choices(&self.app)
                .into_iter()
                .map(|(column, _)| column)
                .filter(|column| !visible.contains(column)),
        );
        order
    }

    pub(super) fn outliner_column_picker_lines(&self) -> Vec<String> {
        let columns = self.outliner_column_picker_order();
        let labels = outliner_column_choices(&self.app)
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        let mut lines = vec![
            "Apply preset: Compact".into(),
            "Apply preset: Planning".into(),
            "Apply preset: Progress".into(),
            "Visible columns · Space toggles · ←/→ reorders · [/] width · Backspace auto".into(),
        ];
        lines.extend(columns.into_iter().map(|column| {
            let selected = self
                .focused_registered_pane()
                .is_some_and(|pane| pane.outliner_columns.contains(&column));
            let marker = if column == OutlinerColumn::Inclusion || selected {
                "[x]"
            } else {
                "[ ]"
            };
            let width = self
                .focused_registered_pane()
                .and_then(|pane| {
                    pane.outliner_column_widths
                        .iter()
                        .find(|(candidate, _)| *candidate == column)
                        .map(|(_, width)| format!("{width} cells"))
                })
                .unwrap_or_else(|| "auto".into());
            format!(
                "{marker} {} · {width}",
                labels
                    .get(&column)
                    .cloned()
                    .unwrap_or_else(|| outliner_column_label(&self.app, column))
            )
        }));
        lines
    }

    pub(super) fn open_outliner_columns_dialog(&mut self) {
        if !self
            .focused_registered_pane()
            .is_some_and(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
        {
            self.message = "Open Outline or Scene Cards to configure its columns".into();
            return;
        }
        let lines = self.outliner_column_picker_lines();
        self.help_panel = Some(HelpPanel {
            title: "Outliner Columns".into(),
            lines,
            scroll: 0,
        });
        self.message = "↑/↓ select · Space toggles · ←/→ reorders visible columns · Enter applies preset · Esc closes".into();
    }

    pub(super) fn start_save_outliner_view(&mut self) {
        if !self
            .focused_registered_pane()
            .is_some_and(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
        {
            self.message = "Focus Outline or Scene Cards before saving an Outliner view".into();
            return;
        }
        self.help_panel = None;
        self.mode = Some('v');
        self.prompt.clear();
        self.prompt_cursor = 0;
        self.prompt_selection_anchor = None;
        self.message = "Save Outliner View · enter a name · Enter saves · Esc cancels".into();
    }

    pub(super) fn save_named_outliner_view(
        &self,
        requested_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let name = validate_outliner_view_name(requested_name)?;
        let pane = self
            .focused_registered_pane()
            .filter(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
            .ok_or("focus Outline or Scene Cards before saving an Outliner view")?;
        let root = self.app.project_root().canonicalize()?;
        let metadata = root.join(".writers-ide");
        ensure_project_managed_directory(&root, &metadata)?;
        let path = metadata.join("outliner-views.json");
        let mut saved = read_named_outliner_views(&path)?;
        let view = NamedOutlinerView {
            name: name.clone(),
            columns: pane.outliner_columns.clone(),
            widths: pane.outliner_column_widths.clone(),
            sort: pane.scene_presentation_sort,
            filter: pane.outline_filter_query,
        };
        if let Some(existing) = saved
            .views
            .iter_mut()
            .find(|view| view.name.eq_ignore_ascii_case(&name))
        {
            *existing = view;
        } else {
            saved.views.push(view);
        }
        saved.views.sort_by_key(|view| view.name.to_lowercase());
        write_json_atomically(&path, &serde_json::to_value(saved)?)?;
        Ok(())
    }

    pub(super) fn open_outliner_view_picker(&mut self) {
        if !self
            .focused_registered_pane()
            .is_some_and(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
        {
            self.message = "Focus Outline or Scene Cards before applying an Outliner view".into();
            return;
        }
        let root = match self.app.project_root().canonicalize() {
            Ok(root) => root,
            Err(error) => {
                self.message = format!("Project location is unavailable: {error}");
                return;
            }
        };
        let path = root.join(".writers-ide/outliner-views.json");
        match read_named_outliner_views(&path) {
            Ok(saved) if saved.views.is_empty() => {
                self.message = "No saved Outliner views · use Outline > Save Outliner View".into();
            }
            Ok(saved) => {
                let mut lines = vec!["Choose a saved view · Enter applies · Esc cancels".into()];
                lines.extend(saved.views.into_iter().map(|view| view.name));
                self.help_panel = Some(HelpPanel {
                    title: "Saved Outliner Views".into(),
                    lines,
                    scroll: 1,
                });
                self.message =
                    "Choose a saved Outliner view · ↑/↓ select · Enter applies · Esc cancels"
                        .into();
            }
            Err(error) => {
                self.message = format!("Saved Outliner views could not be read: {error}");
            }
        }
    }

    pub(super) fn apply_saved_outliner_view(
        &mut self,
        selected_row: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let view_index = selected_row
            .checked_sub(1)
            .ok_or("choose a saved Outliner view")?;
        let root = self.app.project_root().canonicalize()?;
        let saved = read_named_outliner_views(&root.join(".writers-ide/outliner-views.json"))?;
        let view = saved
            .views
            .get(view_index)
            .cloned()
            .ok_or("the selected Outliner view is no longer available")?;
        let valid_queries = self
            .app
            .list_saved_queries()?
            .into_iter()
            .map(|query| query.id)
            .collect::<BTreeSet<_>>();
        let query_missing = view
            .filter
            .is_some_and(|query| !valid_queries.contains(&query));
        let pane = self
            .focused_registered_pane_mut()
            .filter(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
            .ok_or("focus Outline or Scene Cards before applying an Outliner view")?;
        pane.outliner_columns = view.columns;
        pane.outliner_column_widths = view.widths;
        pane.scene_presentation_sort = view.sort;
        pane.outline_filter_query = view.filter.filter(|query| valid_queries.contains(query));
        self.help_panel = None;
        self.message = if query_missing {
            format!(
                "Applied “{}” · its saved filter no longer exists and was cleared",
                view.name
            )
        } else {
            format!("Applied Outliner view “{}”", view.name)
        };
        Ok(())
    }

    pub(super) fn set_outliner_column_preset(&mut self, preset: usize) {
        let columns = match preset {
            0 => OutlinerColumn::default_columns(),
            1 => OutlinerColumn::planning_preset(),
            2 => OutlinerColumn::progress_preset(),
            _ => return,
        };
        if let Some(pane) = self.focused_registered_pane_mut()
            && matches!(pane.workspace, Workspace::Outline | Workspace::Cards)
        {
            pane.outliner_columns = columns;
        }
        let label = ["Compact", "Planning", "Progress"][preset];
        self.message = format!(
            "Outliner columns set to the {label} preset · columns are saved with this workspace"
        );
    }

    pub(super) fn toggle_outliner_column(&mut self, index: usize) {
        let Some(column) = self.outliner_column_picker_order().get(index).copied() else {
            return;
        };
        if column == OutlinerColumn::Inclusion {
            self.message = "Inclusion remains visible in every Outliner preset".into();
            return;
        }
        if let Some(pane) = self.focused_registered_pane_mut()
            && matches!(pane.workspace, Workspace::Outline | Workspace::Cards)
        {
            if let Some(position) = pane
                .outliner_columns
                .iter()
                .position(|candidate| *candidate == column)
            {
                pane.outliner_columns.remove(position);
                self.message =
                    format!("{} column hidden", outliner_column_label(&self.app, column));
            } else {
                pane.outliner_columns.push(column);
                self.message = format!("{} column shown", outliner_column_label(&self.app, column));
            }
        }
        let lines = self.outliner_column_picker_lines();
        if let Some(panel) = self.help_panel.as_mut() {
            panel.lines = lines;
        }
    }

    pub(super) fn move_outliner_column(&mut self, index: usize, direction: isize) {
        let Some(column) = self.outliner_column_picker_order().get(index).copied() else {
            return;
        };
        if column == OutlinerColumn::Inclusion {
            self.message =
                "Inclusion stays visible before the configurable metadata columns".into();
            return;
        }
        let mut moved = false;
        let mut selected_picker_index = index;
        if let Some(pane) = self.focused_registered_pane_mut()
            && matches!(pane.workspace, Workspace::Outline | Workspace::Cards)
            && let Some(position) = pane
                .outliner_columns
                .iter()
                .position(|candidate| *candidate == column)
        {
            let destination = if direction < 0 {
                position.saturating_sub(1)
            } else {
                (position + 1).min(pane.outliner_columns.len().saturating_sub(1))
            };
            if destination != position {
                pane.outliner_columns.swap(position, destination);
                moved = true;
                selected_picker_index = pane
                    .outliner_columns
                    .iter()
                    .position(|candidate| *candidate == column)
                    .unwrap_or(index);
            }
        }
        self.message = if moved {
            format!(
                "{} column order changed",
                outliner_column_label(&self.app, column)
            )
        } else {
            format!(
                "{} is already at that end of the visible column order",
                outliner_column_label(&self.app, column)
            )
        };
        let lines = self.outliner_column_picker_lines();
        if let Some(panel) = self.help_panel.as_mut() {
            panel.lines = lines;
            panel.scroll = 4 + selected_picker_index;
        }
    }

    pub(super) fn adjust_outliner_column_width(&mut self, index: usize, direction: isize) {
        let Some(column) = self.outliner_column_picker_order().get(index).copied() else {
            self.message = "Select a metadata column to adjust its width".into();
            return;
        };
        if column == OutlinerColumn::Inclusion {
            self.message = "Inclusion has a fixed width".into();
            return;
        }
        let mut width = None;
        if let Some(pane) = self.focused_registered_pane_mut()
            && matches!(pane.workspace, Workspace::Outline | Workspace::Cards)
        {
            let entry = pane
                .outliner_column_widths
                .iter_mut()
                .find(|(candidate, _)| *candidate == column);
            let value = if let Some((_, value)) = entry {
                value
            } else {
                pane.outliner_column_widths.push((column, 40));
                &mut pane
                    .outliner_column_widths
                    .last_mut()
                    .expect("width entry was just inserted")
                    .1
            };
            *value = if direction < 0 {
                value.saturating_sub(4).max(12)
            } else {
                value.saturating_add(4).min(120)
            };
            width = Some(*value);
        }
        if let Some(width) = width {
            self.message = format!(
                "{} display width set to {width} cells",
                outliner_column_label(&self.app, column)
            );
        }
        let lines = self.outliner_column_picker_lines();
        if let Some(panel) = self.help_panel.as_mut() {
            panel.lines = lines;
            panel.scroll = 4 + index;
        }
    }

    pub(super) fn reset_outliner_column_width(&mut self, index: usize) {
        let Some(column) = self.outliner_column_picker_order().get(index).copied() else {
            self.message = "Select a metadata column to restore automatic width".into();
            return;
        };
        if let Some(pane) = self.focused_registered_pane_mut()
            && matches!(pane.workspace, Workspace::Outline | Workspace::Cards)
        {
            pane.outliner_column_widths
                .retain(|(candidate, _)| *candidate != column);
        }
        self.message = format!(
            "{} display width restored to automatic",
            outliner_column_label(&self.app, column)
        );
        let lines = self.outliner_column_picker_lines();
        if let Some(panel) = self.help_panel.as_mut() {
            panel.lines = lines;
            panel.scroll = 4 + index;
        }
    }

    pub(super) fn open_scene_presentation_sort_dialog(&mut self) {
        if !self
            .focused_registered_pane()
            .is_some_and(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
        {
            self.message = "Open Outline or Scene Cards to sort its scene rows".into();
            return;
        }
        let active = self
            .focused_registered_pane()
            .map(|pane| pane.scene_presentation_sort)
            .unwrap_or_default();
        let choices = scene_presentation_sort_choices(&self.app);
        let mut lines = vec![
            "Scene rows are sorted within each chapter; saved manuscript order never changes"
                .into(),
        ];
        lines.extend(
            choices.iter().map(|(sort, label)| {
                format!("{} {}", if *sort == active { "›" } else { " " }, label)
            }),
        );
        self.help_panel = Some(HelpPanel {
            title: "Sort Scene Rows".into(),
            lines,
            scroll: choices
                .iter()
                .position(|(sort, _)| *sort == active)
                .unwrap_or(0)
                + 1,
        });
        self.message = "↑/↓ choose presentation order · Enter applies · Esc cancels · saved order is unchanged".into();
    }

    pub(super) fn apply_scene_presentation_sort(&mut self, row: usize) {
        let choices = scene_presentation_sort_choices(&self.app);
        let Some(sort) = row
            .checked_sub(1)
            .and_then(|index| choices.get(index))
            .cloned()
        else {
            self.message = "Choose a scene row ordering".into();
            return;
        };
        let (sort, label) = sort;
        if let Some(pane) = self.focused_registered_pane_mut()
            && matches!(pane.workspace, Workspace::Outline | Workspace::Cards)
        {
            pane.scene_presentation_sort = sort;
        }
        self.help_panel = None;
        self.message = format!(
            "Scene rows sorted by {} · saved manuscript order unchanged",
            label
        );
    }

    pub(super) fn outline_filter_picker_lines(&self) -> Vec<String> {
        let active = self
            .focused_registered_pane()
            .and_then(|pane| pane.outline_filter_query);
        let mut queries = self.app.list_saved_queries().unwrap_or_default();
        queries.sort_by(|first, second| first.name.cmp(&second.name));
        let mut lines = vec!["Show all outline items · clear filter".into()];
        if queries.is_empty() {
            lines.push("No saved scene queries · Tools > Save Scene Query".into());
        } else {
            lines.extend(queries.into_iter().map(|query| {
                let marker = if active == Some(query.id) {
                    "[x]"
                } else {
                    "[ ]"
                };
                format!("{marker} {}", query.name)
            }));
        }
        lines
    }

    pub(super) fn open_outline_filter_dialog(&mut self) {
        if !self
            .focused_registered_pane()
            .is_some_and(|pane| matches!(pane.workspace, Workspace::Outline | Workspace::Cards))
        {
            self.message = "Open Outline or Scene Cards to filter its hierarchy".into();
            return;
        }
        let lines = self.outline_filter_picker_lines();
        self.help_panel = Some(HelpPanel {
            title: "Filter Outline".into(),
            lines,
            scroll: 0,
        });
        self.message = "↑/↓ choose a saved metadata query · Enter applies · Esc cancels".into();
    }

    pub(super) fn apply_outline_filter_selection(&mut self, selected: usize) {
        if selected == 0 {
            if let Some(pane) = self.focused_registered_pane_mut() {
                pane.outline_filter_query = None;
                pane.selected = 0;
            }
            self.help_panel = None;
            if let Err(error) = self.refresh() {
                self.message =
                    format!("Outline filter cleared, but the view did not refresh: {error}");
                return;
            }
            self.message = "Outline filter cleared · full hierarchy shown".into();
            return;
        }
        let mut queries = match self.app.list_saved_queries() {
            Ok(queries) => queries,
            Err(error) => {
                self.message = format!("Saved outline queries could not be loaded: {error}");
                return;
            }
        };
        queries.sort_by(|first, second| first.name.cmp(&second.name));
        let Some(query) = queries.get(selected - 1) else {
            self.message = "Choose a saved scene query or clear the filter".into();
            return;
        };
        let query_id = query.id;
        let name = query.name.clone();
        if let Err(error) = self.app.run_scene_query(query_id) {
            self.message = format!("Saved query ‘{name}’ could not be applied: {error}");
            return;
        }
        if let Some(pane) = self.focused_registered_pane_mut() {
            pane.outline_filter_query = Some(query_id);
            pane.selected = 0;
            pane.selected_scenes.clear();
        }
        self.help_panel = None;
        if let Err(error) = self.refresh() {
            self.message = format!("Saved query applied, but the Outline did not refresh: {error}");
            return;
        }
        let count = self
            .app
            .run_scene_query(query_id)
            .map_or(0, |ids| ids.len());
        self.message = format!(
            "Outline filtered by ‘{name}’ · {count} matching scenes · sort order unchanged"
        );
    }
}
