//! Report-builder choices and transformations shared by report UI and dispatch.
//!
//! This module translates the application model into report-builder options;
//! it does not render widgets or own dialog state.

use std::collections::{BTreeMap, BTreeSet};

use story_analysis::report_builder::{ReportDimension, ReportFilter, ReportMeasure};
use story_app::WriterApp;

#[derive(Clone, Debug)]
pub(super) struct ReportFilterChoice {
    pub(super) label: String,
    pub(super) filter: Option<ReportFilter>,
}

#[derive(Clone, Debug)]
pub(super) struct ReportScopeChoice {
    pub(super) label: String,
    pub(super) node_id: Option<String>,
    pub(super) publication_profile_name: Option<String>,
}

pub(super) fn report_dimension_label(dimension: ReportDimension) -> &'static str {
    use ReportDimension as D;
    match dimension {
        D::Plotline => "Plotline",
        D::Character => "Character",
        D::PointOfView => "Point of View",
        D::Location => "Location",
    }
}

pub(super) fn report_measure_label(measure: ReportMeasure) -> &'static str {
    use ReportMeasure as M;
    match measure {
        M::SceneCount => "Scene count",
        M::ActualWords => "Actual words",
        M::PlannedWords => "Planned words",
    }
}

pub(super) fn report_filter_choices(
    app: &WriterApp,
) -> Result<Vec<ReportFilterChoice>, Box<dyn std::error::Error>> {
    use ReportDimension as D;
    let mut choices = vec![ReportFilterChoice {
        label: "No filter".into(),
        filter: None,
    }];
    for (dimension, label) in [
        (D::Plotline, "Plotline"),
        (D::Character, "Character"),
        (D::PointOfView, "POV"),
        (D::Location, "Location"),
    ] {
        choices.push(ReportFilterChoice {
            label: format!("{label} · Unassigned"),
            filter: Some(ReportFilter {
                dimension,
                value: "unassigned".into(),
            }),
        });
        let entities = match dimension {
            D::Plotline => app
                .list_plotlines()?
                .into_iter()
                .map(|entity| (entity.id.to_string(), entity.name))
                .collect::<Vec<_>>(),
            D::Character | D::PointOfView => app
                .list_characters()?
                .into_iter()
                .map(|entity| (entity.id.to_string(), entity.name))
                .collect::<Vec<_>>(),
            D::Location => app
                .list_locations()?
                .into_iter()
                .map(|entity| (entity.id.to_string(), entity.name))
                .collect::<Vec<_>>(),
        };
        choices.extend(entities.into_iter().map(|(id, name)| ReportFilterChoice {
            label: format!("{label} · {name}"),
            filter: Some(ReportFilter {
                dimension,
                value: id,
            }),
        }));
    }
    Ok(choices)
}

