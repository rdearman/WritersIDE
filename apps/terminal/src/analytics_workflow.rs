//! Author-facing analytics export and saved-report workflows.
//!
//! The report schema, calculations and rendering stay in their respective
//! analytics modules; these methods coordinate dialogue decisions and stable
//! result selection through the application facade.

use super::*;

impl AppState {
    pub(super) fn finish_analytics_export_picker(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(picker) = self.analytics_dialog_state.take_export_picker() else {
            return Ok(());
        };
        let (format, path) = match picker.selected {
            0 => ("CSV", write_analytics_csv(self)?),
            1 => ("TSV", write_analytics_tsv(self)?),
            2 => ("Markdown", write_analytics_markdown(self)?),
            3 => ("Plain text", write_analytics_plain_text(self)?),
            4 => ("HTML", write_analytics_html(self)?),
            5 => ("SVG", write_analytics_svg(self)?),
            6 => ("SVG plotline coverage", write_analytics_plotline_svg(self)?),
            7 => (
                "SVG character coverage",
                write_analytics_character_svg(self)?,
            ),
            8 => ("SVG location coverage", write_analytics_location_svg(self)?),
            9 => ("SVG POV distribution", write_analytics_pov_svg(self)?),
            10 => ("SVG word budget", write_analytics_word_budget_svg(self)?),
            _ => (
                "SVG scene purpose",
                write_analytics_scene_purpose_svg(self)?,
            ),
        };
        self.message = format!("Analysis {format} exported · {}", path.display());
        Ok(())
    }

    pub(super) fn finish_analytics_report_builder(
        &mut self,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Some(AnalyticsReportDialog::Builder {
            name,
            previous_name,
            dimension,
            cross_tab_by,
            measure,
            scope_node_id,
            publication_profile_name,
            selected_filters,
            ..
        }) = self.analytics_dialog_state.report_dialog().cloned()
        else {
            return Ok(());
        };
        let definition = story_analysis::report_builder::ReportDefinition {
            version: 1,
            name: name.trim().to_owned(),
            group_by: dimension,
            cross_tab_by,
            scope_node_id,
            publication_profile_name,
            measure,
            filters: selected_filters,
        };
        let path = if let Some(previous_name) = previous_name {
            self.app
                .update_analysis_report_definition(&previous_name, &definition)?
        } else {
            self.app.save_analysis_report_definition(&definition)?
        };
        self.analytics_dialog_state.clear_report_dialog();
        self.run_analytics_report(definition)?;
        self.message = format!(
            "Saved report definition and opened report · {}",
            path.display()
        );
        Ok(())
    }

    pub(super) fn edit_saved_analysis_report(
        &mut self,
        definition: story_analysis::report_builder::ReportDefinition,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let filters = report_filter_choices(&self.app)?;
        if definition.filters.iter().any(|filter| {
            !filters
                .iter()
                .any(|choice| choice.filter.as_ref() == Some(filter))
        }) {
            self.message =
                "A saved report filter is no longer available in this project; no changes made"
                    .into();
            return Ok(());
        }
        let scope_choices = report_scope_choices(&self.app)?;
        if definition.scope_node_id.as_ref().is_some_and(|scope| {
            !scope_choices
                .iter()
                .any(|choice| choice.node_id.as_ref() == Some(scope))
        }) || definition
            .publication_profile_name
            .as_ref()
            .is_some_and(|profile| {
                !scope_choices
                    .iter()
                    .any(|choice| choice.publication_profile_name.as_ref() == Some(profile))
            })
        {
            self.message =
                "A saved report scope or publication profile no longer exists; no changes made"
                    .into();
            return Ok(());
        }
        let scope_index = definition.scope_node_id.as_ref().map_or_else(
            || {
                definition
                    .publication_profile_name
                    .as_ref()
                    .map_or(0, |profile| {
                        scope_choices
                            .iter()
                            .position(|choice| {
                                choice.publication_profile_name.as_ref() == Some(profile)
                            })
                            .unwrap_or(0)
                    })
            },
            |scope| {
                scope_choices
                    .iter()
                    .position(|choice| choice.node_id.as_ref() == Some(scope))
                    .unwrap_or(0)
            },
        );
        let filter_index = definition
            .filters
            .first()
            .and_then(|filter| {
                filters
                    .iter()
                    .position(|choice| choice.filter.as_ref() == Some(filter))
            })
            .unwrap_or(0);
        self.analytics_dialog_state
            .set_report_dialog(AnalyticsReportDialog::Builder {
                name: definition.name.clone(),
                previous_name: Some(definition.name),
                dimension: definition.group_by,
                cross_tab_by: definition.cross_tab_by,
                measure: definition.measure,
                scope_choices,
                scope_node_id: definition.scope_node_id,
                publication_profile_name: definition.publication_profile_name,
                scope_index,
                filters,
                selected_filters: definition.filters,
                filter_index,
                focus: 0,
            });
        self.message =
            "Edit report · Ctrl+S saves changes and runs; Enter moves between fields".into();
        Ok(())
    }

    pub(super) fn run_analytics_report(
        &mut self,
        definition: story_analysis::report_builder::ReportDefinition,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(scope) = &definition.scope_node_id {
            let exists = self
                .app
                .list_structural_nodes()?
                .iter()
                .any(|node| node.id.to_string() == *scope);
            if !exists {
                return Err("saved report structural scope no longer exists".into());
            }
        }
        if let Some(profile) = &definition.publication_profile_name
            && !self
                .app
                .list_compile_configurations()?
                .iter()
                .any(|name| name == profile)
        {
            return Err(
                format!("saved report publication profile '{profile}' no longer exists").into(),
            );
        }
        let scenes = self.analysis_data_for_report(&definition)?;
        story_analysis::report_builder::run_report(&definition, &scenes)?;
        self.switch(Workspace::Analytics);
        let pane_id = self.focused_pane_id();
        if let Some(pane) = self.pane_states.get_mut(pane_id) {
            pane.custom_analytics_report = Some(pane_registry::CustomAnalyticsReport {
                definition: definition.clone(),
            });
            pane.analytics_expanded_categories = ["Overview".to_owned()].into_iter().collect();
            pane.analytics_results_focused = false;
            pane.analytics_selected_result = None;
        }
        let sections = analytics_sections(&workspace_items(self));
        let expanded = self
            .focused_registered_pane()
            .map(|pane| pane.analytics_expanded_categories.clone())
            .unwrap_or_default();
        let navigation = analytics_navigation_entries(&sections, &expanded);
        self.selected = navigation
            .iter()
            .position(|entry| entry.subsection_index.is_some())
            .unwrap_or(0);
        self.scroll = 0;
        refresh_analytics_result_selection(self);
        self.message = format!("Opened saved report · {}", definition.name);
        Ok(())
    }

    pub(super) fn analysis_data_for_report(
        &self,
        definition: &story_analysis::report_builder::ReportDefinition,
    ) -> Result<Vec<story_analysis::SceneAnalysisInput>, Box<dyn std::error::Error>> {
        let mut scenes = self.app.analytics_dataset()?;
        if let Some(profile) = &definition.publication_profile_name {
            let included = self
                .app
                .analytics_scene_ids_for_publication_profile(profile)?;
            scenes.retain(|scene| included.contains(&scene.scene_id));
        }
        for scene in &mut scenes {
            if let Ok(id) = uuid::Uuid::parse_str(&scene.scene_id) {
                scene.actual_words = self.displayed_scene_words(SceneId(id), scene.actual_words);
            }
        }
        Ok(scenes)
    }
}
