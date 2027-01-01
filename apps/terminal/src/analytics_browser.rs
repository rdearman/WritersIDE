//! Author-facing Analysis browser projection and terminal rendering.

use super::*;

/// Group the deterministic report rows into the author-facing analysis
/// browser. The report calculations remain the source of truth; this is only
/// a navigable projection over their output.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AnalyticsSubsection {
    pub(super) title: String,
    pub(super) rows: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct AnalyticsNavigationEntry {
    pub(super) category_index: usize,
    pub(super) subsection_index: Option<usize>,
    pub(super) label: String,
}

pub(super) fn analytics_sections(rows: &[String]) -> Vec<(String, Vec<String>)> {
    let mut grouped = BTreeMap::<&'static str, Vec<String>>::new();
    let mut current = "Overview";
    for row in rows {
        let row_start = row.trim_start();
        let category = if row_start.starts_with("Scene status")
            || row_start.starts_with("Status ·")
            || row_start.starts_with("Publication inclusion")
            || row_start.starts_with("Prose-document inclusion")
            || row_start.starts_with("Included scenes ·")
            || row_start.starts_with("Excluded scenes ·")
            || row_start.starts_with("Document source · Prose document ·")
        {
            "Scene status"
        } else if row_start.starts_with("POV distribution")
            || row_start.starts_with("POV ·")
            || row_start.starts_with("No recorded POV")
        {
            "Point of view"
        } else if row_start.starts_with("Character conflict analysis")
            || row_start.starts_with("Character conflict ·")
            || row_start.starts_with("Internal conflict ·")
            || row_start.starts_with("External conflict ·")
            || row_start.starts_with("Characters without recorded conflict")
        {
            "Conflict Analysis"
        } else if row_start.starts_with("Continuity")
            || row_start.starts_with("Event order ·")
            || row_start.starts_with("Location rule ·")
            || row_start.starts_with("Character chronology ·")
        {
            "Continuity"
        } else if row_start.starts_with("Character")
            || row_start.starts_with("Parallel character events")
            || row_start.starts_with("Character event lane ·")
            || row_start.starts_with("Heatmap ·")
            || row_start.starts_with("Interaction ·")
            || row_start.starts_with("First/last appearance ·")
            || row_start.starts_with("Longest absence ·")
            || row_start.starts_with("No recorded appearance ·")
            || row_start.starts_with("Mentioned only ·")
            || row_start.starts_with("Appearance ·")
            || row_start.starts_with("Longest gap ·")
            || row_start.starts_with("No presence ·")
            || row_start.starts_with("mentioned only ·")
            || row_start.starts_with("No-character scenes")
        {
            "Characters"
        } else if row_start.starts_with("Location coverage")
            || row_start.starts_with("Location ·")
            || row_start.starts_with("No-location scenes")
            || row_start.starts_with("Within-scene ·")
            || row_start.starts_with("Between scenes ·")
            || row_start.starts_with("Unassigned endpoints ·")
            || row_start.starts_with("Within ·")
            || row_start.starts_with("Between ·")
        {
            "Locations"
        } else if row_start.starts_with("Plotline")
            || row_start.starts_with("Timeline lane ·")
            || row_start.starts_with("Timeline scene ·")
            || row_start.starts_with("Unassigned ·")
            || row_start.starts_with("Associated-word totals")
            || row_start.starts_with("Subplot gaps")
            || row_start.starts_with("Gap ·")
        {
            "Plots and subplots"
        } else if row_start.starts_with("Chronology") {
            "Chronology"
        } else if row_start.starts_with("Manuscript heading hierarchy")
            || row_start.starts_with("Heading level ·")
            || row_start.starts_with("Heading ·")
            || row_start.starts_with("Potential heading level skip ·")
            || row_start.starts_with("No heading markup ·")
            || row_start.starts_with("Heading document ·")
        {
            "Structural Analysis"
        } else if row_start.starts_with("Figures and objects")
            || row_start.starts_with("Embedded images")
            || row_start.starts_with("Image alt text")
            || row_start.starts_with("Missing image alt text")
            || row_start.starts_with("Markdown tables")
            || row_start.starts_with("Equation analysis")
        {
            "Figures and Objects"
        } else if row_start.starts_with("Topics and themes")
            || row_start.starts_with("Topic/theme category")
        {
            "Topics and Themes"
        } else if row_start.starts_with("Content composition")
            || row_start.starts_with("Composition category")
        {
            "Content Composition"
        } else if row_start.starts_with("Custom metadata")
            || row_start.starts_with("Required metadata completeness")
            || row_start.starts_with("Required field ·")
            || row_start.starts_with("Missing required metadata ·")
        {
            "Custom metadata"
        } else if row_start.starts_with("Issue tracking")
            || row_start.starts_with("Issue status")
            || row_start.starts_with("Issue ·")
            || row_start.starts_with("Unlinked issue")
        {
            "Issues"
        } else if row_start.starts_with("Research coverage")
            || row_start.starts_with("Evidence citation coverage")
            || row_start.starts_with("Research item ·")
            || row_start.starts_with("Unused research")
            || row_start.starts_with("Uncited scenes")
        {
            "Research Coverage"
        } else if row_start.starts_with("Linguistic analysis")
            || row_start.starts_with("Lexical diversity")
            || row_start.starts_with("Selection readability")
            || row_start.starts_with("Selection detail")
            || row_start.starts_with("Selection scope")
            || row_start.starts_with("Selection source")
            || row_start.starts_with("Document readability")
            || row_start.starts_with("Document detail")
            || row_start.starts_with("Document source")
            || row_start.starts_with("Chapter readability")
            || row_start.starts_with("Chapter detail")
            || row_start.starts_with("Chapter source")
            || row_start.starts_with("Readability ·")
            || row_start.starts_with("Linguistic method ·")
        {
            "Linguistic Analysis"
        } else if row_start.starts_with("Chapter")
            || row_start.starts_with("Section")
            || row_start.starts_with("Part ")
            || row_start.starts_with("Scene purpose coverage")
            || row_start.starts_with("Scene purpose ·")
            || row_start.starts_with("Unspecified scene purpose")
            || row_start.starts_with("Scene length")
            || row_start.starts_with("Mean ·")
            || row_start.starts_with("Median ·")
            || row_start.starts_with("Shortest scene ·")
            || row_start.starts_with("Longest scene ·")
            || row_start.starts_with("Empty scenes ·")
            || row_start.starts_with("Book ·")
            || row_start.starts_with("Budget")
            || row_start.starts_with("Hierarchical word budget")
        {
            "Structure & budgets"
        } else if row_start.starts_with("Writing")
            || row_start.starts_with("Coverage ")
            || row_start.starts_with("No custom writing")
            || row_start.starts_with("Daily ")
            || row_start.starts_with("Challenge")
            || row_start.starts_with("Hall of Shame")
            || row_start.starts_with("Session")
            || row_start.starts_with("Streak")
        {
            "Writing activity"
        } else if row_start.starts_with("Manuscript progress")
            || row_start.starts_with("Budget preview")
            || row_start.starts_with("Budget suggestion")
            || row_start.ends_with("scenes")
            || row_start.ends_with("characters")
            || row_start.ends_with("plotlines")
        {
            "Overview"
        } else {
            current
        };
        current = category;
        grouped.entry(category).or_default().push(row.clone());
    }

    [
        "Overview",
        "Scene status",
        "Point of view",
        "Characters",
        "Conflict Analysis",
        "Locations",
        "Plots and subplots",
        "Structure & budgets",
        "Structural Analysis",
        "Custom metadata",
        "Issues",
        "Research Coverage",
        "Chronology",
        "Continuity",
        "Writing activity",
        "Linguistic Analysis",
        "Content Composition",
        "Topics and Themes",
        "Figures and Objects",
    ]
    .into_iter()
    .filter_map(|category| {
        grouped
            .remove(category)
            .map(|items| (category.to_owned(), items))
    })
    .collect()
}

