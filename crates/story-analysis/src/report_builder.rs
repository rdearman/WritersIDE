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
    pub measure: ReportMeasure,
    #[serde(default)]
    pub filters: Vec<ReportFilter>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportResult {
    pub entity_id: Option<String>,
    pub label: String,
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
            definition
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

    let mut groups = BTreeMap::<Option<String>, (String, u64, Vec<String>)>::new();
    for scene in &selected {
        let values = dimension_values(scene, definition.group_by);
        for (id, label) in values {
            let value = match definition.measure {
                ReportMeasure::SceneCount => 1,
                ReportMeasure::ActualWords => u64::from(scene.actual_words),
                ReportMeasure::PlannedWords => scene.target_words.unwrap_or(0),
            };
            let group = groups
                .entry(id.clone())
                .or_insert_with(|| (label, 0, Vec::new()));
            group.1 += value;
            group.2.push(scene.scene_id.clone());
        }
    }

    let multiple_per_scene = selected
        .iter()
        .any(|scene| dimension_values(scene, definition.group_by).len() > 1);
    let mut result = groups
        .into_iter()
        .map(|(entity_id, (label, value, scene_ids))| ReportResult {
            entity_id,
            label,
            value,
            denominator,
            percent: (denominator != 0).then(|| value.saturating_mul(100) / denominator),
            overlapping: multiple_per_scene,
            scene_ids,
        })
        .collect::<Vec<_>>();
    if result.is_empty() {
        result.push(ReportResult {
            entity_id: None,
            label: "Unassigned".into(),
            value: 0,
            denominator,
            percent: None,
            overlapping: false,
            scene_ids: Vec::new(),
        });
    }
    result.sort_by_key(|row| row.label.to_lowercase());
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
    fn configured_report_distinguishes_unassigned_from_zero_denominator() {
        let definition = ReportDefinition {
            version: 1,
            name: "POV counts".into(),
            group_by: ReportDimension::PointOfView,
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
}
