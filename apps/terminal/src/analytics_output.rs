//! Analytics chart projections and report export serialization.
//!
//! Report selection and drill-down state remain in the terminal workspace;
//! this module owns pure chart/export formatting and output file publication.

use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AnalyticsChartBar {
    pub(super) label: String,
    pub(super) value: usize,
    pub(super) denominator: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AnalyticsBudgetChartBar {
    pub(super) label: String,
    pub(super) depth: usize,
    pub(super) actual: u64,
    pub(super) target: u64,
    pub(super) mode: String,
}

pub(super) fn analytics_status_chart_data(
    rows: &[String],
) -> Result<Vec<AnalyticsChartBar>, String> {
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Scene status · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "scene status report has no denominator".to_owned())?;
    let mut bars = Vec::new();
    for row in rows {
        let Some(status) = row.strip_prefix("Status · ") else {
            continue;
        };
        let Some((label, counts)) = status.rsplit_once(" · ") else {
            continue;
        };
        let Some(counts) = counts.split(" scenes (").next() else {
            continue;
        };
        let Some((value, row_denominator)) = counts.split_once('/') else {
            continue;
        };
        let (Ok(value), Ok(row_denominator)) =
            (value.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            continue;
        };
        if row_denominator != denominator || label.is_empty() {
            continue;
        }
        bars.push(AnalyticsChartBar {
            label: label.to_owned(),
            value,
            denominator,
        });
    }
    Ok(bars)
}

pub(super) fn analytics_plotline_chart_data(
    rows: &[String],
) -> Result<Vec<AnalyticsChartBar>, String> {
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Plotline coverage · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "plotline coverage report has no denominator".to_owned())?;
    let mut bars = Vec::new();
    for row in rows {
        let Some(value) = row.strip_prefix("Plotline · ") else {
            continue;
        };
        let Some((label_and_count, _word_count)) = value.rsplit_once(" · ") else {
            continue;
        };
        let Some((label, count)) = label_and_count.rsplit_once(" · ") else {
            continue;
        };
        let Some(count) = count.split(" scenes (").next() else {
            continue;
        };
        let Some((count, row_denominator)) = count.split_once('/') else {
            continue;
        };
        let (Ok(value), Ok(row_denominator)) =
            (count.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            continue;
        };
        if label.is_empty() || row_denominator != denominator {
            continue;
        }
        bars.push(AnalyticsChartBar {
            label: label.to_owned(),
            value,
            denominator,
        });
    }
    Ok(bars)
}

pub(super) fn analytics_character_chart_data(
    rows: &[String],
) -> Result<Vec<AnalyticsChartBar>, String> {
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Character coverage · ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "character coverage report has no denominator".to_owned())?;
    let mut bars = Vec::new();
    for row in rows {
        let Some((label_and_count, _rest)) = row.split_once(" scenes (") else {
            continue;
        };
        let Some((label, count)) = label_and_count.rsplit_once(" · ") else {
            continue;
        };
        let Some((value, row_denominator)) = count.split_once('/') else {
            continue;
        };
        let (Ok(value), Ok(row_denominator)) =
            (value.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            continue;
        };
        if label.is_empty() || row_denominator != denominator {
            continue;
        }
        bars.push(AnalyticsChartBar {
            label: label.to_owned(),
            value,
            denominator,
        });
    }
    Ok(bars)
}

pub(super) fn analytics_location_chart_data(
    rows: &[String],
) -> Result<Vec<AnalyticsChartBar>, String> {
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Location coverage · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "location coverage report has no denominator".to_owned())?;
    let mut bars = Vec::new();
    for row in rows {
        let Some(value) = row.strip_prefix("Location · ") else {
            continue;
        };
        let Some((label_and_count, _)) = value.split_once(" scenes (") else {
            continue;
        };
        let Some((label, count)) = label_and_count.rsplit_once(" · ") else {
            continue;
        };
        let Some((count, row_denominator)) = count.split_once('/') else {
            continue;
        };
        let (Ok(value), Ok(row_denominator)) =
            (count.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            continue;
        };
        if label.is_empty() || row_denominator != denominator {
            continue;
        }
        bars.push(AnalyticsChartBar {
            label: label.to_owned(),
            value,
            denominator,
        });
    }
    if let Some((count, row_denominator)) = rows
        .iter()
        .find_map(|row| row.strip_prefix("No-location scenes · ")?.split_once('/'))
    {
        let (Ok(value), Ok(row_denominator)) =
            (count.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            return Ok(bars);
        };
        if row_denominator == denominator {
            bars.push(AnalyticsChartBar {
                label: "No location assigned".into(),
                value,
                denominator,
            });
        }
    }
    Ok(bars)
}