pub(super) fn analytics_subsections(category: &str, rows: &[String]) -> Vec<AnalyticsSubsection> {
    let mut groups = Vec::<AnalyticsSubsection>::new();
    let mut current = match category {
        "Scene status" => "Status counts",
        "Point of view" => "POV distribution",
        "Characters" | "Locations" => "Coverage",
        "Conflict Analysis" => "Recorded character profiles",
        "Plots and subplots" => "Plotline coverage",
        "Structure & budgets" => "Structural distribution",
        "Structural Analysis" => "Heading hierarchy",
        "Custom metadata" => "Field coverage",
        "Issues" => "Status distribution",
        "Research Coverage" => "Evidence coverage",
        "Content Composition" => "Category coverage",
        "Topics and Themes" => "Topic and theme coverage",
        "Figures and Objects" => "Figure and table inventory",
        "Chronology" => "Chronology findings",
        "Continuity" => "Recorded assertions",
        "Writing activity" => "Writing progress",
        _ => "Manuscript overview",
    };
    for row in rows {
        let trimmed = row.trim_start();
        let next = match category {
            "Scene status"
                if trimmed.starts_with("Publication inclusion")
                    || trimmed.starts_with("Prose-document inclusion")
                    || trimmed.starts_with("Included scenes ·")
                    || trimmed.starts_with("Excluded scenes ·")
                    || (trimmed.starts_with("Scene ·") && current == "Publication inclusion")
                    || (trimmed.starts_with("Document source · Prose document ·")
                        && current == "Publication inclusion") =>
            {
                "Publication inclusion"
            }
            "Continuity" if trimmed.starts_with("Location rule ·") => "Location incompatibilities",
            "Continuity" if trimmed.starts_with("Continuity scene ·") => {
                let row_index = rows.iter().position(|row| row == trimmed).unwrap_or(0);
                match rows[..row_index].iter().rev().find(|row| {
                    row.starts_with("Character chronology ·") || row.starts_with("Location rule ·")
                }) {
                    Some(row) if row.starts_with("Character chronology ·") => {
                        "Character interval overlaps"
                    }
                    _ => "Location incompatibilities",
                }
            }
            "Continuity" if trimmed.starts_with("Character chronology ·") => {
                "Character interval overlaps"
            }
            "Continuity"
                if trimmed.starts_with("Event order ·")
                    || trimmed.starts_with("Event ·")
                    || trimmed.starts_with("  Evidence ·") =>
            {
                "Event dependencies"
            }
            "Structural Analysis" => "Heading hierarchy",
            "Conflict Analysis"
                if trimmed.starts_with("Character conflict analysis")
                    || trimmed.starts_with("Character conflict ·")
                    || trimmed.starts_with("Characters without recorded conflict") =>
            {
                "Character conflict coverage"
            }
            "Conflict Analysis"
                if trimmed.starts_with("Internal conflict ·")
                    || trimmed.starts_with("External conflict ·")
                    || trimmed.starts_with("Scene ·") =>
            {
                "Recorded conflict details"
            }
            "Conflict Analysis" => "Recorded character profiles",
            "Characters"
                if trimmed.starts_with("Character appearance heatmap")
                    || trimmed.starts_with("Heatmap ·") =>
            {
                "Scene participation"
            }
            "Characters"
                if trimmed.starts_with("Character interactions")
                    || trimmed.starts_with("Interaction ·")
                    || trimmed.starts_with("Shared scene ·") =>
            {
                "Interactions"
            }
            "Characters"
                if trimmed.starts_with("Character timeline")
                    || trimmed.starts_with("Parallel character events")
                    || trimmed.starts_with("Character event lane ·")
                    || (current == "Timeline"
                        && trimmed.starts_with("Character timeline scene ·"))
                    || (current == "Timeline"
                        && (trimmed.starts_with("Event ·")
                            || trimmed.starts_with("Interval ·")
                            || trimmed.starts_with("No linked manuscript scene")))
                    || trimmed.starts_with("Mentioned-only links")
                    || trimmed.starts_with("First/last appearance ·")
                    || trimmed.starts_with("Longest absence ·")
                    || trimmed.starts_with("No recorded appearance ·")
                    || trimmed.starts_with("Mentioned only ·")
                    || trimmed.starts_with("Appearance ·")
                    || trimmed.starts_with("Longest gap ·")
                    || trimmed.starts_with("No presence ·")
                    || trimmed.starts_with("mentioned only ·")
                    || trimmed.starts_with("First:")
                    || trimmed.starts_with("Last:")
                    || trimmed.starts_with("Between:")
                    || trimmed.starts_with("Scene ·") =>
            {
                "Timeline"
            }
            "Characters" => "Coverage",
            "Locations"
                if trimmed.starts_with("Location transitions")
                    || trimmed.starts_with("Within-scene ·")
                    || trimmed.starts_with("Between scenes ·")
                    || trimmed.starts_with("Unassigned endpoints ·")
                    || trimmed.starts_with("Within ·")
                    || trimmed.starts_with("Between ·")
                    || (trimmed.starts_with("Scene ·") && current == "Transitions") =>
            {
                "Transitions"
            }
            "Locations" => "Location coverage",
            "Plots and subplots"
                if trimmed.starts_with("Plotline timeline lanes")
                    || trimmed.starts_with("Timeline lane ·")
                    || trimmed.starts_with("Timeline scene ·") =>
            {
                "Timeline lanes"
            }
            "Plots and subplots"
                if trimmed.starts_with("Plotline progression")
                    || trimmed.starts_with("Plotline in ")
                    || trimmed.starts_with("Plotline absent from") =>
            {
                "Outline progression"
            }
            "Plots and subplots"
                if trimmed.starts_with("Scene ·") && current == "Outline progression" =>
            {
                "Outline progression"
            }
            "Plots and subplots"
                if trimmed.starts_with("Subplot gaps") || trimmed.starts_with("Gap ·") =>
            {
                "Progression gaps"
            }
            "Plots and subplots" => "Plotline coverage",
            "Structure & budgets"
                if trimmed.starts_with("Scene length")
                    || trimmed.starts_with("Mean ·")
                    || trimmed.starts_with("Median ·")
                    || trimmed.starts_with("Shortest scene ·")
                    || trimmed.starts_with("Longest scene ·")
                    || trimmed.starts_with("Empty scenes ·") =>
            {
                "Scene lengths"
            }
            "Structure & budgets"
                if trimmed.starts_with("Hierarchical word budget")
                    || trimmed.starts_with("Book ·")
                    || trimmed.starts_with("Budget") =>
            {
                "Word budgets"
            }
            "Structure & budgets" if current == "Word budgets" && row.starts_with(' ') => {
                "Word budgets"
            }
            "Structure & budgets"
                if trimmed.starts_with("Scene purpose coverage")
                    || trimmed.starts_with("Scene purpose ·")
                    || trimmed.starts_with("Unspecified scene purpose")
                    || (trimmed.starts_with("Scene ·") && current == "Scene purpose") =>
            {
                "Scene purpose"
            }
            "Issues" if trimmed.starts_with("Scene ·") && current == "Issue records" => {
                "Issue records"
            }
            "Structure & budgets" => "Structural distribution",
            "Writing activity"
                if trimmed.starts_with("Session")
                    || trimmed.starts_with("Daily ")
                    || trimmed.starts_with("Challenge")
                    || trimmed.starts_with("Hall of Shame")
                    || trimmed.starts_with("Streak")
                    || trimmed.starts_with("Writing streak") =>
            {
                "Writing sessions"
            }
            "Writing activity" if trimmed.starts_with("Coverage ") => "Writing progress",
            "Writing activity" => "Writing progress",
            "Linguistic Analysis" if trimmed.starts_with("Linguistic method ·") => {
                "Method and scope"
            }
            "Linguistic Analysis" if trimmed.starts_with("Lexical diversity") => {
                "Lexical diversity"
            }
            "Linguistic Analysis"
                if trimmed.starts_with("Selection readability")
                    || trimmed.starts_with("Selection detail")
                    || trimmed.starts_with("Selection scope")
                    || trimmed.starts_with("Selection source") =>
            {
                "Selected passage"
            }
            "Linguistic Analysis"
                if trimmed.starts_with("Document readability")
                    || trimmed.starts_with("Document detail")
                    || trimmed.starts_with("Document source")
                    || trimmed.starts_with("Chapter readability")
                    || trimmed.starts_with("Chapter detail")
                    || trimmed.starts_with("Chapter source") =>
            {
                "Document comparisons"
            }
            "Linguistic Analysis" => "Readability measures",
            "Custom metadata"
                if trimmed.starts_with("Required metadata completeness")
                    || trimmed.starts_with("Required field ·")
                    || trimmed.starts_with("Missing required metadata ·") =>
            {
                "Required fields"
            }
            "Issues" if trimmed.starts_with("Issue ·") || trimmed.starts_with("Unlinked issue") => {
                "Issue records"
            }
            "Issues" => "Status distribution",
            "Research Coverage"
                if trimmed.starts_with("Research item ·")
                    || trimmed.starts_with("Unused research") =>
            {
                "Source coverage"
            }
            "Research Coverage" if trimmed.starts_with("Uncited scenes") => "Uncited scenes",
            "Research Coverage"
                if trimmed.starts_with("Scene ·") && current == "Uncited scenes" =>
            {
                "Uncited scenes"
            }
            "Research Coverage"
                if trimmed.starts_with("Scene ·") && current == "Source coverage" =>
            {
                "Source coverage"
            }
            "Research Coverage" => "Evidence coverage",
            _ => current,
        };
        current = next;
        if groups.last().is_none_or(|group| group.title != next) {
            if let Some(group) = groups.iter_mut().find(|group| group.title == next) {
                group.rows.push(row.clone());
                continue;
            }
            groups.push(AnalyticsSubsection {
                title: next.to_owned(),
                rows: Vec::new(),
            });
        }
        groups.last_mut().unwrap().rows.push(row.clone());
    }
    groups
}