pub(super) fn report_scope_choices(
    app: &WriterApp,
) -> Result<Vec<ReportScopeChoice>, Box<dyn std::error::Error>> {
    let mut choices = vec![ReportScopeChoice {
        label: "Entire book".into(),
        node_id: None,
        publication_profile_name: None,
    }];
    let nodes = app.list_structural_nodes()?;
    let by_id = nodes
        .iter()
        .map(|node| {
            (
                node.id.to_string(),
                (
                    outline_kind_label(&node.kind),
                    node.title.clone(),
                    node.parent_id.map(|id| id.to_string()),
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let mut scoped = nodes
        .into_iter()
        .map(|node| {
            let mut labels = Vec::new();
            let mut current = Some(node.id.to_string());
            let mut visited = BTreeSet::new();
            while let Some(id) = current {
                if !visited.insert(id.clone()) {
                    break;
                }
                let Some((kind, title, parent)) = by_id.get(&id) else {
                    break;
                };
                labels.push(format!("{kind} · {title}"));
                current = parent.clone();
            }
            labels.reverse();
            ReportScopeChoice {
                label: labels.join(" › "),
                node_id: Some(node.id.to_string()),
                publication_profile_name: None,
            }
        })
        .collect::<Vec<_>>();
    scoped.sort_by_key(|choice| choice.label.to_lowercase());
    choices.extend(scoped);
    for profile_name in app.list_compile_configurations()? {
        let recipe = app.get_compile_configuration(&profile_name)?;
        choices.push(ReportScopeChoice {
            label: format!("Publication · {}", recipe.name),
            node_id: None,
            publication_profile_name: Some(profile_name),
        });
    }
    Ok(choices)
}

pub(super) fn outline_kind_label(kind: &str) -> &'static str {
    match kind {
        "section" => "Section",
        "chapter" => "Chapter",
        "scene" => "Scene",
        "book" => "Book",
        _ => "Structure",
    }
}

pub(super) fn report_scope_labels(
    app: &WriterApp,
    reports: &[story_analysis::report_builder::ReportDefinition],
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let choices = report_scope_choices(app)?;
    Ok(reports
        .iter()
        .map(|definition| {
            if let Some(scope) = &definition.scope_node_id {
                choices
                    .iter()
                    .find(|choice| choice.node_id.as_ref() == Some(scope))
                    .map(|choice| choice.label.clone())
                    .unwrap_or_else(|| "Missing structural item".into())
            } else if let Some(profile) = &definition.publication_profile_name {
                choices
                    .iter()
                    .find(|choice| choice.publication_profile_name.as_ref() == Some(profile))
                    .map(|choice| choice.label.clone())
                    .unwrap_or_else(|| "Missing publication profile".into())
            } else {
                "Entire book".into()
            }
        })
        .collect())
}

pub(super) fn cycle_report_dimension(dimension: ReportDimension, forward: bool) -> ReportDimension {
    let values = [
        ReportDimension::Plotline,
        ReportDimension::Character,
        ReportDimension::PointOfView,
        ReportDimension::Location,
    ];
    let index = values
        .iter()
        .position(|value| *value == dimension)
        .unwrap_or(0);
    values[(index + if forward { 1 } else { values.len() - 1 }) % values.len()]
}

pub(super) fn cycle_report_cross_tab(
    current: Option<ReportDimension>,
    group_by: ReportDimension,
    forward: bool,
) -> Option<ReportDimension> {
    let values = std::iter::once(None)
        .chain(
            [
                ReportDimension::Plotline,
                ReportDimension::Character,
                ReportDimension::PointOfView,
                ReportDimension::Location,
            ]
            .into_iter()
            .filter(|dimension| *dimension != group_by)
            .map(Some),
        )
        .collect::<Vec<_>>();
    let index = values
        .iter()
        .position(|value| *value == current)
        .unwrap_or(0);
    values[(index + if forward { 1 } else { values.len() - 1 }) % values.len()]
}

pub(super) fn cycle_report_measure(measure: ReportMeasure, forward: bool) -> ReportMeasure {
    let values = [
        ReportMeasure::SceneCount,
        ReportMeasure::ActualWords,
        ReportMeasure::PlannedWords,
    ];
    let index = values
        .iter()
        .position(|value| *value == measure)
        .unwrap_or(0);
    values[(index + if forward { 1 } else { values.len() - 1 }) % values.len()]
}

pub(super) fn analytics_percentage(value: u128, denominator: u128) -> String {
    value
        .saturating_mul(1000)
        .saturating_add(denominator / 2)
        .checked_div(denominator)
        .map_or_else(
            || "n/a".to_owned(),
            |tenths| format!("{}.{:01}%", tenths / 10, tenths % 10),
        )
}

#[cfg(test)]
mod percentage_tests {
    use super::analytics_percentage;

    #[test]
    fn percentage_formatting_rounds_to_one_decimal_and_handles_empty_denominators() {
        assert_eq!(analytics_percentage(1, 3), "33.3%");
        assert_eq!(analytics_percentage(2, 3), "66.7%");
        assert_eq!(analytics_percentage(0, 0), "n/a");
    }
}