pub(super) fn analytics_pov_chart_data(rows: &[String]) -> Result<Vec<AnalyticsChartBar>, String> {
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("POV distribution · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "POV distribution report has no denominator".to_owned())?;
    let mut bars = Vec::new();
    for row in rows {
        let (label, count) = row
            .strip_prefix("POV · ")
            .and_then(|value| {
                let (label, count_and_rest) = value.rsplit_once(" · ")?;
                let count = count_and_rest.split(" scenes (").next()?;
                Some((label, count))
            })
            .or_else(|| {
                let value = row.strip_prefix("No recorded POV · ")?;
                Some(("No recorded POV", value.split(" scenes (").next()?))
            })
            .unwrap_or_default();
        if label.is_empty() {
            continue;
        }
        let Some((count, row_denominator)) = count.split_once('/') else {
            continue;
        };
        let (Ok(value), Ok(row_denominator)) =
            (count.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            continue;
        };
        if row_denominator != denominator {
            continue;
        }
        bars.push(AnalyticsChartBar {
            label: label.to_owned(),
            value,
            denominator,
        });
    }
    Ok(bars)
}

pub(super) fn analytics_scene_purpose_chart_data(
    rows: &[String],
) -> Result<Vec<AnalyticsChartBar>, String> {
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Scene purpose coverage · ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "scene purpose report has no denominator".to_owned())?;
    let mut bars = Vec::new();
    for row in rows {
        let Some(value) = row.strip_prefix("Scene purpose · ") else {
            continue;
        };
        let Some((label_and_count, _)) = value.split_once(" scenes (") else {
            continue;
        };
        let Some((label, count)) = label_and_count.rsplit_once(" · ") else {
            continue;
        };
        let Some((count, row_denominator)) = count.split_once('/') else {
            continue;
        };
        let (Ok(value), Ok(row_denominator)) =
            (count.parse::<usize>(), row_denominator.parse::<usize>())
        else {
            continue;
        };
        if label.is_empty() || row_denominator != denominator {
            continue;
        }
        bars.push(AnalyticsChartBar {
            label: label.to_owned(),
            value,
            denominator,
        });
    }
    if let Some(count) = rows
        .iter()
        .find_map(|row| row.strip_prefix("Unspecified scene purpose · "))
        .and_then(|count| count.split(" scenes (").next())
        && let Some((count, row_denominator)) = count.split_once('/')
        && let (Ok(value), Ok(row_denominator)) =
            (count.parse::<usize>(), row_denominator.parse::<usize>())
        && row_denominator == denominator
    {
        bars.push(AnalyticsChartBar {
            label: "Unspecified".to_owned(),
            value,
            denominator,
        });
    }
    Ok(bars)
}

pub(super) fn analytics_word_budget_chart_data(rows: &[String]) -> Vec<AnalyticsBudgetChartBar> {
    rows.iter()
        .filter_map(|row| {
            let indent = row.len().saturating_sub(row.trim_start().len());
            let trimmed = row.trim_start();
            let (before_words, _) = trimmed.split_once(" words")?;
            let (label, allocation) = before_words.rsplit_once(" · ")?;
            let (actual, target) = allocation.split_once('/')?;
            let mode = if row.ends_with(" · manual") {
                "manual"
            } else if row.ends_with(" · calculated") {
                "calculated"
            } else {
                return None;
            };
            let (actual, target) = (actual.parse::<u64>().ok()?, target.parse::<u64>().ok()?);
            if target == 0 {
                return None;
            }
            Some(AnalyticsBudgetChartBar {
                label: label.to_owned(),
                depth: indent / 2,
                actual,
                target,
                mode: mode.to_owned(),
            })
        })
        .collect()
}

pub(super) fn escape_analytics_xml(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        escaped.push_str(match character {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&apos;",
            _ => {
                escaped.push(character);
                continue;
            }
        });
    }
    escaped
}