pub(super) fn analytics_navigation_entries(
    sections: &[(String, Vec<String>)],
    expanded: &BTreeSet<String>,
) -> Vec<AnalyticsNavigationEntry> {
    let mut entries = Vec::new();
    for (category_index, (category, rows)) in sections.iter().enumerate() {
        let subsections = analytics_subsections(category, rows);
        let is_expanded = expanded.contains(category);
        entries.push(AnalyticsNavigationEntry {
            category_index,
            subsection_index: None,
            label: format!("{} {category}", if is_expanded { "▾" } else { "▸" }),
        });
        if is_expanded {
            entries.extend(subsections.into_iter().enumerate().map(
                |(subsection_index, subsection)| AnalyticsNavigationEntry {
                    category_index,
                    subsection_index: Some(subsection_index),
                    label: format!("  · {}", subsection.title),
                },
            ));
        }
    }
    entries
}

pub(super) fn analytics_selected_rows(
    sections: &[(String, Vec<String>)],
    entry: Option<&AnalyticsNavigationEntry>,
) -> (String, Vec<String>) {
    let Some(entry) = entry else {
        return ("Analysis".into(), Vec::new());
    };
    let (category, rows) = &sections[entry.category_index];
    if let Some(subsection_index) = entry.subsection_index {
        let subsection = analytics_subsections(category, rows);
        if let Some(subsection) = subsection.get(subsection_index) {
            return (
                format!("{category} / {}", subsection.title),
                subsection.rows.clone(),
            );
        }
    }
    let report_count = analytics_subsections(category, rows).len();
    if report_count > 0 {
        (
            category.clone(),
            vec![format!(
                "{report_count} reports · expand the category and select a report"
            )],
        )
    } else {
        (category.clone(), rows.clone())
    }
}

