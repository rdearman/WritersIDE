//! Portable, deterministic definitions for author-configured narrative reports.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::SceneAnalysisInput;
use story_core::ParticipationRole;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportDimension {
    Plotline,
    Character,
    PointOfView,
    Location,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportMeasure {
    SceneCount,
    ActualWords,
    PlannedWords,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReportFilter {
    pub dimension: ReportDimension,
    /// Stable entity ID, or the literal `unassigned` for missing associations.
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReportDefinition {
    pub version: u16,
    pub name: String,
    pub group_by: ReportDimension,
    /// Optional second axis for a cross-tabulated report.
    #[serde(default)]
    pub cross_tab_by: Option<ReportDimension>,
    /// Optional stable structural-node identity. A scoped report includes
    /// scenes whose structural path contains this node, so new descendants
    /// appear automatically when the report is rerun.
    #[serde(default)]
    pub scope_node_id: Option<String>,
    /// Optional managed publication-profile identity (the configuration file
    /// stem). When selected, only scenes included by that profile contribute
    /// to the report. This is mutually exclusive with structural scope.
    #[serde(default)]
    pub publication_profile_name: Option<String>,
    pub measure: ReportMeasure,
    #[serde(default)]
    pub filters: Vec<ReportFilter>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportResult {
    pub entity_id: Option<String>,
    pub label: String,
    /// Label on the optional cross-tab axis.
    pub cross_tab_label: Option<String>,
    pub value: u64,
    pub denominator: u64,
    pub percent: Option<u64>,
    pub overlapping: bool,
    /// Stable scene IDs contributing to this row, for author-facing drill-down.
    pub scene_ids: Vec<String>,
}

impl ReportDefinition {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 {
            return Err(format!(
                "unsupported report definition version {}",
                self.version
            ));
        }
        if self.name.trim().is_empty() {
            return Err("report name cannot be empty".into());
        }
        if self.cross_tab_by == Some(self.group_by) {
            return Err(
                "report cross-tab dimension must differ from its grouping dimension".into(),
            );
        }
        if self
            .scope_node_id
            .as_ref()
            .is_some_and(|scope| scope.trim().is_empty())
        {
            return Err("report structural scope identity cannot be empty".into());
        }
        if self
            .publication_profile_name
            .as_ref()
            .is_some_and(|name| name.trim().is_empty())
        {
            return Err("report publication profile identity cannot be empty".into());
        }
        if self.scope_node_id.is_some() && self.publication_profile_name.is_some() {
            return Err(
                "report can use a structural scope or a publication profile, not both".into(),
            );
        }
        if self
            .filters
            .iter()
            .any(|filter| filter.value.trim().is_empty())
        {
            return Err("report filter values cannot be empty".into());
        }
        Ok(())
    }

    pub fn to_toml(&self) -> Result<String, String> {
        self.validate()?;
        toml::to_string_pretty(self).map_err(|error| error.to_string())
    }

    pub fn from_toml(source: &str) -> Result<Self, String> {
        let definition: Self = toml::from_str(source).map_err(|error| error.to_string())?;
        definition.validate()?;
        Ok(definition)
    }
}

/// Execute a portable report definition over the canonical analytical dataset.
/// Association-based measures intentionally sum each association independently;
/// their totals can exceed the manuscript denominator when assignments overlap.
pub fn run_report(
    definition: &ReportDefinition,
    scenes: &[SceneAnalysisInput],
) -> Result<Vec<ReportResult>, String> {
    definition.validate()?;
    let selected = scenes
        .iter()
        .filter(|scene| {
            definition.scope_node_id.as_ref().is_none_or(|scope| {
                scene
                    .structural_path
                    .iter()
                    .any(|ancestor| ancestor == scope)
            }) && definition
                .filters
                .iter()
                .all(|filter| scene_has_value(scene, filter.dimension, &filter.value))
        })
        .collect::<Vec<_>>();
    let denominator = match definition.measure {
        ReportMeasure::SceneCount => selected.len() as u64,
        ReportMeasure::ActualWords => selected
            .iter()
            .map(|scene| u64::from(scene.actual_words))
            .sum(),
        ReportMeasure::PlannedWords => selected.iter().filter_map(|scene| scene.target_words).sum(),
    };

    let mut groups = BTreeMap::<
        (Option<String>, Option<String>),
        (String, Option<String>, u64, Vec<String>),
    >::new();
    for scene in &selected {
        let values = dimension_values(scene, definition.group_by);
        let cross_values = definition
            .cross_tab_by
            .map(|dimension| dimension_values(scene, dimension))
            .unwrap_or_else(|| vec![(None, String::new())]);
        for (id, label) in values {
            for (cross_id, cross_label) in &cross_values {
                let value = match definition.measure {
                    ReportMeasure::SceneCount => 1,
                    ReportMeasure::ActualWords => u64::from(scene.actual_words),
                    ReportMeasure::PlannedWords => scene.target_words.unwrap_or(0),
                };
                let group = groups
                    .entry((id.clone(), cross_id.clone()))
                    .or_insert_with(|| {
                        (
                            label.clone(),
                            definition.cross_tab_by.map(|_| cross_label.clone()),
                            0,
                            Vec::new(),
                        )
                    });
                group.2 += value;
                group.3.push(scene.scene_id.clone());
            }
        }
    }

    let multiple_per_scene = selected.iter().any(|scene| {
        dimension_values(scene, definition.group_by).len() > 1
            || definition
                .cross_tab_by
                .is_some_and(|dimension| dimension_values(scene, dimension).len() > 1)
    });
    let mut result = groups
        .into_iter()
        .map(
            |((entity_id, _cross_id), (label, cross_tab_label, value, scene_ids))| ReportResult {
                entity_id,
                label,
                cross_tab_label,
                value,
                denominator,
                percent: (denominator != 0).then(|| value.saturating_mul(100) / denominator),
                overlapping: multiple_per_scene,
                scene_ids,
            },
        )
        .collect::<Vec<_>>();
    if result.is_empty() {
        result.push(ReportResult {
            entity_id: None,
            label: "Unassigned".into(),
            cross_tab_label: definition.cross_tab_by.map(|_| "Unassigned".to_owned()),
            value: 0,
            denominator,
            percent: None,
            overlapping: false,
            scene_ids: Vec::new(),
        });
    }
    result.sort_by_key(|row| {
        (
            row.label.to_lowercase(),
            row.cross_tab_label
                .as_ref()
                .map(|label| label.to_lowercase()),
        )
    });
    Ok(result)
}

fn scene_has_value(scene: &SceneAnalysisInput, dimension: ReportDimension, value: &str) -> bool {
    dimension_values(scene, dimension)
        .iter()
        .any(|(id, _)| id.as_deref().unwrap_or("unassigned") == value)
}

fn dimension_values(
    scene: &SceneAnalysisInput,
    dimension: ReportDimension,
) -> Vec<(Option<String>, String)> {
    let mut values = match dimension {
        ReportDimension::Plotline => scene
            .plotlines
            .iter()
            .map(|item| (Some(item.id.clone()), item.name.clone()))
            .collect::<Vec<_>>(),
        ReportDimension::Character => scene
            .characters
            .iter()
            .filter(|character| character.role != ParticipationRole::Mentioned)
            .map(|item| (Some(item.id.clone()), item.name.clone()))
            .collect::<Vec<_>>(),
        ReportDimension::PointOfView => scene
            .characters
            .iter()
            .filter(|character| character.role == ParticipationRole::Pov)
            .map(|item| (Some(item.id.clone()), item.name.clone()))
            .collect::<Vec<_>>(),
        ReportDimension::Location => scene
            .locations
            .iter()
            .map(|item| (Some(item.id.clone()), item.name.clone()))
            .collect::<Vec<_>>(),
    };
    let mut seen = BTreeSet::new();
    values.retain(|(id, _)| seen.insert(id.clone()));
    if values.is_empty() {
        values.push((None, "Unassigned".into()));
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CharacterOnScene, PlotlineOnScene, StoryEntityOnScene};
    use story_core::{IntervalBoundary, StoryTime};

    fn scene(id: &str, words: u32) -> SceneAnalysisInput {
        SceneAnalysisInput {
            scene_id: id.into(),
            title: id.into(),
            chapter_id: None,
            structural_path: Vec::new(),
            actual_words: words,
            target_words: Some(u64::from(words) + 10),
            start_time: StoryTime::unknown(),
            end_time: StoryTime::unknown(),
            start_boundary: IntervalBoundary::Inclusive,
            end_boundary: IntervalBoundary::Inclusive,
            characters: Vec::new(),
            plotlines: Vec::new(),
            locations: Vec::new(),
            events: Vec::new(),
        }
    }

    #[test]
    fn saved_report_definitions_round_trip_and_validate_version() {
        let definition = ReportDefinition {
            version: 1,
            name: "Words by plotline".into(),
            group_by: ReportDimension::Plotline,
            cross_tab_by: None,
            scope_node_id: None,
            publication_profile_name: None,
            measure: ReportMeasure::ActualWords,
            filters: vec![ReportFilter {
                dimension: ReportDimension::Character,
                value: "character-1".into(),
            }],
        };
        assert_eq!(
            ReportDefinition::from_toml(&definition.to_toml().unwrap()).unwrap(),
            definition
        );
        let mut unsupported = definition;
        unsupported.version = 2;
        assert!(unsupported.to_toml().is_err());
    }

    #[test]
    fn configured_report_applies_filters_and_reports_overlapping_denominators() {
        let mut first = scene("one", 100);
        first.plotlines = vec![
            PlotlineOnScene {
                id: "main".into(),
                name: "Main".into(),
            },
            PlotlineOnScene {
                id: "subplot".into(),
                name: "Subplot".into(),
            },
        ];
        first.characters.push(CharacterOnScene {
            id: "character-1".into(),
            name: "Ada".into(),
            role: ParticipationRole::Major,
        });
        let mut second = scene("two", 50);
        second.plotlines.push(PlotlineOnScene {
            id: "main".into(),
            name: "Main".into(),
        });
        second.locations.push(StoryEntityOnScene {
            id: "station".into(),
            name: "Station".into(),
        });
        let definition = ReportDefinition {
            version: 1,
            name: "Words by plotline for Ada".into(),
            group_by: ReportDimension::Plotline,
            cross_tab_by: None,
            scope_node_id: None,
            publication_profile_name: None,
            measure: ReportMeasure::ActualWords,
            filters: vec![ReportFilter {
                dimension: ReportDimension::Character,
                value: "character-1".into(),
            }],
        };
        let report = run_report(&definition, &[first, second]).unwrap();
        assert_eq!(report.len(), 2);
        assert_eq!(report.iter().map(|row| row.value).sum::<u64>(), 200);
        assert!(
            report
                .iter()
                .all(|row| row.denominator == 100 && row.overlapping)
        );
        assert!(report.iter().all(|row| row.percent == Some(100)));
    }

    #[test]
    fn configured_report_cross_tabs_dimensions_and_preserves_scene_drill_down() {
        let mut first = scene("one", 100);
        first.plotlines = vec![
            PlotlineOnScene {
                id: "main".into(),
                name: "Main".into(),
            },
            PlotlineOnScene {
                id: "subplot".into(),
                name: "Subplot".into(),
            },
        ];
        first.characters.push(CharacterOnScene {
            id: "ada".into(),
            name: "Ada".into(),
            role: ParticipationRole::Major,
        });
        let mut second = scene("two", 50);
        second.plotlines.push(PlotlineOnScene {
            id: "main".into(),
            name: "Main".into(),
        });
        second.characters.push(CharacterOnScene {
            id: "ben".into(),
            name: "Ben".into(),
            role: ParticipationRole::Pov,
        });
        let definition = ReportDefinition {
            version: 1,
            name: "Plot by character".into(),
            group_by: ReportDimension::Plotline,
            cross_tab_by: Some(ReportDimension::Character),
            scope_node_id: None,
            publication_profile_name: None,
            measure: ReportMeasure::ActualWords,
            filters: Vec::new(),
        };

        let report = run_report(&definition, &[first, second]).unwrap();
        let main_ada = report
            .iter()
            .find(|row| row.label == "Main" && row.cross_tab_label.as_deref() == Some("Ada"))
            .unwrap();
        let main_ben = report
            .iter()
            .find(|row| row.label == "Main" && row.cross_tab_label.as_deref() == Some("Ben"))
            .unwrap();
        let subplot_ada = report
            .iter()
            .find(|row| row.label == "Subplot" && row.cross_tab_label.as_deref() == Some("Ada"))
            .unwrap();

        assert_eq!((main_ada.value, main_ada.denominator), (100, 150));
        assert_eq!(main_ada.scene_ids, ["one"]);
        assert_eq!((main_ben.value, main_ben.denominator), (50, 150));
        assert_eq!(main_ben.scene_ids, ["two"]);
        assert_eq!((subplot_ada.value, subplot_ada.denominator), (100, 150));
        assert_eq!(subplot_ada.scene_ids, ["one"]);
        assert!(main_ada.overlapping && main_ben.overlapping && subplot_ada.overlapping);
    }

    #[test]
    fn configured_report_distinguishes_unassigned_from_zero_denominator() {
        let definition = ReportDefinition {
            version: 1,
            name: "POV counts".into(),
            group_by: ReportDimension::PointOfView,
            cross_tab_by: None,
            scope_node_id: None,
            publication_profile_name: None,
            measure: ReportMeasure::SceneCount,
            filters: Vec::new(),
        };
        let report = run_report(&definition, &[scene("one", 0)]).unwrap();
        assert_eq!(report[0].label, "Unassigned");
        assert_eq!(report[0].value, 1);
        assert_eq!(report[0].denominator, 1);
        let empty = run_report(&definition, &[]).unwrap();
        assert_eq!(empty[0].label, "Unassigned");
        assert_eq!(empty[0].value, 0);
        assert_eq!(empty[0].percent, None);
    }

    #[test]
    fn older_saved_report_without_cross_tab_field_remains_readable() {
        let source = r#"
version = 1
name = "Older report"
group_by = "plotline"
measure = "scene_count"
filters = []
"#;
        let definition = ReportDefinition::from_toml(source).unwrap();
        assert_eq!(definition.cross_tab_by, None);
        assert_eq!(definition.scope_node_id, None);
        assert_eq!(definition.publication_profile_name, None);
    }

    #[test]
    fn report_scope_includes_descendants_by_stable_structure_identity() {
        let mut first = scene("scene-one", 4);
        first.structural_path = vec!["section".into(), "chapter-one".into()];
        first.plotlines.push(PlotlineOnScene {
            id: "plot".into(),
            name: "Main plot".into(),
        });
        let mut second = scene("scene-two", 5);
        second.structural_path = vec!["section".into(), "chapter-two".into()];
        second.plotlines.push(PlotlineOnScene {
            id: "plot".into(),
            name: "Main plot".into(),
        });
        let definition = ReportDefinition {
            version: 1,
            name: "Section report".into(),
            group_by: ReportDimension::Plotline,
            cross_tab_by: None,
            scope_node_id: Some("section".into()),
            publication_profile_name: None,
            measure: ReportMeasure::ActualWords,
            filters: Vec::new(),
        };
        let rows = run_report(&definition, &[first.clone(), second.clone()]).unwrap();
        assert_eq!(rows[0].value, 9);
        assert_eq!(rows[0].denominator, 9);
        assert_eq!(rows[0].scene_ids, vec!["scene-one", "scene-two"]);

        let chapter_scope = ReportDefinition {
            scope_node_id: Some("chapter-one".into()),
            ..definition
        };
        let rows = run_report(&chapter_scope, &[first, second]).unwrap();
        assert_eq!(rows[0].value, 4);
        assert_eq!(rows[0].denominator, 4);
        assert_eq!(rows[0].scene_ids, vec!["scene-one"]);
    }

    #[test]
    fn report_scope_rejects_combining_branch_and_publication_profile() {
        let definition = ReportDefinition {
            version: 1,
            name: "Selected edition".into(),
            group_by: ReportDimension::Plotline,
            cross_tab_by: None,
            scope_node_id: Some("section-one".into()),
            publication_profile_name: Some("ebook".into()),
            measure: ReportMeasure::SceneCount,
            filters: Vec::new(),
        };
        assert!(definition.validate().unwrap_err().contains("not both"));
    }
}