pub(super) fn analytics_status_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_status_chart_data(rows)?;
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Scene status · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "scene status report has no denominator".to_owned())?;
    let height = 112usize.saturating_add(bars.len().saturating_mul(42));
    let max_value = bars.iter().map(|bar| bar.value).max().unwrap_or_default();
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 {height}\" role=\"img\" aria-labelledby=\"title description\">\n<title id=\"title\">Scene status distribution</title>\n<desc id=\"description\">Scene counts grouped by status. Each percentage uses all {denominator} manuscript scenes as its denominator.</desc>\n<style>text{{font-family:system-ui,sans-serif;fill:#20242a}}.muted{{fill:#555}}.bar{{fill:#3978b8}}.track{{fill:#e5eaf0}}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n<text x=\"28\" y=\"38\" font-size=\"24\" font-weight=\"700\">Scene status distribution</text>\n<text x=\"28\" y=\"66\" class=\"muted\" font-size=\"14\">Denominator: {denominator} manuscript scenes</text>\n"
    );
    if bars.is_empty() {
        svg.push_str("<text x=\"28\" y=\"100\" font-size=\"16\">No scenes are available for classification.</text>\n");
    }
    for (index, bar) in bars.iter().enumerate() {
        let y = 104 + index * 42;
        let width = bar
            .value
            .saturating_mul(460)
            .checked_div(max_value)
            .unwrap_or_default();
        let percent = if bar.denominator == 0 {
            "n/a".to_owned()
        } else {
            format!("{:.1}%", bar.value as f64 * 100.0 / bar.denominator as f64)
        };
        let label = escape_analytics_xml(&bar.label);
        svg.push_str(&format!(
            "<g><title>{label}: {}/{}, {percent}</title><text x=\"28\" y=\"{}\" font-size=\"14\">{label}</text><rect class=\"track\" x=\"300\" y=\"{}\" width=\"460\" height=\"20\" rx=\"3\"/><rect class=\"bar\" x=\"300\" y=\"{}\" width=\"{width}\" height=\"20\" rx=\"3\"/><text x=\"775\" y=\"{}\" font-size=\"14\">{}/{}, {percent}</text></g>\n",
            bar.value, bar.denominator, y + 15, y, y, y + 15, bar.value, bar.denominator
        ));
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

pub(super) fn analytics_association_chart_svg(
    title: &str,
    description: &str,
    denominator_label: &str,
    empty_message: &str,
    bars: &[AnalyticsChartBar],
) -> String {
    let height = 130usize.saturating_add(bars.len().saturating_mul(42));
    let max_value = bars.iter().map(|bar| bar.value).max().unwrap_or_default();
    let title = escape_analytics_xml(title);
    let description = escape_analytics_xml(description);
    let denominator_label = escape_analytics_xml(denominator_label);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 {height}\" role=\"img\" aria-labelledby=\"title description\">\n<title id=\"title\">{title}</title>\n<desc id=\"description\">{description}</desc>\n<style>text{{font-family:system-ui,sans-serif;fill:#20242a}}.muted{{fill:#555}}.bar{{fill:#3978b8}}.track{{fill:#e5eaf0}}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n<text x=\"28\" y=\"38\" font-size=\"24\" font-weight=\"700\">{title}</text>\n<text x=\"28\" y=\"66\" class=\"muted\" font-size=\"14\">{denominator_label}</text>\n"
    );
    if bars.is_empty() {
        svg.push_str(&format!(
            "<text x=\"28\" y=\"100\" font-size=\"16\">{}</text>\n",
            escape_analytics_xml(empty_message)
        ));
    }
    for (index, bar) in bars.iter().enumerate() {
        let y = 104 + index * 42;
        let width = bar
            .value
            .saturating_mul(460)
            .checked_div(max_value)
            .unwrap_or_default();
        let percent = if bar.denominator == 0 {
            "n/a".to_owned()
        } else {
            format!("{:.1}%", bar.value as f64 * 100.0 / bar.denominator as f64)
        };
        let label = escape_analytics_xml(&bar.label);
        svg.push_str(&format!(
            "<g><title>{label}: {}/{}, {percent}</title><text x=\"28\" y=\"{}\" font-size=\"14\">{label}</text><rect class=\"track\" x=\"300\" y=\"{}\" width=\"460\" height=\"20\" rx=\"3\"/><rect class=\"bar\" x=\"300\" y=\"{}\" width=\"{width}\" height=\"20\" rx=\"3\"/><text x=\"775\" y=\"{}\" font-size=\"14\">{}/{}, {percent}</text></g>\n",
            bar.value, bar.denominator, y + 15, y, y, y + 15, bar.value, bar.denominator
        ));
    }
    svg.push_str("</svg>\n");
    svg
}