pub(super) fn refresh_analytics_result_selection(state: &mut AppState) {
    let sections = analytics_sections(&workspace_items(state));
    let expanded = state
        .focused_registered_pane()
        .map(|pane| pane.analytics_expanded_categories.clone())
        .unwrap_or_default();
    let navigation = analytics_navigation_entries(&sections, &expanded);
    let (_, rows) = analytics_selected_rows(&sections, navigation.get(state.selected));
    let selected = rows.get(state.scroll).cloned();
    if let Some(pane) = state.pane_states.get_mut(state.focused_pane_id()) {
        pane.analytics_selected_result = selected;
    }
}

pub(super) fn change_analytics_expansion(state: &mut AppState, expand: bool) -> bool {
    if state.workspace != Workspace::Analytics {
        return false;
    }
    let sections = analytics_sections(&workspace_items(state));
    let expanded = state
        .focused_registered_pane()
        .map(|pane| pane.analytics_expanded_categories.clone())
        .unwrap_or_default();
    let navigation = analytics_navigation_entries(&sections, &expanded);
    let Some(entry) = navigation.get(state.selected) else {
        return true;
    };
    let category = sections[entry.category_index].0.clone();
    let mut next_selection = state.selected;
    let mut changed = false;
    let pane_id = state.focused_pane_id();
    if let Some(pane) = state.pane_states.get_mut(pane_id) {
        if expand && entry.subsection_index.is_none() {
            let has_children = !analytics_subsections(
                &sections[entry.category_index].0,
                &sections[entry.category_index].1,
            )
            .is_empty();
            changed = has_children && pane.analytics_expanded_categories.insert(category.clone());
        } else if !expand {
            changed = pane.analytics_expanded_categories.remove(&category);
            if entry.subsection_index.is_some() {
                next_selection = navigation
                    .iter()
                    .position(|candidate| {
                        candidate.category_index == entry.category_index
                            && candidate.subsection_index.is_none()
                    })
                    .unwrap_or(state.selected);
            }
        }
    }
    if changed {
        state.selected = next_selection;
        state.scroll = 0;
        refresh_analytics_result_selection(state);
        state.message = if expand {
            format!("Expanded {category} analysis reports")
        } else {
            format!("Collapsed {category} analysis reports")
        };
    }
    true
}

pub(super) fn csv_escape_field(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, ',' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

pub(super) fn tsv_escape_field(value: &str) -> String {
    if value
        .chars()
        .any(|character| matches!(character, '\t' | '"' | '\n' | '\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

pub(super) fn draw_analytics_browser(
    frame: &mut ratatui::Frame<'_>,
    area: Rect,
    report_rows: &[String],
    selected_category: usize,
    selected_result: Option<&str>,
    expanded_categories: &BTreeSet<String>,
    interaction: (usize, bool),
) {
    let (scroll, results_focused) = interaction;
    let sections = analytics_sections(report_rows);
    let navigation = analytics_navigation_entries(&sections, expanded_categories);
    let selected_category = selected_category.min(navigation.len().saturating_sub(1));
    let (result_title, rows) =
        analytics_selected_rows(&sections, navigation.get(selected_category));
    let selected_result_index = selected_result
        .and_then(|selected| rows.iter().position(|row| row == selected))
        .unwrap_or_else(|| scroll.min(rows.len().saturating_sub(1)));
    if area.width < 64 {
        let panes = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(5), Constraint::Min(1)])
            .split(area);
        let categories = navigation
            .iter()
            .map(|entry| ListItem::new(entry.label.as_str()))
            .collect::<Vec<_>>();
        let mut state = ListState::default().with_selected(
            (!categories.is_empty())
                .then_some(selected_category.min(categories.len().saturating_sub(1))),
        );
        frame.render_stateful_widget(
            List::new(categories)
                .highlight_symbol("")
                .highlight_style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
                .block(
                    Block::default()
                        .title(if results_focused {
                            "Analysis · Tab tree"
                        } else {
                            "Analysis · ↑/↓ · → expand · Tab results"
                        })
                        .borders(Borders::ALL),
                ),
            panes[0],
            &mut state,
        );
        let items = rows
            .iter()
            .map(|row| ListItem::new(row.as_str()))
            .collect::<Vec<_>>();
        let mut result_state = ListState::default()
            .with_selected((!items.is_empty()).then_some(selected_result_index));
        frame.render_stateful_widget(
            List::new(items)
                .highlight_symbol("▸ ")
                .highlight_style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
                .block(
                    Block::default()
                        .title(format!(
                            "{result_title} · {} results · Tab tree · ↑/↓ · Enter opens",
                            rows.len()
                        ))
                        .borders(Borders::ALL),
                ),
            panes[1],
            &mut result_state,
        );
        return;
    }

    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(27), Constraint::Min(1)])
        .split(area);
    let categories = navigation
        .iter()
        .map(|entry| ListItem::new(entry.label.as_str()))
        .collect::<Vec<_>>();
    let mut state = ListState::default().with_selected(
        (!categories.is_empty())
            .then_some(selected_category.min(categories.len().saturating_sub(1))),
    );
    frame.render_stateful_widget(
        List::new(categories)
            .highlight_symbol("")
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .title(if results_focused {
                        "Analysis · Tab tree"
                    } else {
                        "Analysis · ↑/↓ · → expand · Tab results"
                    })
                    .borders(Borders::ALL),
            ),
        panes[0],
        &mut state,
    );
    let items = rows
        .iter()
        .map(|row| ListItem::new(row.as_str()))
        .collect::<Vec<_>>();
    let mut result_state =
        ListState::default().with_selected((!items.is_empty()).then_some(selected_result_index));
    frame.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .title(format!(
                        "{result_title} · {} results · Tab tree · ↑/↓ · Enter opens",
                        rows.len()
                    ))
                    .borders(Borders::ALL),
            ),
        panes[1],
        &mut result_state,
    );
}