pub(super) fn analytics_plotline_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_plotline_chart_data(rows)?;
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Plotline coverage · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "plotline coverage report has no denominator".to_owned())?;
    Ok(analytics_association_chart_svg(
        "Plotline scene coverage",
        &format!(
            "Scene counts associated with each plotline. Plotline associations overlap, so percentages may sum above 100 percent. Each percentage uses all {denominator} manuscript scenes as its denominator."
        ),
        &format!("Denominator: {denominator} manuscript scenes · Associations overlap"),
        "No plotlines are defined.",
        &bars,
    ))
}

pub(super) fn analytics_character_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_character_chart_data(rows)?;
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Character coverage · ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "character coverage report has no denominator".to_owned())?;
    Ok(analytics_association_chart_svg(
        "Character scene coverage",
        &format!(
            "Scene counts associated with each character. Character associations overlap, so percentages may sum above 100 percent. Each percentage uses all {denominator} manuscript scenes as its denominator."
        ),
        &format!("Denominator: {denominator} manuscript scenes · Associations overlap"),
        "No characters are defined.",
        &bars,
    ))
}

pub(super) fn analytics_location_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_location_chart_data(rows)?;
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Location coverage · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "location coverage report has no denominator".to_owned())?;
    Ok(analytics_association_chart_svg(
        "Location scene coverage",
        &format!(
            "Scene counts associated with each location. A scene can use multiple locations, so location percentages can overlap. No location assigned is shown separately. Each percentage uses all {denominator} manuscript scenes as its denominator."
        ),
        &format!("Denominator: {denominator} manuscript scenes · Location assignments can overlap"),
        "No locations or locationless scenes are defined.",
        &bars,
    ))
}

pub(super) fn analytics_pov_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_pov_chart_data(rows)?;
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("POV distribution · denominator ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "POV distribution report has no denominator".to_owned())?;
    Ok(analytics_association_chart_svg(
        "Point-of-view scene distribution",
        &format!(
            "Scene counts assigned to each point-of-view character. POV assignments may overlap when a scene has multiple POV characters. No recorded POV is shown separately. Each percentage uses all {denominator} manuscript scenes as its denominator."
        ),
        &format!("Denominator: {denominator} manuscript scenes · POV assignments can overlap"),
        "No POV assignments are available.",
        &bars,
    ))
}

pub(super) fn analytics_scene_purpose_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_scene_purpose_chart_data(rows)?;
    let denominator = rows
        .iter()
        .find_map(|row| {
            row.strip_prefix("Scene purpose coverage · ")
                .and_then(|tail| tail.split_whitespace().next())
                .and_then(|value| value.parse::<usize>().ok())
        })
        .ok_or_else(|| "scene purpose report has no denominator".to_owned())?;
    Ok(analytics_association_chart_svg(
        "Scene purpose distribution",
        &format!(
            "Scene counts grouped by recorded purpose. Each scene has at most one purpose, so categories do not overlap. Unspecified scenes are shown separately. Each percentage uses all {denominator} active manuscript scenes as its denominator."
        ),
        &format!("Denominator: {denominator} active manuscript scenes · One purpose per scene"),
        "No scenes are available for classification.",
        &bars,
    ))
}