pub(super) fn analytics_result_scene_id(
    app: &WriterApp,
    row: &str,
) -> Result<Option<SceneId>, Box<dyn std::error::Error>> {
    let row = row.trim_start();
    if let Some(rest) = row.strip_prefix("Custom report Scene ·") {
        let id = rest
            .split_once('·')
            .map(|(id, _)| id.trim())
            .ok_or("custom report Scene result is missing its stable identity")?;
        return Ok(Some(SceneId(uuid::Uuid::parse_str(id)?)));
    }
    if let Some(rest) = row.strip_prefix("Timeline scene ·") {
        let (label, scene_prefix) = rest
            .rsplit_once(" · #")
            .ok_or("plotline timeline result is missing its stable scene identity")?;
        if !label.contains(" · at ") {
            return Err("plotline timeline result is missing its fictional story time".into());
        }
        let scene_prefix = scene_prefix.trim();
        if scene_prefix.len() < 8 || !scene_prefix.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("plotline timeline result has an invalid stable scene identity".into());
        }
        let matches = app
            .list_scenes(false)?
            .into_iter()
            .filter(|record| record.scene.id.to_string().starts_with(scene_prefix))
            .map(|record| record.scene.id)
            .collect::<Vec<_>>();
        return match matches.as_slice() {
            [scene] => Ok(Some(*scene)),
            [] => Err(format!(
                "No current scene matches Timeline result identity '#{scene_prefix}'"
            )
            .into()),
            _ => Err(format!(
                "Timeline result identity '#{scene_prefix}' is ambiguous; open it from the Outliner"
            )
            .into()),
        };
    }
    if let Some(rest) = row.strip_prefix("Continuity scene ·") {
        let id = rest
            .split_once('·')
            .map(|(id, _)| id.trim())
            .ok_or("continuity Scene result is missing its stable identity")?;
        return Ok(Some(SceneId(uuid::Uuid::parse_str(id)?)));
    }
    if let Some(rest) = row.strip_prefix("Character timeline scene ·") {
        let id = rest
            .split_once('·')
            .map(|(id, _)| id.trim())
            .ok_or("character Timeline Scene result is missing its stable identity")?;
        return Ok(Some(SceneId(uuid::Uuid::parse_str(id)?)));
    }
    let title = if let Some(title) = row.strip_prefix("Heatmap ·") {
        title
            .split_once('│')
            .map_or(title, |(title, _)| title)
            .trim()
    } else if let Some(title) = row
        .strip_prefix("Heading document · Scene ·")
        .or_else(|| row.strip_prefix("Document source · Scene ·"))
        .or_else(|| row.strip_prefix("Chapter source · Scene ·"))
    {
        title.trim()
    } else if let Some(title) = row
        .strip_prefix("Scene ·")
        .or_else(|| row.strip_prefix("Shared scene ·"))
    {
        title.trim()
    } else if let Some(missing) = row.strip_prefix("Missing required metadata · Scene ·") {
        missing
            .rsplit_once(" · ")
            .map_or(missing, |(title, _field)| title)
            .trim()
    } else if let Some(title) = row
        .strip_prefix("First:")
        .or_else(|| row.strip_prefix("Last:"))
    {
        title.trim()
    } else if let Some(unassigned) = row.strip_prefix("Unassigned scene ·") {
        unassigned.trim()
    } else {
        return Ok(None);
    };
    let matches = app
        .list_scenes(false)?
        .into_iter()
        .filter(|record| record.scene.title == title)
        .map(|record| record.scene.id)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [scene] => Ok(Some(*scene)),
        [] => Err(format!("No current scene matches Analysis result '{title}'").into()),
        _ => Err(format!(
            "Analysis result '{title}' matches multiple scenes; open it from the Outliner"
        )
        .into()),
    }
}