pub(super) fn analytics_word_budget_chart_svg(rows: &[String]) -> Result<String, String> {
    let bars = analytics_word_budget_chart_data(rows);
    let height = 138usize.saturating_add(bars.len().saturating_mul(48));
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1050 {height}\" role=\"img\" aria-labelledby=\"title description\">\n<title id=\"title\">Actual versus planned manuscript words</title>\n<desc id=\"description\">Hierarchical rows compare actual words with positive manual or calculated targets. Each progress bar uses that row's own target; unallocated rows are omitted.</desc>\n<style>text{{font-family:system-ui,sans-serif;fill:#20242a}}.muted{{fill:#555}}.actual{{fill:#3978b8}}.track{{fill:#e5eaf0}}.over{{fill:#c35435}}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n<text x=\"28\" y=\"38\" font-size=\"24\" font-weight=\"700\">Actual versus planned manuscript words</text>\n<text x=\"28\" y=\"66\" class=\"muted\" font-size=\"14\">Actual / target words · blue is within target · red is over target · manual and calculated allocations shown</text>\n"
    );
    if bars.is_empty() {
        svg.push_str(
            "<text x=\"28\" y=\"105\" font-size=\"16\">No positive word-budget targets are available.</text>\n",
        );
    }
    for (index, bar) in bars.iter().enumerate() {
        let y = 100 + index * 48;
        let x = 28 + bar.depth.min(8) * 16;
        let width = bar
            .actual
            .min(bar.target)
            .saturating_mul(430)
            .checked_div(bar.target)
            .unwrap_or_default();
        let percent = analytics_percentage(u128::from(bar.actual), u128::from(bar.target));
        let over = bar.actual > bar.target;
        let label = escape_analytics_xml(&bar.label);
        let class = if over { "over" } else { "actual" };
        let over_label = if over {
            format!(" · {} words over", bar.actual - bar.target)
        } else {
            String::new()
        };
        svg.push_str(&format!(
            "<g><title>{label}: {} / {} words, {percent}, {}{over_label}</title><text x=\"{x}\" y=\"{}\" font-size=\"13\">{label}</text><rect class=\"track\" x=\"430\" y=\"{}\" width=\"430\" height=\"20\" rx=\"3\"/><rect class=\"{class}\" x=\"430\" y=\"{}\" width=\"{width}\" height=\"20\" rx=\"3\"/><text x=\"875\" y=\"{}\" font-size=\"13\">{} / {} · {percent} · {}</text></g>\n",
            bar.actual, bar.target, bar.mode, y + 15, y, y, y + 15, bar.actual, bar.target, bar.mode
        ));
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

pub(super) fn analytics_custom_report_svg(
    definition: &story_analysis::report_builder::ReportDefinition,
    results: &[story_analysis::report_builder::ReportResult],
) -> Result<String, String> {
    if results.is_empty() {
        return Err("custom report has no result rows to export".into());
    }
    let height = 96_u32.saturating_add((results.len() as u32).saturating_mul(34));
    let max_value = results
        .iter()
        .map(|result| result.value)
        .max()
        .unwrap_or(1)
        .max(1);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 {height}\" role=\"img\" aria-labelledby=\"title description\">\n<title id=\"title\">{}</title>\n<desc id=\"description\">{} grouped by {}, measured as {}</desc>\n<style>text{{font-family:system-ui,sans-serif;fill:#172033}}.track{{fill:#e2e8f0}}.value{{fill:#2563eb}}</style>\n<text x=\"24\" y=\"34\" font-size=\"20\" font-weight=\"bold\">{}</text>\n<text x=\"24\" y=\"58\" font-size=\"13\">{} · {} · {} result row(s)</text>\n",
        escape_analytics_xml(&definition.name),
        escape_analytics_xml(&format!("{} results", definition.name)),
        escape_analytics_xml(report_dimension_label(definition.group_by)),
        escape_analytics_xml(report_measure_label(definition.measure)),
        escape_analytics_xml(&definition.name),
        escape_analytics_xml(report_dimension_label(definition.group_by)),
        escape_analytics_xml(report_measure_label(definition.measure)),
        results.len(),
    );
    for (index, result) in results.iter().enumerate() {
        let label = result.cross_tab_label.as_ref().map_or_else(
            || result.label.clone(),
            |cross| format!("{} × {cross}", result.label),
        );
        let y = 82_u32.saturating_add((index as u32).saturating_mul(34));
        let width = (500_u128 * u128::from(result.value) / u128::from(max_value)) as u32;
        let percent = result
            .percent
            .map_or_else(|| "n/a".to_owned(), |value| format!("{value}%"));
        let overlap = if result.overlapping {
            " · overlapping"
        } else {
            ""
        };
        svg.push_str(&format!(
            "<g><title>{}: {} / {} · {}{overlap}</title><text x=\"24\" y=\"{}\" font-size=\"13\">{}</text><rect class=\"track\" x=\"430\" y=\"{}\" width=\"500\" height=\"18\" rx=\"3\"/><rect class=\"value\" x=\"430\" y=\"{}\" width=\"{width}\" height=\"18\" rx=\"3\"/><text x=\"24\" y=\"{}\" font-size=\"12\" fill=\"#475569\">{} / {} · {percent}{overlap}</text></g>\n",
            escape_analytics_xml(&label),
            result.value,
            result.denominator,
            percent,
            y + 13,
            escape_analytics_xml(&label),
            y,
            y,
            y + 29,
            result.value,
            result.denominator,
        ));
    }
    svg.push_str("</svg>\n");
    Ok(svg)
}

pub(super) fn write_analytics_svg(state: &AppState) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let custom = state
        .focused_registered_pane()
        .and_then(|pane| pane.custom_analytics_report.as_ref())
        .map(|report| report.definition.clone());
    if let Some(definition) = custom {
        let data = state.analysis_data_for_report(&definition)?;
        let results = story_analysis::report_builder::run_report(&definition, &data)?;
        let report = analytics_custom_report_svg(&definition, &results)?;
        return write_analytics_text(state, "svg", &report);
    }
    let rows = analytics_scene_status_rows(&state.app);
    let report = analytics_status_chart_svg(&rows)?;
    write_analytics_text(state, "svg", &report)
}

pub(super) fn write_analytics_plotline_svg(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data = state.app.analytics_dataset()?;
    let plotlines = state
        .app
        .list_plotlines()?
        .into_iter()
        .map(|plotline| (plotline.id.to_string(), plotline.name))
        .collect::<Vec<_>>();
    let report =
        analytics_plotline_chart_svg(&analytics_plotline_coverage_rows(&data, &plotlines))?;
    write_analytics_text_with_name(state, "plotline-coverage", "svg", &report)
}

pub(super) fn write_analytics_character_svg(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data = state.app.analytics_dataset()?;
    let characters = state
        .app
        .list_characters()?
        .into_iter()
        .map(|character| (character.id.to_string(), character.name))
        .collect::<Vec<_>>();
    let report =
        analytics_character_chart_svg(&analytics_character_coverage_rows(&data, &characters))?;
    write_analytics_text_with_name(state, "character-coverage", "svg", &report)
}

pub(super) fn write_analytics_location_svg(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data = state.app.analytics_dataset()?;
    let locations = state
        .app
        .list_locations()?
        .into_iter()
        .map(|location| (location.id.to_string(), location.name))
        .collect::<Vec<_>>();
    let report =
        analytics_location_chart_svg(&analytics_location_coverage_rows(&data, &locations))?;
    write_analytics_text_with_name(state, "location-coverage", "svg", &report)
}

pub(super) fn write_analytics_pov_svg(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let report = analytics_pov_chart_svg(&analytics_pov_distribution_rows(
        &state.app.analytics_dataset()?,
    ))?;
    write_analytics_text_with_name(state, "pov-distribution", "svg", &report)
}

pub(super) fn write_analytics_word_budget_svg(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let rows = analytics_word_budget_export_rows(state)?;
    let report = analytics_word_budget_chart_svg(&rows)?;
    write_analytics_text_with_name(state, "word-budget", "svg", &report)
}

pub(super) fn write_analytics_scene_purpose_svg(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let data = state.app.analytics_dataset()?;
    let report =
        analytics_scene_purpose_chart_svg(&analytics_scene_purpose_rows(&state.app, &data))?;
    write_analytics_text_with_name(state, "scene-purpose", "svg", &report)
}

pub(super) fn analytics_word_budget_export_rows(
    state: &AppState,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut scenes = state.app.analytics_dataset()?;
    for scene in &mut scenes {
        let id = uuid::Uuid::parse_str(&scene.scene_id)?;
        scene.actual_words = state.displayed_scene_words(SceneId(id), scene.actual_words);
    }
    let mut units = state.app.list_content_units(false)?;
    for unit in &mut units {
        unit.actual_words = state.displayed_content_unit_words(unit);
    }
    Ok(analytics_hierarchical_word_budget_rows(
        &state.app, &scenes, &units,
    ))
}

pub(super) fn write_analytics_csv(state: &AppState) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let sections = analytics_sections(&workspace_items(state));
    let exports = state.app.project_root().join("exports");
    fs::create_dir_all(&exports)?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let relative = PathBuf::from("exports").join(format!("analysis-report-{timestamp}.csv"));
    let destination = state.app.project_root().join(&relative);
    if destination.exists() {
        return Err(format!(
            "refusing to overwrite existing report {}",
            destination.display()
        )
        .into());
    }

    let mut temporary = tempfile::NamedTempFile::new_in(&exports)?;
    use std::io::Write;
    writeln!(temporary, "Category,Result")?;
    for (category, rows) in sections {
        for row in rows {
            writeln!(
                temporary,
                "{},{}",
                csv_escape_field(&category),
                csv_escape_field(&row)
            )?;
        }
    }
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(&destination)?;
    fs::File::open(&exports)?.sync_all()?;
    Ok(relative)
}