pub(super) fn analytics_result_event_id(
    app: &WriterApp,
    row: &str,
) -> Result<Option<story_core::EventId>, Box<dyn std::error::Error>> {
    let Some(rest) = row.trim_start().strip_prefix("Event ·") else {
        return Ok(None);
    };
    let id = rest
        .split_once('·')
        .map(|(id, _)| id.trim())
        .ok_or("continuity Event result is missing its stable identity")?;
    let id = story_core::EventId(uuid::Uuid::parse_str(id)?);
    if app.list_events()?.iter().any(|event| event.id == id) {
        Ok(Some(id))
    } else {
        Err(format!("Continuity event {id} no longer exists").into())
    }
}

pub(super) fn analytics_result_content_unit_id(
    app: &WriterApp,
    row: &str,
) -> Result<Option<story_core::ContentUnitId>, Box<dyn std::error::Error>> {
    let Some(title) = row
        .trim_start()
        .strip_prefix("Heading document · Prose document ·")
        .or_else(|| {
            row.trim_start()
                .strip_prefix("Document source · Prose document ·")
        })
        .or_else(|| {
            row.trim_start()
                .strip_prefix("Chapter source · Prose document ·")
        })
    else {
        return Ok(None);
    };
    let title = title.trim();
    let matches = app
        .list_content_units(false)?
        .into_iter()
        .filter(|unit| unit.title == title)
        .map(|unit| unit.id)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [unit] => Ok(Some(*unit)),
        [] => Err(format!("No current prose document matches Analysis result '{title}'").into()),
        _ => Err(format!(
            "Analysis result '{title}' matches multiple prose documents; open it from the Outliner"
        )
        .into()),
    }
}