pub(super) fn write_analytics_tsv(state: &AppState) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let sections = analytics_sections(&workspace_items(state));
    let exports = state.app.project_root().join("exports");
    fs::create_dir_all(&exports)?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let relative = PathBuf::from("exports").join(format!("analysis-report-{timestamp}.tsv"));
    let destination = state.app.project_root().join(&relative);
    if destination.exists() {
        return Err(format!(
            "refusing to overwrite existing report {}",
            destination.display()
        )
        .into());
    }

    let mut temporary = tempfile::NamedTempFile::new_in(&exports)?;
    use std::io::Write;
    writeln!(temporary, "Category\tResult")?;
    for (category, rows) in sections {
        for row in rows {
            writeln!(
                temporary,
                "{}\t{}",
                tsv_escape_field(&category),
                tsv_escape_field(&row)
            )?;
        }
    }
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(&destination)?;
    fs::File::open(&exports)?.sync_all()?;
    Ok(relative)
}

pub(super) fn write_analytics_text(
    state: &AppState,
    extension: &str,
    contents: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    write_analytics_text_with_name(state, "report", extension, contents)
}

pub(super) fn write_analytics_text_with_name(
    state: &AppState,
    name: &str,
    extension: &str,
    contents: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let exports = state.app.project_root().join("exports");
    fs::create_dir_all(&exports)?;
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let relative =
        PathBuf::from("exports").join(format!("analysis-{name}-{timestamp}.{extension}"));
    let destination = state.app.project_root().join(&relative);
    if destination.exists() {
        return Err(format!(
            "refusing to overwrite existing report {}",
            destination.display()
        )
        .into());
    }
    let mut temporary = tempfile::NamedTempFile::new_in(&exports)?;
    use std::io::Write;
    temporary.write_all(contents.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(&destination)?;
    fs::File::open(&exports)?.sync_all()?;
    Ok(relative)
}

pub(super) fn write_analytics_markdown(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut report = String::from("# WIDE Analysis Report\n\n");
    for (category, rows) in analytics_sections(&workspace_items(state)) {
        report.push_str("## ");
        report.push_str(&category);
        report.push_str("\n\n");
        for row in rows {
            report.push_str("- ");
            report.push_str(&row.replace('\n', "\n  "));
            report.push('\n');
        }
        report.push('\n');
    }
    write_analytics_text(state, "md", &report)
}

pub(super) fn write_analytics_plain_text(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut report = String::from("WIDE Analysis Report\n====================\n\n");
    for (category, rows) in analytics_sections(&workspace_items(state)) {
        report.push_str(&category);
        report.push('\n');
        report.push_str(&"-".repeat(category.chars().count().max(1)));
        report.push('\n');
        for row in rows {
            report.push_str("  ");
            report.push_str(&row.replace('\n', "\n  "));
            report.push('\n');
        }
        report.push('\n');
    }
    write_analytics_text(state, "txt", &report)
}

pub(super) fn escape_analytics_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        escaped.push_str(match character {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' => "&gt;",
            '"' => "&quot;",
            '\'' => "&#39;",
            '\n' => "<br>",
            _ => {
                escaped.push(character);
                continue;
            }
        });
    }
    escaped
}

pub(super) fn write_analytics_html(
    state: &AppState,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let language = state.app.get_project()?.language_code;
    let mut report = format!(
        "<!doctype html>\n<html lang=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>WIDE Analysis Report</title></head><body><main><h1>WIDE Analysis Report</h1>\n",
        escape_analytics_html(&language)
    );
    for (category, rows) in analytics_sections(&workspace_items(state)) {
        report.push_str("<section><h2>");
        report.push_str(&escape_analytics_html(&category));
        report.push_str("</h2><ul>\n");
        for row in rows {
            report.push_str("<li>");
            report.push_str(&escape_analytics_html(&row));
            report.push_str("</li>\n");
        }
        report.push_str("</ul></section>\n");
    }
    report.push_str("</main></body></html>\n");
    write_analytics_text(state, "html", &report)
}
