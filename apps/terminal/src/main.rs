#[cfg(test)]
use analytics_output::{
    AnalyticsChartBar, analytics_character_chart_data, analytics_character_chart_svg,
    analytics_custom_report_svg, analytics_location_chart_data, analytics_location_chart_svg,
    analytics_plotline_chart_data, analytics_plotline_chart_svg, analytics_pov_chart_data,
    analytics_pov_chart_svg, analytics_scene_purpose_chart_data, analytics_scene_purpose_chart_svg,
    analytics_status_chart_svg, analytics_word_budget_chart_data, analytics_word_budget_chart_svg,
    analytics_word_budget_export_rows, escape_analytics_html,
};
use analytics_output::{
    write_analytics_character_svg, write_analytics_csv, write_analytics_html,
    write_analytics_location_svg, write_analytics_markdown, write_analytics_plain_text,
    write_analytics_plotline_svg, write_analytics_pov_svg, write_analytics_scene_purpose_svg,
    write_analytics_svg, write_analytics_tsv, write_analytics_word_budget_svg,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    env, fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(unix)]
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use analytics_content_reports::{
    analytics_content_composition_rows, analytics_figures_and_tables_rows,
    analytics_heading_hierarchy_rows, analytics_pov_distribution_rows, analytics_prose_documents,
};
#[cfg(test)]
use analytics_content_reports::{
    analytics_semantic_image_alt_text, analytics_semantic_media_counts,
};
use analytics_continuity_report::analytics_continuity_rows;
use analytics_coverage_reports::{
    analytics_issue_rows, analytics_research_coverage_rows, coverage_report_rows,
    load_coverage_config, save_coverage_config,
};
use analytics_entity_reports::{
    analytics_character_conflict_rows, analytics_character_coverage_rows,
    analytics_character_timeline_rows, analytics_location_coverage_rows,
    analytics_location_transition_rows, analytics_parallel_character_event_rows,
    analytics_plotline_container_progress_rows, analytics_plotline_coverage_rows,
    analytics_plotline_timeline_lane_rows, plot_grid_rows,
};
use analytics_linguistic_reports::{
    analytics_chapter_readability_rows, analytics_document_readability_rows,
    analytics_selection_readability_rows,
};
use analytics_project_reports::{
    analytics_prose_inclusion_rows, analytics_publication_inclusion_rows,
    analytics_required_metadata_completeness_rows, analytics_result_custom_metadata_owner,
    analytics_scene_status_rows, analytics_structural_custom_metadata_rows,
    open_analytics_custom_metadata_owner,
};
use analytics_report_dialog::draw_analytics_export_picker_overlay;
use analytics_report_model::{
    ReportFilterChoice, ReportScopeChoice, analytics_percentage, cycle_report_cross_tab,
    cycle_report_dimension, cycle_report_measure, report_dimension_label, report_filter_choices,
    report_measure_label, report_scope_choices, report_scope_labels,
};
use analytics_structure_reports::{
    analytics_chapter_progress_rows, analytics_hierarchical_word_budget_rows,
    analytics_scene_length_rows, analytics_scene_purpose_rows,
};
use crossterm::{
    event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use help_rendering::{context_help_panel, draw_help_overlay};
use narrative_entity_types::{
    parse_entity, parse_participation_role, parse_story_bible_kind, parse_terminal_status,
    participation_role_label,
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
        canvas::{Canvas, Line as CanvasLine, Rectangle},
    },
};
use reference_pane::{
    compile_diagnostics_reference_text, compile_results_reference_text, decode_hex, encode_hex,
    format_location_reference, latest_compile_output, outline_reference_text, parse_compile_range,
    reading_text_display, search_reference_text, timeline_reference_text, workspace_reference_text,
};
use revision_history::{revision_hunks, revision_items};
use story_analysis::linguistic::analytics_readability_rows;
#[cfg(test)]
use story_analysis::linguistic::{
    analytics_lexical_diversity_rows, english_readability_measures, estimated_spanish_syllables,
};
use story_app::WriterApp;
use story_core::{NodeId, SceneId, SceneStatus};
use story_document::spelling::{
    SpellingFinding as TerminalSpellingFinding,
    add_word_to_project_dictionary as add_word_to_project_spelling_dictionary,
    check_text as spellcheck_text_with_engine,
    load_project_dictionary as load_project_spelling_dictionary,
    suggestions as spelling_suggestions,
};
use story_plugin_host::{PermissionRequest, PluginHost};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;
use workspace_preferences::{
    read_named_outliner_views, read_named_window_layouts, validate_outliner_view_name,
    validate_window_layout_name,
};
use workspace_projection::workspace_items;
use workspace_selection::{
    next_list_selection, outline_row_selection_key, outliner_selection_key,
    parse_card_chapter_selection_key, search_scene_rows_for_pane, search_workspace_items_for_pane,
    selected_scene_for_focused_pane, selected_scene_for_pane, selected_scene_for_workspace,
    toggle_scene_selection, workspace_selectable_count,
};
use writing_statistics::{
    challenge_hall_rows, challenge_progress_rows, challenge_streak_rows, daily_session_rows,
    daily_writing_rows, scene_writing_rows, writing_goal_graph_rows, writing_goal_weekly_rows,
    writing_streak_rows,
};

mod analytics_browser;
mod analytics_content_reports;
mod analytics_continuity_report;
mod analytics_coverage_reports;
mod analytics_entity_reports;
mod analytics_linguistic_reports;
mod analytics_output;
mod analytics_project_reports;
mod analytics_report_dialog;
mod analytics_report_model;
mod analytics_structure_reports;
mod analytics_workflow;
mod analytics_workspace;
mod assembly_buffer;
mod atomic_json;
mod background_grammar_workflow;
mod backup_policy;
mod backup_workflow;
mod buffer_workflow;
mod character_detail_workflow;
mod character_workspace_projection;
use character_workspace_projection::format_character_reference;
mod command_dispatch;
mod command_palette;
mod command_registry;
mod compile_diagnostics_workflow;
mod continuous_editing_workflow;
mod custom_metadata;
use custom_metadata::{
    custom_entity_display_name, custom_field_display_value, custom_field_owner_label,
    custom_field_prompt_value, custom_field_value_from_input, parse_custom_numeric_query_operand,
};
mod destructive_action_dialogs;
mod destructive_action_rendering;
use destructive_action_rendering::{
    draw_content_unit_removal_overlay, draw_reading_removal_overlay, draw_scene_removal_overlay,
    draw_structural_node_removal_overlay,
};
mod diagnostic_log;
mod diagnostics;
mod editor_insertion_dialogs;
mod editor_macro_workflow;
mod editor_ops;
mod editor_workspace;
mod event_queue;
mod external_process;
mod external_review_workflow;
mod file_browser_key;
mod file_browser_workflow;
use file_browser_workflow::{
    file_browser_ancestors, file_browser_entries_with_hidden, file_browser_leaf_name_is_safe,
    manuscript_staging_from_text_preview, safe_filename, set_file_browser_directory,
    validate_scrivener_destination,
};
#[cfg(test)]
use file_browser_workflow::{file_browser_entries, file_browser_entries_for_purpose};

mod file_dialog_rendering;
mod find_panel;
mod find_replace_workflow;
mod grammar_dialog;
mod help_rendering;
mod key_sequence;
mod keybinding_dialog;
mod keybinding_render;
mod keymap;
#[cfg(test)]
mod keymap_proposal;
mod manuscript_status_dialog;
mod menu_overlays;
mod menu_render;
#[cfg(test)]
use menu_overlays::menu_command_row;
use menu_overlays::{
    displayed_command_label, draw_command_palette_overlay, draw_menu_overlay,
    truncate_display_cells,
};
mod menu_workflow;
mod narrative_entity_command_workflow;
mod narrative_entity_types;
pub mod onboarding;
mod publication_command_workflow;
mod scene_metadata_workflow;
mod tutorial_content;
mod tutorial_interaction;
mod tutorial_workflow;
mod writing_goal_workflow;
use tutorial_content::{TUTORIAL_NAVIGATION_ACTIONS, tutorial_panel_at, tutorial_required_actions};
use tutorial_interaction::{
    tutorial_expected_action_hint, tutorial_footer_status, tutorial_key_is_expected,
    tutorial_lesson_complete, tutorial_next_action, tutorial_next_action_for_progress,
};
mod outline_cache;
mod outline_inspector;
mod outline_movement_workflow;
mod outline_operations;
use outline_operations::{
    convertible_kind_label, structural_node_is_descendant, structural_nodes_in_outline_order,
};
mod outline_preferences;
mod outline_projection;
mod outline_structure_workflow;
pub mod pane_layout;
mod pane_layout_rendering;
mod pane_layout_workflow;
use pane_layout_rendering::draw_window_layout_picker_overlay;
mod pane_management;
mod planning_board_interaction;
#[cfg(test)]
use planning_board_interaction::planning_world_to_canvas;
use planning_board_interaction::{handle_planning_board_mouse, planning_board_bounds};
mod pane_registry;
mod pointer_interaction;
use pointer_interaction::handle_author_mouse;
mod pane_rendering;
use pane_rendering::pane_frame;
mod plugin_commands;
#[cfg(test)]
use plugin_commands::plugin_permission_review_message;
mod plugin_configuration;
mod plugin_invocation;
mod plugin_manager;
mod plugin_proposal_rendering;
#[cfg(test)]
use plugin_proposal_rendering::{
    plugin_ai_request_panel, plugin_character_proposal_panel, plugin_proposal_panel,
};
use plugin_proposal_rendering::{plugin_ai_result_panel, plugin_execution_status};
mod plugin_proposals;
#[cfg(test)]
use plugin_proposals::load_proposal_review_rows;
#[cfg(test)]
use plugin_proposals::{plugin_character_from_proposal, resolve_local_ai_model};
mod plugin_runtime;
use plugin_invocation::prepare_external_plugin_invocation;
#[cfg(test)]
use plugin_invocation::{capture_plugin_buffer, plugin_context_for_capture};
#[cfg(test)]
use plugin_runtime::launch_plugin_ai_worker_with;
use plugin_runtime::{
    PendingPluginAiWorker, PendingPluginInvocation, PendingPluginWorker, finish_external_plugin,
    invoke_external_plugin, launch_external_plugin_worker, launch_plugin_ai_worker,
};
mod print_workflow;
mod project_git_workflow;
mod project_lifecycle_workflow;
mod project_persistence;
#[cfg(test)]
mod project_persistence_tests;
mod project_transition_workflow;
mod scrivener_import_projection;
use project_transition_workflow::load_recent_projects;
use scrivener_import_projection::{scrivener_binder_path, scrivener_import_detail};
mod project_transition_rendering;
use project_transition_rendering::draw_recent_project_picker_overlay;
mod proofreading_workflow;
use proofreading_workflow::{
    SPELLING_REVIEW_ACTIVE_ERROR_LINE, cycle_spelling_review_action,
    draw_spelling_suggestions_overlay, proofreading_review_text,
    spellcheck_terminal_project_with_engine, thesaurus_data_path,
};
#[cfg(test)]
use proofreading_workflow::{
    spellcheck_terminal_project, spelling_occurrences, spelling_review_pane_text,
    thesaurus_data_path_from,
};
mod publication_workflow;
mod reference_pane;
mod reference_workflow;
mod revision_history;
mod scene_cards_rendering;
use scene_cards_rendering::format_scene_card;
mod selection_dialogs;
mod series_dialog_rendering;
mod series_workflow;
use series_dialog_rendering::{
    book_type_label, draw_book_type_dialog, draw_series_book_removal_overlay,
    draw_series_form_overlay,
};
mod session_lifecycle;
mod session_recovery;
mod timeline_workspace;
mod unicode_dialog_rendering;
use unicode_dialog_rendering::{
    draw_unicode_paste_review_overlay, draw_unicode_policy_dialog_overlay,
    draw_unicode_scope_picker_overlay,
};
mod unicode_workflow;
#[cfg(test)]
use unicode_workflow::unicode_findings;
use unicode_workflow::{unicode_policy_label, unicode_scope_label_for_state};
mod workspace_preferences;
mod workspace_projection;
mod workspace_rendering;
mod workspace_selection;
mod writing_challenge;
mod writing_statistics;

#[cfg(test)]
use analytics_browser::analytics_subsections;
use analytics_browser::{
    analytics_navigation_entries, analytics_result_content_unit_id, analytics_result_event_id,
    analytics_result_scene_id, analytics_sections, analytics_selected_rows,
    change_analytics_expansion, csv_escape_field, draw_analytics_browser,
    refresh_analytics_result_selection, tsv_escape_field,
};
#[cfg(test)]
use analytics_workspace::analytics_report_rows;
use analytics_workspace::analytics_workspace_items;
use assembly_buffer::{assembly_scene_marker, format_assembly_draft, parse_assembly_draft};
use atomic_json::write_json_atomically;
use scene_cards_rendering::draw_scene_cards_workspace;
use series_workflow::{
    filtered_story_event_choices, filtered_story_link_choices, parse_pipe_fields,
    parse_terminal_link_kind,
};
use timeline_workspace::{
    calendar_story_time, format_story_interval, parse_book_story_time,
    parse_event_character_specification, parse_event_location_specification,
    parse_story_time_input, scene_duration_label, story_clock_text, timeline_items,
    timeline_workspace_rows_for_state,
};
#[cfg(test)]
use timeline_workspace::{format_story_tick, timeline_scene_order, timeline_workspace_rows};
use workspace_rendering::{draw_workspace, multiline_editor_context_label};
use writing_challenge::{
    challenge_draft_path, challenge_footer, challenge_warning_background, list_challenge_drafts,
    load_challenge_config, parse_challenge_command, read_challenge_draft, remove_challenge_draft,
    save_challenge_config,
};
#[cfg(test)]
use writing_challenge::{
    challenge_idle_progress_percent, challenge_warning_bar, remove_last_words,
    render_challenge_taunt,
};
use writing_challenge::{
    draw_challenge_draft_picker_overlay, draw_challenge_draft_save_overlay,
    draw_challenge_setup_overlay,
};

#[cfg(test)]
use character_workspace_projection::empty_character_relationship;
use character_workspace_projection::{
    CharacterWorkspaceRow, character_matrix_rows, character_profile_scroll_offset,
    character_reference_text, character_relationship_detail, character_relationship_pair_at,
    character_role_name, character_scene_rows, character_workspace_detail,
    character_workspace_profile_selection, character_workspace_row_for_id,
    character_workspace_rows, character_workspace_rows_for_pane, character_workspace_selected_id,
    draw_character_relationship_matrix, draw_character_relationship_matrix_for_pane,
    draw_character_scenes_pane, draw_character_workspace_pane,
};
#[cfg(test)]
use character_workspace_projection::{
    character_workspace_detail_for_pane, relationship_matrix_pair_indices,
};
use command_palette::{command_palette_invocation, handle_command_palette_key};
use command_palette::{load_command_history, save_command_history};
use command_registry::{
    CommandAction, CommandSpec, MENU_CATEGORIES, MENU_CATEGORY_COMMAND_IDS, MENU_COMMON_COMMANDS,
    NAVIGATE_MENU_INDEX, OUTLINE_MENU_INDEX, PLUGIN_MENU_INDEX, PUBLISH_MENU_INDEX,
    RESEARCH_MENU_INDEX, TABLE_MENU_INDEX, VIEW_MENU_INDEX, command_by_id, command_registry,
    menu_category,
};
#[cfg(test)]
use command_registry::{
    FORMAT_MENU_INDEX, MENU_CATEGORY_DEFAULT_SHORTCUTS, task_group_for_command,
};
#[cfg(test)]
use editor_ops::inline_format_state_for_range;
use editor_ops::{
    TableEdit, continuous_selected_text, continuous_selection_source_ranges,
    escape_markdown_image_alt_text, handle_wordstar_editor_key, inline_format_label,
    inline_format_ranges_needing_state, inline_format_state_at_range_start,
    markdown_image_alt_range, parse_table_dimensions, uniform_inline_format_state_for_range,
};
pub(crate) use editor_workspace::continuous_editor_view;
use editor_workspace::draw_editor_workspace;
#[cfg(test)]
use editor_workspace::{
    EditorRenderOptions, editor_wrapped_line_metrics, inactive_editor_render_lines,
    push_coalesced_editor_span, render_editor_lines,
};
use external_process::open_with_system_viewer;
#[cfg(test)]
use external_process::submit_pdf_to_printer_command;
use file_dialog_rendering::draw_file_browser_overlay;
use find_panel::{
    FindPanel, FindPanelField, find_format_filter_label, handle_find_panel_key,
    is_find_panel_control_key, load_find_panel_session, render_find_field, save_find_panel_session,
    step_find_query_history,
};
use grammar_dialog::{GrammarProviderDialog, draw_grammar_provider_dialog_overlay};
#[cfg(test)]
use key_sequence::format_key_sequence;
#[cfg(test)]
use key_sequence::parse_key_sequence;
use key_sequence::{
    KEY_SEQUENCE_TIMEOUT, format_key_event, is_reserved_command_shortcut, key_sequence_starts_with,
    key_sequences_equal, parse_effective_shortcut, parse_shortcut, same_keycode,
};
use keybinding_dialog::active_keybinding_context;
#[cfg(test)]
use keybinding_dialog::{keybinding_manager_commands, keybinding_manager_group};
#[cfg(test)]
use keybinding_render::command_menu_route;
use keybinding_render::draw_keybinding_manager_overlay;
use keymap::{
    CommandBindings, ContextCommandBinding, EditorKeymapProfile, effective_editor_keymap_profile,
    load_command_bindings_or_default, load_context_command_bindings_or_default,
    load_keymap_scopes_from, user_keymap_path,
};
#[cfg(test)]
use keymap::{
    KeymapFile, load_command_bindings, load_command_bindings_from,
    load_command_bindings_or_default_from, load_context_command_bindings,
    load_context_command_bindings_from, merge_context_keymap_configs,
    validate_command_binding_config,
};
use manuscript_status_dialog::draw_manuscript_status_settings_overlay;
use menu_render::MenuBarItem;
use outline_inspector::{
    draw_selected_outline_item_panel, outline_detail_field_count, outline_detail_initial_field,
};
#[cfg(test)]
use outline_inspector::{outline_detail_rendered_field, selected_outline_detail_for_pane};
#[cfg(test)]
use outline_projection::outline_scene_column_suffix;
use outline_projection::{
    all_scene_card_rows_for_pane, focused_outline_row, manuscript_status_label,
    outline_row_for_content_unit, outline_rows, outline_rows_for_pane, outline_workspace_items,
    outline_workspace_items_for_pane, outliner_column_choices, outliner_column_label,
    scene_card_ids, scene_card_ids_for_inclusion, scene_card_ids_for_pane,
    scene_card_rows_for_pane, scene_presentation_sort_choices, scene_selection_index,
    selected_card_collection_is_included,
};
#[cfg(test)]
use outline_projection::{compare_custom_field_sort_values, scene_card_rows};
use pane_management::handle_window_prefix_key;
use pane_registry::{
    AnalyticsSelectionSnapshot, AnalyticsSelectionSourceSpan, DocumentBuffer, DocumentBuffers,
    OutlinerColumn, PaneOwnership, PaneState, PaneStates, ProofreadingHighlight,
    ScenePresentationSort,
};
#[cfg(test)]
use pane_rendering::draw_manual_pane_layout;
#[cfg(test)]
use pane_rendering::draw_registered_inactive_pane;
#[cfg(test)]
use pane_rendering::{
    draw_inactive_revision_pane, is_character_workspace_pane, workspace_source_key,
};
use pane_rendering::{draw_inactive_workspace_panes, is_scene_metadata_pane};
use project_lifecycle_workflow::handle_backup_failure_key;
use reference_pane::draw_reading_pane;

type SceneRow = (SceneId, String, SceneStatus, u32);
type OutlineScenePlacement = (SceneId, Option<NodeId>, Option<SceneId>, Option<u32>);
type SceneCardRow = (Option<SceneId>, Option<NodeId>, String);
type OutlineMoveDestinations = Vec<(OutlineDestination, String)>;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum OutlineDestination {
    Book,
    Structural(NodeId),
    Scene(SceneId),
}

struct OutlineContainerOrder {
    ordered: Vec<OutlineDestination>,
    parents: BTreeMap<OutlineDestination, OutlineDestination>,
}

const MAX_OSC52_PAYLOAD_BYTES: usize = 100 * 1024;
const CHALLENGE_SUCCESS_IDLE_GRACE: Duration = Duration::from_millis(500);

fn terminal_clipboard_sequence(text: &str) -> Option<String> {
    terminal_clipboard_sequence_for(text, std::env::var_os("TMUX").is_some())
}

fn terminal_clipboard_sequence_for(text: &str, inside_tmux: bool) -> Option<String> {
    let encoded = STANDARD.encode(text.as_bytes());
    if encoded.len() > MAX_OSC52_PAYLOAD_BYTES {
        return None;
    }
    let osc = format!("\x1b]52;c;{encoded}\x07");
    if inside_tmux {
        // tmux filters terminal control sequences emitted by applications.
        // Its passthrough wrapper requires each ESC in the inner sequence to
        // be doubled and the complete OSC to be terminated with DCS ST.
        Some(format!(
            "\x1bPtmux;{}\x1b\\",
            osc.replace('\x1b', "\x1b\x1b")
        ))
    } else {
        Some(osc)
    }
}

fn manual_save_confirmation() -> String {
    let minutes = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 60
        % (24 * 60);
    format!("Saved at {:02}:{:02} UTC", minutes / 60, minutes % 60)
}

fn autosave_failure_message(error: &dyn std::error::Error) -> String {
    format!(
        "Autosave failed: unsaved edits may be lost if WIDE stops; some documents may already have been written. Review the error and your documents: {error}"
    )
}

const RECOVERED_MANUSCRIPT_NOTICE: &str =
    "Recovered copies: Buffer > Switch Buffer. Compare with current documents.";
const QUIT_INSPECTION_FAILED_PROMPT: &str =
    "Keep Work (k) · Quit Without Saving (d) · Cancel (Esc)";
const QUIT_SCRATCH_RESOLUTION_PROMPT: &str =
    "Save Scratch (s) · Keep Scratch (k) · Discard Scratch (d) · Cancel (Esc)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScratchDiscardPolicy {
    RequireResolution,
    Preserve,
    Discard,
}

fn show_recovered_manuscript_notice(state: &mut AppState) {
    if state
        .editor
        .loaded_buffer_ids()
        .iter()
        .any(|id| id.starts_with("scratch-buffer:recovered-manuscript:"))
        && !state.message.contains(RECOVERED_MANUSCRIPT_NOTICE)
    {
        state.message = format!("{RECOVERED_MANUSCRIPT_NOTICE} {}", state.message);
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Workspace {
    Dashboard,
    Outline,
    Cards,
    #[default]
    Editor,
    PlotGrid,
    Characters,
    CharacterReference,
    StoryBible,
    Timeline,
    Analytics,
    Research,
    Issues,
    Search,
    Reading,
    Revisions,
    PlanningBoards,
    Assemblies,
    Series,
}
impl Workspace {
    const ALL: [Self; 18] = [
        Self::Dashboard,
        Self::Outline,
        Self::Cards,
        Self::Editor,
        Self::PlotGrid,
        Self::Characters,
        Self::CharacterReference,
        Self::StoryBible,
        Self::Timeline,
        Self::Analytics,
        Self::Research,
        Self::Issues,
        Self::Search,
        Self::Reading,
        Self::Revisions,
        Self::PlanningBoards,
        Self::Assemblies,
        Self::Series,
    ];
    fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Outline => "Outline",
            Self::Cards => "Outline · Scene Cards",
            Self::Editor => "Manuscript Editor",
            Self::PlotGrid => "Plot Grid",
            Self::Characters => "Characters",
            Self::CharacterReference => "Character Reference",
            Self::StoryBible => "Story Bible",
            Self::Timeline => "Timeline",
            Self::Analytics => "Analytics",
            Self::Research => "Research",
            Self::Issues => "Issues",
            Self::Search => "Search",
            Self::Reading => "Reading",
            Self::Revisions => "Revisions",
            Self::PlanningBoards => "Planning Boards",
            Self::Assemblies => "Manuscript Assemblies",
            Self::Series => "Series Books",
        }
    }
    fn pane_title(self) -> &'static str {
        match self {
            Self::Reading => "Reference Library",
            _ => self.title(),
        }
    }
}

fn default_authoring_workspace(_book_type: story_core::BookType) -> Workspace {
    // Fiction and non-fiction share the same authoritative hierarchy. Scene
    // Cards remain available as an alternate presentation, not a book-type
    // specific workspace.
    Workspace::Outline
}
fn is_manuscript_outliner(workspace: Workspace) -> bool {
    matches!(workspace, Workspace::Outline | Workspace::Cards)
}
fn menu_workspace(state: &AppState) -> Workspace {
    state
        .focused_registered_pane()
        .map(|pane| pane.workspace)
        .unwrap_or(state.workspace)
}

fn destination_title(workspace: Workspace) -> &'static str {
    match workspace {
        Workspace::Editor => "Manuscript",
        Workspace::Reading => "Reference",
        _ => workspace.title(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum OutlineRow {
    Book(story_core::ProjectId),
    Section {
        id: story_core::NodeId,
        title: String,
        collapsed: bool,
    },
    Chapter {
        id: story_core::NodeId,
        title: String,
        scene_count: usize,
        collapsed: bool,
    },
    Scene(SceneId),
    ContentUnit(story_core::ContentUnitId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OutlineClipboardItem {
    Structural(NodeId),
    Scene(SceneId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MixedOutlineSibling {
    Scene(SceneId),
    Structural(story_core::NodeId),
}

#[derive(Clone, Debug)]
struct ReadingRemovalDialog {
    id: story_core::ReadingId,
    title: String,
    restoring: bool,
}

#[derive(Clone, Debug)]
struct SceneRemovalDialog {
    id: SceneId,
    title: String,
    restoring: bool,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct RemovedScenesReturn {
    workspace: Workspace,
    scene: Option<SceneId>,
    chapter: Option<(story_core::NodeId, bool)>,
}

#[derive(Clone, Debug)]
struct ContentUnitRemovalDialog {
    id: story_core::ContentUnitId,
    title: String,
    restoring: bool,
}

#[derive(Clone, Debug)]
struct StructuralNodeRemovalDialog {
    id: story_core::NodeId,
    title: String,
    kind: String,
    restoring: bool,
    descendant_nodes: u32,
    scene_count: u32,
    scene_words: u64,
    included_scene_count: u32,
    excluded_scene_count: u32,
    content_unit_count: u32,
    content_unit_words: u64,
    can_rehome_scenes: bool,
    can_promote_children: bool,
    can_rehome_section_prose: bool,
    target_sections: Vec<story_core::NodeId>,
    target_section_index: usize,
    target_prose_sections: Vec<story_core::NodeId>,
    target_prose_section_index: usize,
    target_chapters: Vec<story_core::NodeId>,
    target_index: usize,
    keep_chapter_prose: bool,
    keep_section_prose: bool,
    owned_content_unit_count: u32,
    owned_content_unit_words: u64,
    choice: usize,
}

#[derive(Clone, Debug)]
struct StructuralConversionDialog {
    item: ConvertibleOutlineItem,
    title: String,
    current: ConvertibleOutlineKind,
    choices: Vec<ConvertibleOutlineKind>,
    selected: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ConvertibleOutlineItem {
    Structural(story_core::NodeId),
    Scene(SceneId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ConvertibleOutlineKind {
    Section,
    Chapter,
    Scene,
}

#[derive(Clone, Debug)]
struct BulkNodeInsertDialog {
    kind: BulkItemKind,
    parent: Option<story_storage::OutlineParent>,
    position: u32,
    count: String,
    first_number: String,
    pattern: String,
    scenes_per_chapter: String,
    scene_pattern: String,
    focus: usize,
}

#[derive(Clone, Debug)]
struct ChallengeSetupDialog {
    target_words: String,
    duration_minutes: String,
    mode: String,
    inactivity_seconds: String,
    grace_pauses: String,
    deletion_words: String,
    destinations: Vec<(SceneId, String)>,
    destination: Option<SceneId>,
    focus: usize,
}

#[derive(Clone, Debug)]
struct ChallengeDraftPicker {
    drafts: Vec<ChallengeDraftFile>,
    selected: usize,
    confirming_discard: bool,
}

#[derive(Clone, Debug)]
struct ChallengeDraftSaveDialog {
    draft: ChallengeDraftFile,
    chapters: Vec<(story_core::NodeId, String)>,
    selected_chapter: usize,
    title: String,
    title_cursor: usize,
    title_selection_anchor: Option<usize>,
    editing_title: bool,
}

#[derive(Clone, Debug)]
struct SceneStatusPicker {
    scenes: Vec<SceneId>,
    title: String,
    choices: Vec<story_core::ManuscriptStatusDefinition>,
    selected: usize,
    purpose: SceneStatusPickerPurpose,
}

#[derive(Clone, Debug, Default)]
struct AnalyticsExportPicker {
    selected: usize,
}

#[derive(Clone, Debug)]
enum AnalyticsReportDialog {
    Builder {
        name: String,
        previous_name: Option<String>,
        dimension: story_analysis::report_builder::ReportDimension,
        cross_tab_by: Option<story_analysis::report_builder::ReportDimension>,
        measure: story_analysis::report_builder::ReportMeasure,
        scope_choices: Vec<ReportScopeChoice>,
        scope_node_id: Option<String>,
        publication_profile_name: Option<String>,
        scope_index: usize,
        filters: Vec<ReportFilterChoice>,
        selected_filters: Vec<story_analysis::report_builder::ReportFilter>,
        filter_index: usize,
        focus: usize,
    },
    Saved {
        reports: Vec<story_analysis::report_builder::ReportDefinition>,
        scope_labels: Vec<String>,
        selected: usize,
        confirm_delete: bool,
    },
}

#[derive(Clone, Debug)]
enum SceneStatusPickerPurpose {
    EditScenes,
    SaveQuery,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UnicodeInspectionScope {
    CurrentDocument,
    SelectedBranch,
    EntireManuscript,
}

#[derive(Clone, Debug)]
struct UnicodeScopePicker {
    choices: Vec<UnicodeInspectionScope>,
    selected: usize,
}

#[derive(Clone, Debug)]
enum UnicodePolicyDialogStage {
    Scope,
    Policy { language: Option<String> },
}

#[derive(Clone, Debug)]
struct UnicodePolicyDialog {
    policy: story_core::unicode_hygiene::UnicodeHygienePolicy,
    languages: Vec<String>,
    stage: UnicodePolicyDialogStage,
    selected: usize,
}

#[derive(Clone, Debug)]
struct EditorPreferencesDialog {
    staged: EditorPreferences,
    selected: usize,
    editing_custom_date: bool,
    editing_backup_destination: bool,
    backup_destination_cursor: usize,
}

#[derive(Clone, Debug)]
struct UnicodePasteReview {
    source_text: String,
    safe_text: Option<String>,
    findings: Vec<story_core::unicode_hygiene::UnicodeHygieneFinding>,
    selected: usize,
    success_message: String,
    source_editor: String,
    buffer_id: String,
    cursor: (usize, usize),
}

#[derive(Clone, Debug)]
struct ManuscriptStatusSettings {
    definitions: Vec<story_core::ManuscriptStatusDefinition>,
    selected: usize,
    editing_label: bool,
    adding_status: bool,
    new_status_label: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BulkItemKind {
    Section,
    Chapter,
    Scene,
}

impl BulkItemKind {
    fn next(self) -> Self {
        match self {
            Self::Chapter => Self::Section,
            Self::Section => Self::Scene,
            Self::Scene => Self::Chapter,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Section => "Section",
            Self::Chapter => "Chapter",
            Self::Scene => "Scene",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CustomFieldDefinitionStage {
    Applicability,
    Name,
    EnumValues,
    EditChoices,
    EditDefault,
    ReferenceKind,
    Rename,
}

struct PendingCustomFieldDefinition {
    scene_id: SceneId,
    owner: Option<story_core::CustomFieldOwner>,
    applicable_owners: Option<Vec<story_core::CustomFieldOwnerKind>>,
    field_id: Option<story_core::FieldId>,
    field_type: Option<story_core::FieldType>,
    name: Option<String>,
    enum_values: Vec<String>,
    reference_kind: Option<String>,
    stage: CustomFieldDefinitionStage,
}

#[derive(Clone, Debug)]
struct PendingScenePlotlineEdit {
    scenes: Vec<SceneId>,
    choices: Vec<(story_core::PlotlineId, String)>,
    selected_plotline_ids: BTreeSet<story_core::PlotlineId>,
    mixed_plotline_ids: BTreeSet<story_core::PlotlineId>,
    original_selected_plotline_ids: BTreeSet<story_core::PlotlineId>,
    original_mixed_plotline_ids: BTreeSet<story_core::PlotlineId>,
    selected: usize,
    inline_created: bool,
}

#[derive(Clone, Debug)]
struct PendingSceneCharacterEdit {
    scenes: Vec<SceneId>,
    choices: Vec<(story_core::CharacterId, String)>,
    roles: Vec<Option<story_core::ParticipationRole>>,
    mixed: Vec<bool>,
    original_roles: Vec<Option<story_core::ParticipationRole>>,
    original_mixed: Vec<bool>,
    selected: usize,
    inline_created: bool,
}

#[derive(Clone, Debug)]
struct PendingSceneSplit {
    scene_id: SceneId,
    expected_hash: String,
    split_byte: usize,
    prefix: String,
    suffix: String,
}

#[derive(Clone, Debug)]
struct PendingSemanticIndexEntry {
    entry_id: Option<story_core::IndexEntryId>,
    scene_id: SceneId,
    buffer_id: String,
    buffer_revision: u64,
    start_byte: u64,
    end_byte: u64,
    quote: String,
    prefix: String,
    suffix: String,
    stage: u8,
    term: String,
    subentry: Option<String>,
    sort_as: Option<String>,
    see: Option<String>,
    see_also: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PublicationReplacementInputStage {
    Pattern,
    Replacement,
}

#[derive(Clone, Debug)]
struct PendingPublicationReplacement {
    profile: String,
    existing_index: Option<usize>,
    stage: PublicationReplacementInputStage,
    rule: story_document::PublicationReplacementRule,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BulkSceneAssociationField {
    PovCharacter,
    StartLocation,
    EndLocation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BulkSceneAssociationChoice {
    Character(story_core::CharacterId),
    Location(story_core::LocationId),
}

#[derive(Clone, Debug)]
struct PendingBulkSceneAssociationEdit {
    scenes: Vec<SceneId>,
    field: BulkSceneAssociationField,
    choices: Vec<Option<BulkSceneAssociationChoice>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SceneAssociationCreation {
    PovCharacter(SceneId),
    Participant(Vec<SceneId>),
    StartLocation(SceneId),
    EndLocation(SceneId),
    Plotline(Vec<SceneId>),
}

#[derive(Clone, Copy, Debug)]
struct OutlineReturnContext {
    workspace: Workspace,
    pane_id: u64,
    selected: usize,
    scroll: usize,
    selected_card_chapter: Option<(NodeId, bool)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BookPublicationField {
    Title,
    Author,
    Genre,
    QuickCompileFormat,
}

struct AppState {
    app: WriterApp,
    temporary_project: bool,
    project_persistence_failed: bool,
    // Outer None means unobserved; inner None records an observed missing file.
    session_revision: Option<Option<String>>,
    scratch_guard: Option<tempfile::TempDir>,
    pending_close_start_screen: Option<PendingCloseStartScreen>,
    pending_project_close_check: Option<PendingProjectCloseCheck>,
    pending_system_print: Option<PendingSystemPrint>,
    scenes: Vec<SceneRow>,
    removed_scene_rows: Vec<SceneRow>,
    scene_move_target: Option<SceneId>,
    structural_move_target: Option<NodeId>,
    prose_move_target: Option<story_core::ContentUnitId>,
    editor: DocumentBuffers,
    mode: Option<char>,
    prompt: String,
    prompt_cursor: usize,
    prompt_selection_anchor: Option<usize>,
    prompt_history: PromptEditHistory,
    hidden_command_prefix_len: Option<usize>,
    message: String,
    help_panel: Option<HelpPanel>,
    pending_scene_custom_field: Option<(SceneId, story_core::FieldId)>,
    pending_scene_split: Option<PendingSceneSplit>,
    pending_semantic_index_entry: Option<PendingSemanticIndexEntry>,
    pending_publication_replacement: Option<PendingPublicationReplacement>,
    pending_scene_custom_field_targets: Vec<SceneId>,
    pending_owner_custom_field: Option<(story_core::CustomFieldOwner, story_core::FieldId)>,
    pending_owner_custom_field_management:
        Option<(story_core::CustomFieldOwner, story_core::FieldId)>,
    pending_book_publication_field: Option<BookPublicationField>,
    pending_scene_plotline_edit: Option<PendingScenePlotlineEdit>,
    pending_scene_character_edit: Option<PendingSceneCharacterEdit>,
    pending_scene_association_creation: Option<SceneAssociationCreation>,
    pending_scene_query_name: Option<String>,
    pending_scene_query_custom_field: Option<story_core::FieldId>,
    pending_scene_query_filters: Vec<story_core::SceneQueryFilter>,
    pending_bulk_scene_association: Option<PendingBulkSceneAssociationEdit>,
    escape_return_context: Option<OutlineReturnContext>,
    pending_custom_field_definition: Option<PendingCustomFieldDefinition>,
    tutorial_preferences_path: PathBuf,
    tutorial_progress_label: Option<String>,
    command_palette: Option<CommandPaletteState>,
    width: usize,
    editor_focus_mode: bool,
    horizontal_split_ratio: u16,
    vertical_split_ratio: u16,
    writing_stats_enabled: bool,
    typed_characters: u64,
    pasted_characters: u64,
    successful_saves: u64,
    writing_session: Option<ActiveWritingSession>,
    pending_reading_removal: Option<ReadingRemovalDialog>,
    pending_scene_removal: Option<SceneRemovalDialog>,
    pending_content_unit_removal: Option<ContentUnitRemovalDialog>,
    pending_structural_node_removal: Option<StructuralNodeRemovalDialog>,
    structural_conversion: Option<StructuralConversionDialog>,
    bulk_node_insert: Option<BulkNodeInsertDialog>,
    challenge_setup: Option<ChallengeSetupDialog>,
    challenge_draft_picker: Option<ChallengeDraftPicker>,
    challenge_draft_save: Option<ChallengeDraftSaveDialog>,
    scene_open_picker: Option<SceneOpenPicker>,
    character_choice_picker: Option<CharacterChoicePicker>,
    scene_status_picker: Option<SceneStatusPicker>,
    analytics_export_picker: Option<AnalyticsExportPicker>,
    analytics_report_dialog: Option<AnalyticsReportDialog>,
    unicode_scope_picker: Option<UnicodeScopePicker>,
    unicode_policy_dialog: Option<UnicodePolicyDialog>,
    editor_preferences_dialog: Option<EditorPreferencesDialog>,
    grammar_provider_dialog: Option<GrammarProviderDialog>,
    unicode_paste_review: Option<UnicodePasteReview>,
    manuscript_status_settings: Option<ManuscriptStatusSettings>,
    function_bindings: Vec<(u8, Workspace)>,
    command_bindings: CommandBindings,
    context_command_bindings: Vec<ContextCommandBinding>,
    quit_requested: bool,
    abandon_unsaved_project_changes: bool,
    quit_after_project_save: bool,
    close_after_project_save: bool,
    pending_project_open: Option<PathBuf>,
    pending_project_browser: Option<FileBrowserPurpose>,
    pending_command_sequence: Option<PendingCommandSequence>,
    keybinding_manager: Option<KeybindingManagerState>,
    clipboard: String,
    format_clipboard: Option<pane_registry::InlineFormatState>,
    outline_clipboard: Option<Vec<OutlineClipboardItem>>,
    pending_terminal_clipboard: Option<String>,
    snippets: BTreeMap<String, String>,
    user_snippets: BTreeMap<String, String>,
    user_snippets_path: PathBuf,
    registers: BTreeMap<String, String>,
    macros: BTreeMap<String, Vec<story_core::EditMacroOp>>,
    recording_macro: Option<(String, Vec<story_core::EditMacroOp>)>,
    command_macros: BTreeMap<String, Vec<RecordedCommand>>,
    recording_command_macro: Option<(String, Vec<RecordedCommand>)>,
    text_expansion: TextExpansionConfig,
    user_text_expansion: TextExpansionConfig,
    editor_preferences: EditorPreferences,
    bookmarks: BTreeMap<String, EditorBookmark>,
    ephemeral_marks: BTreeMap<String, EditorBookmark>,
    kill_ring: Vec<String>,
    kill_ring_index: usize,
    last_yank: Option<LastYank>,
    macro_preview: Option<MacroPreview>,
    multi_replace_preview: Option<MultiReplacePreview>,
    snippet_preview: Option<SnippetPreview>,
    snippet_chooser: Option<SnippetChooser>,
    special_character_picker: Option<SpecialCharacterPicker>,
    pending_replace: Option<Vec<ReplaceTarget>>,
    replace_preview_target: usize,
    replace_preview_match: usize,
    find_panel: Option<FindPanel>,
    active_challenge: Option<ActiveWritingChallenge>,
    menu: Option<MenuState>,
    pane_states: PaneStates,
    window_prefix_active: bool,
    window_layout_picker: Option<WindowLayoutPickerState>,
    pane_layout: Option<pane_layout::PaneLayout>,
    restore_pane_layout: Option<pane_layout::PaneLayout>,
    pane_bounds: pane_layout::PaneRect,
    pending_series_book_removal: Option<story_series::SeriesBook>,
    scrivener_import: Option<ScrivenerImportWizard>,
    series_form: Option<SeriesActionForm>,
    book_type_dialog: Option<story_core::BookType>,
    recent_project_picker: Option<RecentProjectPicker>,
    recent_projects_path: Option<PathBuf>,
    /// Shared last-used directory for every file-browser workflow. The
    /// selected directory is retained across cancellation and command changes.
    last_file_browser_directory: Option<PathBuf>,
    file_browser: Option<FileBrowserState>,
    grammar_worker: Option<GrammarBackgroundWorker>,
    plugin_host: Option<PluginHost>,
    plugin_host_error: Option<String>,
    plugin_permission_review: Option<PluginPermissionReview>,
    plugin_command_choices: Vec<PluginCommandChoice>,
    plugin_parameter_dialog: Option<PluginParameterDialog>,
    plugin_shortcut_dialog: Option<PluginShortcutDialog>,
    plugin_proposal_preview: Option<PluginProposalPreview>,
    plugin_character_proposal_preview: Option<PluginCharacterProposalPreview>,
    plugin_character_update_preview: Option<PluginCharacterUpdatePreview>,
    plugin_custom_metadata_preview: Option<PluginCustomMetadataPreview>,
    plugin_character_association_preview: Option<PluginCharacterAssociationPreview>,
    plugin_outline_proposal_preview: Option<PluginOutlineProposalPreview>,
    plugin_outline_move_preview: Option<PluginOutlineMovePreview>,
    plugin_relationship_proposal_preview: Option<PluginRelationshipProposalPreview>,
    plugin_ai_request_preview: Option<PluginAiRequestPreview>,
    pending_plugin_ai_request: Option<PluginAiRequestPreview>,
    pending_plugin_run: Option<PendingPluginInvocation>,
}

struct PendingCloseStartScreen {
    receiver: mpsc::Receiver<Result<(WriterApp, tempfile::TempDir), String>>,
    discarded_stage: Option<PathBuf>,
    started: Instant,
    cancelled: Arc<std::sync::atomic::AtomicBool>,
}

struct PendingProjectCloseCheck {
    receiver: mpsc::Receiver<Result<bool, String>>,
    cancelled: bool,
    started: Instant,
}

struct PendingSystemPrint {
    receiver: mpsc::Receiver<Result<String, String>>,
}

#[derive(Clone, Debug, Default)]
struct PromptEditHistory {
    scope: Option<String>,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl PromptEditHistory {
    fn begin_if_needed(&mut self, text: &str) {
        if self.scope.is_none() {
            self.scope = Some(text.to_owned());
            self.undo.clear();
            self.redo.clear();
        }
    }

    fn record(&mut self, before: String, after: &str) {
        if self.scope.is_none() || before == after {
            return;
        }
        self.undo.push(before);
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn undo(&mut self, current: &str) -> Option<String> {
        let previous = self.undo.pop()?;
        self.redo.push(current.to_owned());
        Some(previous)
    }

    fn redo(&mut self, current: &str) -> Option<String> {
        let next = self.redo.pop()?;
        self.undo.push(current.to_owned());
        Some(next)
    }

    fn finish(&mut self) {
        self.scope = None;
        self.undo.clear();
        self.redo.clear();
    }
}

// Cursor, scroll and text-selection state belong to the focused pane. The
// legacy editor handlers can keep using `state.cursor` syntax while field
// access resolves through the currently focused pane record. This removes
// the second mutable copy from AppState; switching focus changes the owner
// instead of checkpointing those view fields back and forth.
impl std::ops::Deref for AppState {
    type Target = PaneState;

    fn deref(&self) -> &Self::Target {
        self.pane_states
            .get(self.pane_states.focused_id())
            .expect("focused pane identity must be registered")
    }
}

impl std::ops::DerefMut for AppState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        let focused_id = self.pane_states.focused_id();
        self.pane_states
            .get_mut(focused_id)
            .expect("focused pane identity must be registered")
    }
}

struct GrammarBackgroundWorker {
    sender: Sender<GrammarBackgroundJob>,
    receiver: Receiver<GrammarBackgroundResult>,
    generations: Arc<Mutex<BTreeMap<String, u64>>>,
}

struct GrammarBackgroundJob {
    scene_id: SceneId,
    scene_title: String,
    project_root: String,
    language: String,
    source_hash: String,
    generation: u64,
    text: String,
    language_overrides: Vec<(std::ops::Range<usize>, String)>,
    config: story_analysis::GrammarProofreadingConfig,
    notes: Vec<String>,
}

struct GrammarBackgroundResult {
    scene_id: SceneId,
    scene_title: String,
    project_root: String,
    source_hash: String,
    generation: u64,
    result: Result<story_analysis::GrammarCheckReport, String>,
    notes: Vec<String>,
}

fn next_grammar_job_generation(
    generations: &Mutex<BTreeMap<String, u64>>,
    project_scene_key: &str,
) -> Result<u64, String> {
    let mut generations = generations
        .lock()
        .map_err(|_| "background grammar cancellation state is unavailable".to_owned())?;
    let generation = generations.entry(project_scene_key.to_owned()).or_default();
    *generation = generation
        .checked_add(1)
        .ok_or_else(|| "background grammar job generation overflow".to_owned())?;
    Ok(*generation)
}

fn grammar_job_generation_is_current(
    generations: &Mutex<BTreeMap<String, u64>>,
    project_scene_key: &str,
    generation: u64,
) -> bool {
    generations
        .lock()
        .is_ok_and(|generations| generations.get(project_scene_key) == Some(&generation))
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RenderContextKey {
    workspace: Workspace,
    menu: Option<usize>,
    help_title: Option<String>,
    command_palette: bool,
    recent_projects: bool,
    file_browser: bool,
    series_form: bool,
    find_panel: bool,
    macro_preview: bool,
    replace_preview: bool,
    snippet_chooser: bool,
    snippet_preview: bool,
    structural_conversion: bool,
    bulk_node_insert: bool,
    unicode_paste_review: bool,
    unicode_policy_dialog: bool,
    focused_pane_id: u64,
    editor_focus_mode: bool,
    pane_count: usize,
}

fn render_context_key(state: &AppState) -> RenderContextKey {
    RenderContextKey {
        workspace: state.workspace,
        menu: state.menu.map(|menu| menu.top),
        help_title: state.help_panel.as_ref().map(|panel| panel.title.clone()),
        command_palette: state.command_palette.is_some(),
        recent_projects: state.recent_project_picker.is_some(),
        file_browser: state.file_browser.is_some(),
        series_form: state.series_form.is_some(),
        find_panel: state.find_panel.is_some(),
        macro_preview: state.macro_preview.is_some(),
        replace_preview: state.multi_replace_preview.is_some(),
        snippet_chooser: state.snippet_chooser.is_some(),
        snippet_preview: state.snippet_preview.is_some(),
        structural_conversion: state.structural_conversion.is_some(),
        bulk_node_insert: state.bulk_node_insert.is_some(),
        unicode_paste_review: state.unicode_paste_review.is_some(),
        unicode_policy_dialog: state.unicode_policy_dialog.is_some(),
        focused_pane_id: state.focused_pane_id(),
        editor_focus_mode: state.editor_focus_mode,
        pane_count: state.pane_states.panes.len(),
    }
}

#[derive(Clone, Debug)]
struct ActiveWritingChallenge {
    id: String,
    buffer_id: String,
    previous_buffer_id: String,
    previous_pane_id: u64,
    previous_pane_title: String,
    previous_display: EditorDisplay,
    previous_insertion_format: pane_registry::InlineFormatState,
    initial_words: u32,
    target_words: u32,
    duration_seconds: u32,
    deadline: Instant,
    mode: String,
    last_activity: Instant,
    kamikaze_idle_seconds: u64,
    previous_cursor: (usize, usize),
    previous_scene: Option<SceneId>,
    previous_selection: Option<(usize, usize)>,
    previous_workspace: Workspace,
    grace_pauses_remaining: u8,
    penalties_applied: u32,
    deletion_words_per_penalty: u32,
    words_deleted: u32,
    pauses_consumed: u32,
    failure_taunt: String,
    destination_scene: Option<SceneId>,
    started_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ChallengeDraftFile {
    version: u16,
    challenge_id: String,
    text: String,
    target_words: u32,
    mode: String,
    duration_seconds: u32,
    words_deleted: u32,
    pauses_consumed: u32,
    #[serde(default)]
    destination_scene: Option<SceneId>,
    started_at: i64,
    updated_at: i64,
}

#[derive(Clone, Debug)]
struct ActiveWritingSession {
    id: String,
    scene_id: Option<SceneId>,
}

#[derive(Clone, Debug)]
struct ThesaurusReview {
    buffer_id: String,
    source_text: String,
    selected_range: Option<std::ops::Range<usize>>,
    selected_word: String,
    replacement: Option<String>,
    synonyms: Vec<String>,
    selected_synonym: usize,
}

#[derive(Clone, Debug)]
struct SpellCheckReview {
    document_title: String,
    origin_pane_id: u64,
    highlighted_pane_id: Option<u64>,
    origin_workspace: Workspace,
    scene_id: Option<SceneId>,
    content_unit_id: Option<story_core::ContentUnitId>,
    language: String,
    spellchecker_executable: PathBuf,
    source_text: String,
    occurrences: Vec<SpellCheckOccurrence>,
    selected: usize,
    selected_action: usize,
    jumped_to_source: bool,
    suggestions: Vec<String>,
    selected_suggestion: usize,
    choosing_suggestion: bool,
    choosing_scope: bool,
    documents: Vec<SpellingDocumentReview>,
    selected_document: usize,
}

const SPELLING_REVIEW_ACTIONS: [&str; 8] = [
    "Follow text",
    "Replace",
    "Suggestions",
    "Custom replacement",
    "Ignore once",
    "Ignore all",
    "Add to dictionary",
    "Change scope",
];

#[derive(Clone, Debug)]
struct SpellingDocumentReview {
    document: UnicodeReviewDocument,
    occurrences: Vec<SpellCheckOccurrence>,
}

#[derive(Clone, Debug)]
struct UnicodeReview {
    documents: Vec<UnicodeReviewDocument>,
    findings: Vec<UnicodeReviewFinding>,
    selected: usize,
    preview: Option<std::ops::Range<usize>>,
}

#[derive(Clone, Debug)]
struct UnicodeReviewDocument {
    title: String,
    language: String,
    source_text: String,
    scene_id: Option<SceneId>,
    content_unit_id: Option<story_core::ContentUnitId>,
}

#[derive(Clone, Debug)]
struct UnicodeReviewFinding {
    document: usize,
    finding: story_core::unicode_hygiene::UnicodeHygieneFinding,
}

#[derive(Clone, Debug)]
struct SpellCheckOccurrence {
    word: String,
    byte_range: std::ops::Range<usize>,
    line: usize,
    column: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NamedWindowLayoutsFile {
    version: u16,
    layouts: Vec<NamedWindowLayout>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NamedWindowLayout {
    name: String,
    layout: pane_layout::PaneLayout,
    #[serde(default)]
    focused_pane_id: Option<u64>,
    panes: Vec<NamedWindowPane>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NamedWindowPane {
    pane_id: u64,
    source_key: String,
    source_occurrence: usize,
}

#[derive(Clone, Debug)]
struct WindowLayoutPickerState {
    names: Vec<String>,
    selected: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NamedOutlinerViewsFile {
    version: u16,
    views: Vec<NamedOutlinerView>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct NamedOutlinerView {
    name: String,
    columns: Vec<OutlinerColumn>,
    #[serde(default)]
    widths: Vec<(OutlinerColumn, u16)>,
    sort: ScenePresentationSort,
    filter: Option<story_core::QueryId>,
}

impl Default for NamedOutlinerViewsFile {
    fn default() -> Self {
        Self {
            version: 1,
            views: Vec::new(),
        }
    }
}

impl Default for NamedWindowLayoutsFile {
    fn default() -> Self {
        Self {
            version: 1,
            layouts: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct ProofreadingReview {
    findings: Vec<ProofreadingAction>,
    selected: usize,
    notes: Vec<String>,
}

#[derive(Clone, Debug)]
struct ProofreadingAction {
    scene_id: Option<SceneId>,
    content_unit_id: Option<story_core::ContentUnitId>,
    scene_title: String,
    language: String,
    source_hash: String,
    byte_range: std::ops::Range<usize>,
    expected_text: String,
    context_before: String,
    context_after: String,
    suggestion: Option<String>,
    accepted_text: Option<String>,
    category: String,
    severity: String,
    message: String,
    status: ProofreadingActionStatus,
}

impl ProofreadingAction {
    fn source_key(&self) -> Option<String> {
        match (self.scene_id, self.content_unit_id) {
            (Some(scene), None) => Some(format!("scene:{scene}")),
            (None, Some(unit)) => Some(format!("content-unit:{unit}")),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ProofreadingActionStatus {
    Pending,
    Accepted,
    Ignored,
}

#[derive(Clone, Debug)]
struct SeriesReferenceRow {
    book_title: String,
    document_title: String,
    source_key: String,
    content: String,
}

#[derive(Clone, Debug)]
struct ScrivenerImportWizard {
    series_root: PathBuf,
    folder_name: String,
    destination_selected: bool,
    book_title: String,
    target: ScrivenerImportTarget,
    inventory: story_import::ScrivenerProjectInventory,
    plan: story_import::ScrivenerImportPlan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ScrivenerImportTarget {
    Standalone,
    CurrentProject,
    Series,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SeriesFormKind {
    CreateSeries,
    CreateSeriesThenImport,
    SelectSeries,
    AddCurrentBook,
    NewBook,
    CreateStoryLink,
    CreateCrossReference,
    DeleteStoryLink,
    SetStoryStart,
    SetStoryDeadline,
    SetActiveStoryDeadline,
    CreateWritingGoal,
    CreateTimedStoryEvent,
    EditStoryEventChronology,
}

impl SeriesFormKind {
    fn fields(self) -> &'static [&'static str] {
        match self {
            Self::CreateSeries | Self::CreateSeriesThenImport => {
                &["Series directory", "Series title"]
            }
            Self::SelectSeries => &["Series directory"],
            Self::AddCurrentBook => &["Book title"],
            Self::NewBook => &["Book folder", "Book title"],
            Self::CreateStoryLink => &[
                "Source entity name",
                "Target entity name",
                "Relationship type",
                "Label (optional)",
            ],
            Self::CreateCrossReference => &[
                "Destination item",
                "Destination passage (optional; Scene targets only)",
                "Label (optional)",
            ],
            Self::DeleteStoryLink => &[
                "Source entity name",
                "Target entity name",
                "Relationship type",
            ],
            Self::SetStoryStart => &["Fictional start date and time (YYYY-MM-DD HH:MM)"],
            Self::SetStoryDeadline => &[
                "Deadline name",
                "Fictional deadline date and time (YYYY-MM-DD HH:MM)",
            ],
            Self::SetActiveStoryDeadline => &["Active deadline name"],
            Self::CreateWritingGoal => &[
                "Goal title",
                "Start date (YYYY-MM-DD)",
                "End date (YYYY-MM-DD)",
                "Target words",
                "Baseline words",
                "Time zone (UTC or fixed offset)",
                "Success metric (raw or real)",
                "Scope (project or current scene)",
            ],
            Self::CreateTimedStoryEvent => &[
                "Event title",
                "Start story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "End story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "Source-time description",
            ],
            Self::EditStoryEventChronology => &[
                "Story event",
                "Start story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "End story time (tick, ?, ~nominal,lower,upper, or lower..upper)",
                "Source-time description",
            ],
        }
    }
}

#[derive(Clone, Debug)]
struct SeriesActionForm {
    kind: SeriesFormKind,
    values: Vec<String>,
    input: String,
    entity_choices: Vec<(String, story_core::EntityRef)>,
    selected_entities: Vec<story_core::EntityRef>,
    source_passage: Option<PendingCrossReferencePassage>,
    event_choices: Vec<(String, story_core::EventId)>,
    selected_event: Option<story_core::EventId>,
    selected_choice: usize,
}

#[derive(Clone, Debug)]
struct PendingCrossReferencePassage {
    scene_id: story_core::SceneId,
    buffer_id: String,
    buffer_revision: u64,
    start_byte: u64,
    end_byte: u64,
    quote: String,
    prefix: String,
    suffix: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FileBrowserPurpose {
    NewProject,
    SaveProjectAs,
    SaveBufferAs,
    ExportCurrentScene,
    BackupProjectArchive,
    RestoreProjectBackupSource,
    RestoreProjectBackupDestination,
    OpenProject,
    OpenTextFile,
    InsertFile,
    InsertPicture,
    ImportDocument,
    InspectDocxReview,
    ImportScrivenerSource,
    ImportScrivenerCurrent,
    ImportScrivenerSeries,
    ImportScrivenerDestination,
    Compile(story_document::CompileFormat),
}

#[derive(Clone, Debug)]
struct PictureReplacementTarget {
    buffer_id: String,
    range: std::ops::Range<usize>,
    original: String,
    alt_text: String,
    title: Option<String>,
}

#[derive(Clone, Debug)]
struct FileBrowserState {
    save_buffer_id: Option<String>,
    close_buffer_after_save: Option<bool>,
    /// Pane that initiated Open Text File. Modal navigation must not retarget
    /// the eventual reference open to whichever pane happens to be focused
    /// when the browser closes.
    target_pane_id: Option<u64>,
    picture_replacement: Option<PictureReplacementTarget>,
    restore_archive: Option<PathBuf>,
    purpose: FileBrowserPurpose,
    /// Set only by File → Print. Ordinary Compile/Export always covers the
    /// whole selected publication profile.
    print_scope: Option<PrintScope>,
    print_context: Option<PrintScopeContext>,
    current_dir: PathBuf,
    entries: Vec<(String, bool)>,
    selected: usize,
    tree_selected: usize,
    focus: u8,
    /// Project title; the new-project folder name follows it until explicitly overridden.
    name: String,
    name_cursor: usize,
    name_selection_anchor: Option<usize>,
    new_folder_dialog: Option<NewFolderDialog>,
    folder_name: String,
    folder_name_overridden: bool,
    new_project_book_type: Option<story_core::BookType>,
    overwrite_confirmed: bool,
    compile_profile: Option<story_app::ScrivenerEditionProfile>,
    org_import_mode: story_import::OrgImportMode,
    text_import_preview: Option<story_import::ManuscriptStaging>,
    preview_scroll: usize,
    show_hidden: bool,
    path_editing: bool,
    path_input: String,
    path_cursor: usize,
    path_selection_anchor: Option<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PrintScope {
    Selection,
    CurrentDocument,
    CurrentContinuousView,
    EntireManuscript,
}

#[derive(Clone, Debug, Default)]
struct PrintScopeContext {
    current_source_id: Option<String>,
    current_title: String,
    continuous_source_ids: Vec<String>,
    selected_text: Option<String>,
}

impl PrintScopeContext {
    fn available_scopes(&self) -> Vec<PrintScope> {
        let mut scopes = Vec::new();
        if self.selected_text.is_some() && self.current_source_id.is_some() {
            scopes.push(PrintScope::Selection);
        }
        if self.current_source_id.is_some() {
            scopes.push(PrintScope::CurrentDocument);
        }
        if !self.continuous_source_ids.is_empty() {
            scopes.push(PrintScope::CurrentContinuousView);
        }
        scopes.push(PrintScope::EntireManuscript);
        scopes
    }

    fn label(&self, scope: PrintScope) -> &'static str {
        match scope {
            PrintScope::Selection => "Selection",
            PrintScope::CurrentDocument => "Current Document",
            PrintScope::CurrentContinuousView => "Current Continuous View",
            PrintScope::EntireManuscript => "Entire Manuscript",
        }
    }
}

fn compile_source_id_from_buffer_key(source_key: &str) -> Option<String> {
    source_key
        .strip_prefix("scene:")
        .or_else(|| source_key.strip_prefix("content-unit:"))
        .map(str::to_owned)
}

#[derive(Clone, Debug, Default)]
struct NewFolderDialog {
    name: String,
    cursor: usize,
    selection_anchor: Option<usize>,
    /// 0 = name, 1 = create, 2 = cancel.
    focus: u8,
}

#[derive(Clone, Debug)]
struct EditorSnapshot {
    lines: Vec<String>,
    group_id: Option<uuid::Uuid>,
    group_size: Option<usize>,
}

/// Maps grapheme boundaries through a document revision without storing pane
/// view state in the document's undo history. The pane that invokes undo/redo
/// can rebase its current selection against changed text; peer panes retain
/// their own view state and are never restored from the document history.
fn map_text_offset_between_revisions(
    old: &str,
    new: &str,
    offset: usize,
    follow_insertions_before_retained_text: bool,
) -> usize {
    let old_boundaries = old
        .grapheme_indices(true)
        .map(|(byte, _)| byte)
        .chain(std::iter::once(old.len()))
        .collect::<Vec<_>>();
    let new_boundaries = new
        .grapheme_indices(true)
        .map(|(byte, _)| byte)
        .chain(std::iter::once(new.len()))
        .collect::<Vec<_>>();
    let old_graphemes = old.graphemes(true).collect::<Vec<_>>();
    let new_graphemes = new.graphemes(true).collect::<Vec<_>>();
    let old_count = old_graphemes.len();
    let new_count = new_graphemes.len();

    let mut prefix = 0;
    while prefix < old_count && prefix < new_count && old_graphemes[prefix] == new_graphemes[prefix]
    {
        prefix += 1;
    }
    let mut suffix = 0;
    while suffix < old_count.saturating_sub(prefix)
        && suffix < new_count.saturating_sub(prefix)
        && old_graphemes[old_count - suffix - 1] == new_graphemes[new_count - suffix - 1]
    {
        suffix += 1;
    }

    let old_middle_end = old_count - suffix;
    let new_middle_end = new_count - suffix;
    let mut left_boundaries = vec![None; old_count + 1];
    let mut right_boundaries = vec![None; old_count + 1];
    for index in 0..=prefix {
        left_boundaries[index] = Some(index);
        right_boundaries[index] = Some(index);
    }

    // Match retained graphemes in order inside the changed region. This
    // handles formatting edits that add/remove delimiters around selected
    // prose, as well as ordinary insertions and deletions, without a
    // document-sized quadratic diff table.
    let mut new_positions = HashMap::<&str, Vec<usize>>::new();
    for (index, grapheme) in new_graphemes
        .iter()
        .enumerate()
        .take(new_middle_end)
        .skip(prefix)
    {
        new_positions.entry(*grapheme).or_default().push(index);
    }
    let mut new_index = prefix;
    let mut matched_any = false;
    for old_index in prefix..old_middle_end {
        let matched = new_positions
            .get(old_graphemes[old_index])
            .and_then(|positions| positions.get(positions.partition_point(|i| *i < new_index)))
            .copied();
        if let Some(matched) = matched {
            matched_any = true;
            right_boundaries[old_index] = Some(matched);
            left_boundaries[old_index + 1] = Some(matched + 1);
            new_index = matched + 1;
        } else {
            right_boundaries[old_index] = Some(new_index);
            left_boundaries[old_index + 1] = Some(new_index);
        }
    }
    if old_middle_end > prefix {
        // If the changed region has no corresponding grapheme, its far edge
        // remains anchored immediately before the retained suffix.
        if !matched_any {
            left_boundaries[old_middle_end] = Some(new_middle_end);
        }
        right_boundaries[old_middle_end] = Some(new_middle_end);
    }
    for suffix_offset in 0..suffix {
        let old_index = old_middle_end + suffix_offset;
        let new_index = new_middle_end + suffix_offset;
        right_boundaries[old_index] = Some(new_index);
        left_boundaries[old_index + 1] = Some(new_index + 1);
    }

    let old_offset = offset.min(old.len());
    let old_boundary = old_boundaries
        .partition_point(|boundary| *boundary < old_offset)
        .min(old_boundaries.len() - 1);
    let boundary_index = if old_boundaries.get(old_boundary) == Some(&old_offset) {
        old_boundary
    } else {
        old_boundary.saturating_sub(1)
    };
    let boundary = if follow_insertions_before_retained_text {
        right_boundaries[boundary_index]
    } else {
        left_boundaries[boundary_index]
    }
    .unwrap_or(prefix)
    .min(new_count);
    new_boundaries[boundary]
}

fn manuscript_document_key(identity: &story_app::ManuscriptDocumentIdentity) -> String {
    match identity {
        story_app::ManuscriptDocumentIdentity::Scene(id) => format!("scene:{id}"),
        story_app::ManuscriptDocumentIdentity::ContentUnit(id) => format!("content-unit:{id}"),
    }
}

fn remap_editor_position_between_texts(
    old_text: &str,
    new_text: &str,
    old_lines: &[String],
    new_lines: &[String],
    position: (usize, usize),
    follow_insertions_before_retained_text: bool,
) -> (usize, usize) {
    let byte = editor_position_byte(old_lines, position.0, position.1);
    let mapped = map_text_offset_between_revisions(
        old_text,
        new_text,
        byte,
        follow_insertions_before_retained_text,
    );
    editor_position_from_byte(new_text, mapped).unwrap_or_else(|| {
        let row = position.0.min(new_lines.len().saturating_sub(1));
        (row, position.1.min(grapheme_count(&new_lines[row])))
    })
}

#[derive(Clone, Copy)]
enum CursorMotion {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct MenuState {
    top: usize,
    selected: usize,
}

#[derive(Clone, Debug)]
struct HelpPanel {
    title: String,
    lines: Vec<String>,
    scroll: usize,
}

#[derive(Clone, Debug)]
struct PluginPermissionReview {
    plugin_id: String,
    permissions: Vec<PermissionRequest>,
    approved: BTreeSet<PermissionRequest>,
    trust_unsandboxed: bool,
    selected: usize,
}

#[derive(Clone, Debug)]
struct PluginCommandChoice {
    plugin_id: String,
    command_id: String,
    label: String,
    context: String,
    menu: Option<String>,
    parameters: Vec<story_plugin_host::PluginParameter>,
    requires: Vec<String>,
    terminal_access: bool,
    shortcuts: Vec<String>,
}

#[derive(Clone, Debug)]
struct PluginProposalPreview {
    plugin_name: String,
    command_label: String,
    buffer_id: String,
    buffer_revision: u64,
    project_id: String,
    project_revision: String,
    byte_offset: usize,
    replace_range: Option<(usize, usize)>,
    cursor: (usize, usize),
    source: String,
    text: String,
}

#[derive(Clone, Debug)]
struct PluginCharacterProposalPreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    characters: Vec<story_core::Character>,
}

#[derive(Clone, Debug)]
struct PluginCharacterUpdatePreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    before: story_core::Character,
    after: story_core::Character,
    fields: std::collections::BTreeMap<String, serde_json::Value>,
}

#[derive(Clone, Debug)]
struct PluginCustomMetadataPreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    owner: story_core::CustomFieldOwner,
    definition: story_core::CustomFieldDefinition,
    before: Option<story_core::FieldValue>,
    after: Option<story_core::FieldValue>,
}

fn parse_plugin_custom_metadata_owner(
    kind: &str,
    identity: &str,
) -> Result<story_core::CustomFieldOwner, Box<dyn std::error::Error>> {
    let identity = uuid::Uuid::parse_str(identity)?;
    Ok(match kind {
        "book" => story_core::CustomFieldOwner::Book(story_core::ProjectId(identity)),
        "section" => story_core::CustomFieldOwner::Section(story_core::NodeId(identity)),
        "chapter" => story_core::CustomFieldOwner::Chapter(story_core::NodeId(identity)),
        "scene" => story_core::CustomFieldOwner::Scene(story_core::SceneId(identity)),
        "character" => story_core::CustomFieldOwner::Character(story_core::CharacterId(identity)),
        _ => return Err("unsupported custom metadata owner kind".into()),
    })
}

#[derive(Clone, Debug)]
struct PluginCharacterAssociationPreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    scene_id: story_core::SceneId,
    scene_title: String,
    characters: Vec<(story_core::CharacterId, String)>,
}

#[derive(Clone, Debug)]
struct PluginOutlineProposalPreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    parent_id: String,
    parent: story_storage::OutlineParent,
    position: u32,
    items: Vec<(story_core::NodeKind, String, Option<String>)>,
}

#[derive(Clone, Debug)]
struct PluginOutlineMovePreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    item_id: String,
    item_title: String,
    direction: String,
}

#[derive(Clone, Debug)]
struct PluginRelationshipProposalPreview {
    plugin_name: String,
    command_label: String,
    project_id: String,
    project_revision: String,
    relationships: Vec<(story_core::CharacterRelationship, String, String)>,
}

#[derive(Clone, Debug)]
struct PluginAiRequestPreview {
    plugin_name: String,
    command_label: String,
    model: String,
    instruction: String,
    source_text: String,
}

#[derive(Clone, Debug)]
struct PluginParameterDialog {
    choice: PluginCommandChoice,
    values: Vec<serde_json::Value>,
    selected: usize,
    edit_buffer: Option<String>,
    configure: bool,
    local_ai_model: bool,
}

#[derive(Clone, Debug)]
struct PluginShortcutDialog {
    plugin_id: String,
    choices: Vec<PluginCommandChoice>,
    selected: usize,
    capturing: bool,
}

const COMPILE_CONFIGURATION_PRESETS: &[(&str, &str)] = &[
    ("plain", "Plain text"),
    ("markdown", "Markdown"),
    ("submission", "Manuscript submission (DOCX)"),
    ("ebook", "Ebook (EPUB)"),
    ("paperback", "Paperback (PDF)"),
    ("proof", "Proof (PDF)"),
    ("odt", "OpenDocument (ODT)"),
    ("rtf", "Rich Text (RTF)"),
];

fn welcome_panel(has_progress: bool) -> HelpPanel {
    let mut lines = vec![
        "Choose a project action or start a tutorial. Tutorials use a disposable sample project."
            .into(),
        "Resume Last Project · continue the most recently opened book".into(),
        "New Project · choose Fiction or Non-fiction, then a location".into(),
        "Open Project · continue an existing Writer's IDE project".into(),
        "Recent Projects · reopen a project used recently".into(),
        "Import Scrivener Project · continue an existing manuscript".into(),
        "Guided Tour · overview of navigation, writing, references and publishing".into(),
        "Quick Start · create/open, write and save, then compile".into(),
        "Skip · continue directly to your project; Help remains available".into(),
        "Don't show this again · automatically resume the last project at startup".into(),
    ];
    if has_progress {
        lines.push("Resume Tutorial · return to saved progress".into());
    }
    lines.push("↑/↓ select · Enter choose · Esc skip".into());
    HelpPanel {
        title: "Welcome to Writer's IDE".into(),
        lines,
        scroll: 0,
    }
}

#[derive(Clone, Debug)]
struct CommandPaletteState {
    query: String,
    selected: usize,
    recent_commands: Vec<String>,
    exclude_command_id: Option<&'static str>,
    view_only: bool,
    buffer_only: bool,
    buffer_choices: Vec<BufferChoice>,
}

#[derive(Clone, Debug)]
struct BufferChoice {
    id: String,
    title: String,
    kind: &'static str,
    dirty: bool,
    visible_panes: usize,
    focused: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct CommandHistoryFile {
    version: u16,
    commands: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct RecentProjectsFile {
    version: u16,
    paths: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
struct RecentProjectPicker {
    paths: Vec<PathBuf>,
    selected: usize,
}

#[derive(Clone, Debug)]
struct SceneOpenPicker {
    scenes: Vec<(SceneId, String)>,
    selected: usize,
}

#[derive(Clone, Debug)]
struct CharacterChoicePicker {
    character: story_core::CharacterId,
    choices: Vec<(String, Option<String>)>,
    selected: usize,
    field: CharacterChoiceField,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CharacterChoiceField {
    Role,
    PrimaryPlotline,
    Gender,
}

const CHARACTER_PROFILE_FIELD_COUNT: usize = 18;
const CHARACTER_PROFILE_CUSTOM_METADATA_FIELD: usize = 4;
const CHARACTER_PROFILE_FIELD_LABELS: [&str; CHARACTER_PROFILE_FIELD_COUNT] = [
    "Full name:",
    "Preferred name:",
    "Gender:",
    "Role:",
    "Custom metadata:",
    "Aliases / nicknames:",
    "Public mask:",
    "Goals:",
    "Motivations:",
    "Vulnerability / leverage:",
    "Moral boundary:",
    "Primary plotline:",
    "Physical description:",
    "Background:",
    "Secrets:",
    "Internal conflict:",
    "External conflict:",
    "Notes:",
];

const CHARACTER_MENU_COMMANDS: &[&str] = &[
    "character.create",
    "character.edit-selected",
    "character.delete-selected",
    "character.open-scenes",
    "character.relationship-matrix",
    "character.relationship-edit",
    "character.relationship-delete",
    "character.show-profiles",
    "character.group-role",
    "character.group-flat",
    "character.group-plotline",
    "character.group-custom",
    "character.search",
    "character.clear-search",
];

fn menu_category_available(state: &AppState, index: usize) -> bool {
    let workspace = menu_workspace(state);
    if index == PLUGIN_MENU_INDEX {
        return state.plugin_host.as_ref().is_some_and(|host| {
            host.plugins().any(|plugin| {
                !plugin.manifest.commands.is_empty()
                    && host
                        .settings(&plugin.manifest.plugin.id)
                        .is_some_and(|settings| settings.enabled)
            })
        });
    }
    if index == OUTLINE_MENU_INDEX {
        return is_manuscript_outliner(workspace) || workspace == Workspace::Characters;
    }
    if index == RESEARCH_MENU_INDEX {
        return matches!(workspace, Workspace::Research | Workspace::Reading);
    }
    if index == TABLE_MENU_INDEX {
        return state.cursor_is_table_row();
    }
    // The compact card presentation leaves Publish to the command search.
    !(workspace == Workspace::Cards && index == PUBLISH_MENU_INDEX)
}

fn menu_category_label(state: &AppState, index: usize) -> &'static str {
    if index == OUTLINE_MENU_INDEX && menu_workspace(state) == Workspace::Characters {
        "Characters"
    } else if index == TABLE_MENU_INDEX {
        "Table"
    } else {
        MENU_CATEGORIES[index]
    }
}

fn visible_menu_category_indices(state: &AppState) -> Vec<usize> {
    let mut visible = (0..MENU_CATEGORIES.len())
        .filter(|index| menu_category_available(state, *index))
        .collect::<Vec<_>>();
    let buffer = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Buffer")
        .unwrap();
    visible.retain(|index| *index != buffer);
    let after_view = visible
        .iter()
        .position(|index| *index == VIEW_MENU_INDEX)
        .unwrap()
        + 1;
    visible.insert(after_view, buffer);
    let analysis = MENU_CATEGORIES
        .iter()
        .position(|category| *category == "Analysis")
        .unwrap();
    visible.retain(|index| *index != analysis);
    let after_review = visible
        .iter()
        .position(|index| MENU_CATEGORIES[*index] == "Review")
        .unwrap()
        + 1;
    visible.insert(after_review, analysis);
    visible
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PaneViewSnapshot {
    pane_id: u64,
    #[serde(default)]
    insertion_format: pane_registry::InlineFormatState,
    /// Only read when migrating sessions written before layout leaves and
    /// panes shared one stable identity. New snapshots omit this field.
    #[serde(default, skip_serializing)]
    layout_id: Option<u64>,
    source_key: String,
    #[serde(default)]
    continuous_edit: Option<pane_registry::ContinuousEditPane>,
    scene_id: Option<String>,
    workspace: Workspace,
    selected: usize,
    #[serde(default = "default_character_group_by")]
    character_group_by: String,
    #[serde(default)]
    character_collapsed_groups: Vec<String>,
    #[serde(default)]
    character_search_query: String,
    #[serde(default)]
    character_search_restore_id: Option<String>,
    #[serde(default)]
    analytics_expanded_categories: Vec<String>,
    selection_key: Option<String>,
    cursor: (usize, usize),
    scroll: usize,
    #[serde(default = "default_editor_viewport_width")]
    editor_viewport_width: usize,
    #[serde(default = "default_editor_viewport_height")]
    editor_viewport_height: usize,
    editor_selection: Option<(usize, usize)>,
    narrowed_passage: Option<(usize, usize)>,
    extra_cursors: Vec<(usize, usize)>,
    follow_context: bool,
    shared_scene: bool,
    ownership: PaneOwnership,
    #[serde(default)]
    transient_buffer_contents: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    display: Option<EditorDisplay>,
    #[serde(default)]
    collapsed_outline_nodes: Option<Vec<String>>,
    #[serde(default)]
    collapsed_outline_scenes: Vec<String>,
    #[serde(default)]
    outline_book_collapsed: bool,
    #[serde(default)]
    outliner_columns: Vec<OutlinerColumn>,
    #[serde(default)]
    outliner_column_widths: Vec<(OutlinerColumn, u16)>,
    #[serde(default)]
    scene_presentation_sort: ScenePresentationSort,
    #[serde(default)]
    outline_filter_query: Option<story_core::QueryId>,
    #[serde(default)]
    selected_scenes: Vec<String>,
    #[serde(default)]
    selected_structural_nodes: Vec<String>,
    #[serde(default)]
    removed_scenes_list: bool,
    #[serde(default)]
    removed_scenes_return: Option<RemovedScenesReturn>,
    #[serde(default)]
    removed_content_units_list: bool,
    #[serde(default)]
    removed_structural_nodes_list: bool,
    #[serde(default)]
    outline_root: Option<NodeId>,
    #[serde(default)]
    scene_search_ids: Option<Vec<SceneId>>,
    #[serde(default)]
    reading_document: Option<String>,
    #[serde(default)]
    reading_offset: u64,
    #[serde(default)]
    reading_focus: bool,
    #[serde(default)]
    reading_selection_start: Option<u64>,
    #[serde(default)]
    reading_removed_list: bool,
    #[serde(default)]
    planning_board_id: Option<String>,
    #[serde(default)]
    planning_board_view: Option<PlanningBoardView>,
}

fn default_character_group_by() -> String {
    "role".into()
}

fn default_editor_viewport_width() -> usize {
    78
}

fn default_editor_viewport_height() -> usize {
    18
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct EditorDisplay {
    show_formatting_marks: bool,
    rendered_markdown: bool,
}

impl Default for EditorDisplay {
    fn default() -> Self {
        Self {
            show_formatting_marks: false,
            rendered_markdown: true,
        }
    }
}

impl From<&EditorPreferences> for EditorDisplay {
    fn from(preferences: &EditorPreferences) -> Self {
        Self {
            show_formatting_marks: preferences.show_formatting_marks,
            rendered_markdown: preferences.rendered_markdown,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SessionSnapshot {
    #[serde(default)]
    project_id: Option<story_core::ProjectId>,
    /// Shared file-browser location for author dialogs. A missing or stale
    /// directory is ignored during restoration and each dialog uses its
    /// normal starting location.
    #[serde(default)]
    last_file_browser_directory: Option<String>,
    #[serde(default)]
    #[serde(alias = "scratch_recovery")]
    buffer_recovery: Vec<pane_registry::RecoveryBuffer>,
    /// Read only as a fallback for legacy sessions without pane records.
    #[serde(default, skip_serializing)]
    workspace: String,
    /// Read only for legacy selection restoration; modern selection is local
    /// to each pane's view snapshot.
    #[serde(default, skip_serializing)]
    selected_scene: Option<String>,
    /// Read for legacy sessions only. New sessions store each pane's buffer
    /// identity in `pane_view_states` and must not persist a global active
    /// manuscript document identity.
    #[serde(default, skip_serializing)]
    editing_scene: Option<String>,
    #[serde(default, skip_serializing)]
    editing_content_unit: Option<String>,
    #[serde(default, skip_serializing)]
    primary_pane_scene: Option<String>,
    #[serde(default, skip_serializing)]
    primary_pane_content_unit: Option<String>,
    #[serde(default, skip_serializing)]
    primary_pane_cursor: (usize, usize),
    #[serde(default, skip_serializing)]
    primary_pane_scroll: usize,
    #[serde(default, skip_serializing)]
    primary_pane_workspace: Workspace,
    #[serde(default, skip_serializing)]
    primary_pane_selected: usize,
    #[serde(default, skip_serializing)]
    primary_pane_selection_key: Option<String>,
    #[serde(default, skip_serializing)]
    primary_editor_selection: Option<(usize, usize)>,
    #[serde(default, skip_serializing)]
    primary_narrowed_passage: Option<(usize, usize)>,
    #[serde(default, skip_serializing)]
    primary_extra_cursors: Vec<(usize, usize)>,
    #[serde(default, skip_serializing)]
    cursor: (usize, usize),
    #[serde(default, skip_serializing)]
    selected: usize,
    #[serde(default)]
    narrowed_chapter: Option<String>,
    #[serde(default)]
    narrowed_node: Option<String>,
    /// Legacy fallback; modern reading identity and offset belong to a pane.
    #[serde(default, skip_serializing)]
    reading_document: Option<String>,
    #[serde(default, skip_serializing)]
    reading_offset: u64,
    #[serde(default)]
    editor_focus_mode: bool,
    #[serde(default = "default_split_ratio")]
    horizontal_split_ratio: u16,
    #[serde(default = "default_split_ratio")]
    vertical_split_ratio: u16,
    /// Retained for reading older session files; assembly identity is now in
    /// the owning pane's stable source key.
    #[serde(default, skip_serializing)]
    assembly_draft: Option<String>,
    /// Legacy single-view fallback. Modern snapshots store board identity and
    /// viewport with the pane that displays them.
    #[serde(default, skip_serializing)]
    planning_board_id: Option<String>,
    #[serde(default, skip_serializing)]
    planning_board_view: Option<PlanningBoardView>,
    #[serde(default, skip_serializing)]
    collapsed_outline_nodes: Vec<String>,
    #[serde(default)]
    writing_stats_enabled: bool,
    #[serde(default)]
    typed_characters: u64,
    #[serde(default)]
    pasted_characters: u64,
    #[serde(default)]
    successful_saves: u64,
    #[serde(default, skip_serializing)]
    reference_scene: Option<String>,
    #[serde(default, skip_serializing)]
    reference_scroll: usize,
    #[serde(default, skip_serializing)]
    reference_scenes: Vec<String>,
    #[serde(default, skip_serializing)]
    reference_sources: Vec<String>,
    #[serde(default, skip_serializing)]
    reference_buffer_contents: Vec<String>,
    #[serde(default, skip_serializing)]
    focused_secondary_index: usize,
    #[serde(default, skip_serializing)]
    selected_additional_pane_id: Option<u64>,
    #[serde(default, skip_serializing)]
    reference_scrolls: Vec<usize>,
    #[serde(default, skip_serializing)]
    focused_pane_is_secondary: bool,
    #[serde(default, skip_serializing)]
    reference_follow_modes: Vec<bool>,
    #[serde(default, skip_serializing)]
    reference_shared_scenes: Vec<bool>,
    #[serde(default, skip_serializing)]
    reference_cursors: Vec<(usize, usize)>,
    #[serde(default, skip_serializing)]
    secondary_panes_hidden: bool,
    #[serde(default)]
    pane_layout: Option<pane_layout::PaneLayout>,
    #[serde(default)]
    restore_pane_layout: Option<pane_layout::PaneLayout>,
    /// Pane-local state keyed by stable identity. Legacy primary/reference
    /// arrays below remain readable while older session files are migrated.
    #[serde(default)]
    pane_view_states: Vec<PaneViewSnapshot>,
    #[serde(default = "default_focused_pane_id")]
    focused_pane_id: u64,
    #[serde(default)]
    next_pane_id: Option<u64>,
    #[serde(default, skip_serializing)]
    reference_layout_ids: Vec<Option<u64>>,
    #[serde(default, skip_serializing)]
    reference_ownership: Vec<PaneOwnership>,
    #[serde(default, skip_serializing)]
    reference_workspaces: Vec<Workspace>,
    #[serde(default, skip_serializing)]
    reference_selections: Vec<usize>,
    #[serde(default, skip_serializing)]
    reference_selection_keys: Vec<Option<String>>,
    #[serde(default, skip_serializing)]
    reference_editor_selections: Vec<Option<(usize, usize)>>,
    #[serde(default, skip_serializing)]
    reference_narrowed_passages: Vec<Option<(usize, usize)>>,
    #[serde(default, skip_serializing)]
    reference_extra_cursors: Vec<Vec<(usize, usize)>>,
}

impl SessionSnapshot {
    fn legacy_layout_identity_map(&self) -> Option<BTreeMap<u64, u64>> {
        let mut legacy_to_pane = BTreeMap::new();
        if self.pane_view_states.is_empty() {
            legacy_to_pane.insert(1, 1);
            for layout_id in self.reference_layout_ids.iter().flatten() {
                legacy_to_pane.insert(*layout_id, *layout_id);
            }
        } else {
            for pane in &self.pane_view_states {
                if let Some(layout_id) = pane.layout_id
                    && legacy_to_pane.insert(layout_id, pane.pane_id).is_some()
                {
                    return None;
                }
            }
        }
        Some(legacy_to_pane)
    }

    fn normalize_legacy_layout_identities(
        legacy_to_pane: &BTreeMap<u64, u64>,
        panes: &PaneStates,
        active: &mut Option<pane_layout::PaneLayout>,
        restore: &mut Option<pane_layout::PaneLayout>,
    ) -> bool {
        fn remap(
            layout: &mut pane_layout::PaneLayout,
            legacy_to_pane: &BTreeMap<u64, u64>,
            panes: &PaneStates,
        ) -> bool {
            let mut mapping = Vec::new();
            let mut destinations = BTreeSet::new();
            for layout_id in layout.panes() {
                let pane_id = legacy_to_pane
                    .get(&layout_id)
                    .copied()
                    .or_else(|| panes.get(layout_id).map(|pane| pane.pane_id));
                let Some(pane_id) = pane_id.filter(|pane_id| panes.get(*pane_id).is_some()) else {
                    return false;
                };
                if !destinations.insert(pane_id) {
                    return false;
                }
                mapping.push((layout_id, pane_id));
            }
            layout.remap_panes(&mapping).is_ok()
        }

        let mut normalized_active = active.clone();
        let mut normalized_restore = restore.clone();
        if normalized_active
            .as_mut()
            .is_some_and(|layout| !remap(layout, legacy_to_pane, panes))
            || normalized_restore
                .as_mut()
                .is_some_and(|layout| !remap(layout, legacy_to_pane, panes))
        {
            return false;
        }
        *active = normalized_active;
        *restore = normalized_restore;
        true
    }

    fn repair_duplicate_pane_ids(&mut self) -> Result<bool, pane_layout::LayoutError> {
        let identities = self
            .pane_view_states
            .iter()
            .map(|pane| pane.pane_id)
            .collect::<BTreeSet<_>>();
        if identities.len() == self.pane_view_states.len() {
            return Ok(false);
        }
        let mut next = identities
            .last()
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(pane_layout::LayoutError::PaneIdExhausted)?
            .max(self.next_pane_id.unwrap_or(1));
        // The legacy layout focus disambiguates duplicate pane records. The
        // standalone session focus ID may itself collide with a stale pane ID.
        let focused_layout = self
            .pane_layout
            .as_mut()
            .and_then(pane_layout::PaneLayout::take_legacy_focus);
        let mut retained = BTreeSet::new();
        for pane in &mut self.pane_view_states {
            if retained.insert(pane.pane_id) {
                continue;
            }
            let identity = next;
            next = next
                .checked_add(1)
                .ok_or(pane_layout::LayoutError::PaneIdExhausted)?;
            pane.pane_id = identity;
            if focused_layout.is_some() && pane.layout_id == focused_layout {
                self.focused_pane_id = identity;
            }
        }
        self.next_pane_id = Some(next);
        Ok(true)
    }
}

fn read_session_snapshot(
    path: &Path,
    project_id: story_core::ProjectId,
) -> Result<Option<(SessionSnapshot, String)>, Box<dyn std::error::Error>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not read the previous session: {error}").into()),
    };
    Ok(Some((
        parse_session_snapshot(path, project_id, &bytes)?,
        story_storage::sha256_bytes(&bytes),
    )))
}

fn parse_session_snapshot(
    path: &Path,
    project_id: story_core::ProjectId,
    bytes: &[u8],
) -> Result<SessionSnapshot, Box<dyn std::error::Error>> {
    let snapshot: SessionSnapshot = serde_json::from_slice(bytes).map_err(|error| {
        format!(
            "The saved session at {} is invalid: {error}. Preserve and move that file before opening this project.",
            path.display()
        )
    })?;
    if let Some(id) = snapshot.project_id
        && id != project_id
    {
        return Err(format!(
            "The saved session at {} belongs to another project. Preserve and move that file before opening this project.",
            path.display()
        )
        .into());
    }
    if snapshot
        .buffer_recovery
        .iter()
        .any(|buffer| !buffer.has_lines())
    {
        return Err(format!(
            "The saved session at {} is invalid: a recovered buffer has no lines. Preserve and move that file before opening this project.",
            path.display()
        )
        .into());
    }
    let mut identities = std::collections::BTreeSet::new();
    if snapshot
        .buffer_recovery
        .iter()
        .any(|buffer| !buffer.has_supported_identity() || !identities.insert(buffer.id()))
    {
        return Err(format!(
            "The saved session at {} is invalid: recovered buffers have an unsupported or duplicate identity. Preserve and move that file before opening this project.",
            path.display()
        )
        .into());
    }
    Ok(snapshot)
}

fn publish_session_checkpoint(
    temporary: tempfile::NamedTempFile,
    path: &Path,
    previous: Option<&[u8]>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Read;
    let unchanged = match (fs::File::open(path), previous) {
        (Err(error), None) if error.kind() == io::ErrorKind::NotFound => true,
        (Err(error), Some(_)) if error.kind() == io::ErrorKind::NotFound => false,
        (Err(error), _) => return Err(error.into()),
        (Ok(_), None) => false,
        (Ok(mut file), Some(expected)) => {
            let mut buffer = [0; 8192];
            let mut matches = true;
            for chunk in expected.chunks(buffer.len()) {
                match file.read_exact(&mut buffer[..chunk.len()]) {
                    Ok(()) if &buffer[..chunk.len()] == chunk => {}
                    Ok(()) => {
                        matches = false;
                        break;
                    }
                    Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                        matches = false;
                        break;
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            matches && file.read(&mut buffer[..1])? == 0
        }
    };
    if !unchanged {
        return Err(
            "The saved session changed outside WIDE; preserve it and resolve the conflict before checkpointing."
                .into(),
        );
    }
    temporary.persist(path)?;
    Ok(())
}

#[derive(Clone, Debug)]
enum TimelineItem {
    Scene(Box<story_storage::SceneRecord>),
    Event(story_storage::EventSummary),
}

fn timeline_item_selection_key(item: &TimelineItem) -> String {
    match item {
        TimelineItem::Scene(scene) => format!("scene:{}", scene.scene.id),
        TimelineItem::Event(event) => format!("event:{}", event.id),
    }
}

fn timeline_item_index_for_key(items: &[TimelineItem], key: &str) -> Option<usize> {
    items
        .iter()
        .position(|item| timeline_item_selection_key(item) == key)
}

fn sync_focused_timeline_selection(state: &mut AppState) {
    if state.workspace != Workspace::Timeline {
        return;
    }
    let key = timeline_items(&state.app)
        .get(state.selected)
        .map(timeline_item_selection_key);
    let selected = state.selected;
    if let Some(pane) = state.focused_registered_pane_mut()
        && pane.workspace == Workspace::Timeline
    {
        pane.selected = selected;
        pane.selection_key = key;
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RevisionHunk {
    diff_lines: std::ops::Range<usize>,
    selection: story_core::SnapshotRestoreSelection,
}

#[derive(Clone, Debug)]
struct PendingCommandSequence {
    context: String,
    sequence: Vec<KeyEvent>,
    started: Instant,
}

#[derive(Clone, Debug)]
struct KeybindingManagerState {
    selected: usize,
    context_index: usize,
    user_scope: bool,
    filter: String,
    filtering: bool,
    capture_command_id: Option<String>,
    capture_sequence: Vec<KeyEvent>,
    pending_capture: Option<(String, String)>,
    confirm_reset_all: bool,
}

#[derive(Clone, Debug)]
struct PlanningBoardDrag {
    item_id: story_core::PlanningBoardItemId,
    origin: (f64, f64),
    pointer_origin: (f64, f64),
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PlanningBoardView {
    board_id: story_core::PlanningBoardId,
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct EditorToolsFile {
    version: u16,
    #[serde(default)]
    snippets: BTreeMap<String, String>,
    #[serde(default)]
    registers: BTreeMap<String, String>,
    #[serde(default)]
    macros: BTreeMap<String, Vec<story_core::EditMacroOp>>,
    #[serde(default)]
    command_macros: BTreeMap<String, Vec<RecordedCommand>>,
    #[serde(default)]
    recording_command_macro: Option<(String, Vec<RecordedCommand>)>,
    #[serde(default)]
    bookmarks: BTreeMap<String, EditorBookmark>,
    #[serde(default)]
    kill_ring: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct UserSnippetsFile {
    #[serde(default)]
    snippets: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct RecordedCommand {
    command_id: String,
    invocation: String,
}

#[derive(Clone, Debug)]
struct LastYank {
    buffer_id: String,
    range: std::ops::Range<usize>,
    text: String,
}

#[derive(Clone, Debug)]
struct MacroPreview {
    name: String,
    repetitions: usize,
    buffer_id: String,
    source: String,
    proposed: String,
}

#[derive(Clone, Debug)]
struct MultiReplacePreview {
    buffer_id: String,
    source: String,
    proposed: String,
    ranges: Vec<std::ops::Range<usize>>,
}

#[derive(Clone, Debug)]
struct SnippetPreview {
    buffer_id: String,
    name: String,
    scope: String,
    source: String,
    proposed: String,
    cursor_byte: usize,
    expansion_cursor_byte: usize,
}

#[derive(Clone, Debug)]
struct SnippetChoice {
    name: String,
    personal: bool,
}

#[derive(Clone, Debug)]
struct SnippetChooser {
    choices: Vec<SnippetChoice>,
    selected: usize,
}

#[derive(Clone, Debug)]
struct SpecialCharacterPicker {
    query: String,
    selected: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SpecialCharacterChoice {
    character: char,
    name: String,
    recent: bool,
}

#[derive(Clone, Debug)]
struct ReplaceTarget {
    scene: SceneId,
    title: String,
    expected_hash: String,
    original: String,
    proposed: String,
    replacements: usize,
    pattern: String,
    replacement: String,
    options: story_core::FindOptions,
    language_tag: String,
    accent_sensitive: bool,
    selected_file: bool,
    selected_matches: Vec<bool>,
}

fn replace_preview_match_ranges(target: &ReplaceTarget) -> Vec<std::ops::Range<usize>> {
    story_core::find_matches_with_locale(
        &target.original,
        &target.pattern,
        target.options,
        &target.language_tag,
        target.accent_sensitive,
    )
    .unwrap_or_default()
}

fn highlighted_review_lines(
    source: &str,
    highlight: Option<std::ops::Range<usize>>,
) -> Vec<Line<'static>> {
    let highlight_style = Style::default()
        .fg(Color::Black)
        .bg(Color::Yellow)
        .add_modifier(Modifier::BOLD);
    let mut offset = 0usize;
    source
        .split('\n')
        .map(|line| {
            let line_end = offset + line.len();
            let mut spans = Vec::new();
            if let Some(range) = highlight
                .as_ref()
                .filter(|range| range.start < line_end && range.end > offset)
            {
                let start = range.start.saturating_sub(offset).min(line.len());
                let end = range.end.saturating_sub(offset).min(line.len());
                if start > 0 {
                    spans.push(Span::raw(line[..start].to_owned()));
                }
                if start < end {
                    spans.push(Span::styled(line[start..end].to_owned(), highlight_style));
                }
                if end < line.len() {
                    spans.push(Span::raw(line[end..].to_owned()));
                }
            } else {
                spans.push(Span::raw(line.to_owned()));
            }
            offset = line_end + 1;
            Line::from(spans)
        })
        .collect()
}

fn replace_preview_proposed_range(
    ranges: &[std::ops::Range<usize>],
    selected: &[bool],
    active: usize,
    replacement_len: usize,
) -> Option<std::ops::Range<usize>> {
    let active_range = ranges.get(active)?;
    let preceding_delta: isize = ranges
        .iter()
        .take(active)
        .enumerate()
        .filter_map(|(index, range)| {
            selected
                .get(index)
                .copied()
                .unwrap_or(false)
                .then_some(replacement_len as isize - (range.end - range.start) as isize)
        })
        .sum();
    let start = (active_range.start as isize + preceding_delta)
        .try_into()
        .ok()?;
    let length = if selected.get(active).copied().unwrap_or(false) {
        replacement_len
    } else {
        active_range.end - active_range.start
    };
    Some(start..start.checked_add(length)?)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ReplaceRecoveryFile {
    version: u16,
    operation_id: String,
    entries: Vec<ReplaceRecoveryEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ReplaceRecoveryEntry {
    scene_id: SceneId,
    title: String,
    original: String,
    expected_hash: String,
    proposed: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ReplaceUndoFile {
    version: u16,
    operation_id: String,
    entries: Vec<ReplaceUndoEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ReplaceUndoEntry {
    scene_id: SceneId,
    title: String,
    before: String,
    after: String,
    after_hash: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ExSubstitution {
    current_line_only: bool,
    pattern: String,
    replacement: String,
    global_per_line: bool,
    case_sensitive: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EditorBookmark {
    scene_id: SceneId,
    offset: usize,
    quote: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct ResolvedEditorBookmark {
    scene_id: SceneId,
    cursor: (usize, usize),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TextExpansionFile {
    text_expansion: TextExpansionConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EditorPreferencesFile {
    editor: EditorPreferences,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct TextExpansionConfig {
    enabled: bool,
    triggers: Vec<String>,
    mappings: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct EditorPreferences {
    line_ending: String,
    indentation: String,
    indent_width: usize,
    #[serde(default)]
    show_formatting_marks: bool,
    #[serde(default = "default_rendered_markdown")]
    rendered_markdown: bool,
    contextual_help: bool,
    #[serde(default)]
    recent_special_characters: Vec<String>,
    #[serde(default = "default_date_format")]
    date_format: String,
    #[serde(default = "default_custom_date_format")]
    custom_date_format: String,
    #[serde(default = "default_time_format")]
    time_format: String,
    #[serde(default = "default_time_zone")]
    time_zone: String,
    #[serde(default = "default_automatic_backups")]
    automatic_backups: bool,
    #[serde(default = "default_backup_interval_minutes")]
    backup_interval_minutes: u16,
    #[serde(default = "default_backup_retention")]
    backup_retention: usize,
    #[serde(default)]
    backup_destination: String,
    #[serde(default = "default_backup_on_exit")]
    backup_on_exit: bool,
    #[serde(default = "default_backup_on_close")]
    backup_on_close: bool,
    #[serde(default = "default_backup_changed_only")]
    backup_changed_only: bool,
}

fn default_automatic_backups() -> bool {
    true
}
fn default_backup_interval_minutes() -> u16 {
    15
}
fn default_backup_retention() -> usize {
    24
}
fn default_backup_on_exit() -> bool {
    true
}
fn default_backup_on_close() -> bool {
    true
}
fn default_backup_changed_only() -> bool {
    true
}

fn default_date_format() -> String {
    "auto".into()
}
fn default_custom_date_format() -> String {
    "dd/MM/yyyy".into()
}
fn default_rendered_markdown() -> bool {
    true
}
fn default_time_format() -> String {
    "auto".into()
}
fn default_time_zone() -> String {
    "local".into()
}

impl Default for EditorPreferences {
    fn default() -> Self {
        Self {
            line_ending: "lf".into(),
            indentation: "tabs".into(),
            indent_width: 4,
            show_formatting_marks: false,
            rendered_markdown: true,
            contextual_help: true,
            recent_special_characters: Vec::new(),
            date_format: default_date_format(),
            custom_date_format: default_custom_date_format(),
            time_format: default_time_format(),
            time_zone: default_time_zone(),
            automatic_backups: default_automatic_backups(),
            backup_interval_minutes: default_backup_interval_minutes(),
            backup_retention: default_backup_retention(),
            backup_destination: String::new(),
            backup_on_exit: default_backup_on_exit(),
            backup_on_close: default_backup_on_close(),
            backup_changed_only: default_backup_changed_only(),
        }
    }
}

impl Default for TextExpansionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            triggers: vec!["space".into(), "enter".into()],
            mappings: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct CoverageConfig {
    version: u16,
    #[serde(default)]
    requirements: Vec<CoverageConfigEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CoverageConfigEntry {
    id: String,
    label: String,
    entity_id: String,
    dimension: String,
    minimum_scenes: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ChallengeConfig {
    version: u16,
    #[serde(default = "default_kamikaze_idle_seconds")]
    kamikaze_idle_seconds: u64,
    #[serde(default = "default_challenge_pauses")]
    grace_pauses: u8,
    #[serde(default = "default_challenge_deletion_rate")]
    deletion_words_per_penalty: u32,
    #[serde(default = "default_challenge_taunt")]
    failure_taunt: String,
}

struct ChallengeStart {
    target_words: u32,
    duration_seconds: u32,
    mode: String,
    destination_scene: Option<SceneId>,
}

fn default_kamikaze_idle_seconds() -> u64 {
    10
}

fn default_challenge_pauses() -> u8 {
    2
}

fn default_challenge_deletion_rate() -> u32 {
    1
}

fn default_challenge_taunt() -> String {
    "Apparently {words} words was too much to ask.".into()
}

impl Default for ChallengeConfig {
    fn default() -> Self {
        Self {
            version: 1,
            kamikaze_idle_seconds: default_kamikaze_idle_seconds(),
            grace_pauses: default_challenge_pauses(),
            deletion_words_per_penalty: default_challenge_deletion_rate(),
            failure_taunt: default_challenge_taunt(),
        }
    }
}

fn imported_unicode_feedback(warnings: &str) -> Option<String> {
    // Staged manuscript imports store warning arrays as JSON, while the
    // Scrivener importer stores a human-readable summary. Accept both forms
    // so the author sees the same policy feedback for either import route.
    let decoded;
    let warnings = match serde_json::from_str::<Vec<String>>(warnings) {
        Ok(items) => {
            decoded = items.join("; ");
            decoded.as_str()
        }
        Err(_) => warnings,
    };
    let marker = ["Unicode review:", "Unicode import policy applied"]
        .iter()
        .filter_map(|marker| warnings.find(marker).map(|index| (index, *marker)))
        .min_by_key(|(index, _)| *index)?;
    let text = warnings[marker.0..]
        .split(';')
        .next()
        .unwrap_or_default()
        .trim();
    if text.is_empty() {
        return None;
    }
    if text.starts_with("Unicode review:") {
        let count = text
            .trim_start_matches("Unicode review:")
            .split_whitespace()
            .next()
            .unwrap_or("some");
        return Some(format!("Unicode review: {count} · Tools > Inspect Unicode"));
    }
    if let Some(applied) = text
        .strip_prefix("Unicode import policy applied ")
        .and_then(|text| text.split_whitespace().next())
    {
        let remaining = warnings[marker.0..]
            .split_once(';')
            .and_then(|(_, rest)| rest.split_whitespace().next())
            .unwrap_or("0");
        return Some(format!(
            "Unicode normalised: {applied} · review: {remaining}"
        ));
    }
    Some(text.to_owned())
}

fn command_for_effective_shortcut(state: &AppState, key: KeyEvent) -> Option<CommandSpec> {
    command_registry().into_iter().find(|command| {
        // In an editor reference pane, Ctrl+C copies the selected reference
        // passage. Let the reference-view handler keep that established meaning
        // instead of routing it to the manuscript selection command.
        !(state.workspace == Workspace::Editor
            && !state.focused_pane_is_editable_manuscript_buffer()
            && !state.focused_pane_shares_open_scene()
            && command.id == "edit.copy-selection"
            && key.code == KeyCode::Char('c')
            && key.modifiers == KeyModifiers::CONTROL)
            && !matches!(command.action, CommandAction::Workspace(_))
            && effective_command_shortcuts(state, *command)
                .iter()
                .any(|shortcut| {
                    parse_effective_shortcut(shortcut).is_ok_and(|event| {
                        same_keycode(event.code, key.code) && event.modifiers == key.modifiers
                    })
                })
    })
}

fn workspace_command_for_shortcut(state: &AppState, key: KeyEvent) -> Option<CommandSpec> {
    command_registry().into_iter().find(|command| {
        matches!(command.action, CommandAction::Workspace(_))
            && effective_command_shortcuts(state, *command)
                .iter()
                .any(|shortcut| {
                    parse_effective_shortcut(shortcut).is_ok_and(|event| {
                        same_keycode(event.code, key.code) && event.modifiers == key.modifiers
                    })
                })
    })
}

fn registered_global_command_for_key(state: &AppState, key: KeyEvent) -> Option<CommandSpec> {
    let tutorial_modal_open = state
        .help_panel
        .as_ref()
        .is_some_and(|panel| panel.title.starts_with("Tutorial ·"));
    if let Some((_, command_id)) = state
        .command_bindings
        .iter()
        .find(|(event, _)| same_keycode(event.code, key.code) && event.modifiers == key.modifiers)
        && let Some(command) = command_by_id(command_id)
        && (!tutorial_modal_open || !is_global_pane_command(command))
    {
        return Some(command);
    }
    let context = active_keybinding_context(state);
    let context_bindings = state
        .context_command_bindings
        .iter()
        .filter(|binding| {
            binding.context == context
                && binding.sequence.first().is_some_and(|event| {
                    same_keycode(event.code, key.code) && event.modifiers == key.modifiers
                })
        })
        .collect::<Vec<_>>();
    if !context_bindings.is_empty() {
        return context_bindings
            .iter()
            .find(|binding| binding.sequence.len() == 1)
            .and_then(|binding| command_by_id(&binding.command_id))
            .filter(|command| !tutorial_modal_open || !is_global_pane_command(*command));
    }
    // An unmodified printable key in the manuscript editor is text input by
    // default. User command and contextual bindings have already been checked
    // above, so walking and rebuilding the full command registry for every
    // ordinary character is unnecessary and makes sustained typing costly.
    if state.workspace == Workspace::Editor
        && key.modifiers.is_empty()
        && matches!(key.code, KeyCode::Char(character) if !character.is_control())
    {
        return None;
    }
    // Traditional terminals encode Ctrl+/ as ASCII 0x1F. Crossterm decodes
    // that control byte as Ctrl+7, so recognise it as the menu chord unless
    // an explicit user binding already claimed Ctrl+_.
    if key.code == KeyCode::Char('7')
        && key.modifiers == KeyModifiers::CONTROL
        && let Some(menu) = command_for_effective_shortcut(
            state,
            KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL),
        )
        && menu.id == "menu.main"
    {
        return Some(menu);
    }
    let modal_is_open = state.mode.is_some()
        || state.command_palette.is_some()
        || state.menu.is_some()
        || state.find_panel.is_some()
        || state.keybinding_manager.is_some()
        || state.series_form.is_some()
        || state.macro_preview.is_some()
        || state.multi_replace_preview.is_some()
        || state.snippet_preview.is_some()
        || state.snippet_chooser.is_some()
        || state.special_character_picker.is_some();
    let modal_is_open = modal_is_open
        || state.scene_open_picker.is_some()
        || state.character_choice_picker.is_some();
    let modal_is_open = modal_is_open
        || state.analytics_export_picker.is_some()
        || state.analytics_report_dialog.is_some()
        || state.structural_conversion.is_some()
        || state.bulk_node_insert.is_some()
        || state.challenge_draft_picker.is_some()
        || state.challenge_draft_save.is_some()
        || state.scene_status_picker.is_some()
        || state.unicode_scope_picker.is_some()
        || state.unicode_paste_review.is_some()
        || state.manuscript_status_settings.is_some();
    let modal_is_open = modal_is_open || tutorial_modal_open;
    if let Some(help) = command_for_effective_shortcut(state, key)
        .filter(|command| command.action == CommandAction::Help)
    {
        return Some(help);
    }
    if !modal_is_open
        && let Some(save) = command_for_effective_shortcut(state, key)
        && save.action == CommandAction::Save
    {
        return Some(save);
    }
    if !modal_is_open
        && let Some(command) = command_for_effective_shortcut(state, key)
        && (command.action == CommandAction::WindowPrefix
            || command.action == CommandAction::Save
            || is_global_pane_command(command))
    {
        return Some(command);
    }
    if !modal_is_open
        && !(state.workspace == Workspace::Editor
            && matches!(key.code, KeyCode::F(3 | 5 | 11 | 12)))
        && let Some(command) = workspace_command_for_shortcut(state, key)
    {
        return Some(command);
    }
    if !modal_is_open
        && matches!(
            focused_workspace(state),
            Workspace::Outline | Workspace::Cards
        )
        && let Some(command) = command_for_effective_shortcut(state, key)
        && matches!(
            command.action,
            CommandAction::MoveOutlineUp | CommandAction::MoveOutlineDown
        )
    {
        return Some(command);
    }
    command_for_effective_shortcut(state, key).filter(|command| {
        is_early_command(command.action)
            || (!modal_is_open
                && (matches!(
                    command.action,
                    CommandAction::WindowPrefix | CommandAction::Save
                ) || is_global_pane_command(*command)))
    })
}

fn normalize_standard_terminal_key(state: &AppState, key: KeyEvent) -> KeyEvent {
    if key.code == KeyCode::Char('\\') && key.modifiers == KeyModifiers::CONTROL {
        // Enhanced keyboard protocols preserve Ctrl+Backslash as its printable
        // key plus modifier; the registered legacy-terminal binding is Ctrl+4.
        let mut normalized = key;
        normalized.code = KeyCode::Char('4');
        return normalized;
    }

    let decoded_ctrl_slash = KeyEvent::new(KeyCode::Char('7'), KeyModifiers::CONTROL);
    let decoded_ambiguous_ctrl_slash = KeyEvent::new(
        KeyCode::Char('7'),
        KeyModifiers::CONTROL | KeyModifiers::ALT,
    );
    if !same_keycode(key.code, decoded_ctrl_slash.code)
        || (key.modifiers != decoded_ctrl_slash.modifiers
            && key.modifiers != decoded_ambiguous_ctrl_slash.modifiers)
    {
        return key;
    }
    let explicitly_bound =
        state.command_bindings.iter().any(|(event, _)| {
            same_keycode(event.code, key.code) && event.modifiers == key.modifiers
        }) || state.context_command_bindings.iter().any(|binding| {
            binding.sequence.first().is_some_and(|event| {
                same_keycode(event.code, key.code) && event.modifiers == key.modifiers
            })
        });
    if explicitly_bound {
        key
    } else {
        // The 0x1F control byte is the conventional encoding of Ctrl+/; WIDE
        // normalises Crossterm's Ctrl+7 representation before any view handler.
        // A just-dismissed Escape can add Alt on legacy terminal parsers.
        KeyEvent::new(KeyCode::Char('/'), KeyModifiers::CONTROL)
    }
}

fn is_global_pane_command(command: CommandSpec) -> bool {
    matches!(
        command.action,
        CommandAction::WindowSplit(_)
            | CommandAction::WindowPrefix
            | CommandAction::WindowResize(_)
            | CommandAction::WindowFocusNext(_)
            | CommandAction::WindowClose
            | CommandAction::WindowCloseBuffer(_)
            | CommandAction::WindowOnly
    ) || command.id == "window.maximize"
}

fn dispatch_key_command(
    state: &mut AppState,
    command: CommandSpec,
) -> Result<(), Box<dyn std::error::Error>> {
    diagnostics::command(command.id, "registered-key-command", "dispatch_key_command");
    if let Some(reason) = state.command_disabled_reason(command) {
        diagnostics::rejected(reason);
        state.message = format!("{} unavailable: {reason}", command.label);
    } else if command.id == "scene.create" {
        state.dispatch_registered_command_id(command.id)?;
    } else if command.takes_arguments {
        state.prompt_for_registered_command(command)?;
    } else if command.action == CommandAction::LegacyPalette {
        state.dispatch_registered_with_args(command.action, command.palette_prefix)?;
    } else {
        state.dispatch_registered(command.action)?;
    }
    Ok(())
}

fn is_early_command(action: CommandAction) -> bool {
    matches!(
        action,
        CommandAction::RequestQuit
            | CommandAction::OpenMainMenu
            | CommandAction::OpenMenuCategory(_)
            | CommandAction::Help
            | CommandAction::ResumeTutorial
            | CommandAction::Workspace(_)
    )
}

fn command_for_workspace(workspace: Workspace) -> Option<CommandSpec> {
    command_registry()
        .into_iter()
        .find(|command| command.action == CommandAction::Workspace(workspace))
}

fn workspace_default_shortcuts(workspace: Workspace) -> &'static [&'static str] {
    match workspace {
        Workspace::Dashboard => &["F1"],
        Workspace::Outline => &["F2"],
        Workspace::Cards => &["F3"],
        Workspace::Editor => &["F4"],
        Workspace::PlotGrid => &["F5"],
        Workspace::Characters => &[],
        Workspace::CharacterReference => &[],
        Workspace::StoryBible => &["F7"],
        Workspace::Timeline => &["F8"],
        Workspace::Analytics => &["F9"],
        Workspace::Research => &[],
        Workspace::Issues => &["F11"],
        Workspace::Search => &[],
        Workspace::Reading => &["F13"],
        Workspace::Revisions => &["F14"],
        Workspace::PlanningBoards | Workspace::Assemblies | Workspace::Series => &[],
    }
}

fn command_palette_candidates(query: &str) -> Vec<CommandSpec> {
    let query = query.trim().to_lowercase();
    let tokens = query.split_whitespace().collect::<Vec<_>>();
    let mut candidates = command_registry()
        .into_iter()
        .filter(|command| {
            let searchable = format!(
                "{} {} {} {} {}",
                command.id,
                command.label,
                command.description,
                command.palette_aliases.join(" "),
                command.palette_prefix.unwrap_or_default()
            )
            .to_lowercase();
            // Exact words remain searchable across the full command help,
            // while fuzzy matching is limited to short identifying fields.
            // Running subsequence matching over long descriptions made a
            // query such as "snippet" match unrelated commands by chance.
            let compact_id = command
                .id
                .chars()
                .filter(|character| character.is_alphanumeric())
                .collect::<String>();
            tokens.iter().all(|token| {
                if searchable.contains(token) {
                    true
                } else {
                    let compact_token = token
                        .chars()
                        .filter(|character| character.is_alphanumeric())
                        .collect::<String>();
                    !compact_token.is_empty()
                        && subsequence_matches(compact_token.chars(), compact_id.chars())
                }
            })
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        let score = |command: &CommandSpec| {
            let searchable = format!(
                "{} {} {} {} {}",
                command.id,
                command.label,
                command.description,
                command.palette_aliases.join(" "),
                command.palette_prefix.unwrap_or_default()
            )
            .to_lowercase();
            if query.is_empty() {
                3
            } else if command.id.eq_ignore_ascii_case(&query)
                || command
                    .palette_aliases
                    .iter()
                    .any(|alias| alias.eq_ignore_ascii_case(&query))
                || command
                    .palette_prefix
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(&query))
            {
                0
            } else if command.id.to_lowercase().starts_with(&query)
                || command.label.to_lowercase().starts_with(&query)
            {
                1
            } else if tokens.iter().all(|token| searchable.contains(token)) {
                2
            } else {
                3
            }
        };
        score(left)
            .cmp(&score(right))
            .then_with(|| left.label.cmp(right.label))
            .then_with(|| left.id.cmp(right.id))
    });
    candidates
}

fn command_palette_candidates_with_history(
    query: &str,
    recent_commands: &[String],
) -> Vec<CommandSpec> {
    let mut candidates = command_palette_candidates(query);
    if query.trim().is_empty() && !recent_commands.is_empty() {
        candidates.sort_by_key(|command| {
            recent_commands
                .iter()
                .position(|id| *id == command.id)
                .map_or((1, usize::MAX), |position| (0, position))
        });
    }
    candidates
}

fn scoped_palette_candidates(palette: &CommandPaletteState) -> Vec<CommandSpec> {
    if palette.buffer_only {
        return Vec::new();
    }
    command_palette_candidates_with_history(&palette.query, &palette.recent_commands)
        .into_iter()
        .filter(|command| {
            palette.exclude_command_id != Some(command.id)
                && (!palette.view_only
                    || matches!(command.action, CommandAction::Workspace(_))
                    || command.id.starts_with("view.reference-"))
        })
        .collect()
}

fn subsequence_matches(
    query: impl Iterator<Item = char>,
    candidate: impl Iterator<Item = char>,
) -> bool {
    let mut candidate = candidate.peekable();
    query.into_iter().all(|wanted| {
        while candidate.peek().is_some_and(|current| *current != wanted) {
            candidate.next();
        }
        candidate.next().is_some()
    })
}

fn manuscript_editor_lines(text: &str) -> Vec<String> {
    text.replace("\r\n", "\n")
        .split('\n')
        .map(str::to_owned)
        .collect()
}

fn manuscript_storage_text(text: &str, line_ending: &str) -> String {
    if line_ending == "crlf" {
        text.replace('\n', "\r\n")
    } else {
        text.to_owned()
    }
}

fn manuscript_editor_offset(text: &str, offset: usize) -> Option<usize> {
    let prefix = text.get(..offset)?;
    if prefix.ends_with('\r') && text.as_bytes().get(offset) == Some(&b'\n') {
        return None;
    }
    Some(
        offset
            - prefix
                .as_bytes()
                .windows(2)
                .filter(|pair| *pair == b"\r\n")
                .count(),
    )
}

fn search_source_fingerprint(text: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn editor_position_byte(lines: &[String], row: usize, column: usize) -> usize {
    let prefix_bytes = lines
        .iter()
        .take(row)
        .map(|line| line.len() + 1)
        .sum::<usize>();
    let line = lines.get(row).map(String::as_str).unwrap_or_default();
    prefix_bytes + grapheme_byte(line, column)
}

fn is_markdown_block_prefix(line: &str) -> bool {
    let line = line.trim_start();
    if line.starts_with(['>', '|']) || line.starts_with("```") || line.starts_with("~~~") {
        return true;
    }
    if is_markdown_heading_or_rule(line)
        || line.starts_with("- ")
        || line.starts_with("* ")
        || line.starts_with("+ ")
        || matches!(line, "---" | "***" | "___")
    {
        return true;
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    digits > 0
        && line
            .as_bytes()
            .get(digits)
            .is_some_and(|marker| matches!(marker, b'.' | b')'))
        && line
            .as_bytes()
            .get(digits + 1)
            .is_some_and(u8::is_ascii_whitespace)
}

fn is_markdown_heading_or_rule(line: &str) -> bool {
    let line = line.trim_start();
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    ((1..=6).contains(&hashes)
        && line
            .as_bytes()
            .get(hashes)
            .is_some_and(|byte| matches!(byte, b' ' | b'\t')))
        || matches!(line, "---" | "***" | "___")
}

fn is_markdown_indented_code(line: &str) -> bool {
    line.starts_with('\t') || line.chars().take_while(|ch| *ch == ' ').count() >= 4
}

fn has_explicit_markdown_line_break(line: &str) -> bool {
    line.ends_with('\\') || line.chars().rev().take_while(|ch| *ch == ' ').count() >= 2
}

/// Join soft-wrapped prose lines without changing words or paragraph
/// boundaries. Markdown hard breaks and obvious block-level boundaries remain
/// line breaks; discretionary hyphens are never removed.
fn unwrap_hard_wrapped_prose(source: &str) -> String {
    let lines = source.split('\n').collect::<Vec<_>>();
    let Some(first) = lines.first() else {
        return String::new();
    };
    let mut output = String::with_capacity(source.len());
    output.push_str(first);
    let mut in_fenced_block = false;

    for index in 0..lines.len().saturating_sub(1) {
        let line = lines[index];
        let next = lines[index + 1];
        let trimmed = line.trim_start();
        let opens_or_closes_fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        let preserve_break = in_fenced_block
            || opens_or_closes_fence
            || line.trim().is_empty()
            || next.trim().is_empty()
            || has_explicit_markdown_line_break(line)
            || is_markdown_heading_or_rule(line)
            || is_markdown_block_prefix(next)
            || is_markdown_indented_code(line)
            || is_markdown_indented_code(next)
            || line.trim_start().starts_with('>')
            || line.trim_start().starts_with('|');

        if preserve_break {
            output.push('\n');
            output.push_str(next);
        } else {
            while output.ends_with([' ', '\t']) {
                output.pop();
            }
            let next = next.trim_start_matches([' ', '\t']);
            let previous = line.trim_end().chars().next_back();
            let first = next.chars().next();
            let closes_previous = first.is_some_and(|ch| {
                matches!(
                    ch,
                    ',' | '.'
                        | ';'
                        | ':'
                        | '!'
                        | '?'
                        | ')'
                        | ']'
                        | '}'
                        | '»'
                        | '”'
                        | '’'
                        | '、'
                        | '。'
                        | '，'
                        | '；'
                        | '：'
                        | '！'
                        | '？'
                )
            });
            if previous.is_some_and(|ch| !ch.is_whitespace())
                && first.is_some_and(|ch| !ch.is_whitespace())
                && !closes_previous
            {
                output.push(' ');
            }
            output.push_str(next);
        }

        if opens_or_closes_fence {
            in_fenced_block = !in_fenced_block;
        }
    }
    output
}

fn grapheme_byte(text: &str, column: usize) -> usize {
    text.grapheme_indices(true)
        .nth(column)
        .map(|(offset, _)| offset)
        .unwrap_or(text.len())
}

fn grapheme_count(text: &str) -> usize {
    text.graphemes(true).count()
}

fn grapheme_byte_offset(text: &str, index: usize) -> usize {
    text.grapheme_indices(true)
        .nth(index)
        .map(|(offset, _)| offset)
        .unwrap_or(text.len())
}

fn prompt_previous_word(text: &str, cursor: usize) -> usize {
    let graphemes = text.graphemes(true).collect::<Vec<_>>();
    let mut index = cursor.min(graphemes.len());
    while index > 0 && graphemes[index - 1].chars().all(char::is_whitespace) {
        index -= 1;
    }
    while index > 0 && !graphemes[index - 1].chars().all(char::is_whitespace) {
        index -= 1;
    }
    index
}

fn prompt_next_word(text: &str, cursor: usize) -> usize {
    let graphemes = text.graphemes(true).collect::<Vec<_>>();
    let mut index = cursor.min(graphemes.len());
    while index < graphemes.len() && !graphemes[index].chars().all(char::is_whitespace) {
        index += 1;
    }
    while index < graphemes.len() && graphemes[index].chars().all(char::is_whitespace) {
        index += 1;
    }
    index
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SingleLineEditResult {
    Unhandled,
    Handled,
    Copied,
    Cut,
}

fn single_line_cursor(text: &str, cursor: usize) -> usize {
    cursor.min(grapheme_count(text))
}

fn single_line_selection(
    text: &str,
    cursor: usize,
    anchor: Option<usize>,
) -> Option<(usize, usize)> {
    let anchor = anchor?;
    let cursor = single_line_cursor(text, cursor);
    (anchor != cursor).then_some((anchor.min(cursor), anchor.max(cursor)))
}

fn single_line_replace_selection(
    text: &mut String,
    cursor: &mut usize,
    anchor: &mut Option<usize>,
    replacement: &str,
) {
    let cursor_position = single_line_cursor(text, *cursor);
    let (start, end) = single_line_selection(text, cursor_position, *anchor)
        .unwrap_or((cursor_position, cursor_position));
    let byte_start = grapheme_byte_offset(text, start);
    let byte_end = grapheme_byte_offset(text, end);
    text.replace_range(byte_start..byte_end, replacement);
    *cursor = start + grapheme_count(replacement);
    *anchor = None;
}

fn edit_single_line(
    text: &mut String,
    cursor: &mut usize,
    anchor: &mut Option<usize>,
    key: KeyEvent,
    clipboard: &mut String,
) -> SingleLineEditResult {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let cursor_position = single_line_cursor(text, *cursor);
    let length = grapheme_count(text);
    match key.code {
        KeyCode::Char('a') if control => {
            *anchor = Some(0);
            *cursor = length;
        }
        KeyCode::Char('c') if control => {
            if let Some((start, end)) = single_line_selection(text, cursor_position, *anchor) {
                *clipboard = text
                    [grapheme_byte_offset(text, start)..grapheme_byte_offset(text, end)]
                    .to_owned();
                return SingleLineEditResult::Copied;
            }
        }
        KeyCode::Char('x') if control => {
            if let Some((start, end)) = single_line_selection(text, cursor_position, *anchor) {
                *clipboard = text
                    [grapheme_byte_offset(text, start)..grapheme_byte_offset(text, end)]
                    .to_owned();
                single_line_replace_selection(text, cursor, anchor, "");
                return SingleLineEditResult::Cut;
            }
        }
        KeyCode::Char('v') if control => {
            let replacement = clipboard.clone();
            single_line_replace_selection(text, cursor, anchor, &replacement);
        }
        KeyCode::Left | KeyCode::Right | KeyCode::Home | KeyCode::End => {
            let target = match key.code {
                KeyCode::Home => 0,
                KeyCode::End => length,
                KeyCode::Left if control => prompt_previous_word(text, cursor_position),
                KeyCode::Right if control => prompt_next_word(text, cursor_position),
                KeyCode::Left => cursor_position.saturating_sub(1),
                KeyCode::Right => (cursor_position + 1).min(length),
                _ => cursor_position,
            };
            if shift {
                anchor.get_or_insert(cursor_position);
            } else {
                *anchor = None;
            }
            *cursor = target;
        }
        KeyCode::Backspace => {
            if single_line_selection(text, cursor_position, *anchor).is_some() {
                single_line_replace_selection(text, cursor, anchor, "");
            } else if cursor_position > 0 {
                *anchor = Some(cursor_position - 1);
                single_line_replace_selection(text, cursor, anchor, "");
            }
        }
        KeyCode::Delete => {
            if single_line_selection(text, cursor_position, *anchor).is_some() {
                single_line_replace_selection(text, cursor, anchor, "");
            } else if cursor_position < length {
                *anchor = Some(cursor_position + 1);
                single_line_replace_selection(text, cursor, anchor, "");
            }
        }
        KeyCode::Char(character) if !control && !key.modifiers.contains(KeyModifiers::ALT) => {
            single_line_replace_selection(text, cursor, anchor, &character.to_string());
        }
        _ => return SingleLineEditResult::Unhandled,
    }
    SingleLineEditResult::Handled
}

fn move_prompt_cursor_vertical(text: &str, cursor: usize, down: bool) -> usize {
    let lines = text.split('\n').collect::<Vec<_>>();
    let mut start = 0usize;
    let mut current_line = 0usize;
    let mut column = 0usize;
    for (index, line) in lines.iter().enumerate() {
        let length = grapheme_count(line);
        if cursor <= start.saturating_add(length) || index + 1 == lines.len() {
            current_line = index;
            column = cursor.saturating_sub(start).min(length);
            break;
        }
        start = start.saturating_add(length + 1);
    }
    let target_line = if down {
        (current_line + 1).min(lines.len().saturating_sub(1))
    } else {
        current_line.saturating_sub(1)
    };
    let target_start = lines
        .iter()
        .take(target_line)
        .map(|line| grapheme_count(line) + 1)
        .sum::<usize>();
    target_start.saturating_add(column.min(grapheme_count(lines[target_line])))
}

fn editor_position_from_byte(text: &str, byte: usize) -> Option<(usize, usize)> {
    let prefix = text.get(..byte)?;
    Some((
        prefix.matches('\n').count(),
        grapheme_count(prefix.rsplit('\n').next().unwrap_or_default()),
    ))
}

fn footnote_body_offset_at(source: &str, cursor: usize) -> Option<usize> {
    if cursor > source.len() || !source.is_char_boundary(cursor) {
        return None;
    }
    let line_start = source[..cursor].rfind('\n').map_or(0, |offset| offset + 1);
    let line_end = source[cursor..]
        .find('\n')
        .map_or(source.len(), |offset| cursor + offset);
    let line = &source[line_start..line_end];
    if let Some(label_end) = line.find("]:")
        && line.starts_with("[^")
    {
        let mut body_offset = line_start + label_end + 2;
        while body_offset < line_end && source.as_bytes()[body_offset] == b' ' {
            body_offset += 1;
        }
        return Some(body_offset);
    }

    let marker_start = source[..cursor].rfind("[^")?;
    let marker_end = source[marker_start + 2..]
        .find(']')?
        .checked_add(marker_start + 2)?;
    if marker_end < cursor
        || source[marker_start..=marker_end].contains('\n')
        || marker_start < line_start
    {
        return None;
    }
    let label = &source[marker_start + 2..marker_end];
    if label.is_empty() || label.chars().any(char::is_whitespace) {
        return None;
    }
    let definition = format!("[^{label}]:");
    let definition_start = source.find(&definition)?;
    let body_start = definition_start + definition.len();
    let body_end = source[body_start..]
        .find('\n')
        .map_or(source.len(), |offset| body_start + offset);
    let mut body_offset = body_start;
    while body_offset < body_end && source.as_bytes()[body_offset] == b' ' {
        body_offset += 1;
    }
    Some(body_offset)
}

fn selected_note_reference_label(selected: &str) -> Option<&str> {
    let label = selected.strip_prefix("[^")?.strip_suffix(']')?;
    (!label.is_empty() && !label.chars().any(char::is_whitespace)).then_some(label)
}

fn semantic_note_definitions(source: &str) -> Vec<(String, usize, String)> {
    let document = story_document::SemanticDocument::parse(source.to_owned());
    document
        .nodes
        .iter()
        .filter_map(|node| {
            let story_document::SemanticKind::FootnoteDefinition { label } = &node.kind else {
                return None;
            };
            let line_start = source[..node.source.start]
                .rfind('\n')
                .map_or(0, |index| index + 1);
            let line_end = source[node.source.start..]
                .find('\n')
                .map_or(source.len(), |index| node.source.start + index);
            let line = &source[line_start..line_end];
            let mut body_offset = line_start + line.find("]:")? + 2;
            while body_offset < line_end && source.as_bytes()[body_offset] == b' ' {
                body_offset += 1;
            }
            let body = source
                .get(body_offset..node.source.end.min(source.len()))?
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            Some((label.clone(), body_offset, body))
        })
        .collect()
}

fn remove_note_and_references(source: &str, label: &str) -> Option<String> {
    let document = story_document::SemanticDocument::parse(source.to_owned());
    if !document.nodes.iter().any(|node| {
        matches!(&node.kind, story_document::SemanticKind::FootnoteDefinition { label: found } if found == label)
    }) {
        return None;
    }
    let mut updated = source.to_owned();
    let mut ranges = document
        .nodes
        .iter()
        .filter_map(|node| {
            matches!(&node.kind, story_document::SemanticKind::FootnoteReference { label: found } if found == label)
                .then_some(node.source.start..node.source.end)
        })
        .collect::<Vec<_>>();
    ranges.sort_by_key(|range| std::cmp::Reverse(range.start));
    for range in ranges {
        if range.end <= updated.len()
            && updated.is_char_boundary(range.start)
            && updated.is_char_boundary(range.end)
        {
            let left = updated[..range.start].char_indices().next_back();
            let right = updated[range.end..].chars().next();
            let remove_preceding_space = left.is_some_and(|(_, ch)| {
                ch == ' '
                    && (right.is_none_or(char::is_whitespace)
                        || right.is_some_and(|ch| matches!(ch, '.' | ',' | ';' | ':' | '!' | '?')))
            });
            let start = if remove_preceding_space {
                range.start - 1
            } else {
                range.start
            };
            updated.replace_range(start..range.end, "");
        }
    }
    remove_unreferenced_note_definition(&updated, label)
}

fn remove_unreferenced_note_definition(source: &str, label: &str) -> Option<String> {
    let document = story_document::SemanticDocument::parse(source.to_owned());
    if document.nodes.iter().any(|node| {
        matches!(&node.kind, story_document::SemanticKind::FootnoteReference { label: found } if found == label)
    }) {
        return None;
    }
    let definition = document.nodes.iter().find(|node| {
        matches!(&node.kind, story_document::SemanticKind::FootnoteDefinition { label: found } if found == label)
    })?;
    let mut remove_start = source[..definition.source.start]
        .rfind('\n')
        .map_or(0, |index| index + 1);
    let mut remove_end = source[definition.source.end..]
        .find('\n')
        .map_or(source.len(), |index| definition.source.end + index + 1);

    // Markdown permits a note body to continue on indented lines, with blank
    // lines between continuation paragraphs. Keep those lines in the same
    // atomic removal as the reference; stopping at the first line would leave
    // orphaned note prose in the manuscript.
    loop {
        if remove_end >= source.len() {
            break;
        }
        let line_end = source[remove_end..]
            .find('\n')
            .map_or(source.len(), |index| remove_end + index);
        let line = &source[remove_end..line_end];
        if !line.starts_with(' ') && !line.starts_with('\t') {
            if line.trim().is_empty() {
                let next_start = (line_end + 1).min(source.len());
                let next_end = source[next_start..]
                    .find('\n')
                    .map_or(source.len(), |index| next_start + index);
                if source[next_start..next_end].starts_with(' ')
                    || source[next_start..next_end].starts_with('\t')
                {
                    remove_end = (line_end + 1).min(source.len());
                    continue;
                }
            }
            break;
        }
        remove_end = (line_end + usize::from(line_end < source.len())).min(source.len());
    }
    if remove_start > 0 {
        let previous_end = remove_start - 1;
        let previous_start = source[..previous_end]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        if source[previous_start..previous_end].trim().is_empty() {
            remove_start = previous_start;
        }
    }
    if remove_end == source.len()
        && !source.ends_with('\n')
        && remove_start > 0
        && source[..remove_start].ends_with('\n')
    {
        remove_start -= 1;
    }
    let mut updated = source.to_owned();
    updated.replace_range(remove_start..remove_end, "");
    Some(updated)
}

fn editor_position_from_lines(lines: &[String], mut byte: usize) -> Option<(usize, usize)> {
    for (row, line) in lines.iter().enumerate() {
        if byte <= line.len() {
            return Some((row, grapheme_count(line.get(..byte)?)));
        }
        byte = byte.checked_sub(line.len().saturating_add(1))?;
    }
    None
}

fn ordered_editor_positions(
    left: (usize, usize),
    right: (usize, usize),
) -> ((usize, usize), (usize, usize)) {
    if left <= right {
        (left, right)
    } else {
        (right, left)
    }
}

fn reference_position_byte(text: &str, position: (usize, usize)) -> usize {
    let mut lines = text.split('\n');
    let prefix = lines
        .by_ref()
        .take(position.0)
        .map(|line| line.len().saturating_add(1))
        .sum::<usize>();
    prefix.saturating_add(grapheme_byte(lines.next().unwrap_or_default(), position.1))
}

fn is_editable_buffer_key(key: &str) -> bool {
    key == "manuscript-editor"
        || key.starts_with("scene:")
        || key.starts_with("content-unit:")
        || key.starts_with("assembly-draft:")
        || key.starts_with("scratch-buffer:")
        || key.starts_with("challenge:")
}

fn reading_buffer_key(document: Option<story_core::ReadingId>, pane_id: u64) -> String {
    document.map_or_else(
        || format!("reading-transient:{pane_id}"),
        |id| format!("reading:{id}"),
    )
}

fn pane_is_authoring_view(pane: &PaneState) -> bool {
    is_editable_buffer_key(&pane.source_key)
        && pane.proofreading.is_none()
        && pane.spelling.is_none()
        && pane.unicode.is_none()
        && pane.thesaurus.is_none()
}

const UNAVAILABLE_DOCUMENT_BUFFER: &str =
    "This document buffer is unavailable. Open it again or recover it.";

fn pane_text_buffer(buffers: &DocumentBuffers, pane: &PaneState) -> String {
    buffers
        .get_buffer(&pane.source_key)
        .map(|buffer| buffer.join("\n"))
        .unwrap_or_else(|| {
            if is_editable_buffer_key(&pane.source_key) {
                UNAVAILABLE_DOCUMENT_BUFFER.into()
            } else {
                pane.content.clone()
            }
        })
}

struct ContinuousEditorView {
    lines: Vec<Line<'static>>,
}

/// Copy a UTF-8 byte range from the logical `lines.join("\n")` text without
/// allocating a joined copy of the complete document.
fn reference_selection_byte_range(pane: &PaneState, text: &str) -> Option<std::ops::Range<usize>> {
    let anchor = pane.text_selection_anchor?;
    let start = reference_position_byte(text, anchor);
    let end = reference_position_byte(text, pane.cursor);
    (start < end)
        .then_some(start..end)
        .or_else(|| (end < start).then_some(end..start))
}

fn external_reference_render_lines(
    pane: &PaneState,
    text: &str,
    focused: bool,
    scroll: usize,
    tab_width: usize,
) -> Vec<Line<'static>> {
    let selection = reference_selection_byte_range(pane, text);
    let mut byte_start = text
        .split('\n')
        .take(scroll)
        .map(|line| line.len().saturating_add(1))
        .sum::<usize>();
    text.split('\n')
        .enumerate()
        .skip(scroll)
        .map(|(row, line)| {
            let mut spans = vec![Span::raw(if focused && row == pane.cursor.0 {
                "> "
            } else {
                "  "
            })];
            let mut display_column = 0usize;
            for (column, grapheme) in line.graphemes(true).enumerate() {
                let cells = if grapheme == "\t" {
                    tab_width - display_column % tab_width
                } else {
                    UnicodeWidthStr::width(grapheme).max(1)
                };
                let shown = if grapheme == "\t" {
                    " ".repeat(cells)
                } else {
                    grapheme.to_owned()
                };
                let selected = selection.as_ref().is_some_and(|range| {
                    byte_start < range.end
                        && byte_start.saturating_add(grapheme.len()) > range.start
                });
                let at_cursor = focused && pane.cursor == (row, column);
                let mut style = Style::default();
                if selected {
                    style = style.fg(Color::White).bg(Color::Blue);
                }
                if at_cursor {
                    style = style.add_modifier(Modifier::REVERSED);
                }
                spans.push(Span::styled(shown, style));
                display_column = display_column.saturating_add(cells);
                byte_start = byte_start.saturating_add(grapheme.len());
            }
            if focused && pane.cursor.0 == row && pane.cursor.1 >= grapheme_count(line) {
                spans.push(Span::styled(
                    " ",
                    Style::default().add_modifier(Modifier::REVERSED),
                ));
            }
            byte_start = byte_start.saturating_add(1);
            Line::from(spans)
        })
        .collect()
}

fn move_external_reference_cursor(
    pane: &mut PaneState,
    text: &str,
    code: KeyCode,
    modifiers: KeyModifiers,
) {
    let lines = text.split('\n').collect::<Vec<_>>();
    let old = pane.cursor;
    let mut row = old.0.min(lines.len().saturating_sub(1));
    let mut column = old.1.min(grapheme_count(lines[row]));
    let control = modifiers.contains(KeyModifiers::CONTROL);
    match code {
        KeyCode::Left if control => {
            let byte = reference_position_byte(text, (row, column));
            let before = text.get(..byte).unwrap_or_default();
            let mut boundaries = before.grapheme_indices(true).collect::<Vec<_>>();
            let mut target = byte;
            while let Some((start, grapheme)) = boundaries.pop() {
                if grapheme.chars().all(char::is_whitespace) {
                    if target != byte {
                        break;
                    }
                    target = start;
                } else {
                    target = start;
                    break;
                }
            }
            if let Some(position) = editor_position_from_byte(text, target) {
                (row, column) = position;
            }
        }
        KeyCode::Right if control => {
            let byte = reference_position_byte(text, (row, column));
            let mut target = byte;
            let mut seen_word = false;
            for (offset, grapheme) in text.get(byte..).unwrap_or_default().grapheme_indices(true) {
                if grapheme.chars().all(char::is_alphanumeric) {
                    seen_word = true;
                } else if seen_word || target != byte {
                    break;
                }
                target = byte.saturating_add(offset).saturating_add(grapheme.len());
            }
            if let Some(position) = editor_position_from_byte(text, target) {
                (row, column) = position;
            }
        }
        KeyCode::Left => {
            if column > 0 {
                column -= 1;
            } else if row > 0 {
                row -= 1;
                column = grapheme_count(lines[row]);
            }
        }
        KeyCode::Right => {
            if column < grapheme_count(lines[row]) {
                column += 1;
            } else if row + 1 < lines.len() {
                row += 1;
                column = 0;
            }
        }
        KeyCode::Up => row = row.saturating_sub(1),
        KeyCode::Down => row = (row + 1).min(lines.len().saturating_sub(1)),
        KeyCode::Home if control => (row, column) = (0, 0),
        KeyCode::End if control => {
            row = lines.len().saturating_sub(1);
            column = grapheme_count(lines[row]);
        }
        KeyCode::Home => column = 0,
        KeyCode::End => column = grapheme_count(lines[row]),
        KeyCode::PageUp => row = row.saturating_sub(10),
        KeyCode::PageDown => row = (row + 10).min(lines.len().saturating_sub(1)),
        _ => return,
    }
    if !modifiers.contains(KeyModifiers::SHIFT) {
        pane.text_selection_anchor = None;
    } else if pane.text_selection_anchor.is_none() {
        pane.text_selection_anchor = Some(old);
    }
    pane.cursor = (row, column.min(grapheme_count(lines[row])));
    pane.selection_anchor = None;
}

fn focused_external_reference_area(state: &AppState) -> Option<Rect> {
    let pane = state.pane_states.get(state.focused_pane_id())?;
    if !pane.source_key.starts_with("external-text:") {
        return None;
    }
    if let Some(layout) = state.pane_layout.as_ref() {
        return layout
            .rectangles(state.pane_states.focused_id(), state.pane_bounds, 18, 6)
            .into_iter()
            .find(|(pane_id, _)| *pane_id == pane.pane_id)
            .map(|(_, rect)| Rect::new(rect.x, rect.y, rect.width, rect.height));
    }
    Some(state.editor_screen_area)
}

fn editor_sentence_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut paragraphs = Vec::new();
    let mut offset = 0;
    let mut paragraph_start = None;
    let mut paragraph_end = 0;
    for line in text.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if content.trim().is_empty() {
            if let Some(start) = paragraph_start.take() {
                paragraphs.push(start..paragraph_end);
            }
        } else {
            paragraph_start.get_or_insert(offset);
            paragraph_end = offset + content.len();
        }
        offset += line.len();
    }
    if let Some(start) = paragraph_start {
        paragraphs.push(start..paragraph_end);
    }

    let mut ranges = Vec::new();
    for paragraph in paragraphs {
        let Some(source) = text.get(paragraph.clone()) else {
            continue;
        };
        let mut sentence_start = 0;
        while sentence_start < source.len() {
            while source[sentence_start..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
            {
                sentence_start += source[sentence_start..].chars().next().unwrap().len_utf8();
            }
            if sentence_start >= source.len() {
                break;
            }
            let mut scan = sentence_start;
            let boundary = loop {
                if scan >= source.len() {
                    break None;
                }
                let character = source[scan..].chars().next().unwrap();
                let after_character = scan + character.len_utf8();
                if matches!(character, '.' | '!' | '?' | '…') {
                    let mut sentence_end = after_character;
                    while source[sentence_end..].chars().next().is_some_and(|next| {
                        matches!(next, '\"' | '\'' | '”' | '’' | ')' | ']' | '}')
                    }) {
                        sentence_end += source[sentence_end..].chars().next().unwrap().len_utf8();
                    }
                    let follows_space_or_end = source[sentence_end..]
                        .chars()
                        .next()
                        .is_none_or(char::is_whitespace);
                    let abbreviation =
                        character == '.' && is_nonterminal_period(source, scan, after_character);
                    if follows_space_or_end && !abbreviation {
                        let next_start = sentence_end
                            + source[sentence_end..]
                                .chars()
                                .take_while(|next| next.is_whitespace())
                                .map(char::len_utf8)
                                .sum::<usize>();
                        break Some((sentence_end, next_start));
                    }
                }
                scan = after_character;
            };
            if let Some((sentence_end, next_start)) = boundary {
                if sentence_end > sentence_start {
                    ranges.push(paragraph.start + sentence_start..paragraph.start + sentence_end);
                }
                sentence_start = next_start;
            } else {
                let sentence_end = source.trim_end().len();
                if sentence_end > sentence_start {
                    ranges.push(paragraph.start + sentence_start..paragraph.start + sentence_end);
                }
                break;
            }
        }
    }
    ranges
}

fn is_nonterminal_period(source: &str, period: usize, after_period: usize) -> bool {
    let token = source[..period]
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default()
        .trim_matches(|character: char| !character.is_alphanumeric())
        .to_ascii_lowercase();
    let next = source[after_period..].trim_start().chars().next();
    matches!(
        token.as_str(),
        "mr" | "mrs" | "ms" | "dr" | "prof" | "sr" | "jr" | "st" | "vs" | "etc" | "eg" | "ie"
    ) || (token.chars().count() == 1 && token.chars().all(char::is_alphabetic))
        || (source[..period]
            .chars()
            .next_back()
            .is_some_and(char::is_numeric)
            && next.is_some_and(char::is_numeric))
}

fn parse_processing_stages(names: &str) -> Result<Vec<story_pipeline::Stage>, String> {
    if names.trim().is_empty() {
        return Err("provide at least one processing stage".into());
    }
    names
        .split(',')
        .map(|name| {
            story_pipeline::Stage::parse_name(name.trim())
                .ok_or_else(|| format!("unknown processing stage '{name}'"))
        })
        .collect()
}

fn parse_find_mode(value: &str) -> Result<story_core::FindMode, String> {
    match value.to_ascii_lowercase().as_str() {
        "normal" => Ok(story_core::FindMode::Normal),
        "extended" => Ok(story_core::FindMode::Extended),
        "wildcard" => Ok(story_core::FindMode::Wildcard),
        "regex" => Ok(story_core::FindMode::Regex),
        _ => Err("search mode must be normal, extended, wildcard, or regex".into()),
    }
}

fn parse_ex_substitution(command: &str) -> Result<Option<ExSubstitution>, String> {
    let command = command.strip_prefix(':').unwrap_or(command);
    let (current_line_only, source) = if let Some(source) = command.strip_prefix("%s/") {
        (false, format!("/{source}"))
    } else if let Some(source) = command.strip_prefix("s/") {
        (true, format!("/{source}"))
    } else {
        return Ok(None);
    };
    let mut chars = source.chars().peekable();
    if chars.next() != Some('/') {
        return Err(
            "substitution syntax is :%s/pattern/replacement/flags or :s/pattern/replacement/flags"
                .into(),
        );
    }
    let read_segment =
        |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| -> Result<String, String> {
            let mut value = String::new();
            while let Some(character) = chars.next() {
                match character {
                    '/' => return Ok(value),
                    '\\' if chars.peek() == Some(&'/') => {
                        chars.next();
                        value.push('/');
                    }
                    '\\' => {
                        value.push('\\');
                        if let Some(escaped) = chars.next() {
                            value.push(escaped);
                        }
                    }
                    _ => value.push(character),
                }
            }
            Err("substitution requires a pattern and replacement separated by '/'".into())
        };
    let pattern = read_segment(&mut chars)?;
    if pattern.is_empty() {
        return Err("substitution pattern cannot be empty".into());
    }
    let replacement = read_segment(&mut chars)?;
    let flags = chars.collect::<String>();
    let mut global_per_line = false;
    let mut case_sensitive = true;
    for flag in flags.chars() {
        match flag {
            'g' if !global_per_line => global_per_line = true,
            'i' => case_sensitive = false,
            _ => {
                return Err(format!(
                    "unsupported or repeated substitution flag '{flag}'"
                ));
            }
        }
    }
    Ok(Some(ExSubstitution {
        current_line_only,
        pattern,
        replacement,
        global_per_line,
        case_sensitive,
    }))
}

fn load_editor_tools(root: &Path) -> Result<EditorToolsFile, Box<dyn std::error::Error>> {
    let path = root.join(".writers-ide/editor-tools.json");
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(EditorToolsFile {
                version: 1,
                ..EditorToolsFile::default()
            });
        }
        Err(error) => return Err(error.into()),
    };
    let tools: EditorToolsFile = serde_json::from_slice(&bytes)?;
    if tools.version != 1 {
        return Err(format!("unsupported editor-tools version {}", tools.version).into());
    }
    Ok(tools)
}

fn load_text_expansion(root: &Path) -> Result<TextExpansionConfig, Box<dyn std::error::Error>> {
    load_text_expansion_file(&root.join(".writers-ide/text-expansion.toml"))
}

fn user_text_expansion_path() -> PathBuf {
    user_keymap_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("text-expansion.toml")
}

fn user_snippets_path() -> PathBuf {
    user_keymap_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("snippets.toml")
}

fn load_user_snippets_file(
    path: &Path,
) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error.into()),
    };
    if text.len() > 1024 * 1024 {
        return Err("personal snippets file exceeds the 1 MiB limit".into());
    }
    let config: UserSnippetsFile = toml::from_str(&text)?;
    validate_user_snippets(&config.snippets)?;
    Ok(config.snippets)
}

fn save_user_snippets_file(
    path: &Path,
    snippets: &BTreeMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
    validate_user_snippets(snippets)?;
    let config = UserSnippetsFile {
        snippets: snippets.clone(),
    };
    let bytes = toml::to_string(&config)?;
    if bytes.len() > 1024 * 1024 {
        return Err("personal snippets file exceeds the 1 MiB limit".into());
    }
    let parent = path
        .parent()
        .ok_or("personal snippet path needs a parent")?;
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    use std::io::Write;
    temporary.write_all(bytes.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    fs::File::open(parent)?.sync_all()?;
    Ok(())
}

fn validate_user_snippets(snippets: &BTreeMap<String, String>) -> io::Result<()> {
    if snippets.len() > 1000 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "personal snippets exceed 1000 entries",
        ));
    }
    for (name, body) in snippets {
        if name.is_empty()
            || name.len() > 64
            || name.chars().any(char::is_control)
            || name.chars().any(char::is_whitespace)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "snippet names must be 1–64 non-whitespace characters",
            ));
        }
        if body.is_empty() || body.len() > 32 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "snippet bodies must contain 1–32768 UTF-8 bytes",
            ));
        }
    }
    Ok(())
}

fn load_text_expansion_file(
    path: &Path,
) -> Result<TextExpansionConfig, Box<dyn std::error::Error>> {
    match fs::read_to_string(path) {
        Ok(text) => {
            let config: TextExpansionFile = toml::from_str(&text)?;
            validate_text_expansion(&config.text_expansion)?;
            Ok(config.text_expansion)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(TextExpansionConfig::default()),
        Err(error) => Err(error.into()),
    }
}

fn validate_text_expansion(config: &TextExpansionConfig) -> io::Result<()> {
    if config
        .triggers
        .iter()
        .any(|trigger| !matches!(trigger.as_str(), "space" | "enter" | "tab"))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "text expansion triggers must be space, enter, or tab",
        ));
    }
    if config
        .mappings
        .iter()
        .any(|(key, _)| key.is_empty() || key.chars().any(char::is_whitespace))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "text expansion abbreviations must be non-empty and contain no whitespace",
        ));
    }
    Ok(())
}

fn merge_text_expansion_mappings(
    user: &TextExpansionConfig,
    project: &TextExpansionConfig,
) -> BTreeMap<String, String> {
    let mut mappings = user.mappings.clone();
    mappings.extend(
        project
            .mappings
            .iter()
            .map(|(key, value)| (key.clone(), value.clone())),
    );
    mappings
}

fn save_text_expansion(
    root: &Path,
    config: &TextExpansionConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    save_text_expansion_file(&root.join(".writers-ide/text-expansion.toml"), config)
}

fn save_text_expansion_file(
    path: &Path,
    config: &TextExpansionConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    validate_text_expansion(config)?;
    let directory = path.parent().ok_or("text expansion path has no parent")?;
    fs::create_dir_all(directory)?;
    let text = toml::to_string_pretty(&TextExpansionFile {
        text_expansion: config.clone(),
    })?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    use std::io::Write;
    temporary.write_all(text.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

fn load_editor_preferences(root: &Path) -> Result<EditorPreferences, Box<dyn std::error::Error>> {
    let path = root.join(".writers-ide/editor-preferences.toml");
    match fs::read_to_string(path) {
        Ok(text) => {
            let file: EditorPreferencesFile = toml::from_str(&text)?;
            validate_editor_preferences(&file.editor)?;
            Ok(file.editor)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(EditorPreferences::default()),
        Err(error) => Err(error.into()),
    }
}

fn save_editor_preferences(
    root: &Path,
    preferences: &EditorPreferences,
) -> Result<(), Box<dyn std::error::Error>> {
    validate_editor_preferences(preferences)?;
    let directory = root.join(".writers-ide");
    fs::create_dir_all(&directory)?;
    let path = directory.join("editor-preferences.toml");
    let text = toml::to_string_pretty(&EditorPreferencesFile {
        editor: preferences.clone(),
    })?;
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(text.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

fn replace_recovery_directory(root: &Path) -> PathBuf {
    root.join(".writers-ide/recovery")
}

fn ensure_replace_recovery_directory(root: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let root = root.canonicalize()?;
    let directory = root.join(".writers-ide/recovery");
    fs::create_dir_all(&directory)?;
    let metadata = fs::symlink_metadata(&directory)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("replacement recovery path must be a real project directory".into());
    }
    let canonical = directory.canonicalize()?;
    if !canonical.starts_with(&root) {
        return Err("replacement recovery path escapes the project".into());
    }
    Ok(canonical)
}

fn persist_replace_recovery(
    root: &Path,
    operation: &ReplaceRecoveryFile,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let directory = ensure_replace_recovery_directory(root)?;
    let path = directory.join(format!("replace-group-{}.json", operation.operation_id));
    let bytes = serde_json::to_vec_pretty(operation)?;
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(&bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(path)
}

fn remove_replace_recovery(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let directory = path
        .parent()
        .ok_or("replacement recovery record has no parent")?;
    fs::remove_file(path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

fn replace_undo_path(root: &Path) -> PathBuf {
    replace_recovery_directory(root).join("replace-undo.json")
}

fn persist_replace_undo(
    root: &Path,
    undo: &ReplaceUndoFile,
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = ensure_replace_recovery_directory(root)?;
    let path = directory.join("replace-undo.json");
    let bytes = serde_json::to_vec_pretty(undo)?;
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(&bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(&path)?;
    fs::File::open(directory)?.sync_all()?;
    Ok(())
}

fn load_replace_undo(root: &Path) -> Result<Option<ReplaceUndoFile>, Box<dyn std::error::Error>> {
    let path = replace_undo_path(root);
    let metadata = match fs::symlink_metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("replacement undo record cannot be a symlink".into());
    }
    let bytes = fs::read(&path)?;
    let undo: ReplaceUndoFile = serde_json::from_slice(&bytes)?;
    if undo.version != 1 || undo.entries.is_empty() {
        return Err("invalid replacement undo record".into());
    }
    Ok(Some(undo))
}

fn remove_replace_undo(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let path = replace_undo_path(root);
    match fs::remove_file(&path) {
        Ok(()) => fs::File::open(path.parent().ok_or("undo file has no parent")?)?.sync_all()?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

fn recover_replace_groups(app: &mut WriterApp) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let configured_directory = replace_recovery_directory(app.project_root());
    if fs::symlink_metadata(&configured_directory)
        .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
    {
        return Ok(Vec::new());
    }
    let directory = ensure_replace_recovery_directory(app.project_root())?;
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("replace-group-") && name.ends_with(".json"))
        })
        .collect::<Vec<_>>();
    paths.sort();
    let mut notices = Vec::new();
    for path in paths {
        if fs::symlink_metadata(&path)?.file_type().is_symlink() {
            return Err(format!(
                "refusing symlinked replacement recovery file {}",
                path.display()
            )
            .into());
        }
        let operation: ReplaceRecoveryFile = serde_json::from_slice(&fs::read(&path)?)?;
        if operation.version != 1 || operation.entries.is_empty() {
            return Err(format!("invalid replacement recovery record {}", path.display()).into());
        }
        let mut states = Vec::new();
        let mut conflict = None;
        for entry in &operation.entries {
            let (current, hash) = app.load_scene_text(entry.scene_id)?;
            if current == entry.original && hash == entry.expected_hash {
                states.push((entry.scene_id, hash, false));
            } else if current == entry.proposed {
                states.push((entry.scene_id, hash, true));
            } else {
                conflict = Some(format!(
                    "replacement recovery {} conflicts with externally changed scene {}; record retained at {}",
                    operation.operation_id,
                    entry.title,
                    path.display()
                ));
                break;
            }
        }
        if let Some(conflict) = conflict {
            notices.push(conflict);
            continue;
        }
        for (scene_id, hash, was_replaced) in states {
            if was_replaced {
                let original = operation
                    .entries
                    .iter()
                    .find(|entry| entry.scene_id == scene_id)
                    .ok_or("replacement recovery entry disappeared")?;
                app.save_scene_text(scene_id, Some(&hash), &original.original)?;
            }
        }
        remove_replace_recovery(&path)?;
        if load_replace_undo(app.project_root())?
            .is_some_and(|undo| undo.operation_id == operation.operation_id)
        {
            remove_replace_undo(app.project_root())?;
        }
        notices.push(format!(
            "Interrupted replacement {} was rolled back safely",
            operation.operation_id
        ));
    }
    Ok(notices)
}

fn validate_editor_preferences(
    preferences: &EditorPreferences,
) -> Result<(), Box<dyn std::error::Error>> {
    if !matches!(preferences.line_ending.as_str(), "lf" | "crlf")
        || !matches!(preferences.indentation.as_str(), "tabs" | "spaces")
        || !(1..=8).contains(&preferences.indent_width)
    {
        return Err("editor preferences require line_ending=lf|crlf, indentation=tabs|spaces, and indent_width=1..8".into());
    }
    if !matches!(
        preferences.date_format.as_str(),
        "auto" | "en-GB" | "en-US" | "european" | "korean" | "iso" | "long" | "custom"
    ) || !matches!(
        preferences.time_format.as_str(),
        "auto" | "12-hour" | "24-hour"
    ) || !matches!(preferences.time_zone.as_str(), "local" | "utc")
        || validate_custom_date_format(&preferences.custom_date_format).is_err()
    {
        return Err("date/time preferences require a supported date format, time format, timezone and valid custom date pattern".into());
    }
    if !(5..=720).contains(&preferences.backup_interval_minutes)
        || !(1..=96).contains(&preferences.backup_retention)
        || preferences.backup_destination.len() > 4096
    {
        return Err("automatic backup interval must be 5–720 minutes, retention 1–96, and destination at most 4096 bytes".into());
    }
    if preferences.recent_special_characters.len() > 12
        || preferences
            .recent_special_characters
            .iter()
            .any(|character| {
                character.chars().count() != 1 || character.chars().any(char::is_control)
            })
        || preferences
            .recent_special_characters
            .iter()
            .collect::<BTreeSet<_>>()
            .len()
            != preferences.recent_special_characters.len()
    {
        return Err(
            "recent special characters must contain at most 12 distinct printable Unicode scalars"
                .into(),
        );
    }
    Ok(())
}

fn validate_backup_destination(
    project_root: &Path,
    destination: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if destination.trim().is_empty() {
        return Ok(());
    }
    let path = Path::new(destination.trim());
    if !path.is_absolute() {
        return Err("backup destination must be an absolute folder path".into());
    }
    let project = project_root.canonicalize()?;
    let mut existing = path;
    while !existing.exists() {
        existing = existing
            .parent()
            .ok_or("backup destination has no existing parent folder")?;
    }
    let canonical = existing.canonicalize()?;
    if canonical.starts_with(project) {
        return Err("automatic backups must be stored outside the project folder".into());
    }
    Ok(())
}

fn validate_custom_date_format(pattern: &str) -> Result<(), String> {
    if pattern.is_empty() || pattern.len() > 64 {
        return Err("custom date format must contain 1 to 64 characters".into());
    }
    let mut index = 0;
    let mut has_year = false;
    let mut has_month = false;
    let mut has_day = false;
    while index < pattern.len() {
        let remaining = &pattern[index..];
        let token = ["yyyy", "MMMM", "MMM", "yy", "MM", "dd", "M", "d"]
            .into_iter()
            .find(|token| remaining.starts_with(token));
        if let Some(token) = token {
            match token {
                "yyyy" | "yy" => has_year = true,
                "MMMM" | "MMM" | "MM" | "M" => has_month = true,
                "dd" | "d" => has_day = true,
                _ => {}
            }
            index += token.len();
        } else {
            let character = remaining.chars().next().expect("non-empty remainder");
            if character.is_ascii_alphanumeric() || character.is_control() {
                return Err(format!(
                    "unsupported custom date format token near '{character}'"
                ));
            }
            index += character.len_utf8();
        }
    }
    if !has_year || !has_month || !has_day {
        return Err("custom date format must include year, month and day".into());
    }
    Ok(())
}

fn format_date_pattern(date: time::Date, pattern: &str, locale: &str) -> String {
    let year = date.year();
    let month = date.month() as u8;
    let day = date.day();
    let month_names = match locale {
        "fr" => [
            "janvier",
            "février",
            "mars",
            "avril",
            "mai",
            "juin",
            "juillet",
            "août",
            "septembre",
            "octobre",
            "novembre",
            "décembre",
        ],
        "de" => [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ],
        "it" => [
            "gennaio",
            "febbraio",
            "marzo",
            "aprile",
            "maggio",
            "giugno",
            "luglio",
            "agosto",
            "settembre",
            "ottobre",
            "novembre",
            "dicembre",
        ],
        "es" => [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ],
        _ => [
            "January",
            "February",
            "March",
            "April",
            "May",
            "June",
            "July",
            "August",
            "September",
            "October",
            "November",
            "December",
        ],
    };
    let mut result = String::new();
    let mut index = 0;
    while index < pattern.len() {
        let remaining = &pattern[index..];
        if remaining.starts_with("yyyy") {
            result.push_str(&format!("{year:04}"));
            index += 4;
        } else if remaining.starts_with("MMMM") {
            result.push_str(month_names[usize::from(month - 1)]);
            index += 4;
        } else if remaining.starts_with("MMM") {
            let name = month_names[usize::from(month - 1)];
            result.push_str(name.chars().take(3).collect::<String>().as_str());
            index += 3;
        } else if remaining.starts_with("yy") {
            result.push_str(&format!("{:02}", year.rem_euclid(100)));
            index += 2;
        } else if remaining.starts_with("MM") {
            result.push_str(&format!("{month:02}"));
            index += 2;
        } else if remaining.starts_with("dd") {
            result.push_str(&format!("{day:02}"));
            index += 2;
        } else if remaining.starts_with('M') {
            result.push_str(&month.to_string());
            index += 1;
        } else if remaining.starts_with('d') {
            result.push_str(&day.to_string());
            index += 1;
        } else {
            let character = remaining.chars().next().expect("non-empty remainder");
            result.push(character);
            index += character.len_utf8();
        }
    }
    result
}

fn system_date_locale() -> &'static str {
    let locale = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    let language = locale
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('-', "_");
    if language.ends_with("_US") {
        "en-US"
    } else if language.starts_with("ko") {
        "ko"
    } else if language.starts_with("fr") {
        "fr"
    } else if language.starts_with("de") {
        "de"
    } else if language.starts_with("it") {
        "it"
    } else if language.starts_with("es") {
        "es"
    } else {
        "en-GB"
    }
}

fn effective_date_pattern(preferences: &EditorPreferences, locale: &str) -> String {
    match preferences.date_format.as_str() {
        "en-GB" => "dd/MM/yyyy".into(),
        "en-US" => "MM/dd/yyyy".into(),
        "european" => "dd.MM.yyyy".into(),
        "korean" => "yyyy.MM.dd".into(),
        "iso" => "yyyy-MM-dd".into(),
        "long" if locale == "en-US" => "MMMM d, yyyy".into(),
        "long" if locale == "ko" => "yyyy년 M월 d일".into(),
        "long" if locale == "fr" => "d MMMM yyyy".into(),
        "long" if locale == "de" => "d. MMMM yyyy".into(),
        "long" if locale == "it" || locale == "es" => "d MMMM yyyy".into(),
        "long" => "d MMMM yyyy".into(),
        "custom" => preferences.custom_date_format.clone(),
        _ if locale == "en-US" => "MM/dd/yyyy".into(),
        _ if locale == "ko" => "yyyy.MM.dd".into(),
        _ if matches!(locale, "fr" | "de" | "it" | "es") => "dd.MM.yyyy".into(),
        _ => "dd/MM/yyyy".into(),
    }
}

fn format_insert_date_time(
    now: time::OffsetDateTime,
    preferences: &EditorPreferences,
    locale: &str,
    local_offset: Option<time::UtcOffset>,
    kind: DateTimeInsertion,
) -> Result<String, String> {
    let utc = preferences.time_zone == "utc";
    let timestamp = if utc {
        now.to_offset(time::UtcOffset::UTC)
    } else if let Some(offset) = local_offset {
        now.to_offset(offset)
    } else {
        now.to_offset(time::UtcOffset::UTC)
    };
    let date_pattern = effective_date_pattern(preferences, locale);
    let date = format_date_pattern(timestamp.date(), &date_pattern, locale);
    let use_twelve_hour = match preferences.time_format.as_str() {
        "12-hour" => true,
        "24-hour" => false,
        _ => locale == "en-US",
    };
    let hour = timestamp.hour();
    let time = if use_twelve_hour {
        let suffix = if hour < 12 { "am" } else { "pm" };
        format!(
            "{}:{:02} {suffix}",
            match hour % 12 {
                0 => 12,
                value => value,
            },
            timestamp.minute()
        )
    } else {
        format!("{hour:02}:{:02}", timestamp.minute())
    };
    let time = if utc { format!("{time} UTC") } else { time };
    match kind {
        DateTimeInsertion::Date => Ok(date),
        DateTimeInsertion::Time => Ok(time),
        DateTimeInsertion::DateAndTime => Ok(format!("{date} {time}")),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DateTimeInsertion {
    Date,
    Time,
    DateAndTime,
}

fn formatting_line_marker(line: &str, next_line: Option<&str>) -> Option<&'static str> {
    next_line.map(|next| {
        if line.is_empty() || next.is_empty() {
            "¶"
        } else {
            "↵"
        }
    })
}

fn parse_macro_recipe(
    recipe: &str,
) -> Result<Vec<story_core::EditMacroOp>, Box<dyn std::error::Error>> {
    recipe
        .split('|')
        .map(|part| {
            let part = part.trim();
            if part == "upper" {
                Ok(story_core::EditMacroOp::UppercaseSelection)
            } else if part == "lower" {
                Ok(story_core::EditMacroOp::LowercaseSelection)
            } else if let Some(text) = part
                .strip_prefix("insert:")
                .or_else(|| part.strip_prefix("insert "))
            {
                Ok(story_core::EditMacroOp::Insert(text.to_owned()))
            } else if let Some(pair) = part
                .strip_prefix("replace:")
                .or_else(|| part.strip_prefix("replace "))
            {
                let (from, to) = pair
                    .split_once("=>")
                    .ok_or("macro replace must use FROM=>TO")?;
                Ok(story_core::EditMacroOp::Replace {
                    from: from.to_owned(),
                    to: to.to_owned(),
                })
            } else {
                Err(format!("unknown edit macro operation: {part}").into())
            }
        })
        .collect()
}

fn parse_macro_run_arguments(input: &str) -> Result<(&str, usize), String> {
    let mut parts = input.split_whitespace();
    let name = parts.next().ok_or("use macro-run NAME [REPETITIONS]")?;
    let repetitions = parts
        .next()
        .map(str::parse::<usize>)
        .transpose()
        .map_err(|_| "macro repetitions must be a positive integer")?
        .unwrap_or(1);
    if parts.next().is_some() || !(1..=100).contains(&repetitions) {
        return Err("use macro-run NAME [REPETITIONS], with repetitions from 1 to 100".into());
    }
    Ok((name, repetitions))
}

fn repeated_macro_operations(
    operations: &[story_core::EditMacroOp],
    repetitions: usize,
) -> Result<Vec<story_core::EditMacroOp>, String> {
    if operations.is_empty() || !(1..=100).contains(&repetitions) {
        return Err("macro must contain operations and repetitions must be from 1 to 100".into());
    }
    Ok((0..repetitions)
        .flat_map(|_| operations.iter().cloned())
        .collect())
}

fn is_destructive_macro_op(operation: &story_core::EditMacroOp) -> bool {
    matches!(
        operation,
        story_core::EditMacroOp::Backspace
            | story_core::EditMacroOp::DeleteForward
            | story_core::EditMacroOp::Replace { .. }
            | story_core::EditMacroOp::UppercaseSelection
            | story_core::EditMacroOp::LowercaseSelection
    )
}

fn parse_terminal_query_assertion(
    value: &str,
) -> Result<story_core::QueryAssertion, Box<dyn std::error::Error>> {
    match value {
        "non-empty" => Ok(story_core::QueryAssertion::NonEmpty),
        "empty" => Ok(story_core::QueryAssertion::Empty),
        _ => {
            let (kind, value) = value
                .split_once(':')
                .ok_or("numeric assertion must be kind:threshold")?;
            let value = value.parse::<u64>()?;
            Ok(match kind {
                "at-least" => story_core::QueryAssertion::AtLeast(value),
                "at-most" => story_core::QueryAssertion::AtMost(value),
                "exactly" => story_core::QueryAssertion::Exactly(value),
                _ => {
                    return Err(
                        "assertion kind must be at-least, at-most, exactly, empty, or non-empty"
                            .into(),
                    );
                }
            })
        }
    }
}

fn default_bindings() -> Vec<(u8, Workspace)> {
    command_registry()
        .into_iter()
        .filter_map(|command| match command.action {
            CommandAction::Workspace(workspace) => command
                .default_shortcuts
                .iter()
                .find_map(|shortcut| shortcut.strip_prefix('F')?.parse::<u8>().ok())
                .map(|function_key| (function_key, workspace)),
            _ => None,
        })
        .collect()
}

fn structural_subtree_ids(
    nodes: &[story_storage::StructuralNodeSummary],
    root: story_core::NodeId,
) -> BTreeSet<story_core::NodeId> {
    let mut children = BTreeMap::<_, Vec<_>>::new();
    for node in nodes {
        if let Some(parent) = node.parent_id {
            children.entry(parent).or_default().push(node.id);
        }
    }
    let mut descendants = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if descendants.insert(node)
            && let Some(nested) = children.get(&node)
        {
            pending.extend(nested);
        }
    }
    descendants
}

fn load_bindings(project: &Path) -> Result<Vec<(u8, Workspace)>, Box<dyn std::error::Error>> {
    load_bindings_from(&user_keymap_path(), project)
}

fn load_bindings_from(
    user_path: &Path,
    project: &Path,
) -> Result<Vec<(u8, Workspace)>, Box<dyn std::error::Error>> {
    let mut result = default_bindings();
    for config in load_keymap_scopes_from(user_path, project)? {
        for (key, name) in config.bindings {
            let number: u8 = key
                .strip_prefix('F')
                .ok_or("keymap keys must use F1 through F14")?
                .parse()?;
            if !(1..=14).contains(&number) {
                return Err(format!("unsupported function key {key}").into());
            }
            let workspace = Workspace::ALL
                .iter()
                .copied()
                .find(|w| w.title().eq_ignore_ascii_case(&name))
                .ok_or_else(|| format!("unknown workspace in keymap: {name}"))?;
            if let Some(binding) = result.iter_mut().find(|(function, _)| *function == number) {
                *binding = (number, workspace);
            } else {
                result.push((number, workspace));
                result.sort_by_key(|(function, _)| *function);
            }
        }
    }
    Ok(result)
}

fn user_recent_projects_path() -> PathBuf {
    user_keymap_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("recent-projects.json")
}

fn user_data_root() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from(".local/share"))
}

fn plugin_host_paths(project_root: &Path) -> (Vec<PathBuf>, PathBuf, PathBuf) {
    let keymap_path = user_keymap_path();
    let config_root = keymap_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let data_root = user_data_root().join("writers-ide");
    (
        vec![
            data_root.join("plugins"),
            project_root.join(".writers-ide/plugins"),
        ],
        config_root.join("plugins.toml"),
        data_root.join("plugin-data"),
    )
}

fn user_tutorial_preferences_path() -> PathBuf {
    user_keymap_path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("tutorial-state.json")
}

fn user_tutorial_project_path() -> PathBuf {
    let data_root = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from(".local/share"));
    data_root.join("writers-ide/tutorial/sample-project")
}

const STAGED_PROJECT_MARKER: &str = ".writers-ide/staging.json";
const STAGED_PROMOTION_INTENT: &str = ".writers-ide/promotion.json";

#[derive(Debug, Serialize, Deserialize)]
struct StagedProjectMarker {
    version: u32,
    created_at: i64,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
struct StagedPromotionIntent {
    version: u32,
    destination: PathBuf,
    project_id: String,
}

#[cfg(not(test))]
fn application_data_root() -> PathBuf {
    if cfg!(target_os = "windows") {
        return std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("WIDE");
    }
    if cfg!(target_os = "macos") {
        return std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/WIDE");
    }
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from(".local/share"))
        .join("writers-ide")
}

#[cfg(test)]
fn staged_projects_root() -> PathBuf {
    let test_name = std::thread::current()
        .name()
        .unwrap_or("unnamed-test")
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' {
                character
            } else {
                '-'
            }
        })
        .collect::<String>();
    std::env::temp_dir().join(format!(
        "writers-ide-staging-tests-{}-{test_name}",
        std::process::id()
    ))
}

#[cfg(not(test))]
fn staged_projects_root() -> PathBuf {
    application_data_root().join("staging")
}

fn set_private_directory_permissions(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn is_staged_project(path: &Path) -> bool {
    path.join(STAGED_PROJECT_MARKER).is_file()
}

fn write_staged_project_marker(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let marker_path = path.join(STAGED_PROJECT_MARKER);
    set_private_directory_permissions(path)?;
    if let Some(parent) = marker_path.parent() {
        fs::create_dir_all(parent)?;
        set_private_directory_permissions(parent)?;
    }
    let value = serde_json::to_value(StagedProjectMarker {
        version: 1,
        created_at: time::OffsetDateTime::now_utc().unix_timestamp(),
    })?;
    write_json_atomically(&marker_path, &value)
}

fn reconcile_staged_promotions() -> (Vec<PathBuf>, Vec<String>) {
    reconcile_staged_promotions_from(&staged_projects_root())
}

fn reconcile_staged_promotions_from(root: &Path) -> (Vec<PathBuf>, Vec<String>) {
    let mut promoted = Vec::new();
    let mut conflicts = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return (promoted, conflicts);
    };
    for entry in entries.filter_map(Result::ok) {
        let staged = entry.path();
        let intent_path = staged.join(STAGED_PROMOTION_INTENT);
        if !staged.is_dir() || !is_staged_project(&staged) || !intent_path.is_file() {
            continue;
        }
        let intent = match fs::read(&intent_path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                serde_json::from_slice::<StagedPromotionIntent>(&bytes)
                    .map_err(|error| error.to_string())
            }) {
            Ok(intent) if intent.version == 1 => intent,
            Ok(_) => {
                conflicts.push(format!(
                    "A staged project at {} has an unsupported Save As recovery record; its files were preserved",
                    staged.display()
                ));
                continue;
            }
            Err(error) => {
                conflicts.push(format!(
                    "A staged project at {} has an unreadable Save As recovery record ({error}); its files were preserved",
                    staged.display()
                ));
                continue;
            }
        };
        if !intent.destination.exists() {
            if let Err(error) = fs::remove_file(&intent_path) {
                conflicts.push(format!(
                    "The interrupted Save As for {} could not be cleared ({error}); the staged project remains available",
                    staged.display()
                ));
            }
            continue;
        }
        let source_id = WriterApp::open_project(&staged)
            .and_then(|app| app.get_project().map(|project| project.id.to_string()));
        let destination_id = WriterApp::open_project(&intent.destination)
            .and_then(|app| app.get_project().map(|project| project.id.to_string()));
        match (source_id, destination_id) {
            (Ok(source_id), Ok(destination_id))
                if source_id == destination_id && source_id == intent.project_id =>
            {
                match fs::remove_dir_all(&staged) {
                    Ok(()) => promoted.push(intent.destination),
                    Err(error) => conflicts.push(format!(
                        "The saved project is available at {}, but temporary recovery data remains at {} ({error})",
                        intent.destination.display(), staged.display()
                    )),
                }
            }
            _ => conflicts.push(format!(
                "Save As recovery found different or unreadable projects at {} and {}; both were preserved for review",
                staged.display(), intent.destination.display()
            )),
        }
    }
    (promoted, conflicts)
}

fn create_staged_project_directory(title: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let root = staged_projects_root();
    fs::create_dir_all(&root)?;
    set_private_directory_permissions(&root)?;
    let stem = safe_filename(title);
    for _ in 0..8 {
        let path = root.join(format!("{}-{stem}", uuid::Uuid::new_v4()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    }
    Err("could not allocate a unique temporary working-project folder".into())
}

fn allocate_staged_project_path(title: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    fs::create_dir_all(staged_projects_root())?;
    Ok(staged_projects_root().join(format!("{}-{}", uuid::Uuid::new_v4(), safe_filename(title))))
}

fn recoverable_staged_projects() -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(staged_projects_root()) else {
        return Vec::new();
    };
    let mut paths = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_dir() && path.join("project.toml").is_file() && is_staged_project(path)
        })
        .collect::<Vec<_>>();
    paths.sort_by_key(|path| {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
    });
    paths.reverse();
    paths
}

fn mark_staged_project_for_discard(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !is_staged_project(path) {
        return Ok(());
    }
    let marker = path.join(".writers-ide/discard-on-exit");
    if let Some(parent) = marker.parent() {
        fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let parent = marker.parent().ok_or("discard marker has no parent")?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(b"discard requested by author\n")?;
    temporary.as_file().sync_all()?;
    temporary.persist_noclobber(&marker)?;
    if let Err(error) = fs::File::open(parent).and_then(|directory| directory.sync_all()) {
        if let Err(cleanup) = fs::remove_file(&marker) {
            return Err(format!(
                "Could not sync or remove the temporary-project discard marker; preserve the project before restarting: {error}; cleanup failed: {cleanup}"
            )
            .into());
        }
        return Err(error.into());
    }
    Ok(())
}

fn cleanup_staged_project_discards() -> Vec<String> {
    cleanup_staged_project_discards_from(&staged_projects_root(), &user_recent_projects_path())
}

fn cleanup_staged_project_discards_from(root: &Path, recent_projects_path: &Path) -> Vec<String> {
    let Ok(root_metadata) = fs::symlink_metadata(root) else {
        return Vec::new();
    };
    if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
        return vec![format!(
            "WIDE staging location {} is not a safe directory; discarded temporary projects were left untouched",
            root.display()
        )];
    }
    let Ok(entries) = fs::read_dir(root) else {
        return vec![format!(
            "WIDE could not inspect staging location {}; discarded temporary projects were left untouched",
            root.display()
        )];
    };
    let mut failures = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            failures.push(format!(
                "WIDE could not inspect an entry in {}; discarded temporary projects were left untouched",
                root.display()
            ));
            continue;
        };
        let path = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            failures.push(format!(
                "WIDE could not inspect {}; discarded temporary project was left untouched",
                path.display()
            ));
            continue;
        };
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            continue;
        }
        let marker = path.join(".writers-ide/discard-on-exit");
        let Ok(marker_metadata) = fs::symlink_metadata(&marker) else {
            continue;
        };
        if !marker_metadata.is_file() || marker_metadata.file_type().is_symlink() {
            continue;
        }

        if let Err(error) = forget_recent_project(recent_projects_path, &path) {
            failures.push(format!(
                "WIDE could not remove {} from Recent Projects; its discarded project data were left untouched: {error}",
                path.display()
            ));
            continue;
        }
        if let Err(error) = fs::remove_dir_all(&path) {
            let restore = remember_recent_project(recent_projects_path, &path);
            failures.push(match restore {
                Ok(()) => format!(
                    "WIDE removed {} from Recent Projects but could not remove its discarded project data; it remains available for recovery: {error}",
                    path.display()
                ),
                Err(restore_error) => format!(
                    "WIDE could not remove discarded project data at {} ({error}) or restore its Recent Projects entry ({restore_error})",
                    path.display()
                ),
            });
        }
    }
    failures
}

fn cleanup_incomplete_staged_projects() -> Vec<String> {
    cleanup_incomplete_staged_projects_from(&staged_projects_root())
}

fn cleanup_incomplete_staged_projects_from(root: &Path) -> Vec<String> {
    let Ok(root_metadata) = fs::symlink_metadata(root) else {
        return Vec::new();
    };
    if !root_metadata.is_dir() || root_metadata.file_type().is_symlink() {
        return vec![format!(
            "WIDE staging location {} is not a safe directory; incomplete work was left untouched",
            root.display()
        )];
    }
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path).ok()?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let is_wide_transaction = name.starts_with(".tmp")
                || name
                    .get(..36)
                    .filter(|_| name.as_bytes().get(36) == Some(&b'-'))
                    .is_some_and(|prefix| uuid::Uuid::parse_str(prefix).is_ok());
            (metadata.is_dir()
                && !metadata.file_type().is_symlink()
                && is_wide_transaction
                && !is_staged_project(&path))
            .then_some(path)
        })
        .filter_map(|path| {
            fs::remove_dir_all(&path)
                .err()
                .map(|error| format!("{}: {error}", path.display()))
        })
        .collect()
}

fn remember_recent_project(
    store_path: &Path,
    project_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let project_path = project_path.canonicalize()?;
    if !project_path.join("project.toml").is_file() {
        return Err("recent project must contain project.toml".into());
    }
    let mut paths = load_recent_projects(store_path)?;
    paths.retain(|path| path != &project_path);
    paths.insert(0, project_path);
    paths.truncate(12);
    let value = serde_json::to_value(RecentProjectsFile { version: 1, paths })?;
    write_json_atomically(store_path, &value)
}

fn forget_recent_project(
    store_path: &Path,
    project_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let project_path = project_path
        .canonicalize()
        .unwrap_or_else(|_| project_path.to_owned());
    let mut paths = load_recent_projects(store_path)?;
    paths.retain(|path| path != &project_path);
    let value = serde_json::to_value(RecentProjectsFile { version: 1, paths })?;
    write_json_atomically(store_path, &value)
}

fn load_bindings_or_default(project: &Path) -> (Vec<(u8, Workspace)>, Option<String>) {
    match load_bindings(project) {
        Ok(bindings) => (bindings, None),
        Err(error) => (
            default_bindings(),
            Some(format!("Keybinding configuration ignored: {error}")),
        ),
    }
}

#[cfg(test)]
fn load_bindings_or_default_from(
    user_path: &Path,
    project: &Path,
) -> (Vec<(u8, Workspace)>, Option<String>) {
    match load_bindings_from(user_path, project) {
        Ok(bindings) => (bindings, None),
        Err(error) => (
            default_bindings(),
            Some(format!("Keybinding configuration ignored: {error}")),
        ),
    }
}

fn effective_command_shortcuts(state: &AppState, command: CommandSpec) -> Vec<String> {
    let configured = state
        .command_bindings
        .iter()
        .filter(|(_, id)| *id == command.id)
        .map(|(event, _)| format_key_event(*event))
        .collect::<Vec<_>>();
    if !configured.is_empty() {
        return configured;
    }
    if command.id == MENU_CATEGORY_COMMAND_IDS[OUTLINE_MENU_INDEX]
        && focused_workspace(state) == Workspace::Characters
    {
        let character_mnemonic = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::ALT);
        let globally_claimed = state.command_bindings.iter().any(|(event, id)| {
            same_keycode(event.code, character_mnemonic.code)
                && event.modifiers == character_mnemonic.modifiers
                && id != command.id
        });
        let context = active_keybinding_context(state);
        let context_claimed = state.context_command_bindings.iter().any(|binding| {
            binding.context == context
                && binding.sequence.first().is_some_and(|event| {
                    same_keycode(event.code, character_mnemonic.code)
                        && event.modifiers == character_mnemonic.modifiers
                })
                && binding.command_id != command.id
        });
        if !globally_claimed && !context_claimed {
            return vec!["Alt+C".to_owned()];
        }
    }
    if matches!(
        focused_workspace(state),
        Workspace::Outline | Workspace::Cards
    ) {
        let outline_default = match command.id {
            "scene.create" => Some("Insert"),
            "structure.chapter" => Some("Alt+Insert"),
            "structure.section" => Some("Alt+Shift+Insert"),
            "outline.move-up" => Some("Shift+Up"),
            "outline.move-down" => Some("Shift+Down"),
            "outline.promote" => Some("Shift+Left"),
            "outline.demote" => Some("Shift+Right"),
            "document.delete-selected" => Some("Delete"),
            "document.rename-heading" => Some("Ctrl+R"),
            _ => None,
        };
        if let Some(shortcut) = outline_default {
            return vec![shortcut.to_owned()];
        }
    }
    if let CommandAction::Workspace(workspace) = command.action {
        return state
            .function_bindings
            .iter()
            .filter(|(_, bound_workspace)| *bound_workspace == workspace)
            .map(|(number, _)| format!("F{number}"))
            .collect();
    }
    if command.action == CommandAction::Help {
        let context = active_keybinding_context(state);
        return state
            .context_command_bindings
            .iter()
            .filter(|binding| binding.context == context && binding.command_id == command.id)
            .map(|binding| {
                binding
                    .sequence
                    .iter()
                    .map(|event| format_key_event(*event))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect::<Vec<_>>();
    }
    if command.action == CommandAction::OpenMainMenu {
        let context = active_keybinding_context(state);
        let mut shortcuts = state
            .context_command_bindings
            .iter()
            .filter(|binding| binding.context == context && binding.command_id == command.id)
            .map(|binding| {
                binding
                    .sequence
                    .iter()
                    .map(|event| format_key_event(*event))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect::<Vec<_>>();
        for shortcut in command.default_shortcuts {
            let Ok(event) = parse_shortcut(shortcut) else {
                continue;
            };
            let assigned_to_another_command =
                state
                    .command_bindings
                    .iter()
                    .any(|(bound_event, command_id)| {
                        same_keycode(bound_event.code, event.code)
                            && bound_event.modifiers == event.modifiers
                            && command_id != command.id
                    });
            let claimed_by_context_sequence =
                state.context_command_bindings.iter().any(|binding| {
                    binding.context == context
                        && binding.sequence.first().is_some_and(|first| {
                            same_keycode(first.code, event.code)
                                && first.modifiers == event.modifiers
                        })
                });
            let claimed_by_workspace = event.code == KeyCode::F(10)
                && state
                    .function_bindings
                    .iter()
                    .any(|(number, _)| *number == 10);
            if !assigned_to_another_command && !claimed_by_context_sequence && !claimed_by_workspace
            {
                shortcuts.push((*shortcut).to_owned());
            }
        }
        return shortcuts;
    }
    command
        .default_shortcuts
        .iter()
        .map(|shortcut| (*shortcut).to_owned())
        .collect()
}

fn focused_workspace(state: &AppState) -> Workspace {
    state
        .focused_registered_pane()
        .map_or(state.workspace, |pane| pane.workspace)
}

impl AppState {
    fn new(mut app: WriterApp, function_bindings: Vec<(u8, Workspace)>) -> Self {
        outline_cache::clear();
        let replacement_recovery_notice = match recover_replace_groups(&mut app) {
            Ok(notices) => notices.join(" · "),
            Err(error) => format!("Replacement recovery requires attention: {error}"),
        };
        let explicit_save_notice = match app.ensure_explicit_save() {
            Ok(()) => String::new(),
            Err(error) => format!(
                "Project save baseline unavailable; Discard is blocked until resolved: {error}"
            ),
        };
        let draft_notice = list_challenge_drafts(app.project_root(), |scene_id| {
            let project = app.get_project().ok();
            scene_id
                .and_then(|scene| app.get_scene(scene).ok())
                .and_then(|record| {
                    project
                        .as_ref()
                        .map(|project| record.scene.effective_word_count_policy(project))
                })
                .or_else(|| project.map(|project| project.word_count_policy))
                .unwrap_or_default()
        })
        .ok()
        .filter(|notice| notice != "No recoverable challenge drafts")
        .map(|_| {
            "Recoverable isolated challenge draft(s) found; choose Tools → Review Challenge Drafts…"
                .to_owned()
        });
        let (tools, tools_error) = match load_editor_tools(app.project_root()) {
            Ok(tools) => (tools, String::new()),
            Err(error) => (
                EditorToolsFile::default(),
                format!("Editor tools not loaded: {error}"),
            ),
        };
        let user_snippets_path = user_snippets_path();
        let (user_snippets, user_snippets_error) =
            match load_user_snippets_file(&user_snippets_path) {
                Ok(snippets) => (snippets, String::new()),
                Err(error) => (
                    BTreeMap::new(),
                    format!("Personal snippets not loaded: {error}"),
                ),
            };
        let (text_expansion, expansion_error) = match load_text_expansion(app.project_root()) {
            Ok(config) => (config, String::new()),
            Err(error) => (
                TextExpansionConfig::default(),
                format!("Text expansions not loaded: {error}"),
            ),
        };
        let (user_text_expansion, user_expansion_error) =
            match load_text_expansion_file(&user_text_expansion_path()) {
                Ok(config) => (config, String::new()),
                Err(error) => (
                    TextExpansionConfig::default(),
                    format!("Personal text expansions not loaded: {error}"),
                ),
            };
        let (editor_preferences, preferences_error) =
            match load_editor_preferences(app.project_root()) {
                Ok(preferences) => (preferences, String::new()),
                Err(error) => (
                    EditorPreferences::default(),
                    format!("Editor preferences not loaded: {error}"),
                ),
            };
        let writing_session = app
            .list_writing_sessions()
            .ok()
            .and_then(|sessions| {
                sessions
                    .into_iter()
                    .find(|session| session.status == "active")
            })
            .map(|session| ActiveWritingSession {
                id: session.id,
                scene_id: session.scene_id,
            });
        let selected_series_root = story_series::SeriesStore::open_for_book(app.project_root())
            .ok()
            .map(|(series, _)| series.root().to_owned());
        let existing_notice = draft_notice
            .into_iter()
            .chain([
                tools_error,
                expansion_error,
                user_expansion_error,
                user_snippets_error,
                preferences_error,
            ])
            .filter(|notice| !notice.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let compile_recovery_notice = app.compile_recovery_notice().unwrap_or_default();
        let (plugin_roots, plugin_state_path, plugin_data_root) =
            plugin_host_paths(app.project_root());
        let (plugin_host, plugin_host_error) =
            match PluginHost::open(plugin_roots, plugin_state_path, plugin_data_root) {
                Ok(host) => (Some(host), None),
                Err(error) => (None, Some(format!("Plugin host unavailable: {error}"))),
            };
        let message = [
            explicit_save_notice,
            existing_notice,
            replacement_recovery_notice,
            compile_recovery_notice,
            plugin_host_error.clone().unwrap_or_default(),
        ]
        .into_iter()
        .filter(|notice| !notice.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        let mut pane_states = PaneStates::for_workspace(Workspace::Dashboard);
        pane_states.panes[0].display = EditorDisplay::from(&editor_preferences);
        pane_states.panes[0].selected_series_root = selected_series_root;
        Self {
            app,
            temporary_project: false,
            project_persistence_failed: false,
            session_revision: None,
            scratch_guard: None,
            pending_close_start_screen: None,
            pending_project_close_check: None,
            pending_system_print: None,
            scenes: Vec::new(),
            removed_scene_rows: Vec::new(),
            scene_move_target: None,
            structural_move_target: None,
            prose_move_target: None,
            editor: DocumentBuffers::default(),
            mode: None,
            prompt: String::new(),
            prompt_cursor: 0,
            prompt_selection_anchor: None,
            prompt_history: PromptEditHistory::default(),
            hidden_command_prefix_len: None,
            message,
            help_panel: None,
            pending_scene_custom_field: None,
            pending_scene_split: None,
            pending_semantic_index_entry: None,
            pending_publication_replacement: None,
            pending_scene_custom_field_targets: Vec::new(),
            pending_owner_custom_field: None,
            pending_owner_custom_field_management: None,
            pending_book_publication_field: None,
            pending_scene_plotline_edit: None,
            pending_scene_character_edit: None,
            pending_scene_association_creation: None,
            pending_scene_query_name: None,
            pending_scene_query_custom_field: None,
            pending_scene_query_filters: Vec::new(),
            pending_bulk_scene_association: None,
            escape_return_context: None,
            pending_custom_field_definition: None,
            tutorial_preferences_path: user_tutorial_preferences_path(),
            tutorial_progress_label: onboarding::load(&user_tutorial_preferences_path())
                .ok()
                .and_then(|preferences| preferences.active_tutorial)
                .map(|progress| {
                    let total = match progress.track {
                        onboarding::TutorialTrack::QuickStart => 3,
                        onboarding::TutorialTrack::GuidedTour => 6,
                    };
                    format!("Tutorial {}/{}", progress.step + 1, total)
                }),
            command_palette: None,
            width: 80,
            editor_focus_mode: true,
            horizontal_split_ratio: default_split_ratio(),
            vertical_split_ratio: default_split_ratio(),
            writing_stats_enabled: writing_session.is_some(),
            typed_characters: 0,
            pasted_characters: 0,
            successful_saves: 0,
            writing_session,
            pending_reading_removal: None,
            pending_scene_removal: None,
            pending_content_unit_removal: None,
            pending_structural_node_removal: None,
            pending_series_book_removal: None,
            scrivener_import: None,
            series_form: None,
            book_type_dialog: None,
            recent_project_picker: None,
            recent_projects_path: None,
            last_file_browser_directory: None,
            file_browser: None,
            grammar_worker: None,
            plugin_host,
            plugin_host_error,
            plugin_permission_review: None,
            plugin_command_choices: Vec::new(),
            plugin_parameter_dialog: None,
            plugin_shortcut_dialog: None,
            plugin_proposal_preview: None,
            plugin_character_proposal_preview: None,
            plugin_character_update_preview: None,
            plugin_custom_metadata_preview: None,
            plugin_character_association_preview: None,
            plugin_outline_proposal_preview: None,
            plugin_outline_move_preview: None,
            plugin_relationship_proposal_preview: None,
            plugin_ai_request_preview: None,
            pending_plugin_ai_request: None,
            pending_plugin_run: None,
            function_bindings,
            command_bindings: Vec::new(),
            context_command_bindings: Vec::new(),
            quit_requested: false,
            abandon_unsaved_project_changes: false,
            quit_after_project_save: false,
            close_after_project_save: false,
            pending_project_open: None,
            pending_project_browser: None,
            pending_command_sequence: None,
            keybinding_manager: None,
            clipboard: String::new(),
            format_clipboard: None,
            outline_clipboard: None,
            pending_terminal_clipboard: None,
            snippets: tools.snippets,
            user_snippets,
            user_snippets_path,
            registers: tools.registers,
            macros: tools.macros,
            recording_macro: None,
            command_macros: tools.command_macros,
            recording_command_macro: tools.recording_command_macro,
            text_expansion,
            user_text_expansion,
            editor_preferences,
            bookmarks: tools.bookmarks,
            ephemeral_marks: BTreeMap::new(),
            kill_ring: tools.kill_ring,
            kill_ring_index: 0,
            last_yank: None,
            macro_preview: None,
            multi_replace_preview: None,
            snippet_preview: None,
            snippet_chooser: None,
            special_character_picker: None,
            structural_conversion: None,
            bulk_node_insert: None,
            challenge_setup: None,
            challenge_draft_picker: None,
            challenge_draft_save: None,
            scene_open_picker: None,
            character_choice_picker: None,
            scene_status_picker: None,
            analytics_export_picker: None,
            analytics_report_dialog: None,
            unicode_scope_picker: None,
            unicode_policy_dialog: None,
            editor_preferences_dialog: None,
            grammar_provider_dialog: None,
            unicode_paste_review: None,
            manuscript_status_settings: None,
            pending_replace: None,
            replace_preview_target: 0,
            replace_preview_match: 0,
            find_panel: None,
            active_challenge: None,
            menu: None,
            window_prefix_active: false,
            window_layout_picker: None,
            pane_states,
            // A newly opened or created project begins with one ordinary
            // registered pane. Splitting extends this tree; it is not created
            // lazily by an editor/reference compatibility path.
            pane_layout: Some(pane_layout::PaneLayout::default()),
            restore_pane_layout: None,
            pane_bounds: pane_layout::PaneRect {
                x: 0,
                y: 1,
                width: 80,
                height: 18,
            },
        }
    }
    fn persist_editor_tools(&self) -> Result<(), Box<dyn std::error::Error>> {
        let directory = self.app.project_root().join(".writers-ide");
        fs::create_dir_all(&directory)?;
        let path = directory.join("editor-tools.json");
        let bytes = serde_json::to_vec_pretty(&EditorToolsFile {
            version: 1,
            snippets: self.snippets.clone(),
            registers: self.registers.clone(),
            macros: self.macros.clone(),
            command_macros: self.command_macros.clone(),
            recording_command_macro: self.recording_command_macro.clone(),
            bookmarks: self.bookmarks.clone(),
            kill_ring: self.kill_ring.clone(),
        })?;
        let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
        use std::io::Write;
        temporary.write_all(&bytes)?;
        temporary.as_file().sync_all()?;
        temporary.persist(&path)?;
        fs::File::open(directory)?.sync_all()?;
        Ok(())
    }
    fn insert_named_snippet(
        &mut self,
        arguments: &str,
        personal_only: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut parts = arguments.split_whitespace();
        let name = parts
            .next()
            .ok_or("use snippet-insert NAME [key=value ...]")?;
        let values = parts
            .map(|item| {
                let (key, value) = item
                    .split_once('=')
                    .ok_or("snippet values must use key=value")?;
                Ok((key.to_owned(), value.to_owned()))
            })
            .collect::<Result<BTreeMap<_, _>, Box<dyn std::error::Error>>>()?;
        let source = if personal_only {
            self.user_snippets.get(name)
        } else {
            self.snippets
                .get(name)
                .or_else(|| self.user_snippets.get(name))
        }
        .ok_or("unknown snippet in the requested scope")?
        .clone();
        let expansion = story_core::expand_snippet(&source, &values)?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("open a registered manuscript buffer before inserting a snippet")?
            .to_owned();
        self.insert_text_at_cursor(&expansion.text)?;
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        let text = buffer.lines().join("\n");
        if let Some((row, column)) = editor_position_from_byte(
            &text,
            editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1)
                .saturating_sub(expansion.text.len())
                .saturating_add(expansion.cursor_byte),
        ) {
            self.cursor = (row, column);
        }
        self.message = format!(
            "Inserted {} snippet {name}",
            if personal_only {
                "personal"
            } else {
                "effective"
            }
        );
        Ok(())
    }
    fn preview_named_snippet(
        &mut self,
        arguments: &str,
        personal_only: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut parts = arguments.split_whitespace();
        let name = parts
            .next()
            .ok_or("use snippet-preview NAME [key=value ...]")?;
        let values = parts
            .map(|item| {
                let (key, value) = item
                    .split_once('=')
                    .ok_or("snippet values must use key=value")?;
                Ok((key.to_owned(), value.to_owned()))
            })
            .collect::<Result<BTreeMap<_, _>, Box<dyn std::error::Error>>>()?;
        let (template, scope) = if personal_only {
            (self.user_snippets.get(name), "personal")
        } else if let Some(template) = self.snippets.get(name) {
            (Some(template), "project")
        } else {
            (self.user_snippets.get(name), "personal")
        };
        let expansion = story_core::expand_snippet(
            template.ok_or("unknown snippet in the requested scope")?,
            &values,
        )?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("open a registered manuscript buffer before previewing a snippet")?
            .to_owned();
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("focused manuscript buffer is unavailable")?;
        let source = buffer.lines().join("\n");
        self.snippet_preview = Some(SnippetPreview {
            buffer_id,
            name: name.to_owned(),
            scope: scope.to_owned(),
            source,
            proposed: expansion.text,
            cursor_byte: editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1),
            expansion_cursor_byte: expansion.cursor_byte,
        });
        self.message = format!("Previewing {scope} snippet {name} · Enter inserts, Esc cancels");
        Ok(())
    }
    fn persist_find_panel_session(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(panel) = self.find_panel.as_ref() else {
            return Ok(());
        };
        let mut session = load_find_panel_session(self.app.project_root());
        session.pattern = panel.pattern.clone();
        session.replacement = panel.replacement.clone();
        session.case_sensitive = panel.case_sensitive;
        session.whole_word = panel.whole_word;
        session.accent_sensitive = panel.accent_sensitive;
        save_find_panel_session(self.app.project_root(), &session)
    }
    fn remember_find_panel_query(&self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(panel) = self
            .find_panel
            .as_ref()
            .filter(|panel| !panel.pattern.is_empty())
        else {
            return Ok(());
        };
        let mut session = load_find_panel_session(self.app.project_root());
        session.history.retain(|query| query != &panel.pattern);
        session.history.insert(0, panel.pattern.clone());
        session.history.truncate(50);
        session.pattern = panel.pattern.clone();
        session.replacement = panel.replacement.clone();
        session.case_sensitive = panel.case_sensitive;
        session.whole_word = panel.whole_word;
        session.accent_sensitive = panel.accent_sensitive;
        save_find_panel_session(self.app.project_root(), &session)
    }
    fn remember_kill(&mut self, text: String) -> Result<(), Box<dyn std::error::Error>> {
        self.last_yank = None;
        if text.is_empty() {
            return Ok(());
        }
        if self.kill_ring.first() != Some(&text) {
            self.kill_ring.insert(0, text);
            self.kill_ring.truncate(32);
        }
        self.kill_ring_index = 0;
        self.persist_editor_tools()
    }
    fn insert_kill_ring_entry(&mut self, index: usize) -> Result<(), Box<dyn std::error::Error>> {
        let text = self
            .kill_ring
            .get(index)
            .ok_or("kill-ring index is out of range")?
            .clone();
        self.kill_ring_index = index;
        self.clipboard = text.clone();
        self.push_undo();
        self.paste_text(&text);
        Ok(())
    }
    fn yank_pop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let last = self
            .last_yank
            .clone()
            .ok_or("yank-pop requires a recent manuscript paste")?;
        let buffer_id = self
            .focused_registered_buffer_identity()
            .ok_or("yank-pop requires an open document buffer")?
            .to_owned();
        if last.buffer_id != buffer_id {
            return Err("yank-pop cannot cross a document-buffer change".into());
        }
        if self.kill_ring.len() < 2 {
            return Err("yank-pop needs at least two retained entries".into());
        }
        let next_index = (self.kill_ring_index + 1) % self.kill_ring.len();
        let replacement = self.kill_ring[next_index].clone();
        let mut text = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("yank-pop requires a loaded document buffer")?
            .lines()
            .join("\n");
        if text.get(last.range.clone()) != Some(last.text.as_str()) {
            return Err("the last yanked passage changed; yank-pop was cancelled".into());
        }
        let before = text.clone();
        self.push_undo();
        text.replace_range(last.range.clone(), &replacement);
        let mut lines = text.split('\n').map(str::to_owned).collect::<Vec<_>>();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let buffer = self
            .editor
            .get_buffer_mut(&buffer_id)
            .expect("yank-pop document buffer must remain loaded");
        buffer.replace_lines(lines);
        buffer.dirty = true;
        self.cursor = editor_position_from_byte(&text, last.range.start + replacement.len())
            .ok_or("replacement cursor is not a valid UTF-8 position")?;
        self.update_narrowed_passage_with_text(&before, &text);
        self.kill_ring_index = next_index;
        self.last_yank = Some(LastYank {
            buffer_id,
            range: last.range.start..last.range.start + replacement.len(),
            text: replacement,
        });
        Ok(())
    }
    fn refresh(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let character_anchors = self
            .pane_states
            .panes
            .iter()
            .filter(|pane| {
                pane.workspace == Workspace::Characters
                    && pane.source_key != "workspace:character-matrix"
                    && !pane.source_key.starts_with("workspace:character-scenes:")
            })
            .filter_map(|pane| {
                character_workspace_selected_id(self, pane, pane.selected)
                    .map(|character| (pane.pane_id, character))
            })
            .collect::<Vec<_>>();
        let unfocused_outline_anchors = self
            .pane_states
            .panes
            .iter()
            .filter(|pane| {
                pane.workspace == Workspace::Outline
                    && pane.pane_id != self.pane_states.focused_id()
            })
            .map(|pane| {
                let rows = outline_rows_for_pane(self, pane);
                let selected_key = pane
                    .selection_key
                    .clone()
                    .or_else(|| rows.get(pane.selected).map(outline_row_selection_key));
                (
                    pane.pane_id,
                    selected_key.clone(),
                    if pane.scroll == pane.selected {
                        selected_key
                    } else {
                        rows.get(pane.scroll).map(outline_row_selection_key)
                    },
                    pane.selected,
                    pane.scroll,
                )
            })
            .collect::<Vec<_>>();
        let selected_outline_row = (self.workspace == Workspace::Outline)
            .then(|| outline_rows(self).get(self.selected).cloned())
            .flatten();
        let selected_card = (self.workspace == Workspace::Cards)
            .then(|| selected_scene_for_workspace(self))
            .flatten();
        let selected_search_scene = (self.workspace == Workspace::Search)
            .then(|| selected_scene_for_workspace(self))
            .flatten();
        let timeline_anchors = self
            .pane_states
            .panes
            .iter()
            .filter(|pane| pane.workspace == Workspace::Timeline)
            .map(|pane| {
                let items = timeline_items(&self.app);
                (
                    pane.pane_id,
                    pane.selection_key
                        .clone()
                        .or_else(|| items.get(pane.selected).map(timeline_item_selection_key)),
                    if pane.scroll == pane.selected {
                        items.get(pane.selected).map(timeline_item_selection_key)
                    } else {
                        items.get(pane.scroll).map(timeline_item_selection_key)
                    },
                    pane.selected,
                    pane.scroll,
                )
            })
            .collect::<Vec<_>>();
        self.refresh_scene_catalog()?;
        if self.workspace == Workspace::Outline {
            let rows = outline_rows(self);
            self.selected = selected_outline_row
                .and_then(|selected| rows.iter().position(|row| *row == selected))
                .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
        } else if self.workspace == Workspace::Cards {
            let cards = scene_card_ids(self);
            self.selected = selected_card
                .and_then(|scene| cards.iter().position(|id| *id == scene))
                .unwrap_or_else(|| self.selected.min(cards.len().saturating_sub(1)));
        } else if self.workspace == Workspace::Search {
            if self.search_hits.is_empty() {
                let rows = search_scene_rows_for_pane(self, self)?;
                self.selected = selected_search_scene
                    .and_then(|scene| rows.iter().position(|row| row.0 == scene))
                    .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
            } else {
                self.selected = self.selected.min(self.search_hits.len().saturating_sub(1));
            }
        } else if self.workspace == Workspace::Characters {
            // Character selection belongs to the cast/matrix view, not to the
            // manuscript scene catalogue. Clamping against `self.scenes` here
            // silently redirected a selected character after a dossier save,
            // especially in empty or small manuscripts, so a second edit
            // could target a different character.
            let row_count = workspace_items(self).len();
            self.selected = self.selected.min(row_count.saturating_sub(1));
        } else if self.workspace == Workspace::Timeline {
            let items = timeline_items(&self.app);
            self.selected = self.selected.min(items.len().saturating_sub(1));
        } else if !self.scenes.is_empty() {
            self.selected = self.selected.min(self.scenes.len() - 1);
        }
        for (pane_id, character) in character_anchors {
            let Some(index) = self
                .pane_states
                .get(pane_id)
                .and_then(|pane| character_workspace_row_for_id(self, pane, character))
            else {
                continue;
            };
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.selected = index;
            }
            if pane_id == self.pane_states.focused_id() {
                self.selected = index;
            }
        }
        // Structural changes can shift rows while another pane owns focus.
        // Preserve every unfocused Outline pane's selected identity and
        // viewport anchor instead of leaving stale numeric row offsets that
        // silently select a different manuscript item.
        let outline_view_updates = unfocused_outline_anchors
            .into_iter()
            .filter_map(|(pane_id, selected_key, scroll_key, selected, scroll)| {
                let pane = self.pane_states.get(pane_id)?;
                let rows = outline_rows_for_pane(self, pane);
                let selected = selected_key
                    .and_then(|key| {
                        rows.iter()
                            .position(|row| outline_row_selection_key(row) == key)
                    })
                    .unwrap_or_else(|| selected.min(rows.len().saturating_sub(1)));
                let scroll = scroll_key
                    .and_then(|key| {
                        rows.iter()
                            .position(|row| outline_row_selection_key(row) == key)
                    })
                    .unwrap_or_else(|| scroll.min(rows.len().saturating_sub(1)));
                Some((pane_id, selected, scroll))
            })
            .collect::<Vec<_>>();
        for (pane_id, selected, scroll) in outline_view_updates {
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.selected = selected;
                pane.scroll = scroll;
            }
        }
        // Chronology edits reorder the Timeline independently of manuscript
        // order. Preserve the selected event/scene identity across refresh so
        // a changed date cannot silently redirect subsequent author input.
        let timeline_view_updates = timeline_anchors
            .into_iter()
            .filter_map(|(pane_id, selected_key, scroll_key, selected, scroll)| {
                let items = timeline_items(&self.app);
                let selected = selected_key
                    .as_deref()
                    .and_then(|key| timeline_item_index_for_key(&items, key))
                    .unwrap_or_else(|| selected.min(items.len().saturating_sub(1)));
                let scroll = scroll_key
                    .as_deref()
                    .and_then(|key| timeline_item_index_for_key(&items, key))
                    .unwrap_or_else(|| scroll.min(items.len().saturating_sub(1)));
                Some((pane_id, selected, scroll))
            })
            .collect::<Vec<_>>();
        for (pane_id, selected, scroll) in timeline_view_updates {
            if let Some(pane) = self.pane_states.get_mut(pane_id) {
                pane.selected = selected;
                pane.scroll = scroll;
            }
            if pane_id == self.pane_states.focused_id() || self.workspace == Workspace::Timeline {
                self.selected = selected;
            }
        }
        if self
            .pane_states
            .panes
            .iter()
            .any(|pane| pane.selected_card_chapter.is_some())
        {
            let chapters = self
                .app
                .list_structural_nodes()?
                .into_iter()
                .filter(|node| node.kind == "chapter")
                .map(|node| node.id)
                .collect::<BTreeSet<_>>();
            for pane in &mut self.pane_states.panes {
                if pane
                    .selected_card_chapter
                    .is_some_and(|(chapter, _)| !chapters.contains(&chapter))
                {
                    pane.selected_card_chapter = None;
                    if pane
                        .selection_key
                        .as_deref()
                        .and_then(parse_card_chapter_selection_key)
                        .is_some()
                    {
                        pane.selection_key = None;
                    }
                }
            }
        }
        Ok(())
    }

    fn refresh_scene_catalog(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let include_removed = self
            .pane_states
            .panes
            .iter()
            .any(|pane| pane.removed_scenes_list);
        let mut active = Vec::new();
        let mut removed = Vec::new();
        for record in self.app.list_scenes(include_removed)? {
            let archived = record.scene.archived;
            let row = (
                record.scene.id,
                record.scene.title,
                record.scene.status,
                record.actual_words,
            );
            if archived {
                removed.push(row);
            } else {
                active.push(row);
            }
        }
        self.scenes = active;
        self.removed_scene_rows = removed;
        Ok(())
    }

    fn active_scene(&self) -> Option<SceneId> {
        let pane = self.focused_registered_pane()?;
        if pane.workspace == Workspace::Outline {
            return match outline_rows(self).get(pane.selected) {
                Some(OutlineRow::Scene(id)) => Some(*id),
                _ => None,
            };
        }
        if pane.workspace == Workspace::Cards {
            return scene_card_ids(self).get(pane.selected).copied();
        }
        if pane.workspace == Workspace::Search {
            return selected_scene_for_workspace(self);
        }
        if pane.workspace == Workspace::Timeline {
            return timeline_items(&self.app)
                .get(pane.selected)
                .and_then(|item| match item {
                    TimelineItem::Scene(scene) => Some(scene.scene.id),
                    TimelineItem::Event(_) => None,
                });
        }
        if pane.workspace == Workspace::Editor
            && let Some(id) = pane
                .source_key
                .strip_prefix("scene:")
                .and_then(|id| uuid::Uuid::parse_str(id).ok())
        {
            return Some(SceneId(id));
        }
        if pane.workspace == Workspace::Editor && pane.source_key != "manuscript-editor" {
            return None;
        }
        if pane.workspace == Workspace::Editor {
            return self.scenes.get(pane.selected).map(|x| x.0);
        }
        // Non-manuscript panes have their own row models and selection
        // indices. They must not interpret that index against the global
        // scene list. A scene is in scope only when the pane carries an
        // explicit manuscript context.
        pane.scene_id
    }
    fn current_writing_words(
        &self,
        scene_id: Option<SceneId>,
    ) -> Result<u32, Box<dyn std::error::Error>> {
        if let Some(scene_id) = scene_id {
            if let Some(buffer) = self.editor.get_buffer(&format!("scene:{scene_id}")) {
                return Ok(buffer.word_count(self.word_count_policy_for_scene(Some(scene_id))));
            }
            let text = self.app.load_scene_text(scene_id)?.0;
            return Ok(self.count_words_for_scene(&text, Some(scene_id)));
        }
        let scenes = self.app.list_scenes(false)?;
        let units = self.app.list_content_units(false)?;
        let total = scenes
            .iter()
            .map(|row| u64::from(self.displayed_scene_words(row.scene.id, row.actual_words)))
            .chain(
                units
                    .iter()
                    .map(|unit| u64::from(self.displayed_content_unit_words(unit))),
            )
            .sum::<u64>();
        Ok(total.min(u64::from(u32::MAX)) as u32)
    }
    fn count_words_for_project(&mut self, text: &str) -> u32 {
        let challenge_buffer_id = self
            .active_challenge
            .as_ref()
            .map(|challenge| challenge.buffer_id.clone());
        let challenge_text = challenge_buffer_id
            .and_then(|buffer_id| self.editor.render_data(&buffer_id, true))
            .and_then(|(source, projection)| {
                (source.as_ref() == text)
                    .then(|| projection.map(|projection| projection.text.clone()))
                    .flatten()
            })
            .unwrap_or_else(|| {
                if self.active_challenge.is_some() {
                    story_document::SemanticDocument::parse(text)
                        .editable_projection()
                        .text
                } else {
                    text.to_owned()
                }
            });
        self.count_words_for_scene(
            &challenge_text,
            self.active_challenge
                .as_ref()
                .and_then(|challenge| challenge.previous_scene)
                .or_else(|| self.focused_scene_id()),
        )
    }
    fn count_words_for_scene(&self, text: &str, scene_id: Option<SceneId>) -> u32 {
        story_core::count_words_with_policy(text, self.word_count_policy_for_scene(scene_id))
    }
    fn displayed_scene_words(&self, scene: SceneId, saved_words: u32) -> u32 {
        self.editor
            .get_buffer(&format!("scene:{scene}"))
            .map(|buffer| buffer.word_count(self.word_count_policy_for_scene(Some(scene))))
            .unwrap_or(saved_words)
    }
    fn displayed_content_unit_words(&self, unit: &story_storage::ContentUnitRecord) -> u32 {
        self.editor
            .get_buffer(&format!("content-unit:{}", unit.id))
            .map(|buffer| buffer.word_count(self.word_count_policy_for_scene(None)))
            .unwrap_or(unit.actual_words)
    }
    fn word_count_policy_for_scene(
        &self,
        scene_id: Option<SceneId>,
    ) -> story_core::WordCountPolicy {
        let project = self.app.get_project().ok();
        self.focused_scene_id()
            .filter(|editing| Some(*editing) == scene_id)
            .or(scene_id)
            .and_then(|scene| self.app.effective_scene_word_count_policy(scene).ok())
            .or_else(|| project.map(|project| project.word_count_policy))
            .unwrap_or_default()
    }
    fn scenes_for_scope(
        &self,
        scope: &str,
    ) -> Result<Vec<story_storage::SceneRecord>, Box<dyn std::error::Error>> {
        let scenes = self.app.list_scenes(false)?;
        if scope == "all" {
            return Ok(scenes);
        }
        if scope == "selected" {
            if self.selected_scenes.is_empty() {
                return Err("select one or more scenes first".into());
            }
            return Ok(scenes
                .into_iter()
                .filter(|record| self.selected_scenes.contains(&record.scene.id))
                .collect());
        }
        if scope == "open" {
            let mut open_ids = BTreeSet::new();
            if let Some(scene) = self.focused_scene_id() {
                open_ids.insert(scene);
            }
            open_ids.extend(
                self.pane_states
                    .panes
                    .iter()
                    .filter_map(|pane| pane.scene_id),
            );
            if let Some(draft_id) = self.focused_assembly_draft_id() {
                open_ids.extend(
                    self.app
                        .load_assembly_draft(draft_id)?
                        .items
                        .into_iter()
                        .map(|item| item.scene_id),
                );
            }
            return Ok(scenes
                .into_iter()
                .filter(|record| open_ids.contains(&record.scene.id))
                .collect());
        }
        if let Some(id) = scope.strip_prefix("chapter:") {
            let chapter = story_core::NodeId(id.parse()?);
            return Ok(scenes
                .into_iter()
                .filter(|record| record.chapter_id == Some(chapter))
                .collect());
        }
        if let Some(id) = scope.strip_prefix("assembly:") {
            let assembly = story_core::AssemblyId(id.parse()?);
            if !self
                .app
                .list_assemblies()?
                .iter()
                .any(|candidate| candidate.id == assembly)
            {
                return Err("manuscript assembly does not exist".into());
            }
            let mut by_id = scenes
                .into_iter()
                .map(|record| (record.scene.id, record))
                .collect::<std::collections::HashMap<_, _>>();
            let mut ordered = Vec::new();
            for item in self.app.list_assembly_items(assembly)? {
                if item.included
                    && let Some(scene) = item.scene_id
                    && let Some(record) = by_id.remove(&scene)
                {
                    ordered.push(record);
                }
            }
            return Ok(ordered);
        }
        let id = if scope == "current" {
            self.focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?
        } else {
            SceneId(scope.parse()?)
        };
        Ok(scenes
            .into_iter()
            .filter(|record| record.scene.id == id)
            .collect())
    }
    fn open_external_text_file(
        &mut self,
        path: &Path,
        target_pane_id: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let canonical_path = path.canonicalize()?;
        let text = fs::read_to_string(&canonical_path)
            .map_err(|error| format!("{} is not readable UTF-8 text: {error}", path.display()))?;
        if self.pane_states.get(target_pane_id).is_none()
            || !self
                .pane_layout
                .as_ref()
                .is_some_and(|layout| layout.contains(target_pane_id))
            || !self
                .pane_states
                .layouts_reference_registered_panes(&self.pane_layout, &self.restore_pane_layout)
        {
            return Err("the pane that opened the file browser is no longer available".into());
        }
        if self.focused_pane_id() != target_pane_id && !self.focus_manual_pane(target_pane_id) {
            return Err("the pane that opened the file browser could not be restored".into());
        }
        let title = canonical_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("External text")
            .to_owned();
        self.workspace = Workspace::Editor;
        self.open_pane_buffer(
            format!("external-text:{}", canonical_path.display()),
            None,
            format!("External · {title} · read-only"),
            text,
            PaneOwnership::Author,
            true,
        );
        self.last_file_browser_directory = canonical_path
            .parent()
            .filter(|directory| directory.is_dir())
            .map(Path::to_path_buf);
        self.message = r"Read-only reference · arrows move · Shift+arrows select · Ctrl+A selects all · Ctrl+C copies · Ctrl+\ then Tab changes pane".into();
        Ok(())
    }
    fn toggle_removed_scenes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let entering_removed = !self.removed_scenes_list;
        if entering_removed {
            let selected_outline_chapter = if self.workspace == Workspace::Outline {
                match outline_rows(self).get(self.selected) {
                    Some(OutlineRow::Chapter { id, .. }) => Some((*id, true)),
                    _ => None,
                }
            } else {
                None
            };
            self.removed_scenes_return = Some(RemovedScenesReturn {
                workspace: self.workspace,
                scene: selected_scene_for_workspace(self),
                chapter: self.selected_card_chapter.or(selected_outline_chapter),
            });
        }
        if self.workspace != Workspace::Cards {
            self.switch(Workspace::Cards);
        }
        self.removed_scenes_list = entering_removed;
        self.selected_card_chapter = None;
        self.selected = 0;
        self.refresh()?;
        if !entering_removed && let Some(previous) = self.removed_scenes_return.take() {
            self.workspace = previous.workspace;
            let previous_chapter = previous.chapter.filter(|(id, _)| {
                self.app
                    .list_structural_nodes()
                    .is_ok_and(|nodes| nodes.iter().any(|node| node.id == *id))
            });
            if self.workspace == Workspace::Cards {
                self.selected_card_chapter = previous_chapter;
            } else if let Some((chapter, _)) = previous_chapter {
                self.selected = outline_rows(self)
                    .iter()
                    .position(|row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter))
                    .unwrap_or(self.selected);
            }
            if let Some(scene) = previous.scene {
                self.selected_card_chapter = None;
                if self.workspace == Workspace::Outline {
                    self.select_scene_in_current_outliner(scene);
                } else {
                    self.selected = scene_card_ids(self)
                        .iter()
                        .position(|candidate| *candidate == scene)
                        .unwrap_or(0);
                }
            }
        }
        self.message = if entering_removed {
            "Removed Scenes · select a scene and choose Restore Selected Scene".into()
        } else {
            "Returned to Outline · previous selection restored where available".into()
        };
        Ok(())
    }
    fn begin_scene_removal(&mut self, restoring: bool) -> Result<(), Box<dyn std::error::Error>> {
        if !matches!(self.workspace, Workspace::Cards | Workspace::Outline) {
            self.message = "Open the manuscript Outline and select a scene first".into();
            return Ok(());
        }
        if restoring != self.removed_scenes_list {
            self.message = if restoring {
                "Show Removed Scenes and select a scene to restore".into()
            } else {
                "Select an active scene to move to Removed Scenes".into()
            };
            return Ok(());
        }
        let Some(id) = selected_scene_for_workspace(self) else {
            self.message = if restoring {
                "There are no removed scenes to restore".into()
            } else {
                "Select a scene to remove".into()
            };
            return Ok(());
        };
        if self.focused_pane_buffer_is_dirty() && self.focused_scene_id() == Some(id) {
            self.message =
                "Save or cancel this scene's unsaved edits before moving it to Removed Scenes"
                    .into();
            return Ok(());
        }
        let scene = self.app.get_scene(id)?;
        self.pending_scene_removal = Some(SceneRemovalDialog {
            id,
            title: scene.scene.title,
            restoring,
        });
        Ok(())
    }
    fn finish_scene_removal(
        &mut self,
        dialog: SceneRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if dialog.restoring {
            self.app.restore_archived_scene(dialog.id)?;
            self.removed_scenes_list = false;
            self.removed_scenes_return = None;
        } else {
            self.app.archive_scene(dialog.id)?;
            if self.focused_scene_id() == Some(dialog.id) {
                let return_workspace = self
                    .focused_registered_pane()
                    .map(|pane| pane.workspace)
                    .unwrap_or(self.workspace);
                self.cursor = (0, 0);
                self.clear_focused_manuscript_identity();
                // Clearing the active document normally returns an Editor
                // pane to an empty scratch buffer. When removal was initiated
                // from an authoring browser, keep that browser as the active
                // workspace so its restore and structural commands remain
                // available without a detour through View.
                if matches!(return_workspace, Workspace::Outline | Workspace::Cards) {
                    self.workspace = return_workspace;
                    if let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id()) {
                        pane.workspace = return_workspace;
                    }
                }
            }
        }
        self.pending_scene_removal = None;
        self.selected = self.selected.saturating_sub(usize::from(!dialog.restoring));
        self.refresh()?;
        if dialog.restoring {
            self.selected = scene_card_ids(self)
                .iter()
                .position(|scene| *scene == dialog.id)
                .unwrap_or(self.selected);
        }
        self.message = if dialog.restoring {
            format!(
                "Restored scene ‘{}’ to its original manuscript position",
                dialog.title
            )
        } else {
            format!(
                "Moved scene ‘{}’ to Removed Scenes · prose, identity and links preserved",
                dialog.title
            )
        };
        Ok(())
    }
    fn toggle_removed_content_units(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            self.switch(Workspace::Outline);
        }
        self.removed_content_units_list = !self.removed_content_units_list;
        self.removed_structural_nodes_list = false;
        self.selected = 0;
        self.message = if self.removed_content_units_list {
            "Removed Prose Documents · select a document and choose Restore Selected Prose Document"
                .into()
        } else {
            "Outline · chapters and sections · chapter prose remains independent of scenes".into()
        };
        Ok(())
    }
    fn toggle_removed_structural_nodes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            self.switch(Workspace::Outline);
        }
        self.removed_structural_nodes_list = !self.removed_structural_nodes_list;
        self.removed_content_units_list = false;
        self.selected = 0;
        self.message = if self.removed_structural_nodes_list {
            "Removed Sections and Chapters · select one and choose Restore Selected Section or Chapter".into()
        } else {
            "Outline · select a section or chapter to remove, move or restore".into()
        };
        Ok(())
    }
    fn begin_structural_node_removal(
        &mut self,
        restoring: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if focused_workspace(self) != Workspace::Outline {
            self.message = "Open Outline and select a section or chapter first".into();
            return Ok(());
        }
        if restoring != self.removed_structural_nodes_list {
            self.message = if restoring {
                "Show Removed Sections and Chapters and select one to restore"
            } else {
                "Return to the active Outline first"
            }
            .into();
            return Ok(());
        }
        let Some(row @ (OutlineRow::Section { .. } | OutlineRow::Chapter { .. })) =
            focused_outline_row(self)
        else {
            self.message = "Select a section or chapter first".into();
            return Ok(());
        };
        let id = match row {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => id,
            _ => unreachable!(),
        };
        let node = if restoring {
            self.app.list_archived_structural_nodes()?
        } else {
            self.app.list_structural_nodes()?
        }
        .into_iter()
        .find(|node| node.id == id)
        .ok_or("selected section or chapter no longer exists")?;
        let active_nodes = self.app.list_structural_nodes()?;
        let mut subtree_ids = vec![id];
        let mut changed = true;
        while changed {
            changed = false;
            for candidate in &active_nodes {
                if candidate
                    .parent_id
                    .is_some_and(|parent| subtree_ids.contains(&parent))
                    && !subtree_ids.contains(&candidate.id)
                {
                    subtree_ids.push(candidate.id);
                    changed = true;
                }
            }
        }
        let subtree_chapters: Vec<_> = active_nodes
            .iter()
            .filter(|candidate| subtree_ids.contains(&candidate.id) && candidate.kind == "chapter")
            .map(|candidate| candidate.id)
            .collect();
        let scenes: Vec<_> = self
            .app
            .list_scenes(true)?
            .into_iter()
            .filter(|scene| {
                scene
                    .chapter_id
                    .is_some_and(|chapter| subtree_chapters.contains(&chapter))
            })
            .collect();
        let mut included_scene_count = 0;
        let mut excluded_scene_count = 0;
        for scene in &scenes {
            // Archived scenes are already outside the active manuscript and
            // should not be presented as a change to current Compile output.
            if scene.scene.archived {
                continue;
            }
            if self.app.scene_is_included(scene.scene.id)? {
                included_scene_count += 1;
            } else {
                excluded_scene_count += 1;
            }
        }
        let units: Vec<_> = self
            .app
            .list_content_units(true)?
            .into_iter()
            .filter(|unit| {
                unit.parent_id
                    .is_some_and(|parent| subtree_ids.contains(&parent))
            })
            .collect();
        let owned_units: Vec<_> = units
            .iter()
            .filter(|unit| unit.parent_id == Some(id))
            .collect();
        let descendant_nodes = subtree_ids.len().saturating_sub(1) as u32;
        let can_rehome_scenes = !restoring
            && node.kind == "chapter"
            && descendant_nodes == 0
            && (!scenes.is_empty() || !units.is_empty());
        let direct_children = active_nodes
            .iter()
            .filter(|candidate| candidate.parent_id == Some(id))
            .count();
        let can_promote_children = !restoring
            && self.app.get_project()?.book_type == story_core::BookType::Nonfiction
            && node.kind == "section"
            && direct_children > 0;
        let target_sections = active_nodes
            .iter()
            .filter(|candidate| {
                candidate.kind == "section"
                    && candidate.id != id
                    && Some(candidate.id) != node.parent_id
                    && !subtree_ids.contains(&candidate.id)
            })
            .map(|candidate| candidate.id)
            .collect();
        let target_prose_sections: Vec<story_core::NodeId> = active_nodes
            .iter()
            .filter(|candidate| {
                candidate.kind == "section"
                    && candidate.id != id
                    && !subtree_ids.contains(&candidate.id)
            })
            .map(|candidate| candidate.id)
            .collect();
        let target_chapters: Vec<story_core::NodeId> = active_nodes
            .iter()
            .filter(|candidate| {
                candidate.kind == "chapter"
                    && candidate.id != id
                    && !subtree_ids.contains(&candidate.id)
            })
            .map(|candidate| candidate.id)
            .collect();
        let keep_chapter_prose = !units.is_empty() && !target_chapters.is_empty();
        let can_rehome_section_prose = !restoring
            && node.kind == "section"
            && owned_units.iter().any(|unit| !unit.archived)
            && !target_prose_sections.is_empty();
        let keep_section_prose = can_rehome_section_prose;
        let target_prose_section_index = node
            .parent_id
            .and_then(|parent| target_prose_sections.iter().position(|id| *id == parent))
            .unwrap_or(0);
        self.pending_structural_node_removal = Some(StructuralNodeRemovalDialog {
            id,
            title: node.title,
            kind: node.kind,
            restoring,
            descendant_nodes,
            scene_count: scenes.len() as u32,
            scene_words: scenes
                .iter()
                .map(|scene| u64::from(scene.actual_words))
                .sum(),
            included_scene_count,
            excluded_scene_count,
            content_unit_count: units.len() as u32,
            content_unit_words: units.iter().map(|unit| u64::from(unit.actual_words)).sum(),
            can_rehome_scenes,
            can_promote_children,
            can_rehome_section_prose,
            target_sections,
            target_section_index: 0,
            target_prose_sections,
            target_prose_section_index,
            target_chapters,
            target_index: 0,
            keep_chapter_prose,
            keep_section_prose,
            owned_content_unit_count: owned_units.iter().filter(|unit| !unit.archived).count()
                as u32,
            owned_content_unit_words: owned_units
                .iter()
                .filter(|unit| !unit.archived)
                .map(|unit| u64::from(unit.actual_words))
                .sum(),
            choice: if can_rehome_scenes || can_promote_children || can_rehome_section_prose {
                0
            } else {
                2
            },
        });
        Ok(())
    }
    fn finish_structural_node_removal(
        &mut self,
        dialog: StructuralNodeRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if dialog.restoring {
            self.app.restore_latest_structural_removal(dialog.id)?;
            self.removed_structural_nodes_list = false;
        } else if dialog.can_rehome_scenes && dialog.choice < 2 {
            let scene_destination = if dialog.scene_count > 0 && dialog.choice == 1 {
                let Some(target) = dialog.target_chapters.get(dialog.target_index).copied() else {
                    self.message = "Create another chapter before moving these scenes".into();
                    return Ok(());
                };
                Some(target)
            } else {
                None
            };
            let retain_prose_in_active_chapter = dialog.content_unit_count > 0
                && dialog.keep_chapter_prose
                && !(dialog.scene_count == 0 && dialog.choice == 1);
            let prose_destination = if retain_prose_in_active_chapter {
                let Some(target) = dialog.target_chapters.get(dialog.target_index).copied() else {
                    self.message = "Choose a destination chapter for the prose or move it to Removed Documents".into();
                    return Ok(());
                };
                Some(target)
            } else {
                None
            };
            self.app.remove_chapter_rehome_scenes_and_prose(
                dialog.id,
                scene_destination,
                prose_destination,
            )?;
        } else if dialog.can_promote_children && dialog.choice < 2 {
            let child_destination = if dialog.choice == 0 {
                self.app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == dialog.id)
                    .and_then(|node| node.parent_id)
            } else {
                let Some(target) = dialog
                    .target_sections
                    .get(dialog.target_section_index)
                    .copied()
                else {
                    self.message = "Create another section before moving these subsections".into();
                    return Ok(());
                };
                Some(target)
            };
            let prose_destination = if dialog.keep_section_prose {
                dialog
                    .target_prose_sections
                    .get(dialog.target_prose_section_index)
                    .copied()
            } else {
                None
            };
            self.app.promote_section_children_and_rehome_prose(
                dialog.id,
                child_destination,
                prose_destination,
            )?;
        } else if dialog.can_rehome_section_prose
            && !dialog.can_promote_children
            && dialog.choice == 0
        {
            let Some(destination) = dialog
                .target_prose_sections
                .get(dialog.target_prose_section_index)
                .copied()
            else {
                self.message = "Create another section before moving this prose".into();
                return Ok(());
            };
            self.app.promote_section_children_and_rehome_prose(
                dialog.id,
                None,
                Some(destination),
            )?;
        } else {
            self.app.archive_structural_subtree(dialog.id)?;
        }
        self.pending_structural_node_removal = None;
        self.selected = if dialog.restoring {
            outline_rows(self).iter().position(|row| matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == dialog.id)).unwrap_or(0)
        } else {
            self.selected.saturating_sub(1)
        };
        let chapter_prose_summary = if dialog.content_unit_count == 0 {
            String::new()
        } else if dialog.keep_chapter_prose {
            let destination = dialog
                .target_chapters
                .get(dialog.target_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected chapter".into());
            format!(
                " · {} prose document(s) kept in ‘{}’",
                dialog.content_unit_count, destination
            )
        } else {
            format!(
                " · {} prose document(s) retained in Removed Documents",
                dialog.content_unit_count
            )
        };
        let section_prose_summary = if dialog.owned_content_unit_count == 0 {
            String::new()
        } else if dialog.keep_section_prose && dialog.choice < 2 {
            let destination = dialog
                .target_prose_sections
                .get(dialog.target_prose_section_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected section".into());
            format!(
                " · {} heading prose document(s) kept in ‘{}’",
                dialog.owned_content_unit_count, destination
            )
        } else {
            format!(
                " · {} heading prose document(s) retained in Removed Documents",
                dialog.owned_content_unit_count
            )
        };
        self.message = if dialog.restoring {
            format!(
                "Restored {} ‘{}’ to its original place",
                dialog.kind, dialog.title
            )
        } else if dialog.can_rehome_scenes && dialog.scene_count == 0 && dialog.choice == 0 {
            let destination = dialog
                .target_chapters
                .get(dialog.target_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected chapter".into());
            format!(
                "Removed chapter ‘{}’ · {} prose document(s) kept in ‘{}’ · recoverable",
                dialog.title, dialog.content_unit_count, destination
            )
        } else if dialog.can_rehome_scenes && dialog.scene_count == 0 && dialog.choice == 1 {
            format!(
                "Removed chapter ‘{}’ · {} prose document(s) retained in Removed Documents · recoverable",
                dialog.title, dialog.content_unit_count
            )
        } else if dialog.can_rehome_scenes && dialog.choice == 0 {
            format!(
                "Removed chapter ‘{}’ · {} scene(s) moved to Unplaced{} · recoverable",
                dialog.title, dialog.scene_count, chapter_prose_summary
            )
        } else if dialog.can_rehome_scenes && dialog.choice == 1 {
            let destination = dialog
                .target_chapters
                .get(dialog.target_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected chapter".into());
            format!(
                "Removed chapter ‘{}’ · {} scene(s) moved to ‘{}’{} · recoverable",
                dialog.title, dialog.scene_count, destination, chapter_prose_summary
            )
        } else if dialog.can_promote_children && dialog.choice == 0 {
            format!(
                "Removed section ‘{}’ · child sections promoted to parent{} · recoverable",
                dialog.title, section_prose_summary
            )
        } else if dialog.can_promote_children && dialog.choice == 1 {
            let destination = dialog
                .target_sections
                .get(dialog.target_section_index)
                .and_then(|target| {
                    self.app
                        .list_structural_nodes()
                        .ok()?
                        .into_iter()
                        .find(|node| node.id == *target)
                        .map(|node| node.title)
                })
                .unwrap_or_else(|| "selected section".into());
            format!(
                "Removed section ‘{}’ · child sections moved to ‘{}’{} · recoverable",
                dialog.title, destination, section_prose_summary
            )
        } else if dialog.can_rehome_section_prose && !dialog.can_promote_children {
            if dialog.choice == 0 {
                let destination = dialog
                    .target_prose_sections
                    .get(dialog.target_prose_section_index)
                    .and_then(|target| {
                        self.app
                            .list_structural_nodes()
                            .ok()?
                            .into_iter()
                            .find(|node| node.id == *target)
                            .map(|node| node.title)
                    })
                    .unwrap_or_else(|| "selected section".into());
                format!(
                    "Removed section ‘{}’ · {} prose document(s) kept in ‘{}’ · recoverable",
                    dialog.title, dialog.owned_content_unit_count, destination
                )
            } else {
                format!(
                    "Removed section ‘{}’ · {} prose document(s) retained in Removed Documents · recoverable",
                    dialog.title, dialog.owned_content_unit_count
                )
            }
        } else {
            format!(
                "Moved {} ‘{}’ and its contents to Removed Documents · identity retained",
                dialog.kind, dialog.title
            )
        };
        Ok(())
    }
    fn selected_content_unit_for_removal(&self) -> Option<story_core::ContentUnitId> {
        match outline_rows(self).get(self.selected)? {
            OutlineRow::ContentUnit(id) if !self.removed_content_units_list => Some(*id),
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }
                if !self.removed_content_units_list =>
            {
                let kind = self
                    .app
                    .list_structural_nodes()
                    .ok()?
                    .into_iter()
                    .find(|node| node.id == *id)
                    .and_then(|node| match node.kind.as_str() {
                        "chapter" => Some(story_core::ContentUnitKind::ChapterBody),
                        "section" => Some(story_core::ContentUnitKind::SectionBody),
                        _ => None,
                    })?;
                self.app
                    .list_content_units(false)
                    .ok()?
                    .into_iter()
                    .find(|unit| unit.parent_id == Some(*id) && unit.kind == kind)
                    .map(|unit| unit.id)
            }
            _ => None,
        }
    }

    fn begin_content_unit_removal(
        &mut self,
        restoring: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            self.message = "Open Outline and select a prose document first".into();
            return Ok(());
        }
        if restoring != self.removed_content_units_list {
            self.message = if restoring {
                "Show Removed Prose Documents and select one to restore".into()
            } else {
                "Select chapter or section prose in Outline first".into()
            };
            return Ok(());
        }
        let Some(row) = outline_rows(self).get(self.selected).cloned() else {
            self.message = "Select a chapter or section prose document first".into();
            return Ok(());
        };
        let id = if restoring {
            match row {
                OutlineRow::ContentUnit(id) => id,
                _ => {
                    self.message = "Select a removed prose document first".into();
                    return Ok(());
                }
            }
        } else if let Some(id) = self.selected_content_unit_for_removal() {
            id
        } else {
            self.message = "Select a chapter or section with its own prose document first".into();
            return Ok(());
        };
        if !restoring && self.content_unit_buffer_is_dirty(id) {
            self.message = "Save or cancel this document's unsaved edits before removing it".into();
            return Ok(());
        }
        let unit = self.app.get_content_unit(id)?;
        self.pending_content_unit_removal = Some(ContentUnitRemovalDialog {
            id,
            title: unit.title,
            restoring,
        });
        Ok(())
    }
    fn finish_content_unit_removal(
        &mut self,
        dialog: ContentUnitRemovalDialog,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let unit_parent = self.app.get_content_unit(dialog.id)?.parent_id;
        if dialog.restoring {
            self.app.restore_archived_content_unit(dialog.id)?;
            self.removed_content_units_list = false;
        } else {
            if self.content_unit_buffer_is_dirty(dialog.id) {
                self.pending_content_unit_removal = None;
                self.message =
                    "Save or cancel this document's unsaved edits before removing it".into();
                return Ok(());
            }
            self.app.archive_content_unit(dialog.id)?;
            let buffer_key = format!("content-unit:{}", dialog.id);
            let affected_panes = self
                .pane_states
                .panes
                .iter()
                .filter(|pane| pane.source_key == buffer_key)
                .map(|pane| pane.pane_id)
                .collect::<Vec<_>>();
            for pane_id in affected_panes {
                let scratch_key = self.editor.create_scratch_buffer();
                if let Some(pane) = self.pane_states.get_mut(pane_id) {
                    pane.source_key = scratch_key.clone();
                    pane.scene_id = None;
                    pane.shared_scene = false;
                    pane.content.clear();
                    if pane.workspace == Workspace::Editor {
                        pane.title = "Scratch".into();
                        pane.cursor = (0, 0);
                        pane.scroll = 0;
                        pane.editor_selection = None;
                        pane.narrowed_passage = None;
                        pane.extra_cursors.clear();
                        pane.selection_anchor = None;
                        pane.text_selection_anchor = None;
                    }
                }
                if pane_id == self.focused_pane_id() {
                    self.editor.ensure_buffer(scratch_key.clone());
                    #[cfg(test)]
                    self.editor.activate(scratch_key);
                }
            }
        }
        self.pending_content_unit_removal = None;
        let rows = outline_rows(self);
        self.selected = unit_parent
            .and_then(|parent| {
                rows.iter().position(|row| match row {
                    OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                        *id == parent
                    }
                    _ => false,
                })
            })
            .or_else(|| {
                dialog
                    .restoring
                    .then(|| {
                        rows.iter()
                            .position(|row| *row == OutlineRow::ContentUnit(dialog.id))
                    })
                    .flatten()
            })
            .unwrap_or_else(|| self.selected.saturating_sub(usize::from(!dialog.restoring)));
        self.message = if dialog.restoring {
            format!(
                "Restored prose document ‘{}’ to its original location",
                dialog.title
            )
        } else {
            format!(
                "Moved ‘{}’ to Removed Prose Documents · text and identity preserved",
                dialog.title
            )
        };
        Ok(())
    }
    fn open_selected_from_outline(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let origin = self
            .focused_registered_pane()
            .filter(|pane| is_manuscript_outliner(pane.workspace))
            .map(|pane| OutlineReturnContext {
                workspace: pane.workspace,
                pane_id: pane.pane_id,
                selected: pane.selected,
                scroll: pane.scroll,
                selected_card_chapter: pane.selected_card_chapter,
            });
        self.escape_return_context = None;
        self.open_selected()?;
        if self.workspace == Workspace::Editor {
            self.escape_return_context = origin;
        }
        Ok(())
    }

    fn open_selected(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace == Workspace::Characters
            && let Some(character) = self
                .focused_registered_pane()
                .and_then(|pane| pane.source_key.strip_prefix("workspace:character-scenes:"))
                .and_then(|id| id.parse::<uuid::Uuid>().ok())
                .map(story_core::CharacterId)
        {
            let scene_ids = self
                .app
                .list_scenes(false)?
                .into_iter()
                .filter(|scene| {
                    self.app
                        .scene_character_analytics(scene.scene.id)
                        .unwrap_or_default()
                        .iter()
                        .any(|(id, _, _)| id == &character.to_string())
                })
                .map(|scene| scene.scene.id)
                .collect::<Vec<_>>();
            if let Some(scene) = scene_ids.get(self.selected).copied() {
                return self.open_scene(scene);
            }
            self.message = "This character has no associated manuscript scenes".into();
            return Ok(());
        }
        if self.workspace == Workspace::Characters {
            // Selecting a cast member inspects its dossier. Never fall through
            // to opening whichever manuscript Scene happened to remain active.
            return Ok(());
        }
        if self.workspace == Workspace::Outline {
            match outline_rows(self).get(self.selected).cloned() {
                Some(OutlineRow::Section { id, .. }) => return self.open_outline_container(id),
                Some(OutlineRow::Chapter { id, .. }) => return self.open_outline_container(id),
                Some(OutlineRow::Scene(id)) => return self.open_scene(id),
                Some(OutlineRow::ContentUnit(id)) => return self.open_content_unit(id),
                Some(OutlineRow::Book(_)) => return Ok(()),
                None => return Ok(()),
            }
        }
        if self.workspace == Workspace::Search && !self.search_hits.is_empty() {
            let hit = self
                .search_hits
                .get(self.selected)
                .cloned()
                .ok_or("search selection is out of range")?;
            self.remember_editor_location();
            self.search_hits.clear();
            match hit.entity_kind.as_str() {
                "scene" => {
                    let id = SceneId(hit.entity_id.parse()?);
                    self.selected = self
                        .scenes
                        .iter()
                        .position(|scene| scene.0 == id)
                        .ok_or("search scene no longer exists")?;
                    return self.open_scene(id);
                }
                "chapter" | "section" => {
                    let id = story_core::NodeId(hit.entity_id.parse()?);
                    let row = outline_rows(self)
                        .iter()
                        .position(|row| matches!(row, OutlineRow::Chapter { id: row_id, .. } | OutlineRow::Section { id: row_id, .. } if *row_id == id))
                        .ok_or("symbol chapter no longer exists in the current outline")?;
                    self.selected = row;
                    self.switch(Workspace::Outline);
                    return Ok(());
                }
                "reading" => {
                    let id = story_core::ReadingId(hit.entity_id.parse()?);
                    let docs = self.app.list_reading_documents()?;
                    self.selected = docs
                        .iter()
                        .position(|doc| doc.id == id)
                        .ok_or("search reference no longer exists")?;
                    self.switch(Workspace::Reading);
                    return self.open_reading_selected();
                }
                "character" => {
                    let id = story_core::CharacterId(hit.entity_id.parse()?);
                    self.selected = self
                        .app
                        .list_characters()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("search character no longer exists")?;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "plotline" => {
                    let id = story_core::PlotlineId(hit.entity_id.parse()?);
                    let plotline_index = self
                        .app
                        .list_plotlines()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("search plotline no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + plotline_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "location" => {
                    let id = story_core::LocationId(hit.entity_id.parse()?);
                    let location_index = self
                        .app
                        .list_locations()?
                        .iter()
                        .position(|location| location.id == id)
                        .ok_or("search location no longer exists")?;
                    self.selected = self.app.list_characters()?.len() + location_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "object" => {
                    let id = story_core::StoryObjectId(hit.entity_id.parse()?);
                    let objects = self.app.list_story_objects()?;
                    let object_index = objects
                        .iter()
                        .position(|object| object.id == id)
                        .ok_or("search object no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + self.app.list_events()?.len()
                        + self.app.list_approved_knowledge_claims()?.len()
                        + object_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "research" => {
                    let id = story_core::ResearchId(hit.entity_id.parse()?);
                    self.selected = self
                        .app
                        .list_research_items()?
                        .iter()
                        .position(|x| x.id == id)
                        .ok_or("search research item no longer exists")?;
                    self.switch(Workspace::Research);
                    return Ok(());
                }
                "event" => {
                    let id = story_core::EventId(hit.entity_id.parse()?);
                    let event_index = self
                        .app
                        .list_events()?
                        .iter()
                        .position(|event| event.id == id)
                        .ok_or("search event no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + event_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "knowledge_claim" => {
                    let id = story_core::KnowledgeClaimId(hit.entity_id.parse()?);
                    let knowledge_index = self
                        .app
                        .list_approved_knowledge_claims()?
                        .iter()
                        .position(|claim| claim.id == id)
                        .ok_or("approved knowledge claim no longer exists")?;
                    self.selected = self.app.list_characters()?.len()
                        + self.app.list_locations()?.len()
                        + self.app.list_plotlines()?.len()
                        + self.app.list_events()?.len()
                        + knowledge_index;
                    self.switch(Workspace::StoryBible);
                    return Ok(());
                }
                "issue" => {
                    let id = story_core::IssueId(hit.entity_id.parse()?);
                    self.selected = self
                        .app
                        .list_issues()?
                        .iter()
                        .position(|issue| issue.id == id)
                        .ok_or("search issue no longer exists")?;
                    self.switch(Workspace::Issues);
                    return Ok(());
                }
                kind => return Err(format!("unsupported search entity kind: {kind}").into()),
            }
        }
        if self.workspace == Workspace::Search {
            let matches = search_scene_rows_for_pane(self, self)?;
            if matches.is_empty() {
                self.selected = 0;
                self.message = if self.query_view.is_some() {
                    "Saved query has no matching scenes"
                } else {
                    "Search has no matching scenes"
                }
                .into();
                return Ok(());
            }
            let id = matches[self.selected.min(matches.len() - 1)].0;
            self.selected = self
                .scenes
                .iter()
                .position(|scene| scene.0 == id)
                .ok_or("query scene no longer exists")?;
            return self.open_scene(id);
        }
        if self.workspace == Workspace::PlanningBoards {
            if self.planning_board_id.is_none() {
                let boards = self.app.list_planning_boards()?;
                let board = boards
                    .get(self.selected)
                    .ok_or("planning board selection is out of range")?;
                self.planning_board_id = Some(board.id);
                self.planning_connector_source = None;
                self.planning_board_view = None;
                self.selected = 0;
                self.message = format!(
                    "{} · Ctrl+arrows move cards · Esc returns to boards",
                    board.title
                );
            } else {
                let board = self.planning_board_id.unwrap();
                let items = self.app.list_planning_board_items(board)?;
                let item = items
                    .get(self.selected)
                    .ok_or("planning board card selection is out of range")?;
                if item.entity_kind == "scene" {
                    let id = SceneId(item.entity_id.parse()?);
                    self.selected = self
                        .scenes
                        .iter()
                        .position(|scene| scene.0 == id)
                        .ok_or("board scene no longer exists")?;
                    return self.open_scene(id);
                }
                self.message = format!("{} {} · {}", item.entity_kind, item.entity_id, item.note);
            }
            return Ok(());
        }
        if matches!(
            self.workspace,
            Workspace::StoryBible | Workspace::Issues | Workspace::Research
        ) {
            if let Some(row) = workspace_items(self).get(self.selected) {
                self.message = row.clone();
            }
            return Ok(());
        }
        if let Some(id) = self.active_scene() {
            self.open_scene(id)?;
        }
        Ok(())
    }
    /// Open a chapter or section as a transient projection over its existing
    /// shared document buffers. The source buffers remain independently
    /// editable and saveable; no assembly draft or flattened manuscript is
    /// created.
    fn open_scene(&mut self, id: SceneId) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            return Err("finish the active writing challenge before opening another scene".into());
        }
        let buffer_key = format!("scene:{id}");
        self.ensure_manual_pane_layout()?;
        let focused_pane_id = self.pane_states.focused_id();
        let pane_keeps_view_state = self
            .pane_states
            .get(self.pane_states.focused_id())
            .is_some_and(|pane| pane.source_key == buffer_key);
        if !pane_keeps_view_state {
            self.narrowed_passage = None;
            self.extra_cursors.clear();
        }
        let cached = self.editor.get_buffer(&buffer_key).is_some();
        let same_live_document = pane_keeps_view_state && cached;
        let already_shown_in_pane = self
            .pane_states
            .get(self.pane_states.focused_id())
            .is_some_and(|pane| pane.source_key == buffer_key);
        self.editor.ensure_buffer(buffer_key.clone());
        if !same_live_document && !pane_keeps_view_state {
            self.narrowed_passage = None;
        }
        if !cached {
            let (text, hash) = self.app.load_scene_text(id)?;
            self.app.reindex_scene_mentions(id, &text, &hash)?;
            // Preserve the final empty editor row when prose ends in a newline
            // so restored end-of-document cursors remain after the last paragraph.
            self.editor
                .seed_loaded_buffer(buffer_key.clone(), manuscript_editor_lines(&text));
            self.cursor = (0, 0);
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_key)
                .expect("loaded scene buffer must remain registered");
            buffer.saved_hash = hash.clone();
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
            buffer.dirty = false;
            self.editor_selection = None;
            self.last_yank = None;
        } else if !same_live_document && !already_shown_in_pane {
            self.cursor = (0, 0);
            self.scroll = 0;
            self.editor_selection = None;
        }
        // Apply the workspace transition while the old pane view is still
        // authoritative so its selection/history can be captured. The pane
        // record is updated below after the transition.
        self.switch(Workspace::Editor);
        let scene_title = self.app.get_scene(id)?.scene.title;
        let view_cursor = self.cursor;
        let view_scroll = self.scroll;
        let view_selection = self.editor_selection;
        let view_narrowing = self.narrowed_passage;
        let view_extra_cursors = self.extra_cursors.clone();
        if let Some(pane) = self.pane_states.get_mut(focused_pane_id) {
            // Every pane adopts the opened document through the same state
            // update. Pane ID 1 has no separate editor ownership path.
            pane.workspace = Workspace::Editor;
            pane.scene_id = Some(id);
            pane.source_key = format!("scene:{id}");
            pane.continuous_edit = None;
            pane.title = scene_title;
            pane.content.clear();
            pane.shared_scene = true;
            pane.selection_anchor = None;
            pane.text_selection_anchor = None;
            pane.cursor = view_cursor;
            pane.scroll = view_scroll;
            // A linked Scene Metadata view becomes an authoring buffer when
            // the author opens its scene. It must stop following as a
            // reference pane before the follow-refresh runs below.
            pane.follow_context = false;
            pane.editor_selection = view_selection;
            pane.narrowed_passage = view_narrowing;
            pane.extra_cursors = view_extra_cursors;
        }
        self.pane_states.focus(focused_pane_id)?;
        #[cfg(test)]
        self.editor.activate(buffer_key.clone());
        self.set_focused_assembly_draft_identity(None);
        self.record_tutorial_action("scene");
        for pane in &mut self.pane_states.panes {
            let is_scene_document = pane.source_key.starts_with("scene:");
            pane.shared_scene = is_scene_document && pane.scene_id == Some(id);
            if is_scene_document {
                pane.content.clear();
            }
        }
        self.refresh_following_scene_cards()?;
        let mentions = self.app.list_scene_mentions(id)?;
        let detected = mentions
            .iter()
            .filter(|mention| matches!(mention.state.as_str(), "detected" | "ambiguous"))
            .count();
        if detected > 0 {
            self.message =
                format!("{detected} possible story-bible mention(s) · use :mentions to review");
        }
        Ok(())
    }
    fn open_scene_from_timeline(&mut self, id: SceneId) -> Result<(), Box<dyn std::error::Error>> {
        let timeline_pane = self.pane_states.focused_id();
        let is_authoring_editor = |pane: &PaneState| {
            pane.pane_id != timeline_pane
                && pane.workspace == Workspace::Editor
                && pane_is_authoring_view(pane)
        };
        let editor_pane = self
            .pane_states
            .preferred_other_pane_id
            .and_then(|pane_id| self.pane_states.get(pane_id))
            .filter(|pane| is_authoring_editor(pane))
            .map(|pane| pane.pane_id)
            .or_else(|| {
                self.pane_states
                    .panes
                    .iter()
                    .find(|pane| is_authoring_editor(pane))
                    .map(|pane| pane.pane_id)
            });
        if let Some(editor_pane) = editor_pane {
            if !self.focus_manual_pane(editor_pane) {
                return Err("the manuscript pane is no longer available".into());
            }
            self.open_scene(id)?;
            self.message = format!(
                "Opened {} in the manuscript pane · Timeline remains open",
                self.app.get_scene(id)?.scene.title
            );
            return Ok(());
        }
        self.open_scene(id)
    }
    fn start_scene_open_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = self
            .app
            .list_scenes(false)?
            .into_iter()
            .map(|row| (row.scene.id, row.scene.title))
            .collect::<Vec<_>>();
        if scenes.is_empty() {
            self.message = "There are no manuscript scenes to open".into();
            return Ok(());
        }
        let selected = self
            .focused_scene_id()
            .and_then(|id| scenes.iter().position(|scene| scene.0 == id))
            .unwrap_or(0);
        self.scene_open_picker = Some(SceneOpenPicker { scenes, selected });
        self.message = "Open Scene in Focused Pane · ↑/↓ choose · Enter opens · Esc cancels".into();
        Ok(())
    }
    fn finish_scene_open_picker(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene) = self
            .scene_open_picker
            .as_ref()
            .and_then(|picker| picker.scenes.get(picker.selected))
            .map(|(scene, _)| *scene)
        else {
            self.message = "Choose a manuscript scene, or Esc to cancel".into();
            return Ok(());
        };
        self.scene_open_picker = None;
        self.open_scene(scene)?;
        self.message = format!("Opened in the focused pane: {}", self.selected_scene());
        Ok(())
    }
    fn start_writing(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.refresh()?;
        if self.app.get_project()?.book_type == story_core::BookType::Nonfiction {
            if let Some(unit) = self
                .app
                .list_content_units(false)?
                .into_iter()
                .find(|unit| unit.kind == story_core::ContentUnitKind::ChapterBody)
            {
                self.open_content_unit(unit.id)?;
                return Ok(());
            }
            let nodes = self.app.list_structural_nodes()?;
            let chapter = if let Some(chapter) = nodes.iter().find(|node| node.kind == "chapter") {
                chapter.id
            } else {
                let position = nodes.iter().filter(|node| node.parent_id.is_none()).count() as u32;
                self.app.create_chapter(None, "Chapter 1", position)?
            };
            let unit = self.app.create_content_unit(
                story_core::ContentUnitKind::ChapterBody,
                "Chapter 1 prose",
                Some(chapter),
                0,
                None,
            )?;
            self.refresh()?;
            self.open_content_unit(unit)?;
            self.message = "Your first chapter document is ready. Type to draft.".into();
            return Ok(());
        }
        if let Some((scene, _, _, _)) = self.scenes.first().cloned() {
            return self.open_scene(scene);
        }
        let nodes = self.app.list_structural_nodes()?;
        let chapter = if let Some(chapter) = nodes.iter().find(|node| node.kind == "chapter") {
            chapter.id
        } else {
            let position = nodes.iter().filter(|node| node.parent_id.is_none()).count() as u32;
            self.app.create_chapter(None, "Chapter 1", position)?
        };
        let scene = self.app.create_scene(chapter, "Scene 1", 0)?;
        self.refresh()?;
        self.open_scene(scene)?;
        self.message =
            "Your first scene is ready. Type to draft; rename it later from the command palette."
                .into();
        Ok(())
    }
    fn write_selected_chapter(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let selected = outline_rows(self).get(self.selected).cloned();
        let Some(OutlineRow::Chapter {
            id: chapter, title, ..
        }) = selected
        else {
            self.message = "Select a chapter in Outline to write its prose".into();
            return Ok(());
        };
        let existing = self
            .app
            .list_content_units(false)?
            .into_iter()
            .find(|unit| {
                unit.kind == story_core::ContentUnitKind::ChapterBody
                    && unit.parent_id == Some(chapter)
            });
        let unit = if let Some(unit) = existing {
            unit.id
        } else {
            let unit = self.app.create_content_unit(
                story_core::ContentUnitKind::ChapterBody,
                &format!("{title} prose"),
                Some(chapter),
                0,
                None,
            )?;
            self.refresh()?;
            unit
        };
        self.open_content_unit(unit)?;
        Ok(())
    }
    fn open_content_unit(
        &mut self,
        id: story_core::ContentUnitId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            return Err(
                "finish the active writing challenge before opening other manuscript content"
                    .into(),
            );
        }
        let buffer_key = format!("content-unit:{id}");
        self.ensure_manual_pane_layout()?;
        let focused_identity = self.pane_states.focused_id();
        let pane_keeps_view_state = self
            .pane_states
            .get(focused_identity)
            .is_some_and(|pane| pane.source_key == buffer_key);
        if !pane_keeps_view_state {
            self.narrowed_passage = None;
            self.extra_cursors.clear();
        }
        let cached = self.editor.get_buffer(&buffer_key).is_some();
        let same_live_document = pane_keeps_view_state && cached;
        let already_shown_in_pane = self
            .pane_states
            .get(focused_identity)
            .is_some_and(|pane| pane.source_key == buffer_key);
        self.editor.ensure_buffer(buffer_key.clone());
        let source = if cached {
            None
        } else {
            Some(self.app.load_content_unit_text(id)?)
        };
        let title = self.app.get_content_unit(id)?.title;
        if let Some((text, hash)) = source {
            self.editor
                .seed_loaded_buffer(buffer_key.clone(), manuscript_editor_lines(&text));
            self.cursor = (0, 0);
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_key)
                .expect("loaded content-unit buffer must remain registered");
            buffer.saved_hash = hash;
            buffer.dirty = false;
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
            self.set_focused_assembly_draft_identity(None);
            self.narrowed_passage = None;
            self.editor_selection = None;
            self.scroll = 0;
        } else if !same_live_document && !already_shown_in_pane {
            self.cursor = (0, 0);
            self.scroll = 0;
            self.editor_selection = None;
        }
        self.switch(Workspace::Editor);
        let view_cursor = self.cursor;
        let view_scroll = self.scroll;
        let view_selection = self.editor_selection;
        let view_narrowing = self.narrowed_passage;
        let view_extra_cursors = self.extra_cursors.clone();
        if let Some(pane) = self.pane_states.get_mut(focused_identity) {
            pane.workspace = Workspace::Editor;
            pane.source_key = format!("content-unit:{id}");
            pane.continuous_edit = None;
            pane.scene_id = None;
            pane.title = title.clone();
            pane.content.clear();
            pane.shared_scene = false;
            pane.follow_context = false;
            pane.editor_selection = view_selection;
            pane.cursor = view_cursor;
            pane.scroll = view_scroll;
            pane.narrowed_passage = view_narrowing;
            pane.extra_cursors = view_extra_cursors;
        }
        self.pane_states.focus(focused_identity)?;
        #[cfg(test)]
        self.editor.activate(buffer_key);
        self.message = format!("{title} · direct prose");
        Ok(())
    }

    fn open_selected_outline_item(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace == Workspace::Editor {
            return self.start_scene_open_picker();
        }
        if self.workspace == Workspace::Cards {
            return match selected_scene_for_workspace(self) {
                Some(scene) => self.open_scene(scene),
                None => {
                    self.message = "Select a scene to open".into();
                    Ok(())
                }
            };
        }
        self.open_selected()
    }
    fn open_assembly_draft(
        &mut self,
        id: story_core::AssemblyDraftId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.active_challenge.is_some() {
            return Err("finish the active writing challenge before opening an assembly".into());
        }
        let draft = self.app.load_assembly_draft(id)?;
        let buffer_key = format!("assembly-draft:{id}");
        if !self
            .editor
            .get_buffer(&buffer_key)
            .is_some_and(|buffer| buffer.dirty)
        {
            let mut lines = format_assembly_draft(&draft)
                .lines()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if lines.is_empty() {
                lines.push(String::new());
            }
            self.editor.seed_loaded_buffer(buffer_key.clone(), lines);
        }
        self.editor.ensure_buffer(buffer_key);
        self.cursor = (0, 0);
        self.scroll = 0;
        self.set_focused_assembly_draft_identity(Some(id));
        self.set_focused_pane_source_key(format!("assembly-draft:{id}"));
        let title = self.assembly_title(draft.assembly_id);
        if let Some(pane) = self.pane_states.get_mut(self.focused_pane_id()) {
            pane.title = title.clone();
        }
        self.workspace = Workspace::Editor;
        self.message = format!("Editing {title} · save to update its included scenes");
        Ok(())
    }
    fn start_split_current_document(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(scene_id) = self.focused_scene_id() else {
            return Err("focus a Scene manuscript buffer before splitting it".into());
        };
        let buffer_id = format!("scene:{scene_id}");
        if self.focused_registered_buffer_identity() != Some(buffer_id.as_str())
            || self
                .focused_registered_pane()
                .is_some_and(|pane| pane.continuous_edit.is_some())
        {
            return Err("split a Scene from its own manuscript pane; continuous manuscript views must be split from a Scene editor".into());
        }
        if self.focused_pane_is_dirty_for_buffer(&buffer_id) {
            self.persist_manuscript_buffer(&buffer_id)?;
        }
        let buffer = self
            .editor
            .get_buffer(&buffer_id)
            .ok_or("the focused Scene buffer is no longer loaded")?;
        let source = buffer.lines().join("\n");
        let (split_byte, prefix, suffix, selected_title) =
            if let Some(((start_row, start_col), (end_row, end_col))) = self.selection_bounds() {
                let start = editor_position_byte(buffer.lines(), start_row, start_col);
                let end = editor_position_byte(buffer.lines(), end_row, end_col);
                let selected = source
                    .get(start..end)
                    .ok_or("the selected passage is no longer valid in this Scene")?;
                let title = selected.split_whitespace().collect::<Vec<_>>().join(" ");
                (
                    end,
                    source[..start].to_owned(),
                    source[end..].to_owned(),
                    title,
                )
            } else {
                let split = editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1);
                (
                    split,
                    source[..split].to_owned(),
                    source[split..].to_owned(),
                    String::new(),
                )
            };
        let default_title = format!(
            "{} (continued)",
            self.app.get_scene_metadata(scene_id)?.title
        );
        let suggested_title = if selected_title.trim().is_empty() {
            default_title
        } else {
            selected_title
        };
        self.pending_scene_split = Some(PendingSceneSplit {
            scene_id,
            expected_hash: buffer.saved_hash.clone(),
            split_byte,
            prefix,
            suffix,
        });
        self.mode = Some('S');
        self.prompt = suggested_title;
        self.prompt_cursor = self.prompt.len();
        self.prompt_selection_anchor = None;
        self.message = "Split Scene · selected text becomes the new Scene title and is removed from prose; otherwise split at the caret · Enter confirms · Esc cancels".into();
        Ok(())
    }

    fn focused_pane_is_dirty_for_buffer(&self, buffer_id: &str) -> bool {
        self.editor
            .get_buffer(buffer_id)
            .is_some_and(|buffer| buffer.dirty)
    }

    fn selected_scene_ids_in_outline_order(
        &self,
    ) -> Result<Vec<SceneId>, Box<dyn std::error::Error>> {
        let selected = self.selected_scenes.clone();
        let ordered = outline_rows(self)
            .into_iter()
            .filter_map(|row| match row {
                OutlineRow::Scene(id) if selected.contains(&id) => Some(id),
                _ => None,
            })
            .collect::<Vec<_>>();
        if ordered.len() != selected.len() {
            return Err("selected Scenes must be visible in the current Outline".into());
        }
        if ordered.len() < 2 {
            return Err("select at least two Scenes with Ctrl+Space".into());
        }
        Ok(ordered)
    }

    fn start_merge_selected_scenes(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.workspace != Workspace::Outline {
            return Err("open Outline and select at least two adjacent Scenes".into());
        }
        let scenes = self.selected_scene_ids_in_outline_order()?;
        for scene in &scenes {
            let buffer_id = format!("scene:{scene}");
            if self.focused_pane_is_dirty_for_buffer(&buffer_id) {
                self.persist_manuscript_buffer(&buffer_id)?;
            }
        }
        let conflicts = self.app.scene_merge_conflicts(&scenes)?;
        // 'M' is already the Outline's structural Move mode. Keep this
        // confirmation prompt distinct so the move handler cannot consume it.
        self.mode = Some('#');
        self.prompt = if conflicts.is_empty() {
            "MERGE".into()
        } else {
            "KEEP FIRST".into()
        };
        self.prompt_cursor = self.prompt.len();
        self.prompt_selection_anchor = None;
        self.message = if conflicts.is_empty() {
            "Merge adjacent selected Scenes · type MERGE and press Enter · Esc cancels".into()
        } else {
            format!(
                "Conflicting values: {} · type KEEP FIRST to retain the first Scene's values and merge associations · Esc cancels",
                conflicts.join(", ")
            )
        };
        Ok(())
    }

    fn confirm_merge_selected_scenes(
        &mut self,
        keep_first_conflicts: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let scenes = self.selected_scene_ids_in_outline_order()?;
        let hashes = scenes
            .iter()
            .map(|scene| self.app.load_scene_text(*scene).map(|(_, hash)| hash))
            .collect::<Result<Vec<_>, _>>()?;
        let primary = self
            .app
            .merge_scene_documents(&scenes, &hashes, keep_first_conflicts)?;
        let primary_buffer = format!("scene:{primary}");
        self.open_scene(primary)?;
        let (text, hash) = self.app.load_scene_text(primary)?;
        if let Some(buffer) = self.editor.get_buffer_mut(&primary_buffer) {
            buffer.replace_lines(manuscript_editor_lines(&text));
            buffer.saved_hash = hash;
            buffer.dirty = false;
            buffer.undo_stack.clear();
            buffer.redo_stack.clear();
        }
        let primary_title = self.app.get_scene_metadata(primary)?.title;
        for scene in scenes.iter().copied().skip(1) {
            let old_buffer = format!("scene:{scene}");
            for pane in &mut self.pane_states.panes {
                if pane.source_key == old_buffer {
                    pane.source_key = primary_buffer.clone();
                    pane.scene_id = Some(primary);
                    pane.title = primary_title.clone();
                    pane.editor_selection = None;
                    pane.selection_anchor = None;
                    pane.text_selection_anchor = None;
                    pane.continuous_edit = None;
                }
            }
            self.editor.remove_buffer(&old_buffer);
        }
        self.selected_scenes.clear();
        self.refresh()?;
        self.message = format!(
            "Merged {} adjacent Scenes into the first Scene; archived source records and pre-merge snapshots are available for recovery",
            scenes.len()
        );
        Ok(())
    }

    fn switch(&mut self, w: Workspace) {
        if w == Workspace::Analytics
            && let Some(pane) = self.pane_states.get_mut(self.focused_pane_id())
        {
            pane.custom_analytics_report = None;
        }
        if self.workspace != w {
            self.escape_return_context = None;
        }
        if self.active_challenge.is_some() && w != Workspace::Editor {
            self.message = "Finish the active writing challenge before changing workspace".into();
            return;
        }
        if self.workspace != w {
            let analytics_selection_snapshot = if w == Workspace::Analytics {
                self.analytics_selection_snapshot()
            } else {
                None
            };
            if w == Workspace::Analytics {
                self.selected = 0;
                self.scroll = 0;
            }
            let previous = self.workspace;
            if w == Workspace::Outline
                && let Err(error) = self.retire_temporary_panes_except(None)
            {
                self.message = error.to_string();
            }
            let outline_selection = (previous == Workspace::Outline)
                .then(|| outline_rows(self).get(self.selected).cloned())
                .flatten();
            let card_chapter = self.selected_card_chapter;
            let selected_container = matches!(
                &outline_selection,
                Some(
                    OutlineRow::Section { .. }
                        | OutlineRow::Chapter { .. }
                        | OutlineRow::ContentUnit(_)
                )
            ) || card_chapter.is_some();
            let chapter_body_parent = (previous == Workspace::Editor && w == Workspace::Outline)
                .then_some(self.focused_content_unit_id())
                .flatten()
                .and_then(|unit| self.app.get_content_unit(unit).ok())
                .filter(|unit| {
                    matches!(
                        unit.kind,
                        story_core::ContentUnitKind::ChapterBody
                            | story_core::ContentUnitKind::SectionBody
                    )
                })
                .and_then(|unit| unit.parent_id);
            let current_scene = selected_scene_for_workspace(self).or_else(|| {
                (!selected_container && chapter_body_parent.is_none())
                    .then(|| self.focused_scene_id().or_else(|| self.active_scene()))
                    .flatten()
            });
            if is_manuscript_outliner(previous) && is_manuscript_outliner(w) {
                // Scene Cards and the hierarchical Outline are two views of
                // one manuscript outliner. Keep the editor's return target
                // aligned with the presentation the author most recently
                // used, rather than leaving a stale sibling view in history.
                let history_index = self.history_index;
                if self.history.is_empty() {
                    self.history.push(w);
                    self.history_index = 0;
                } else if history_index < self.history.len() {
                    self.history[history_index] = w;
                    self.history.truncate(history_index + 1);
                }
            } else {
                let history_index = self.history_index;
                let previous_workspace = self.workspace;
                if history_index + 1 < self.history.len() {
                    self.history.truncate(history_index + 1);
                }
                self.history.push(previous_workspace);
                self.history_index = self.history.len() - 1;
            }
            if w == Workspace::Cards {
                if let Some(scene) = current_scene {
                    self.selected = scene_card_ids(self)
                        .iter()
                        .position(|id| *id == scene)
                        .unwrap_or(0);
                    self.selected_card_chapter = None;
                } else if let Some(OutlineRow::Chapter { id, .. }) = outline_selection {
                    self.selected_card_chapter = Some((id, true));
                    self.selected = 0;
                }
            } else if w == Workspace::Outline {
                let rows = outline_rows(self);
                if let Some(chapter) = chapter_body_parent {
                    self.selected = rows
                        .iter()
                        .position(
                            |row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter),
                        )
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else if let Some(scene) = current_scene {
                    self.selected = rows
                        .iter()
                        .position(|row| *row == OutlineRow::Scene(scene))
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else if let Some(content_unit) = self.focused_content_unit_id() {
                    self.selected = rows
                        .iter()
                        .position(|row| *row == OutlineRow::ContentUnit(content_unit))
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else if let Some((chapter, _)) = card_chapter {
                    self.selected = rows
                        .iter()
                        .position(
                            |row| matches!(row, OutlineRow::Chapter { id, .. } if *id == chapter),
                        )
                        .unwrap_or(self.selected.min(rows.len().saturating_sub(1)));
                } else {
                    self.selected = self.selected.min(rows.len().saturating_sub(1));
                }
            } else if previous == Workspace::Cards && w != Workspace::Outline {
                self.selected = current_scene
                    .and_then(|scene| self.scenes.iter().position(|row| row.0 == scene))
                    .unwrap_or(0);
            }
            if w == Workspace::Revisions {
                self.revision_index = 0;
                self.revision_diff = None;
                self.revision_scene = None;
                self.revision_hunk = 0;
            }
            if w == Workspace::Research {
                self.proposal_review_active = false;
                self.proposal_review_rows.clear();
                self.proposal_review_index = 0;
            }
            self.workspace = w;
            let focused_pane_id = self.pane_states.focused_id();
            if let Some(pane) = self.pane_states.get_mut(focused_pane_id) {
                pane.analytics_selection_snapshot = analytics_selection_snapshot;
                if w == Workspace::Analytics {
                    pane.analytics_selected_result = None;
                }
            }
            if w == Workspace::Analytics {
                refresh_analytics_result_selection(self);
            }
            if w == Workspace::Outline {
                self.record_tutorial_action("outline");
                self.record_tutorial_action("show-outline");
            } else if w == Workspace::Cards {
                self.record_tutorial_action("cards");
            }
        }
    }
    fn selected_scene(&self) -> String {
        if let Some(review) = self
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
        {
            return format!("Spell Check > {}", review.document_title);
        }
        let proofreading_content_unit = self.focused_registered_pane().and_then(|pane| {
            pane.proofreading
                .as_ref()?
                .findings
                .get(pane.proofreading.as_ref()?.selected)?
                .content_unit_id
        });
        let origin_content_unit = self.focused_registered_pane().and_then(|pane| {
            let PaneOwnership::ApplicationTemporary {
                origin_pane_id: Some(origin),
                ..
            } = &pane.ownership
            else {
                return None;
            };
            self.pane_states.get(*origin).and_then(|origin| {
                origin
                    .source_key
                    .strip_prefix("content-unit:")
                    .and_then(|id| uuid::Uuid::parse_str(id).ok())
                    .map(story_core::ContentUnitId)
            })
        });
        if let Some(id) = self
            .focused_content_unit_id()
            .or(proofreading_content_unit)
            .or(origin_content_unit)
        {
            let Ok(unit) = self.app.get_content_unit(id) else {
                return "Manuscript document unavailable".into();
            };
            let book = self
                .app
                .get_project()
                .map(|project| project.title)
                .unwrap_or_else(|_| "Manuscript".into());
            let parent = unit.parent_id.and_then(|id| {
                self.app
                    .list_structural_nodes()
                    .ok()?
                    .into_iter()
                    .find(|node| node.id == id)
                    .map(|node| node.title)
            });
            return parent.map_or_else(
                || format!("{book} > {}", unit.title),
                |parent| format!("{book} > {parent} > {}", unit.title),
            );
        }
        let proofreading_scene = self.focused_registered_pane().and_then(|pane| {
            pane.proofreading
                .as_ref()?
                .findings
                .get(pane.proofreading.as_ref()?.selected)
                .and_then(|finding| finding.scene_id)
        });
        let origin_scene = self.focused_registered_pane().and_then(|pane| {
            let PaneOwnership::ApplicationTemporary {
                origin_pane_id: Some(origin),
                ..
            } = &pane.ownership
            else {
                return None;
            };
            self.pane_states
                .get(*origin)
                .and_then(|origin| origin.scene_id)
        });
        let Some(id) = self
            .focused_scene_id()
            .or(proofreading_scene)
            .or(origin_scene)
            .or_else(|| self.active_scene())
        else {
            return "No manuscript open".into();
        };
        let Ok(record) = self.app.get_scene(id) else {
            return "Manuscript scene unavailable".into();
        };
        let chapter = record.chapter_id.and_then(|chapter| {
            self.app
                .list_structural_nodes()
                .ok()?
                .into_iter()
                .find(|node| node.id == chapter)
                .map(|node| node.title)
        });
        let book = self
            .app
            .get_project()
            .map(|project| project.title)
            .unwrap_or_else(|_| "Manuscript".into());
        chapter.map_or_else(
            || format!("{book} > {}", record.scene.title),
            |chapter| format!("{book} > {chapter} > {}", record.scene.title),
        )
    }
    fn assembly_title(&self, id: story_core::AssemblyId) -> String {
        self.app
            .list_assemblies()
            .ok()
            .and_then(|assemblies| {
                assemblies
                    .into_iter()
                    .find(|assembly| assembly.id == id)
                    .map(|assembly| assembly.title)
            })
            .unwrap_or_else(|| "Manuscript assembly".into())
    }
    fn toggle_outline_node(
        &mut self,
        node: story_core::NodeId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let valid_group = self
            .app
            .list_structural_nodes()?
            .iter()
            .find(|item| item.id == node)
            .is_some_and(|item| matches!(item.kind.as_str(), "chapter" | "section"));
        if !valid_group {
            return Err("outline toggle target must be a chapter or section".into());
        }
        let selected_scene = match outline_rows(self).get(self.selected) {
            Some(OutlineRow::Scene(scene)) => Some(*scene),
            _ => None,
        };
        if !self.collapsed_outline_nodes.insert(node) {
            self.collapsed_outline_nodes.remove(&node);
            self.message = "Outline group expanded".into();
        } else {
            self.message = "Outline group collapsed".into();
        }
        let rows = outline_rows(self);
        self.selected = selected_scene
            .and_then(|scene| rows.iter().position(|row| *row == OutlineRow::Scene(scene)))
            .or_else(|| {
                rows.iter()
                    .position(|row| matches!(row, OutlineRow::Chapter { id, .. } | OutlineRow::Section { id, .. } if *id == node))
            })
            .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
        self.save_session()?;
        Ok(())
    }
    fn move_outline_horizontal(&mut self, expand: bool) -> Result<(), Box<dyn std::error::Error>> {
        let rows = outline_rows(self);
        let Some(row) = rows.get(self.selected).cloned() else {
            return Ok(());
        };
        if matches!(&row, OutlineRow::Book(_)) {
            if expand
                && self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_book_collapsed)
            {
                let focused_id = self.pane_states.focused_id();
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.outline_book_collapsed = false;
                }
                self.message = "Book outline expanded".into();
                self.refresh()?;
                self.save_session()?;
                return Ok(());
            }
            if !expand {
                let focused_id = self.pane_states.focused_id();
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.outline_book_collapsed = true;
                }
                self.message = "Book outline collapsed".into();
                self.refresh()?;
                self.save_session()?;
                return Ok(());
            }
            let first_book_child =
                rows.iter()
                    .enumerate()
                    .skip(self.selected + 1)
                    .find_map(|(index, candidate)| {
                        let is_root_item = match candidate {
                            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => self
                                .app
                                .list_structural_nodes()
                                .ok()?
                                .into_iter()
                                .find(|node| node.id == *id)?
                                .parent_id
                                .is_none(),
                            OutlineRow::Scene(id) => {
                                let scene = self.app.get_scene(*id).ok()?;
                                scene.chapter_id.is_none() && scene.position.is_some()
                            }
                            OutlineRow::ContentUnit(id) => {
                                self.app.get_content_unit(*id).ok()?.parent_id.is_none()
                            }
                            OutlineRow::Book(_) => false,
                        };
                        is_root_item.then_some(index)
                    });
            if let Some(index) = first_book_child {
                self.selected = index;
                self.message = "Moved to first Book item".into();
            } else {
                self.message = "The Book has no outline items yet".into();
            }
            self.save_session()?;
            return Ok(());
        }
        if let OutlineRow::Scene(scene_id) = &row {
            let scene_id = *scene_id;
            let record = self.app.get_scene(scene_id)?;
            let nodes = self.app.list_structural_nodes()?;
            let placements = self.app.list_scene_placement_summaries(false)?;
            let has_children = nodes
                .iter()
                .any(|node| node.parent_scene_id == Some(scene_id))
                || placements
                    .iter()
                    .any(|placement| placement.parent_scene_id == Some(scene_id));
            if expand {
                let focused_id = self.pane_states.focused_id();
                let was_collapsed = self
                    .pane_states
                    .get_mut(focused_id)
                    .is_some_and(|pane| pane.collapsed_outline_scenes.remove(&scene_id));
                if was_collapsed {
                    self.message = "Scene outline expanded".into();
                    self.refresh()?;
                } else {
                    let first_child = rows.iter().enumerate().skip(self.selected + 1).find_map(
                        |(index, candidate)| {
                            let is_child = match candidate {
                                OutlineRow::Scene(id) => placements.iter().any(|placement| {
                                    placement.scene_id == *id
                                        && placement.parent_scene_id == Some(scene_id)
                                }),
                                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                                    nodes.iter().any(|node| {
                                        node.id == *id && node.parent_scene_id == Some(scene_id)
                                    })
                                }
                                _ => false,
                            };
                            is_child.then_some(index)
                        },
                    );
                    if let Some(index) = first_child {
                        self.selected = index;
                        self.message = "Moved to first Scene child".into();
                    } else {
                        self.message = "Scene has no outline children".into();
                    }
                }
            } else if has_children {
                let focused_id = self.pane_states.focused_id();
                let pane = self
                    .pane_states
                    .get_mut(focused_id)
                    .ok_or_else(|| "focused Outline pane is no longer registered".to_owned())?;
                if pane.collapsed_outline_scenes.insert(scene_id) {
                    self.message = "Scene outline collapsed".into();
                    self.refresh()?;
                } else {
                    let parent_row = if let Some(parent) = record.parent_scene_id {
                        rows.iter()
                            .position(|candidate| *candidate == OutlineRow::Scene(parent))
                    } else if let Some(parent) = record.chapter_id {
                        rows.iter().position(|candidate| matches!(candidate,
                            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == parent))
                    } else {
                        rows.iter()
                            .position(|candidate| matches!(candidate, OutlineRow::Book(_)))
                    };
                    if let Some(index) = parent_row {
                        self.selected = index;
                        self.message = "Moved to parent outline item".into();
                    } else {
                        self.message = "Parent outline item is unavailable".into();
                    }
                }
            } else {
                let parent_row = if let Some(parent) = record.parent_scene_id {
                    rows.iter()
                        .position(|candidate| *candidate == OutlineRow::Scene(parent))
                } else if let Some(parent) = record.chapter_id {
                    rows.iter().position(|candidate| matches!(candidate,
                        OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == parent))
                } else {
                    rows.iter()
                        .position(|candidate| matches!(candidate, OutlineRow::Book(_)))
                };
                if let Some(index) = parent_row {
                    self.selected = index;
                    self.message = "Moved to parent outline item".into();
                } else {
                    self.message = "Scene has no visible parent".into();
                }
            }
            self.save_session()?;
            return Ok(());
        }
        if !expand {
            let is_direct_book_child = match &row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == *id)
                    .is_some_and(|node| node.parent_id.is_none()),
                OutlineRow::Scene(id) => {
                    let scene = self.app.get_scene(*id)?;
                    scene.chapter_id.is_none()
                        && scene.parent_scene_id.is_none()
                        && scene.position.is_some()
                }
                OutlineRow::ContentUnit(id) => self.app.get_content_unit(*id)?.parent_id.is_none(),
                OutlineRow::Book(_) => false,
            };
            let is_structural_container =
                matches!(row, OutlineRow::Section { .. } | OutlineRow::Chapter { .. });
            let is_already_collapsed = match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                    self.collapsed_outline_nodes.contains(&id)
                }
                _ => false,
            };
            if is_direct_book_child
                && (!is_structural_container || is_already_collapsed)
                && let Some(book_index) = rows
                    .iter()
                    .position(|candidate| matches!(candidate, OutlineRow::Book(_)))
            {
                self.selected = book_index;
                self.message = "Moved to Book root".into();
                self.save_session()?;
                return Ok(());
            }
        }
        let structural = matches!(row, OutlineRow::Section { .. } | OutlineRow::Chapter { .. });
        let current_node = match row {
            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => Some(id),
            OutlineRow::Scene(id) => self.app.get_scene(id)?.chapter_id,
            OutlineRow::ContentUnit(id) => self.app.get_content_unit(id)?.parent_id,
            OutlineRow::Book(_) => None,
        };
        if expand {
            if let Some(id) = current_node.filter(|_| structural)
                && self.collapsed_outline_nodes.remove(&id)
            {
                self.message = "Outline group expanded".into();
            } else {
                let parent = current_node.filter(|_| structural);
                let direct_child = rows.iter().enumerate().skip(self.selected + 1).find_map(
                    |(index, candidate)| {
                        let child_parent = match candidate {
                            OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => {
                                self.app
                                    .list_structural_nodes()
                                    .ok()?
                                    .into_iter()
                                    .find(|node| node.id == *id)?
                                    .parent_id
                            }
                            OutlineRow::Scene(id) => self.app.get_scene(*id).ok()?.chapter_id,
                            OutlineRow::ContentUnit(id) => {
                                self.app.get_content_unit(*id).ok()?.parent_id
                            }
                            OutlineRow::Book(_) => None,
                        };
                        (parent.is_some() && child_parent == parent).then_some(index)
                    },
                );
                if let Some(index) = direct_child {
                    self.selected = index;
                    self.message = "Moved to first child".into();
                } else {
                    self.message = "No child item to open".into();
                }
            }
        } else if structural
            && current_node.is_some_and(|id| !self.collapsed_outline_nodes.contains(&id))
        {
            let id = current_node.unwrap();
            self.collapsed_outline_nodes.insert(id);
            self.message = "Outline group collapsed".into();
        } else {
            let parent = match row {
                OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } => self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == id)
                    .and_then(|node| node.parent_id),
                OutlineRow::Scene(id) => self.app.get_scene(id)?.chapter_id,
                OutlineRow::ContentUnit(id) => self.app.get_content_unit(id)?.parent_id,
                OutlineRow::Book(_) => None,
            };
            if let Some(parent) = parent
                && let Some(index) = outline_rows(self).iter().position(|candidate| matches!(candidate,
                    OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == parent
                ))
            {
                self.selected = index;
                self.message = "Moved to parent".into();
            } else {
                self.message = "Already at the manuscript root".into();
            }
        }
        self.save_session()?;
        Ok(())
    }
    fn toggle_outline_inclusion(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let selected_structural_nodes = self
            .focused_registered_pane()
            .filter(|pane| {
                !pane.removed_structural_nodes_list
                    && !pane.removed_content_units_list
                    && !pane.removed_scenes_list
            })
            .map(|pane| pane.selected_structural_nodes.clone())
            .unwrap_or_default();
        let has_structural_selection = !selected_structural_nodes.is_empty();
        if !self.selected_scenes.is_empty() || !selected_structural_nodes.is_empty() {
            let mut scene_ids = self.selected_scenes.clone();
            let mut content_unit_ids = BTreeSet::new();
            if !selected_structural_nodes.is_empty() {
                let nodes = self.app.list_structural_nodes()?;
                let active_node_ids = nodes.iter().map(|node| node.id).collect::<BTreeSet<_>>();
                if let Some(missing) = selected_structural_nodes
                    .iter()
                    .find(|id| !active_node_ids.contains(id))
                {
                    self.message = format!(
                        "Selected outline item {missing} is no longer active · no inclusion changes made"
                    );
                    return Ok(());
                }
                let mut descendants = selected_structural_nodes;
                loop {
                    let before = descendants.len();
                    for node in &nodes {
                        if node
                            .parent_id
                            .is_some_and(|parent| descendants.contains(&parent))
                        {
                            descendants.insert(node.id);
                        }
                    }
                    if descendants.len() == before {
                        break;
                    }
                }
                content_unit_ids.extend(
                    self.app
                        .list_content_units(false)?
                        .into_iter()
                        .filter(|unit| {
                            unit.parent_id
                                .is_some_and(|parent| descendants.contains(&parent))
                        })
                        .map(|unit| unit.id),
                );
                scene_ids.extend(
                    self.app
                        .list_scenes(false)?
                        .into_iter()
                        .filter(|scene| {
                            scene
                                .chapter_id
                                .is_some_and(|parent| descendants.contains(&parent))
                        })
                        .map(|scene| scene.scene.id),
                );
            }
            let scenes = scene_ids.into_iter().collect::<Vec<_>>();
            let units = content_unit_ids.into_iter().collect::<Vec<_>>();
            if scenes.is_empty() && units.is_empty() {
                self.message = "Selected outline items contain no manuscript content".into();
                return Ok(());
            }
            let mut states = Vec::with_capacity(scenes.len() + units.len());
            for scene in &scenes {
                states.push(self.app.scene_is_included(*scene)?);
            }
            for unit in &units {
                states.push(self.app.content_unit_is_included(*unit)?);
            }
            let include = !states.iter().all(|included| *included);
            self.app
                .set_manuscript_inclusions(&units, &scenes, include)?;
            self.refresh()?;
            self.message = if !has_structural_selection && units.is_empty() {
                format!(
                    "{} {} selected scene{} · text and planning metadata retained",
                    if include { "Included" } else { "Excluded" },
                    scenes.len(),
                    if scenes.len() == 1 { "" } else { "s" }
                )
            } else {
                format!(
                    "{} selected outline content · {} Scene(s), {} prose document(s); manuscript text retained",
                    if include { "Included" } else { "Excluded" },
                    scenes.len(),
                    units.len()
                )
            };
            return Ok(());
        }
        let Some(row) = outline_rows(self).get(self.selected).cloned() else {
            self.message = "Select manuscript content to change publication inclusion".into();
            return Ok(());
        };
        match row {
            OutlineRow::Scene(scene) => {
                let included = self.app.scene_is_included(scene)?;
                self.app.set_scene_included(scene, !included)?;
                let title = self.app.get_scene(scene)?.scene.title;
                self.refresh()?;
                self.selected = outline_rows(self)
                    .iter()
                    .position(|row| *row == OutlineRow::Scene(scene))
                    .unwrap_or(self.selected);
                self.message = if included {
                    format!("Moved ‘{title}’ to Excluded · its text is retained")
                } else {
                    format!("Moved ‘{title}’ to Included")
                };
            }
            OutlineRow::ContentUnit(unit) => self.toggle_content_unit_inclusion(unit)?,
            OutlineRow::Book(_) => {
                self.message = "Select manuscript content to change publication inclusion".into();
            }
            OutlineRow::Chapter { id, .. } | OutlineRow::Section { id, .. } => {
                let nodes = self.app.list_structural_nodes()?;
                let mut descendants = BTreeSet::from([id]);
                loop {
                    let before = descendants.len();
                    for node in &nodes {
                        if node
                            .parent_id
                            .is_some_and(|parent| descendants.contains(&parent))
                        {
                            descendants.insert(node.id);
                        }
                    }
                    if before == descendants.len() {
                        break;
                    }
                }
                let units = self
                    .app
                    .list_content_units(false)?
                    .into_iter()
                    .filter(|unit| {
                        unit.parent_id
                            .is_some_and(|parent| descendants.contains(&parent))
                    })
                    .collect::<Vec<_>>();
                let scenes = self
                    .app
                    .list_scenes(false)?
                    .into_iter()
                    .filter(|scene| {
                        scene
                            .chapter_id
                            .is_some_and(|parent| descendants.contains(&parent))
                    })
                    .collect::<Vec<_>>();
                if units.is_empty() && scenes.is_empty() {
                    self.message = "This outline item has no manuscript content to include".into();
                    return Ok(());
                }
                let mut states = Vec::new();
                for unit in &units {
                    states.push(self.app.content_unit_is_included(unit.id)?);
                }
                for scene in &scenes {
                    states.push(self.app.scene_is_included(scene.scene.id)?);
                }
                let include = !states.iter().all(|included| *included);
                let sole_unit_title =
                    (units.len() == 1 && scenes.is_empty()).then(|| units[0].title.clone());
                self.app.set_manuscript_inclusions(
                    &units.iter().map(|unit| unit.id).collect::<Vec<_>>(),
                    &scenes
                        .iter()
                        .map(|scene| scene.scene.id)
                        .collect::<Vec<_>>(),
                    include,
                )?;
                self.refresh()?;
                self.message = match (include, sole_unit_title) {
                    (false, Some(title)) => {
                        format!("Moved ‘{title}’ to Excluded · its prose and metadata are retained")
                    }
                    (true, _) => {
                        "Included selected outline branch and its manuscript content".into()
                    }
                    (false, _) => {
                        "Excluded selected outline branch; all content is retained".into()
                    }
                };
            }
        }
        Ok(())
    }
    fn toggle_content_unit_inclusion(
        &mut self,
        unit: story_core::ContentUnitId,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let included = self.app.content_unit_is_included(unit)?;
        self.app.set_content_unit_included(unit, !included)?;
        let title = self.app.get_content_unit(unit)?.title;
        self.refresh()?;
        self.selected = outline_rows(self)
            .iter()
            .position(|row| *row == OutlineRow::ContentUnit(unit))
            .unwrap_or(self.selected);
        self.message = if included {
            format!("Moved ‘{title}’ to Excluded · its prose is retained")
        } else {
            format!("Moved ‘{title}’ to Included")
        };
        Ok(())
    }
    fn toggle_menu(&mut self) {
        self.pending_command_sequence = None;
        self.command_palette = None;
        self.recent_project_picker = None;
        if self.menu.take().is_some() {
            self.message = "Menu closed; editor focus restored".into();
        } else {
            self.menu = Some(MenuState {
                top: 0,
                selected: 0,
            });
            if self.editor_preferences.contextual_help {
                self.message = "Main menu · arrows navigate · Enter selects · Esc closes".into();
            }
            self.record_tutorial_action("menu");
        }
    }
    fn record_recent_command(&mut self, command_id: &str) {
        if command_id == "command.palette-open"
            || command_id == "menu.main"
            || command_id.starts_with("menu.")
            // Command-history persistence uses a durable atomic write (file
            // and directory fsync). Never put that synchronous convenience
            // write after a project lifecycle command: on a stalled journal
            // it can freeze the UI after Close Project has started its
            // cancellable background inspection, or after Save/Open/Quit has
            // otherwise completed its author-facing action.
            || matches!(
                command_id,
                "file.open-project"
                    | "file.close-project"
                    | "file.save"
                    | "file.save-as"
                    | "file.backup-archive"
                    | "file.restore-backup"
                    | "file.quit"
            )
        {
            return;
        }
        let mut recent_commands = match load_command_history(self.app.project_root()) {
            Ok(commands) => commands,
            Err(error) => {
                self.message = format!("Command ran; recent-command history unavailable: {error}");
                return;
            }
        };
        recent_commands.retain(|id| id != command_id);
        recent_commands.insert(0, command_id.to_owned());
        recent_commands.truncate(12);
        match save_command_history(self.app.project_root(), &recent_commands) {
            Ok(()) => {
                if let Some(palette) = self.command_palette.as_mut() {
                    palette.recent_commands.clone_from(&recent_commands);
                }
            }
            Err(error) => {
                self.message =
                    format!("Command ran; recent-command history was not saved: {error}");
            }
        }
    }

    fn handle_context_command_key(
        &mut self,
        key: KeyEvent,
        context: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let pending = self.pending_command_sequence.take();
        let had_pending = pending.is_some();
        let mut prefix = Vec::new();
        if let Some(pending) = pending
            && pending.context == context
            && (pending.started.elapsed() < KEY_SEQUENCE_TIMEOUT
                || (context == "menu"
                    && pending
                        .sequence
                        .first()
                        .is_some_and(|first| self.is_configured_opener_for_current_menu(*first))))
        {
            prefix = pending.sequence;
        }
        let sequence_key = match (context, key.code, key.modifiers) {
            ("menu", KeyCode::Char(character), KeyModifiers::SHIFT)
                if character.is_ascii_alphabetic() && !prefix.is_empty() =>
            {
                let unshifted = KeyEvent::new(
                    KeyCode::Char(character.to_ascii_lowercase()),
                    KeyModifiers::NONE,
                );
                let mut exact = prefix.clone();
                exact.push(key);
                let mut fallback = prefix.clone();
                fallback.push(unshifted);
                if !self.context_command_bindings.iter().any(|binding| {
                    binding.context == context
                        && key_sequence_starts_with(&binding.sequence, &exact)
                }) && self.context_command_bindings.iter().any(|binding| {
                    binding.context == context
                        && key_sequence_starts_with(&binding.sequence, &fallback)
                }) {
                    unshifted
                } else {
                    key
                }
            }
            _ => key,
        };
        prefix.push(sequence_key);
        let candidates = self
            .context_command_bindings
            .iter()
            .filter(|binding| {
                binding.context == context && key_sequence_starts_with(&binding.sequence, &prefix)
            })
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return if had_pending {
                self.handle_context_command_key(key, context)
            } else {
                Ok(false)
            };
        }
        if let Some(binding) = candidates
            .iter()
            .find(|binding| key_sequences_equal(&binding.sequence, &prefix))
        {
            let command_id = binding.command_id.clone();
            let menu_bridge = context == "menu"
                && prefix.len() > 1
                && self.is_configured_opener_for_current_menu(prefix[0]);
            if menu_bridge {
                if let Some(index) = self
                    .menu_visible_entries()
                    .iter()
                    .position(|command| command.id == command_id)
                {
                    if let Some(menu) = self.menu.as_mut() {
                        menu.selected = index;
                    }
                    return self
                        .handle_menu_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))
                        .map(|()| true);
                }
                self.message = "That command is not available in this menu".into();
                return Ok(true);
            }
            self.message.clear();
            self.dispatch_registered_command_id(&command_id)?;
            diagnostics::handler("contextual-command-binding", "handle_context_command_key");
            return Ok(true);
        }
        self.pending_command_sequence = Some(PendingCommandSequence {
            context: context.to_owned(),
            sequence: prefix,
            started: Instant::now(),
        });
        self.message = format!(
            "Key sequence pending for {context} · next chord within {} ms; Esc cancels",
            KEY_SEQUENCE_TIMEOUT.as_millis()
        );
        Ok(true)
    }

    fn dispatch_registered(
        &mut self,
        action: CommandAction,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.dispatch_registered_with_args(action, None)
    }
    fn open_command_palette(&mut self, view_only: bool) {
        self.menu = None;
        let recent_commands = match load_command_history(self.app.project_root()) {
            Ok(commands) => commands,
            Err(error) => {
                self.message = format!("Recent commands unavailable: {error}");
                Vec::new()
            }
        };
        self.command_palette = Some(CommandPaletteState {
            query: String::new(),
            selected: 0,
            recent_commands,
            exclude_command_id: None,
            view_only,
            buffer_only: false,
            buffer_choices: Vec::new(),
        });
        if self.message.is_empty() || !self.message.starts_with("Recent commands unavailable") {
            self.message = if view_only {
                "Switch View · search open and available views · Enter selects · Esc returns".into()
            } else {
                "Search commands · recent commands appear first".into()
            };
        }
    }
    fn prompt_for_registered_command(
        &mut self,
        command: CommandSpec,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.hidden_command_prefix_len = None;
        if command.id == "compile.configuration" {
            return self.open_compile_configurations();
        }
        match command.action {
            CommandAction::CreateSection => {
                self.mode = Some('P');
                self.prompt.clear();
                self.message =
                    "New section · enter a title · Enter creates it at the selected outline location · Esc cancels".into();
                return Ok(());
            }
            CommandAction::CreateChapter => {
                self.mode = Some('H');
                self.prompt.clear();
                self.message = "New chapter · enter a title · Enter creates it at the selected outline location · Esc cancels".into();
                return Ok(());
            }
            CommandAction::EditPictureAltText => {
                self.start_picture_alt_text_edit();
                return Ok(());
            }
            CommandAction::ReplacePicture => {
                self.start_picture_replacement()?;
                return Ok(());
            }
            _ => {}
        }
        if command.id == "scene.subchapter" {
            self.execute_legacy_palette_command("subchapter")?;
            return Ok(());
        }
        let prefix = command
            .palette_prefix
            .or_else(|| command.palette_aliases.first().copied())
            .ok_or("argument command has no command-palette invocation")?;
        self.mode = Some(':');
        self.prompt = format!("{prefix} ");
        self.hidden_command_prefix_len = Some(self.prompt.len());
        self.message = format!(
            "{} · enter the requested details · Enter runs · Esc cancels",
            command.description
        );
        Ok(())
    }
    fn command(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let outline_detail_context = self
            .focused_registered_pane()
            .filter(|pane| pane.workspace == Workspace::Outline)
            .map(|pane| (pane.outline_detail_focused, pane.outline_detail_field));
        let mode = self.mode.take();
        if mode == Some('Y') {
            self.prompt_history.finish();
        }
        let prompt = std::mem::take(&mut self.prompt);
        let cmd = if mode == Some('Y') {
            prompt
        } else {
            prompt.trim().to_owned()
        };
        self.hidden_command_prefix_len = None;
        if mode == Some('E')
            && let Some(mut pending) = self.pending_publication_replacement.take()
        {
            match pending.stage {
                PublicationReplacementInputStage::Pattern => {
                    if cmd.trim().is_empty() {
                        self.pending_publication_replacement = Some(pending);
                        self.mode = Some('E');
                        self.message =
                            "Find pattern cannot be empty · enter a pattern or Esc cancels".into();
                        return Ok(());
                    }
                    pending.rule.pattern = cmd;
                    pending.stage = PublicationReplacementInputStage::Replacement;
                    self.prompt = pending.rule.replacement.clone();
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.prompt_selection_anchor = None;
                    self.mode = Some('E');
                    self.message =
                        "Enter replacement text · Enter saves this rule · Esc cancels".into();
                    self.pending_publication_replacement = Some(pending);
                    return Ok(());
                }
                PublicationReplacementInputStage::Replacement => {
                    pending.rule.replacement = cmd;
                    let mut recipe = self.app.get_compile_configuration(&pending.profile)?;
                    if let Some(index) = pending.existing_index {
                        if index >= recipe.presentation.replacement_rules.len() {
                            self.message =
                                "Publication rule changed elsewhere · no update was saved".into();
                            return Ok(());
                        }
                        recipe.presentation.replacement_rules[index] = pending.rule;
                    } else {
                        recipe.presentation.replacement_rules.push(pending.rule);
                    }
                    if let Err(error) = self
                        .app
                        .update_compile_configuration(&pending.profile, &recipe)
                    {
                        self.message = format!("Publication replacement was not saved: {error}");
                        self.open_publication_replacement_manager(&pending.profile)?;
                        return Ok(());
                    }
                    self.open_publication_replacement_manager(&pending.profile)?;
                    self.message = format!(
                        "Publication replacement saved in {} · source manuscript unchanged",
                        pending.profile
                    );
                    return Ok(());
                }
            }
        }
        if mode == Some('i') {
            self.set_picture_alt_text(&cmd);
            return Ok(());
        }
        if mode == Some('t') {
            match parse_table_dimensions(&cmd) {
                Ok((rows, columns)) => self.insert_table_with_dimensions(rows, columns)?,
                Err(error) => {
                    self.mode = Some('t');
                    self.prompt = cmd;
                    self.prompt_cursor = grapheme_count(&self.prompt);
                    self.message = format!("{error} · table unchanged");
                }
            }
            return Ok(());
        }
        if mode == Some('G') {
            self.finish_group_outline_items(&cmd)?;
            return Ok(());
        }
        if mode == Some('#') {
            match cmd.to_ascii_uppercase().as_str() {
                "MERGE" => self.confirm_merge_selected_scenes(false)?,
                "KEEP FIRST" => self.confirm_merge_selected_scenes(true)?,
                _ => {
                    self.mode = Some('#');
                    self.prompt = cmd;
                    self.prompt_cursor = self.prompt.len();
                    self.message =
                        "Merge cancelled · enter MERGE or KEEP FIRST to confirm, or press Esc"
                            .into();
                }
            }
            return Ok(());
        }
        if mode == Some('S') {
            if cmd.trim().is_empty() {
                self.mode = Some('S');
                self.prompt = cmd;
                self.prompt_cursor = self.prompt.len();
                self.message =
                    "Scene not split · enter a title for the new Scene or press Esc to cancel"
                        .into();
                return Ok(());
            }
            let Some(pending) = self.pending_scene_split.take() else {
                self.message = "Scene split cancelled · no pending document operation".into();
                return Ok(());
            };
            let result = self.app.split_scene_document(
                pending.scene_id,
                &pending.expected_hash,
                pending.split_byte,
                &cmd,
                &pending.prefix,
                &pending.suffix,
            );
            let (created, prefix_hash, _suffix_hash) = match result {
                Ok(result) => result,
                Err(error) => {
                    self.pending_scene_split = Some(pending);
                    self.mode = Some('S');
                    self.prompt = cmd;
                    self.prompt_cursor = self.prompt.len();
                    self.message =
                        format!("Scene was not split: {error} · correct the title or cancel");
                    return Ok(());
                }
            };
            let source_buffer_id = format!("scene:{}", pending.scene_id);
            let prefix_lines = manuscript_editor_lines(&pending.prefix);
            if let Some(buffer) = self.editor.get_buffer_mut(&source_buffer_id) {
                buffer.replace_lines(prefix_lines.clone());
                buffer.undo_stack.clear();
                buffer.redo_stack.clear();
            }
            self.editor.mark_saved(&source_buffer_id, prefix_hash);
            let final_row = prefix_lines.len().saturating_sub(1);
            let final_column = prefix_lines
                .last()
                .map(|line| line.graphemes(true).count())
                .unwrap_or(0);
            for pane in &mut self.pane_states.panes {
                if pane.source_key == source_buffer_id {
                    pane.cursor = (final_row, final_column);
                    pane.editor_selection = None;
                    pane.selection_anchor = None;
                    pane.text_selection_anchor = None;
                    pane.scroll = pane.scroll.min(final_row);
                }
            }
            self.refresh()?;
            self.open_scene(created)?;
            self.mode = None;
            self.prompt.clear();
            self.prompt_selection_anchor = None;
            self.message = format!(
                "Split Scene into two adjacent documents · created “{}”",
                cmd.trim()
            );
            return Ok(());
        }
        if mode == Some('Y') {
            if self.workspace == Workspace::Characters
                && self
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused)
            {
                return self.save_focused_character_detail_text(&cmd);
            }
            if self.pending_scene_custom_field.is_some() {
                return self.save_pending_long_custom_field(&cmd);
            }
            let synopsis = if cmd.trim().is_empty() {
                String::new()
            } else {
                cmd
            };
            if self.workspace == Workspace::Outline && !self.selected_scenes.is_empty() {
                let scenes = self.selected_scenes.iter().copied().collect::<Vec<_>>();
                self.app.update_scene_synopses(&scenes, &synopsis)?;
                self.refresh()?;
                if let Some(scene_id) = scenes.first().copied() {
                    self.select_scene_in_current_outliner(scene_id);
                }
                self.message = format!("Saved synopsis for {} selected scenes", scenes.len());
                self.prompt_selection_anchor = None;
                return Ok(());
            }
            if let Some(scene_id) = selected_scene_for_focused_pane(self) {
                let mut scene = self.app.get_scene(scene_id)?.scene;
                scene.synopsis = synopsis;
                self.app.update_scene_metadata(&scene)?;
                self.refresh()?;
                self.select_scene_in_current_outliner(scene_id);
                if let Some(pane) = self
                    .focused_registered_pane_mut()
                    .filter(|pane| pane.workspace == Workspace::Outline)
                {
                    pane.outline_detail_focused = true;
                    pane.outline_detail_field =
                        outline_detail_context.map(|(_, field)| field).unwrap_or(5);
                }
                self.message = format!("Saved synopsis for ‘{}’", scene.title);
            } else if let Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) =
                outline_rows(self).get(self.selected).cloned()
            {
                let node = self
                    .app
                    .list_structural_nodes()?
                    .into_iter()
                    .find(|node| node.id == id)
                    .ok_or("selected outline item is no longer available")?;
                self.app.update_structural_node_synopsis(id, &synopsis)?;
                self.refresh()?;
                if let Some(pane) = self
                    .focused_registered_pane_mut()
                    .filter(|pane| pane.workspace == Workspace::Outline)
                {
                    pane.outline_detail_focused = true;
                    pane.outline_detail_field =
                        outline_detail_context.map(|(_, field)| field).unwrap_or(2);
                }
                self.message = format!("Saved synopsis for ‘{}’", node.title);
            } else {
                self.message =
                    "Synopsis was not saved because its outline item is unavailable".into();
            }
            self.prompt_selection_anchor = None;
            return Ok(());
        }
        if matches!(mode, Some('A' | 'G' | 'O'))
            && self.workspace == Workspace::Outline
            && !self.selected_scenes.is_empty()
        {
            let scenes = self.selected_scenes.iter().copied().collect::<Vec<_>>();
            let field = match mode {
                Some('A') => "purpose",
                Some('G') => "goal",
                Some('O') => "outcome",
                _ => unreachable!(),
            };
            let result = match field {
                "purpose" => self.app.update_scene_purposes(&scenes, &cmd),
                "goal" => self.app.update_scene_goals(&scenes, &cmd),
                "outcome" => self.app.update_scene_outcomes(&scenes, &cmd),
                _ => unreachable!(),
            };
            match result {
                Ok(()) => {
                    self.refresh()?;
                    self.message = format!("Saved {field} for {} selected scenes", scenes.len());
                }
                Err(error) => {
                    self.message = format!("{field} was not changed for selected scenes: {error}");
                }
            }
            return Ok(());
        }
        if mode == Some('Q')
            && !self.selected_scenes.is_empty()
            && self.workspace == Workspace::Outline
        {
            let target = match cmd.trim() {
                "" => None,
                value => match value.parse::<u64>() {
                    Ok(words) => Some(words),
                    Err(_) => {
                        self.mode = Some('Q');
                        self.prompt = cmd;
                        self.prompt_cursor = grapheme_count(&self.prompt);
                        self.message =
                            "Planned words must be a non-negative whole number; unchanged".into();
                        return Ok(());
                    }
                },
            };
            let scenes = self.selected_scenes.iter().copied().collect::<Vec<_>>();
            match self.app.update_scene_target_words(&scenes, target) {
                Ok(()) => {
                    self.refresh()?;
                    self.message = target.map_or_else(
                        || format!("Cleared planned words for {} selected scenes", scenes.len()),
                        |words| {
                            format!(
                                "Set planned words to {words} for {} selected scenes",
                                scenes.len()
                            )
                        },
                    );
                }
                Err(error) => {
                    self.message =
                        format!("Planned words were not changed for the selected scenes: {error}");
                }
            }
            return Ok(());
        }
        if mode == Some('Q')
            && self.workspace == Workspace::Outline
            && self
                .focused_registered_pane()
                .filter(|pane| pane.workspace == Workspace::Outline)
                .and_then(|pane| {
                    outline_rows_for_pane(self, pane)
                        .get(pane.selected)
                        .cloned()
                })
                .or_else(|| outline_rows(self).get(self.selected).cloned())
                .is_some_and(|row| !matches!(row, OutlineRow::Scene(_)))
        {
            let target = match cmd.trim() {
                "" => None,
                value => match value.parse::<u64>() {
                    Ok(words) => Some(words),
                    Err(_) => {
                        self.mode = Some('Q');
                        self.prompt = cmd;
                        self.prompt_cursor = grapheme_count(&self.prompt);
                        self.message =
                            "Planned words must be a non-negative whole number; unchanged".into();
                        return Ok(());
                    }
                },
            };
            let selected_row = self
                .focused_registered_pane()
                .filter(|pane| pane.workspace == Workspace::Outline)
                .and_then(|pane| {
                    outline_rows_for_pane(self, pane)
                        .get(pane.selected)
                        .cloned()
                })
                .or_else(|| outline_rows(self).get(self.selected).cloned());
            if let Some(OutlineRow::Book(id)) = selected_row.clone() {
                self.app
                    .set_word_budget_target(story_core::WordBudgetOwner::Book(id), target)?;
                self.refresh()?;
                self.message = target.map_or_else(
                    || "Cleared Book word target".into(),
                    |words| format!("Book word target set to {words}"),
                );
                return Ok(());
            }
            let Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) =
                selected_row
            else {
                self.message =
                    "Planned words were not saved because the outline item is unavailable".into();
                return Ok(());
            };
            let title = self
                .app
                .list_structural_nodes()?
                .into_iter()
                .find(|node| node.id == id)
                .map(|node| node.title)
                .unwrap_or_else(|| "selected item".into());
            self.app.update_structural_node_target_words(id, target)?;
            self.refresh()?;
            self.message = target.map_or_else(
                || format!("Cleared planned words for ‘{title}’"),
                |words| format!("Planned words for ‘{title}’ set to {words}"),
            );
            return Ok(());
        }
        if mode == Some('v') {
            let result = if cmd.is_empty() {
                Err("enter a view name, or press Esc to cancel".into())
            } else {
                self.save_named_outliner_view(&cmd)
                    .map(|()| format!("Saved Outliner view “{}”", cmd.trim()))
            };
            self.message = match result {
                Ok(message) => message,
                Err(error) => format!("Outliner view was not saved: {error}"),
            };
            return Ok(());
        }
        if mode == Some('g') {
            if cmd.is_empty() {
                self.message = "Enter a name for the scene query; no query was saved".into();
            } else {
                self.open_save_scene_query_filter_picker(&cmd)?;
            }
            return Ok(());
        }
        if mode == Some('a') {
            if self.pending_scene_query_name.is_none() {
                self.message = "Scene-query creation expired · no query was saved".into();
                return Ok(());
            }
            if cmd.trim().is_empty() {
                self.mode = Some('a');
                self.message = if self.pending_scene_query_custom_field.is_some() {
                    "Enter a value for the selected custom metadata field · no query was saved"
                        .into()
                } else {
                    "Enter non-empty text to find in scenes · no query was saved".into()
                };
            } else {
                let filter = if let Some(field_id) = self.pending_scene_query_custom_field {
                    let Some(definition) = self
                        .app
                        .list_custom_field_definitions()?
                        .into_iter()
                        .find(|field| field.id == field_id)
                    else {
                        self.pending_scene_query_custom_field = None;
                        self.message =
                            "The selected metadata field no longer exists · no query was saved"
                                .into();
                        return Ok(());
                    };
                    match definition.field_type {
                        story_core::FieldType::Text
                        | story_core::FieldType::LongText
                        | story_core::FieldType::DateTime => {
                            story_core::SceneQueryFilter::CustomMetadataTextContains {
                                field_id,
                                text: cmd.trim().to_owned(),
                            }
                        }
                        story_core::FieldType::Enum => {
                            let value = match custom_field_value_from_input(
                                self,
                                &definition,
                                cmd.trim(),
                            ) {
                                Ok(value) => value,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid choice for ‘{}’: {error} · try again or Esc to cancel",
                                        definition.name
                                    );
                                    return Ok(());
                                }
                            };
                            story_core::SceneQueryFilter::CustomMetadataEquals { field_id, value }
                        }
                        story_core::FieldType::Integer | story_core::FieldType::Decimal => {
                            let (comparison, operand) = match parse_custom_numeric_query_operand(
                                cmd.trim(),
                            ) {
                                Ok(parsed) => parsed,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid numeric query: {error} · try again or Esc to cancel"
                                    );
                                    return Ok(());
                                }
                            };
                            let value = match custom_field_value_from_input(
                                self,
                                &definition,
                                operand,
                            ) {
                                Ok(value) => value,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid value for ‘{}’: {error} · try again or Esc to cancel",
                                        definition.name
                                    );
                                    return Ok(());
                                }
                            };
                            story_core::SceneQueryFilter::CustomMetadataNumberCompare {
                                field_id,
                                comparison,
                                value,
                            }
                        }
                        _ => {
                            let value = match custom_field_value_from_input(
                                self,
                                &definition,
                                cmd.trim(),
                            ) {
                                Ok(value) => value,
                                Err(error) => {
                                    self.mode = Some('a');
                                    self.message = format!(
                                        "Invalid value for ‘{}’: {error} · try again or Esc to cancel",
                                        definition.name
                                    );
                                    return Ok(());
                                }
                            };
                            story_core::SceneQueryFilter::CustomMetadataEquals { field_id, value }
                        }
                    }
                } else {
                    story_core::SceneQueryFilter::TextContains(cmd.trim().to_owned())
                };
                self.finish_save_scene_query(filter)?;
            }
            return Ok(());
        }
        if matches!(mode, Some('L' | 'l')) {
            let result = if cmd.is_empty() {
                Err("Enter a layout name, or press Esc to cancel".into())
            } else if mode == Some('L') {
                self.save_named_window_layout(&cmd)
                    .map(|()| format!("Saved window layout “{}”", cmd.trim()))
            } else {
                self.load_named_window_layout(&cmd)
                    .map(|()| format!("Loaded window layout “{}”", cmd.trim()))
            };
            self.message = match result {
                Ok(message) => message,
                Err(error) => format!("Window layout was not changed: {error}"),
            };
            return Ok(());
        }
        if mode == Some('Z') {
            return self.apply_selected_spelling_replacement(&cmd);
        }
        if mode == Some('D') {
            return self.handle_scene_custom_field_definition_input(&cmd);
        }
        if mode == Some('E') {
            if self.pending_semantic_index_entry.is_some() {
                return self.save_semantic_index_entry(&cmd);
            }
            if self.pending_scene_association_creation.is_some() {
                return self.finish_scene_association_creation(&cmd);
            }
            if let Some(field) = self.pending_book_publication_field.take() {
                if field == BookPublicationField::QuickCompileFormat {
                    let Some(format) = story_document::CompileFormat::parse(cmd.trim()) else {
                        self.pending_book_publication_field = Some(field);
                        self.mode = Some('E');
                        self.prompt = cmd;
                        self.message = "Unsupported Compile format · enter EPUB, DOCX, Markdown, or another supported format; no setting changed".into();
                        return Ok(());
                    };
                    self.app
                        .set_project_setting("quick_compile_format", format.extension())?;
                    if let Some(pane) = self.pane_states.get_mut(self.pane_states.focused_id()) {
                        pane.outline_detail_focused = true;
                        pane.outline_detail_field = 4;
                    }
                    self.refresh()?;
                    self.message = format!("Quick Compile format set to {}", format.extension());
                    self.save_session()?;
                    return Ok(());
                }
                let mut project = self.app.get_project()?;
                match field {
                    BookPublicationField::Title if cmd.trim().is_empty() => {
                        self.pending_book_publication_field = Some(field);
                        self.mode = Some('E');
                        self.prompt = cmd;
                        self.message =
                            "Book title cannot be empty · enter a title or Esc to cancel".into();
                        return Ok(());
                    }
                    BookPublicationField::Title => project.title = cmd.trim().to_owned(),
                    BookPublicationField::Author => project.author = cmd.trim().to_owned(),
                    BookPublicationField::Genre => project.genre = cmd.trim().to_owned(),
                    BookPublicationField::QuickCompileFormat => unreachable!("handled above"),
                }
                if let Err(error) = self.app.update_project_publication_details(
                    &project.title,
                    &project.author,
                    &project.genre,
                ) {
                    self.pending_book_publication_field = Some(field);
                    self.mode = Some('E');
                    self.prompt = cmd;
                    self.message =
                        format!("Book details were not saved: {error} · correct and retry");
                    return Ok(());
                }
                let (detail_field, label) = match field {
                    BookPublicationField::Title => (0, "title"),
                    BookPublicationField::Author => (1, "author"),
                    BookPublicationField::Genre => (2, "genre"),
                    BookPublicationField::QuickCompileFormat => unreachable!("handled above"),
                };
                let focused_id = self.pane_states.focused_id();
                if let Some(pane) = self.pane_states.get_mut(focused_id) {
                    pane.outline_detail_focused = true;
                    pane.outline_detail_field = detail_field;
                }
                self.refresh()?;
                self.message = format!("Book {label} saved");
                self.save_session()?;
                return Ok(());
            }
            if let Some((owner, field_id)) = self.pending_owner_custom_field {
                let definition = self
                    .app
                    .custom_field_values_for_owner(owner)?
                    .into_iter()
                    .find(|(definition, _)| definition.id == field_id)
                    .map(|(definition, _)| definition);
                let Some(definition) = definition else {
                    self.pending_owner_custom_field = None;
                    self.message =
                        "Custom metadata field is no longer available · unchanged".into();
                    return Ok(());
                };
                let value = match custom_field_value_from_input(self, &definition, &cmd) {
                    Ok(value) => value,
                    Err(error) => {
                        self.pending_owner_custom_field = Some((owner, field_id));
                        self.mode = Some('E');
                        self.prompt = cmd;
                        self.message = format!("{} · correct the value and press Enter", error);
                        return Ok(());
                    }
                };
                if let Err(error) = self.app.set_custom_field_for_owner(owner, field_id, &value) {
                    self.pending_owner_custom_field = Some((owner, field_id));
                    self.mode = Some('E');
                    self.prompt = cmd;
                    self.message = format!("Value was not saved: {error} · correct it and retry");
                    return Ok(());
                }
                self.pending_owner_custom_field = None;
                self.refresh()?;
                self.message = format!("{} saved", definition.name);
                return Ok(());
            }
            let Some((scene_id, field_id)) = self.pending_scene_custom_field else {
                self.message = "Custom metadata editor expired · no value changed".into();
                return Ok(());
            };
            let definition = match self.app.scene_custom_field_values(scene_id).map(|fields| {
                fields
                    .into_iter()
                    .find(|(definition, _)| definition.id == field_id)
                    .map(|(definition, _)| definition)
            }) {
                Ok(Some(definition)) => definition,
                Ok(None) => {
                    self.pending_scene_custom_field = None;
                    self.message =
                        "Custom metadata field is no longer available · no value changed".into();
                    return Ok(());
                }
                Err(error) => {
                    self.pending_scene_custom_field = None;
                    self.message = format!("Custom metadata was not saved: {error}");
                    return Ok(());
                }
            };
            let value = match custom_field_value_from_input(self, &definition, &cmd) {
                Ok(value) => value,
                Err(error) => {
                    self.pending_scene_custom_field = Some((scene_id, field_id));
                    self.mode = Some('E');
                    self.prompt = cmd;
                    self.message = format!("{} · correct the value and press Enter", error);
                    return Ok(());
                }
            };
            let targets = if self.pending_scene_custom_field_targets.is_empty() {
                vec![scene_id]
            } else {
                self.pending_scene_custom_field_targets.clone()
            };
            if let Err(error) = self
                .app
                .set_custom_field_for_scenes(&targets, field_id, &value)
            {
                self.pending_scene_custom_field = Some((scene_id, field_id));
                self.mode = Some('E');
                self.prompt = cmd;
                self.message = format!("Value was not saved: {error} · correct it and retry");
                return Ok(());
            }
            self.pending_scene_custom_field = None;
            self.pending_scene_custom_field_targets.clear();
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.message = if targets.len() == 1 {
                format!("{} saved", definition.name)
            } else {
                format!(
                    "{} saved for {} selected scenes",
                    definition.name,
                    targets.len()
                )
            };
            return Ok(());
        }
        if mode == Some('H') {
            if cmd.is_empty() {
                self.message = "Chapter not created · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            self.create_empty_chapter_at_selection(&cmd)?;
            return Ok(());
        }
        if mode == Some('P') {
            let title = cmd.trim();
            if title.is_empty() {
                self.message = "Section not created · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            self.create_section_at_selection(title)?;
            return Ok(());
        }
        if mode == Some('h') {
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                if cmd.is_empty() {
                    return Err("Chapter not created · enter a title or press Esc to cancel".into());
                }
                if focused_outline_row(self)
                    .or_else(|| outline_rows(self).get(self.selected).cloned())
                    .is_none()
                {
                    return Err("Select an outline item before adding a chapter".into());
                }
                self.create_empty_chapter_at_selection(&cmd)?;
                Ok(())
            })();
            if let Err(error) = result {
                self.message = error.to_string();
            }
            return Ok(());
        }
        if mode == Some('N') {
            if cmd.is_empty() {
                self.message = "Scene not created · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let (return_workspace, selected_card_chapter, selected_outline_row) = self
                .focused_registered_pane()
                .map(|pane| {
                    (
                        pane.workspace,
                        pane.selected_card_chapter,
                        (pane.workspace == Workspace::Outline)
                            .then(|| {
                                outline_rows_for_pane(self, pane)
                                    .get(pane.selected)
                                    .cloned()
                            })
                            .flatten(),
                    )
                })
                .unwrap_or((self.workspace, self.selected_card_chapter, None));
            let selected_scene = match (return_workspace, selected_outline_row.as_ref()) {
                (Workspace::Outline, Some(OutlineRow::Scene(id))) => Some(*id),
                (Workspace::Cards, _) => None,
                _ => selected_scene_for_focused_pane(self),
            };
            let mut selected_scene_anchor = selected_scene;
            if let Some(mut scene_id) = selected_scene_anchor {
                let mut scene = self.app.get_scene(scene_id)?;
                let mut visited = BTreeSet::new();
                while let Some(parent_scene) = scene.parent_scene_id {
                    if !visited.insert(scene_id) {
                        return Err("cannot insert a Scene from a cyclic Scene hierarchy".into());
                    }
                    scene_id = parent_scene;
                    scene = self.app.get_scene(scene_id)?;
                }
                selected_scene_anchor = Some(scene_id);
            }
            let selected_parent = match return_workspace {
                Workspace::Cards => selected_card_chapter.map(|(chapter, _)| chapter),
                Workspace::Outline => match selected_outline_row.as_ref() {
                    Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => {
                        Some(*id)
                    }
                    Some(OutlineRow::Scene(_)) => {
                        selected_scene_anchor.and_then(|id| self.app.get_scene(id).ok()?.chapter_id)
                    }
                    _ => None,
                },
                _ => selected_scene_anchor
                    .and_then(|scene| self.app.get_scene(scene).ok()?.chapter_id),
            };
            let selected_root_position = if let Some(id) = selected_scene_anchor {
                let scene = self.app.get_scene(id)?;
                if scene.chapter_id.is_none() && scene.position.is_some() {
                    Some(self.mixed_outline_position_after(
                        OutlineDestination::Book,
                        MixedOutlineSibling::Scene(id),
                    )?)
                } else {
                    None
                }
            } else if matches!(selected_outline_row, Some(OutlineRow::Book(_))) {
                Some(
                    self.app
                        .next_outline_item_position(story_storage::OutlineParent::Book)?,
                )
            } else {
                None
            };
            let created = if let Some(parent_scene) = selected_scene {
                let position =
                    self.next_mixed_outline_position(OutlineDestination::Scene(parent_scene))?;
                self.app
                    .create_scene_under_scene(parent_scene, &cmd, position)
            } else if let Some(parent) = selected_parent {
                let position = if let Some(anchor) = selected_scene_anchor.filter(|anchor| {
                    self.app
                        .get_scene(*anchor)
                        .is_ok_and(|scene| scene.chapter_id == Some(parent))
                }) {
                    self.mixed_outline_position_after(
                        OutlineDestination::Structural(parent),
                        MixedOutlineSibling::Scene(anchor),
                    )?
                } else {
                    self.app.next_outline_item_position(
                        story_storage::OutlineParent::Structural(parent),
                    )?
                };
                self.app.create_scene(parent, &cmd, position)
            } else if let Some(position) = selected_root_position {
                self.app.create_book_scene(&cmd, position)
            } else {
                self.app.create_unplaced_scene(&cmd)
            };
            match created {
                Ok(scene) => {
                    self.selected_card_chapter = None;
                    self.refresh()?;
                    self.workspace = if return_workspace == Workspace::Outline {
                        Workspace::Outline
                    } else {
                        Workspace::Cards
                    };
                    if return_workspace == Workspace::Outline
                        && let Some(parent) = selected_parent
                    {
                        self.reveal_outline_destination(OutlineDestination::Structural(parent))?;
                    }
                    self.select_scene_in_current_outliner(scene);
                    self.message = if let Some(parent) = selected_parent {
                        let parent_title = self
                            .app
                            .list_structural_nodes()?
                            .into_iter()
                            .find(|node| node.id == parent)
                            .map(|node| node.title)
                            .unwrap_or_else(|| "selected outline item".into());
                        format!("Created “{cmd}” in {parent_title}")
                    } else if selected_scene.is_some() {
                        let parent_title = selected_scene
                            .and_then(|parent| self.app.get_scene(parent).ok())
                            .map(|scene| scene.scene.title)
                            .unwrap_or_else(|| "selected Scene".into());
                        format!("Created “{cmd}” beneath Scene “{parent_title}”")
                    } else if selected_root_position.is_some() {
                        format!("Created “{cmd}” directly in the Book outline")
                    } else {
                        format!("Created “{cmd}” as Included · unplaced")
                    };
                }
                Err(error) => self.message = format!("Could not create scene: {error}"),
            }
            return Ok(());
        }
        if mode == Some('J') {
            if cmd.trim().is_empty() {
                self.message =
                    "Heading title unchanged · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let card_chapter = (self.workspace == Workspace::Cards)
                .then_some(self.selected_card_chapter)
                .flatten();
            let node_id = match card_chapter {
                Some((id, _)) => id,
                None => match outline_rows(self).get(self.selected) {
                    Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => *id,
                    _ => {
                        self.message = "Select a section or chapter in Outline first".into();
                        return Ok(());
                    }
                },
            };
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                self.app.rename_structural_node(node_id, &cmd)?;
                self.refresh()?;
                if self.workspace == Workspace::Cards {
                    self.selected_card_chapter = Some((node_id, card_chapter.unwrap().1));
                    self.message = format!("Renamed chapter to “{cmd}”");
                } else {
                    self.selected = outline_rows(self)
                        .iter()
                        .position(|row| {
                            matches!(row, OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. } if *id == node_id)
                        })
                        .unwrap_or(0);
                    self.message = format!("Renamed heading to “{cmd}”");
                }
                Ok(())
            })();
            if let Err(error) = result {
                self.message = format!("Heading was not renamed: {error}");
            }
            return Ok(());
        }
        if mode == Some('U') {
            if cmd.trim().is_empty() {
                self.message =
                    "Document title unchanged · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let Some(OutlineRow::ContentUnit(id)) = outline_rows(self).get(self.selected).cloned()
            else {
                self.message =
                    "Selected document is no longer available · nothing was renamed".into();
                return Ok(());
            };
            self.app.rename_content_unit(id, cmd.trim())?;
            self.refresh()?;
            self.selected = outline_rows(self)
                .iter()
                .position(|row| *row == OutlineRow::ContentUnit(id))
                .unwrap_or(0);
            self.message = format!("Renamed document to ‘{}’", cmd.trim());
            return Ok(());
        }
        if mode == Some('I') {
            let Some(scene_id) = selected_scene_for_workspace(self) else {
                self.message = "Select a scene in the Outline first · chronology unchanged".into();
                return Ok(());
            };
            let Some((start, end)) = cmd.split_once('|') else {
                self.message = "Enter start | end; chronology unchanged".into();
                return Ok(());
            };
            let origin = self.app.chronology_preferences()?.calendar_origin;
            let (start, end) = match (
                parse_book_story_time(start.trim(), origin),
                parse_book_story_time(end.trim(), origin),
            ) {
                (Ok(start), Ok(end)) => (start, end),
                (Err(error), _) | (_, Err(error)) => {
                    self.message = format!("Chronology unchanged: {error}");
                    return Ok(());
                }
            };
            self.app.update_scene_story_time(scene_id, start, end)?;
            self.refresh()?;
            self.select_scene_in_current_outliner(scene_id);
            self.mode = None;
            self.prompt.clear();
            self.message = "Scene chronology saved; Timeline and story clock recalculated".into();
            return Ok(());
        }
        if matches!(mode, Some('T' | 'Y' | 'A' | 'G' | 'O' | 'Q')) {
            let Some(scene_id) = selected_scene_for_workspace(self) else {
                self.message = "Select a scene in the Outline first · no scene was changed".into();
                return Ok(());
            };
            let target_words = if mode == Some('Q') {
                match cmd.trim() {
                    "" => None,
                    value => match value.parse::<u64>() {
                        Ok(words) => Some(words),
                        Err(_) => {
                            self.message =
                                "Word target must be a non-negative whole number; metadata unchanged"
                                    .into();
                            return Ok(());
                        }
                    },
                }
            } else {
                None
            };
            if mode == Some('T') && cmd.trim().is_empty() {
                self.message =
                    "Scene title unchanged · enter a title or press Esc to cancel".into();
                return Ok(());
            }
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                let mut scene = self.app.get_scene(scene_id)?.scene;
                let planning_field = match mode {
                    Some('A') => "purpose",
                    Some('G') => "goal",
                    Some('O') => "outcome",
                    Some('Q') => "target_words",
                    _ => "synopsis",
                };
                if mode == Some('T') {
                    scene.title = cmd.clone();
                } else if mode == Some('Q') {
                    scene.target_words = target_words;
                } else {
                    match planning_field {
                        "synopsis" => scene.synopsis = cmd.clone(),
                        "purpose" => scene.purpose = cmd.clone(),
                        "goal" => scene.goal = cmd.clone(),
                        "outcome" => scene.outcome = cmd.clone(),
                        _ => unreachable!(),
                    }
                }
                self.app.update_scene_metadata(&scene)?;
                self.refresh()?;
                self.select_scene_in_current_outliner(scene_id);
                self.message = if mode == Some('T') {
                    format!("Renamed scene to “{cmd}”")
                } else if mode == Some('Q') {
                    if let Some(words) = target_words {
                        format!("Scene word target set to {words}")
                    } else {
                        "Scene word target cleared".into()
                    }
                } else {
                    format!("Scene {planning_field} saved")
                };
                Ok(())
            })();
            if let Err(error) = result {
                self.message = format!("Scene was not changed: {error}");
            }
            return Ok(());
        }
        if mode == Some('n') {
            self.create_reading_selection("note", &cmd)?;
            return Ok(());
        }
        if mode == Some('/') {
            if self.workspace == Workspace::Characters {
                let selected_character = self
                    .focused_registered_pane()
                    .and_then(|pane| pane.character_search_restore_id.as_deref())
                    .and_then(|id| uuid::Uuid::parse_str(id).ok())
                    .map(story_core::CharacterId);
                if let Some(pane) = self.focused_registered_pane_mut() {
                    pane.character_search_query = cmd.trim().to_owned();
                    pane.selected = 0;
                }
                self.selected = 0;
                if let Some(character) = selected_character {
                    self.restore_character_selection(character);
                }
                self.mode = None;
                self.prompt.clear();
                self.message = if cmd.trim().is_empty() {
                    "Character name search cleared".into()
                } else {
                    let count = self
                        .focused_registered_pane()
                        .map(|pane| character_workspace_rows_for_pane(self, pane))
                        .unwrap_or_default()
                        .iter()
                        .filter(|row| row.character.is_some())
                        .count();
                    format!("Character search · {count} result(s)")
                };
                return Ok(());
            }
            if self.workspace == Workspace::Reading {
                let matches = self.app.search_reading(&cmd)?;
                self.message = matches
                    .into_iter()
                    .map(|(_, title, snippet)| format!("{title}: {snippet}"))
                    .collect::<Vec<_>>()
                    .join(" · ");
                return Ok(());
            }
            let active_ids = self.scenes.iter().map(|row| row.0).collect::<BTreeSet<_>>();
            let results = self
                .app
                .search_scenes(&cmd)?
                .into_iter()
                .filter(|id| active_ids.contains(id))
                .collect::<Vec<_>>();
            let result_count = results.len();
            self.focused_registered_pane_mut()
                .ok_or("the focused Search pane is unavailable")?
                .scene_search_ids = Some(results);
            self.query_view = None;
            self.search_hits.clear();
            self.search_locations.clear();
            self.search_result_rows.clear();
            self.selected = 0;
            self.workspace = Workspace::Search;
            self.message = format!("{result_count} search results");
            return Ok(());
        }
        if let Some((spec, arguments)) = command_palette_invocation(&cmd) {
            let dispatch_arguments = if spec.action == CommandAction::LegacyPalette {
                Some(cmd.as_str())
            } else {
                arguments
            };
            self.dispatch_registered_with_args(spec.action, dispatch_arguments)?;
            self.record_command_macro_step(spec, &cmd)?;
        } else {
            self.execute_legacy_palette_command(&cmd)?;
        }
        Ok(())
    }
    fn execute_legacy_palette_command(
        &mut self,
        cmd: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if cmd == "analytics-export" {
            if self.workspace != Workspace::Analytics {
                self.switch(Workspace::Analytics);
            }
            self.analytics_export_picker = Some(AnalyticsExportPicker::default());
            self.message = "Choose an Analysis report format".into();
            return Ok(());
        }
        if matches!(
            cmd,
            "spellcheck" | "spellcheck current" | "spellcheck branch" | "spellcheck manuscript"
        ) {
            return self.dispatch_registered_command_id_with_args(
                "analysis.spellcheck",
                cmd.strip_prefix("spellcheck ").or(Some("current")),
            );
        }
        if cmd == "window-layout-save" {
            if self.workspace != Workspace::Editor {
                self.message = "Open a manuscript view before saving a window layout".into();
                return Ok(());
            }
            self.mode = Some('L');
            self.prompt.clear();
            self.message = "Save Layout · enter a name · Enter saves · Esc cancels".into();
            return Ok(());
        }
        if cmd == "window-layout-load" {
            let names = match self.named_window_layout_names() {
                Ok(names) => names,
                Err(error) => {
                    self.message = format!("Saved window layouts could not be read: {error}");
                    return Ok(());
                }
            };
            if names.is_empty() {
                self.message = "No saved window layouts · use View > Save Layout first".into();
                return Ok(());
            }
            self.mode = Some('l');
            self.prompt.clear();
            self.message = format!(
                "Load Layout · enter a name ({}) · Enter loads · Esc cancels",
                names.join(", ")
            );
            return Ok(());
        }
        match cmd {
            "open-selected-continuous" => return self.open_selected_continuous_items(),
            "reading-remove" => return self.begin_reading_removal(false),
            "reading-removed" => return self.toggle_removed_readings(),
            "reading-restore" => return self.begin_reading_removal(true),
            _ => {}
        }
        if cmd == "subchapter" {
            let selected_outline_row = focused_outline_row(self)
                .or_else(|| outline_rows(self).get(self.selected).cloned());
            if !matches!(
                selected_outline_row,
                Some(
                    OutlineRow::Book(_)
                        | OutlineRow::Section { .. }
                        | OutlineRow::Chapter { .. }
                        | OutlineRow::Scene(_)
                )
            ) {
                self.message =
                    "Select a Book, Section, Chapter or Scene in Outline before adding a chapter"
                        .into();
                return Ok(());
            }
            self.mode = Some('h');
            self.prompt.clear();
            self.message = "New Chapter at selected location · Enter a title · Esc cancels".into();
            return Ok(());
        }
        if let Some(arguments) = cmd.strip_prefix("content-open ") {
            let id = story_core::ContentUnitId(arguments.trim().parse()?);
            return self.open_content_unit(id);
        }
        if let Some(arguments) = cmd.strip_prefix("content-new ") {
            let (kind, remainder) = arguments
                .split_once(' ')
                .ok_or("use content-new <chapter|section|front|back> <parent-uuid|-> <title>")?;
            let (parent, title) = remainder
                .split_once(' ')
                .ok_or("content-new requires a parent and title")?;
            let kind = match kind {
                "chapter" => story_core::ContentUnitKind::ChapterBody,
                "section" => story_core::ContentUnitKind::SectionBody,
                "front" => story_core::ContentUnitKind::FrontMatter,
                "back" => story_core::ContentUnitKind::BackMatter,
                _ => return Err("content kind must be chapter, section, front, or back".into()),
            };
            let parent = if parent == "-" {
                None
            } else {
                Some(story_core::NodeId(parent.parse()?))
            };
            let id = self
                .app
                .create_content_unit(kind, title.trim(), parent, 0, None)?;
            self.refresh()?;
            return self.open_content_unit(id);
        }
        if cmd == "series-open" {
            self.scrivener_import = None;
            self.series_reference_view = false;
            self.series_removed_books_view = false;
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message =
                "Series Books · Enter opens a book · Ctrl+/ opens File and Series actions".into();
            return Ok(());
        }
        if cmd == "series-remove-selected-book" {
            if self.workspace != Workspace::Series
                || self.series_reference_view
                || self.series_removed_books_view
            {
                return Err("Open the active Series Books list and select a book first".into());
            }
            let (book, _) = self
                .series_books()?
                .get(self.selected)
                .cloned()
                .ok_or("Select a book to remove from the series")?;
            self.selected_series_root = Some(self.series_root()?);
            self.pending_series_book_removal = Some(book.clone());
            self.message = format!(
                "Remove '{}' from this series? Its project and manuscript will be kept.",
                book.title
            );
            return Ok(());
        }
        if cmd == "series-removed-books" {
            let root = self.series_root()?;
            self.selected_series_root = Some(root);
            self.series_reference_view = false;
            self.series_removed_books_view = true;
            self.scrivener_import = None;
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = "Removed Books · projects and manuscript files are preserved · Enter restores the selected membership".into();
            return Ok(());
        }
        if cmd == "series-restore-selected-book" {
            if self.workspace != Workspace::Series || !self.series_removed_books_view {
                return Err("Show Removed Books first".into());
            }
            let root = self.series_root()?;
            let mut series = story_series::SeriesStore::open(&root)?;
            let book = series
                .list_removed_books()?
                .get(self.selected)
                .cloned()
                .ok_or("Select a removed book to restore")?;
            series.restore_book(book.id)?;
            self.series_removed_books_view = false;
            self.selected_series_root = Some(root);
            self.selected = 0;
            self.message = format!(
                "Restored '{}' to the series · original position retained",
                book.title
            );
            return Ok(());
        }
        if let Some(path) = cmd
            .strip_prefix("open-project ")
            .or_else(|| cmd.strip_prefix("project-open "))
        {
            let path = path.trim();
            if path.is_empty() {
                return Err("use open-project PROJECT_DIRECTORY".into());
            }
            match self.request_open_project(PathBuf::from(path)) {
                Ok(()) => {}
                Err(error) => self.message = format!("Could not open project '{path}': {error}"),
            }
            return Ok(());
        }
        if let Some(arguments) = cmd.strip_prefix("series-create ") {
            let fields =
                parse_pipe_fields(arguments, 2, "use series-create <directory> | <title>")?;
            let root = PathBuf::from(fields[0]);
            let series = story_series::SeriesStore::create(&root, fields[1])?;
            self.selected_series_root = Some(series.root().to_owned());
            self.series_reference_view = false;
            self.scrivener_import = None;
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = format!(
                "Created series '{}' · import books or create Book 3 from the Series menu",
                series.title()
            );
            return Ok(());
        }
        if let Some(root) = cmd.strip_prefix("series-select ") {
            let root = PathBuf::from(root.trim());
            let series = story_series::SeriesStore::open(&root)?;
            self.selected_series_root = Some(series.root().to_owned());
            self.series_reference_view = false;
            self.scrivener_import = None;
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = format!("Selected series '{}' · Enter opens a book", series.title());
            return Ok(());
        }
        if let Some(title) = cmd.strip_prefix("series-add-current ") {
            let root = self.series_root()?;
            let project_id = self.app.get_project()?.id;
            let mut series = story_series::SeriesStore::open(&root)?;
            let book = series.add_book(project_id, self.app.project_root(), title.trim(), None)?;
            self.selected_series_root = Some(root);
            self.series_reference_view = false;
            self.scrivener_import = None;
            self.selected = 0;
            self.switch(Workspace::Series);
            self.message = format!("Added current project as '{}'", book.title);
            return Ok(());
        }
        if let Some(arguments) = cmd.strip_prefix("series-import ") {
            let fields = parse_pipe_fields(
                arguments,
                3,
                "use series-import <.scriv path> | <book folder> | <book title>",
            )?;
            self.start_scrivener_import(
                PathBuf::from(fields[0]),
                fields[1].to_owned(),
                fields[2].to_owned(),
            )?;
            return Ok(());
        }
        if let Some(arguments) = cmd.strip_prefix("series-new-book ") {
            let fields = parse_pipe_fields(
                arguments,
                2,
                "use series-new-book <book folder> | <book title>",
            )?;
            self.create_series_book(fields[0], fields[1])?;
            return Ok(());
        }
        if cmd == "series-references" {
            self.list_series_references()?;
            return Ok(());
        }
        if cmd == "tags-export" {
            let path = self.app.export_emacs_tags()?;
            self.message = format!(
                "Emacs TAGS export written to {} · definition lines resolve to stable symbol records",
                path.display()
            );
            return Ok(());
        }
        if cmd == "find-history-older" || cmd == "find-history-newer" {
            step_find_query_history(self, cmd == "find-history-older")?;
            return Ok(());
        }
        if matches!(
            cmd,
            "find-panel" | "replace-panel" | "find-open" | "find-project"
        ) {
            open_find_panel(self, cmd == "replace-panel");
            if cmd == "find-open"
                && let Some(panel) = &mut self.find_panel
            {
                panel.scope = "open".into();
                panel.scope_cursor = panel.scope.graphemes(true).count();
            }
            if cmd == "find-project"
                && let Some(panel) = &mut self.find_panel
            {
                panel.scope = "all".into();
                panel.scope_cursor = panel.scope.graphemes(true).count();
            }
            return Ok(());
        }
        if self.handle_legacy_keymap_command(cmd)? {
            return Ok(());
        }
        if self.handle_legacy_command_macro(cmd)? {
            return Ok(());
        }
        if let Some(start) = parse_challenge_command(cmd)? {
            let target = start.target_words;
            let seconds = start.duration_seconds;
            let mode = start.mode;
            let destination_scene = start.destination_scene;
            if self.active_challenge.is_some() {
                return Err("finish the current challenge before starting another".into());
            }
            if self.focused_pane_buffer_is_dirty() {
                return Err(
                    "save existing manuscript edits before starting an isolated challenge".into(),
                );
            }
            let previous_buffer_id = self
                .focused_registered_buffer_identity()
                .ok_or("challenge needs a registered editor buffer")?
                .to_owned();
            let previous_pane_id = self.focused_pane_id();
            let previous_pane_title = self
                .pane_states
                .get(previous_pane_id)
                .map(|pane| pane.title.clone())
                .ok_or("challenge pane is not registered")?;
            let previous_display = self
                .pane_states
                .get(previous_pane_id)
                .map(|pane| pane.display)
                .ok_or("challenge pane is not registered")?;
            let previous_insertion_format = self
                .pane_states
                .get(previous_pane_id)
                .map(|pane| pane.insertion_format)
                .ok_or("challenge pane is not registered")?;
            let challenge_config = load_challenge_config(self.app.project_root())?;
            if let Some(scene) = destination_scene {
                self.app.load_scene_text(scene)?;
                if self.focused_scene_id() != Some(scene) {
                    self.app
                        .create_snapshot(scene, &format!("Before {} word challenge", target))?;
                }
            }
            if let Some(scene) = self.focused_scene_id() {
                self.app
                    .create_snapshot(scene, &format!("Before {} word challenge", target))?;
            }
            let previous_cursor = self.cursor;
            let previous_scene = self.focused_scene_id();
            let previous_selection = self.editor_selection;
            let previous_workspace = self.workspace;
            let id = self.app.start_writing_challenge(target, seconds, &mode)?;
            let buffer_id = format!("challenge:{id}");
            self.editor
                .seed_loaded_buffer(buffer_id.clone(), vec![String::new()]);
            self.editor.ensure_buffer(buffer_id.clone());
            self.set_focused_pane_source_key(buffer_id.clone());
            if let Some(pane) = self.pane_states.get_mut(previous_pane_id) {
                pane.workspace = Workspace::Editor;
                pane.scene_id = None;
                pane.title = "Writing Challenge".into();
                pane.display.rendered_markdown = true;
                pane.insertion_format = pane_registry::InlineFormatState::default();
            }
            let initial_words = 0;
            let now = Instant::now();
            self.active_challenge = Some(ActiveWritingChallenge {
                id,
                buffer_id,
                previous_buffer_id,
                previous_pane_id,
                previous_pane_title,
                previous_display,
                previous_insertion_format,
                initial_words,
                target_words: target,
                duration_seconds: seconds,
                deadline: now + Duration::from_secs(u64::from(seconds)),
                mode: mode.clone(),
                last_activity: now,
                kamikaze_idle_seconds: challenge_config.kamikaze_idle_seconds,
                previous_cursor,
                previous_scene,
                previous_selection,
                previous_workspace,
                grace_pauses_remaining: challenge_config.grace_pauses,
                penalties_applied: 0,
                deletion_words_per_penalty: challenge_config.deletion_words_per_penalty,
                words_deleted: 0,
                pauses_consumed: 0,
                failure_taunt: challenge_config.failure_taunt.clone(),
                destination_scene,
                started_at: time::OffsetDateTime::now_utc().unix_timestamp(),
            });
            self.cursor = (0, 0);
            self.editor_selection = None;
            let challenge_buffer_id = self
                .active_challenge
                .as_ref()
                .map(|challenge| challenge.buffer_id.clone())
                .ok_or("challenge buffer was not registered")?;
            let challenge_buffer = self
                .editor
                .get_buffer_mut(&challenge_buffer_id)
                .ok_or("challenge buffer was not loaded")?;
            challenge_buffer.undo_stack.clear();
            challenge_buffer.redo_stack.clear();
            challenge_buffer.dirty = false;
            self.workspace = Workspace::Editor;
            self.message = if mode == "kamikaze" {
                format!(
                    "Isolated Kamikaze draft armed: {target} words; first {} idle intervals are grace pauses.",
                    challenge_config.kamikaze_idle_seconds,
                )
            } else {
                format!(
                    "Isolated {} draft: {target} words in {seconds} seconds",
                    mode,
                )
            };
            self.persist_challenge_draft()?;
        } else if cmd == "challenge-finish" {
            self.finish_active_challenge("quit")?;
        } else if matches!(cmd, "challenge-recoveries" | "challenge-list-drafts") {
            self.open_challenge_draft_picker()?;
        } else if let Some(rest) = cmd.strip_prefix("challenge-save-new ") {
            let (draft_id, rest) = rest
                .split_once(' ')
                .ok_or("use challenge-save-new DRAFT-UUID CHAPTER-UUID TITLE")?;
            let (chapter_id, title) = rest
                .split_once(' ')
                .ok_or("provide a chapter UUID and scene title")?;
            let draft_id = uuid::Uuid::parse_str(draft_id)?.to_string();
            let draft = read_challenge_draft(self.app.project_root(), &draft_id)?;
            let chapter = story_core::NodeId(uuid::Uuid::parse_str(chapter_id)?);
            let scene = self.app.create_scene(chapter, title.trim(), 0)?;
            let (_, hash) = self.app.load_scene_text(scene)?;
            self.app.save_scene_text(scene, Some(&hash), &draft.text)?;
            remove_challenge_draft(self.app.project_root(), &draft_id)?;
            self.refresh()?;
            self.message = format!(
                "Recovered challenge draft saved as a new scene ({scene}); existing prose was untouched"
            );
        } else if let Some(draft_id) = cmd.strip_prefix("challenge-save-target ") {
            let draft_id = uuid::Uuid::parse_str(draft_id.trim())?.to_string();
            let draft = read_challenge_draft(self.app.project_root(), &draft_id)?;
            let scene = draft
                .destination_scene
                .ok_or("this challenge has no destination scene; use challenge-save-new")?;
            let (existing, expected_hash) = self.app.load_scene_text(scene)?;
            let combined = if existing.is_empty() {
                draft.text.clone()
            } else if draft.text.is_empty() {
                existing
            } else {
                format!("{existing}\n\n{}", draft.text)
            };
            self.app
                .save_scene_text(scene, Some(&expected_hash), &combined)?;
            remove_challenge_draft(self.app.project_root(), &draft_id)?;
            self.refresh()?;
            self.message = format!(
                "Recovered challenge draft appended to scene {scene} using optimistic concurrency"
            );
        } else if let Some(draft_id) = cmd.strip_prefix("challenge-discard ") {
            let draft_id = uuid::Uuid::parse_str(draft_id.trim())?.to_string();
            remove_challenge_draft(self.app.project_root(), &draft_id)?;
            self.message = format!("Challenge draft {draft_id} discarded");
        } else if let Some(value) = cmd.strip_prefix("challenge-idle ") {
            let seconds = value.trim().parse::<u64>()?;
            if !(1..=3600).contains(&seconds) {
                return Err("Kamikaze idle threshold must be between 1 and 3600 seconds".into());
            }
            let mut config = load_challenge_config(self.app.project_root())?;
            config.kamikaze_idle_seconds = seconds;
            save_challenge_config(self.app.project_root(), &config)?;
            self.message = format!("Saved Kamikaze idle threshold: {seconds} seconds");
        } else if let Some(value) = cmd.strip_prefix("challenge-pauses ") {
            let pauses = value.trim().parse::<u8>()?;
            if pauses > 20 {
                return Err("grace pause count must be between 0 and 20".into());
            }
            let mut config = load_challenge_config(self.app.project_root())?;
            config.grace_pauses = pauses;
            save_challenge_config(self.app.project_root(), &config)?;
            self.message = format!("Saved challenge grace pauses: {pauses}");
        } else if let Some(value) = cmd.strip_prefix("challenge-delete-rate ") {
            let rate = value.trim().parse::<u32>()?;
            if !(1..=100).contains(&rate) {
                return Err("deletion rate must be between 1 and 100 words per penalty".into());
            }
            let mut config = load_challenge_config(self.app.project_root())?;
            config.deletion_words_per_penalty = rate;
            save_challenge_config(self.app.project_root(), &config)?;
            self.message =
                format!("Saved progressive deletion rate: {rate} words per penalty step");
        } else if let Some(value) = cmd.strip_prefix("challenge-taunt ") {
            let taunt = value.trim();
            if taunt.is_empty()
                || taunt.len() > 200
                || taunt.chars().any(char::is_control)
                || !taunt.contains("{words}")
            {
                return Err("taunt must be 1–200 printable characters and include {words}".into());
            }
            let mut config = load_challenge_config(self.app.project_root())?;
            config.failure_taunt = taunt.to_owned();
            save_challenge_config(self.app.project_root(), &config)?;
            self.message = "Saved the challenge failure taunt".into();
        } else if let Some(rest) = cmd.strip_prefix("snippet ") {
            let (name, body) = rest.split_once(' ').ok_or("use snippet NAME TEXT")?;
            self.snippets.insert(name.to_owned(), body.to_owned());
            self.persist_editor_tools()?;
            self.message = format!("Snippet {name} saved in this project");
        } else if let Some(rest) = cmd.strip_prefix("snippet-user-set ") {
            let (name, body) = rest
                .split_once(' ')
                .ok_or("use snippet-user-set NAME TEXT")?;
            let name = name.to_owned();
            let body = body.to_owned();
            let mut snippets = self.user_snippets.clone();
            snippets.insert(name.clone(), body);
            save_user_snippets_file(&self.user_snippets_path, &snippets)?;
            self.user_snippets = snippets;
            self.message = format!("Saved personal snippet {name}");
        } else if let Some(name) = cmd.strip_prefix("snippet-user-remove ") {
            let name = name.trim();
            let mut snippets = self.user_snippets.clone();
            if snippets.remove(name).is_none() {
                return Err("unknown personal snippet".into());
            }
            save_user_snippets_file(&self.user_snippets_path, &snippets)?;
            self.user_snippets = snippets;
            self.message = format!("Removed personal snippet {name}");
        } else if cmd == "snippet-list" {
            let mut rows = self
                .snippets
                .keys()
                .map(|name| format!("{name} [project]"))
                .collect::<Vec<_>>();
            rows.extend(
                self.user_snippets
                    .keys()
                    .filter(|name| !self.snippets.contains_key(*name))
                    .map(|name| format!("{name} [personal]")),
            );
            self.message = if rows.is_empty() {
                "No project or personal snippets".into()
            } else {
                rows.join(" | ")
            };
        } else if let Some(arguments) = cmd.strip_prefix("snippet-preview ") {
            self.preview_named_snippet(arguments, false)?;
        } else if let Some(arguments) = cmd.strip_prefix("snippet-insert ") {
            self.insert_named_snippet(arguments, false)?;
        } else if let Some(arguments) = cmd.strip_prefix("snippet-user-preview ") {
            self.preview_named_snippet(arguments, true)?;
        } else if let Some(arguments) = cmd.strip_prefix("snippet-user-insert ") {
            self.insert_named_snippet(arguments, true)?;
        } else if let Some(name) = cmd.strip_prefix("register-save ") {
            let lines = self
                .focused_registered_buffer()
                .ok_or("focused document buffer is unavailable")?
                .lines();
            let value = if let Some(start) = self.editor_selection {
                let a = editor_position_byte(lines, start.0, start.1);
                let b = editor_position_byte(lines, self.cursor.0, self.cursor.1);
                lines
                    .join("\n")
                    .get(a.min(b)..a.max(b))
                    .unwrap_or("")
                    .to_owned()
            } else {
                lines
                    .get(self.cursor.0)
                    .ok_or("editor cursor is outside the focused buffer")?
                    .clone()
            };
            self.registers.insert(name.trim().to_owned(), value);
            self.persist_editor_tools()?;
            self.message = format!("Saved register {}", name.trim());
        } else if let Some(name) = cmd.strip_prefix("register-insert ") {
            let value = self
                .registers
                .get(name.trim())
                .ok_or("unknown session register")?
                .clone();
            self.insert_text_at_cursor(&value)?;
            self.message = format!("Inserted register {}", name.trim());
        } else if let Some(names) = cmd.strip_prefix("register-rotate ") {
            let names = names.split_whitespace().collect::<Vec<_>>();
            if names.len() < 2 {
                return Err("use register-rotate NAME NAME [NAME...]".into());
            }
            let unique = names.iter().copied().collect::<BTreeSet<_>>();
            if unique.len() != names.len() {
                return Err("register names must be unique".into());
            }
            let mut values = names
                .iter()
                .map(|name| self.registers.get(*name).cloned().ok_or("unknown register"))
                .collect::<Result<Vec<_>, _>>()?;
            values.rotate_right(1);
            for (name, value) in names.iter().zip(values) {
                self.registers.insert((*name).to_owned(), value);
            }
            self.persist_editor_tools()?;
            self.message = format!("Rotated {} registers (right)", names.len());
        } else if let Some(rest) = cmd.strip_prefix("cursor-add ") {
            let (row, column) = rest
                .split_once(' ')
                .ok_or("use cursor-add ROW COLUMN (zero based grapheme positions)")?;
            let row = row.parse::<usize>()?;
            let column = column.parse::<usize>()?;
            let lines = self
                .focused_registered_buffer()
                .ok_or("focused document buffer is unavailable")?
                .lines();
            if row >= lines.len() || column > grapheme_count(&lines[row]) {
                return Err("multi-cursor position is outside the editor buffer".into());
            }
            let cursor = (row, column);
            if cursor != self.cursor && !self.extra_cursors.contains(&cursor) {
                self.extra_cursors.push(cursor);
            }
            self.message = format!("{} additional cursor(s) active", self.extra_cursors.len());
        } else if cmd == "cursor-clear" {
            self.extra_cursors.clear();
            self.message = "Additional cursors cleared".into();
        } else if let Some(rest) = cmd.strip_prefix("multi-insert ") {
            let (positions, text) = rest
                .split_once(' ')
                .ok_or("use multi-insert BYTE,BYTE,... TEXT")?;
            let anchors = positions
                .split(',')
                .map(str::parse::<usize>)
                .collect::<Result<Vec<_>, _>>()?;
            let buffer_id = self
                .focused_registered_buffer_identity()
                .ok_or("open a registered document buffer before inserting")?
                .to_owned();
            let original = self
                .editor
                .get_buffer(&buffer_id)
                .ok_or("focused document buffer is not loaded")?
                .lines()
                .join("\n");
            self.push_undo();
            let updated = story_core::insert_at_anchors(&original, &anchors, text)?;
            let lines = updated.split('\n').map(str::to_owned).collect::<Vec<_>>();
            let buffer = self
                .editor
                .get_buffer_mut(&buffer_id)
                .ok_or("focused document buffer is not loaded")?;
            buffer.replace_lines(lines);
            buffer.dirty = true;
            self.update_narrowed_passage_with_text(&original, &updated);
            self.message = format!(
                "Inserted at {} distinct UTF-8 cursor anchors",
                anchors.iter().collect::<BTreeSet<_>>().len()
            );
        } else if let Some(rest) = cmd.strip_prefix("multi-replace-matches ") {
            if self.focused_scene_id().is_none() && self.focused_content_unit_id().is_none() {
                return Err("open a manuscript scene or direct-prose document first".into());
            }
            let (needle, replacement) = rest
                .split_once(" => ")
                .ok_or("use multi-replace-matches TEXT => REPLACEMENT")?;
            if needle.is_empty() {
                return Err("multi-replace-matches needs non-empty search text".into());
            }
            let buffer_id = self
                .focused_registered_buffer_identity()
                .ok_or("open a registered document buffer before replacing")?
                .to_owned();
            let source = self
                .editor
                .get_buffer(&buffer_id)
                .ok_or("focused document buffer is not loaded")?
                .lines()
                .join("\n");
            let (narrow_start, narrow_end) = self.narrowed_passage.unwrap_or((0, source.len()));
            let ranges = source
                .match_indices(needle)
                .map(|(start, found)| start..start + found.len())
                .filter(|range| range.start >= narrow_start && range.end <= narrow_end)
                .collect::<Vec<_>>();
            if ranges.is_empty() {
                return Err("no exact matches in the active buffer or narrowed passage".into());
            }
            let proposed = story_core::replace_at_grapheme_ranges(&source, &ranges, replacement)?;
            self.multi_replace_preview = Some(MultiReplacePreview {
                buffer_id,
                source,
                proposed,
                ranges,
            });
            self.message = format!(
                "Previewing {} exact match(es) in the active buffer · Enter applies, Esc cancels",
                self.multi_replace_preview
                    .as_ref()
                    .map_or(0, |preview| preview.ranges.len())
            );
        } else if let Some(rest) = cmd.strip_prefix("multi-replace ") {
            let (ranges_text, replacement) = rest
                .split_once(' ')
                .ok_or("use multi-replace START:END[,START:END...] TEXT")?;
            let ranges = ranges_text
                .split(',')
                .map(|item| {
                    let (start, end) = item
                        .split_once(':')
                        .ok_or("multi-selection ranges must use START:END")?;
                    Ok(start.parse::<usize>()?..end.parse::<usize>()?)
                })
                .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
            let buffer_id = self
                .focused_registered_buffer_identity()
                .ok_or("open a registered document buffer before replacing")?
                .to_owned();
            let original = self
                .editor
                .get_buffer(&buffer_id)
                .ok_or("focused document buffer is not loaded")?
                .lines()
                .join("\n");
            if self.narrowed_passage.is_some_and(|(start, end)| {
                ranges
                    .iter()
                    .any(|range| range.start < start || range.end > end)
            }) {
                return Err(
                    "all multi-selection ranges must stay inside the narrowed passage".into(),
                );
            }
            let updated = story_core::replace_at_grapheme_ranges(&original, &ranges, replacement)?;
            self.multi_replace_preview = Some(MultiReplacePreview {
                buffer_id,
                source: original,
                proposed: updated,
                ranges: ranges.clone(),
            });
            self.message = format!(
                "Previewing {} grapheme-bounded selections · Enter applies, Esc cancels",
                ranges.len()
            );
        } else if let Some(rest) = cmd.strip_prefix("macro-define ") {
            let (name, recipe) = rest
                .split_once(' ')
                .ok_or("use macro-define NAME OP|OP...")?;
            let operations = parse_macro_recipe(recipe)?;
            self.macros.insert(name.to_owned(), operations);
            self.persist_editor_tools()?;
            self.message = format!("Saved macro {name}");
        } else if let Some(name) = cmd.strip_prefix("macro-record ") {
            let name = name.trim();
            if name.is_empty() {
                return Err("macro name cannot be empty".into());
            }
            if self.recording_macro.is_some() {
                return Err("stop the current macro recording first".into());
            }
            self.recording_macro = Some((name.to_owned(), Vec::new()));
            self.message = format!("Recording macro {name}; edit text, then run macro-stop");
        } else if cmd == "macro-stop" {
            let (name, operations) = self
                .recording_macro
                .take()
                .ok_or("no macro is being recorded")?;
            if operations.is_empty() {
                self.message = format!("Discarded empty macro {name}");
            } else {
                self.macros.insert(name.clone(), operations);
                self.persist_editor_tools()?;
                self.message = format!("Saved recorded macro {name}");
            }
        } else if let Some(arguments) = cmd.strip_prefix("macro-preview ") {
            let (name, repetitions) = parse_macro_run_arguments(arguments)?;
            let operations = self.macros.get(name).ok_or("unknown saved macro")?;
            let repeated = repeated_macro_operations(operations, repetitions)?;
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
            let output = self.preview_edit_macro(&repeated)?;
            self.macro_preview = Some(MacroPreview {
                name: name.to_owned(),
                repetitions,
                buffer_id,
                source: source.clone(),
                proposed: output.clone(),
            });
            self.message = format!(
                "Macro preview · {name} × {repetitions} · {} → {} bytes · Enter applies, Esc cancels",
                source.len(),
                output.len()
            );
        } else if let Some(arguments) = cmd.strip_prefix("macro-run ") {
            let (name, repetitions) = parse_macro_run_arguments(arguments)?;
            let operations = self.macros.get(name).ok_or("unknown saved macro")?.clone();
            let repeated = repeated_macro_operations(&operations, repetitions)?;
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
            let needs_preview = repetitions > 1 && repeated.iter().any(is_destructive_macro_op);
            let preview_is_current = self.macro_preview.as_ref().is_some_and(|preview| {
                preview.name == name
                    && preview.repetitions == repetitions
                    && preview.buffer_id == buffer_id
                    && preview.source == source
                    && self
                        .preview_edit_macro(&repeated)
                        .is_ok_and(|output| output == preview.proposed)
            });
            if needs_preview && !preview_is_current {
                let output = self.preview_edit_macro(&repeated)?;
                self.macro_preview = Some(MacroPreview {
                    name: name.to_owned(),
                    repetitions,
                    buffer_id: buffer_id.clone(),
                    source: source.clone(),
                    proposed: output.clone(),
                });
                self.message = format!(
                    "Destructive macro preview · {} → {} bytes · Enter applies, Esc cancels",
                    source.len(),
                    output.len()
                );
            } else {
                self.macro_preview = None;
                let snapshot = if needs_preview {
                    if self
                        .editor
                        .get_buffer(&buffer_id)
                        .is_some_and(|buffer| buffer.dirty)
                    {
                        self.save()?;
                        if self
                            .editor
                            .get_buffer(&buffer_id)
                            .is_some_and(|buffer| buffer.dirty)
                        {
                            return Err("repeated destructive macro cancelled because the manuscript could not be saved safely".into());
                        }
                    }
                    self.app
                        .git_snapshot(&format!("Before repeated macro {name}"))?
                } else {
                    None
                };
                self.apply_edit_macro(&repeated)?;
                self.message = format!(
                    "Applied saved macro {name} × {repetitions} (undo available){}",
                    snapshot
                        .map(|_| " · pre-change project snapshot created")
                        .unwrap_or("")
                );
            }
        } else if let Some(value) = cmd.strip_prefix("text-expansion-user-set ") {
            let (abbreviation, replacement) = value
                .split_once("=>")
                .ok_or("use text-expansion-user-set ABBREVIATION => REPLACEMENT")?;
            let abbreviation = abbreviation.trim();
            if abbreviation.is_empty() || abbreviation.chars().any(char::is_whitespace) {
                return Err("abbreviation must be non-empty and contain no whitespace".into());
            }
            self.user_text_expansion
                .mappings
                .insert(abbreviation.to_owned(), replacement.trim().to_owned());
            save_text_expansion_file(&user_text_expansion_path(), &self.user_text_expansion)?;
            self.message = format!("Saved personal text expansion {abbreviation}");
        } else if let Some(abbreviation) = cmd.strip_prefix("text-expansion-user-remove ") {
            if self
                .user_text_expansion
                .mappings
                .remove(abbreviation.trim())
                .is_none()
            {
                return Err("unknown personal text expansion".into());
            }
            save_text_expansion_file(&user_text_expansion_path(), &self.user_text_expansion)?;
            self.message = format!("Removed personal text expansion {}", abbreviation.trim());
        } else if let Some(value) = cmd.strip_prefix("text-expansion-user ") {
            match value.trim() {
                "on" | "off" => {
                    self.user_text_expansion.enabled = value.trim() == "on";
                    save_text_expansion_file(
                        &user_text_expansion_path(),
                        &self.user_text_expansion,
                    )?;
                    self.message = format!(
                        "Personal text expansion {}",
                        if self.user_text_expansion.enabled {
                            "enabled"
                        } else {
                            "disabled"
                        }
                    );
                }
                "list" => {
                    self.message = self
                        .user_text_expansion
                        .mappings
                        .iter()
                        .map(|(abbreviation, replacement)| {
                            format!("{abbreviation} → {replacement}")
                        })
                        .collect::<Vec<_>>()
                        .join(" · ");
                }
                _ => return Err("use text-expansion-user on|off|list".into()),
            }
        } else if let Some(value) = cmd.strip_prefix("text-expansion-set ") {
            let (abbreviation, replacement) = value
                .split_once("=>")
                .ok_or("use text-expansion-set ABBREVIATION => REPLACEMENT")?;
            let abbreviation = abbreviation.trim();
            if abbreviation.is_empty() || abbreviation.chars().any(char::is_whitespace) {
                return Err("abbreviation must be non-empty and contain no whitespace".into());
            }
            self.text_expansion
                .mappings
                .insert(abbreviation.to_owned(), replacement.trim().to_owned());
            save_text_expansion(self.app.project_root(), &self.text_expansion)?;
            self.message = format!("Saved text expansion {abbreviation}");
        } else if let Some(abbreviation) = cmd.strip_prefix("text-expansion-remove ") {
            if self
                .text_expansion
                .mappings
                .remove(abbreviation.trim())
                .is_none()
            {
                return Err("unknown text expansion".into());
            }
            save_text_expansion(self.app.project_root(), &self.text_expansion)?;
            self.message = format!("Removed text expansion {}", abbreviation.trim());
        } else if let Some(value) = cmd.strip_prefix("text-expansion ") {
            match value.trim() {
                "on" | "off" => {
                    self.text_expansion.enabled = value.trim() == "on";
                    save_text_expansion(self.app.project_root(), &self.text_expansion)?;
                    self.message = format!(
                        "Text expansion {}",
                        if self.text_expansion.enabled {
                            "enabled"
                        } else {
                            "disabled"
                        }
                    );
                }
                "list" => {
                    let effective = merge_text_expansion_mappings(
                        &self.user_text_expansion,
                        &self.text_expansion,
                    );
                    self.message = effective
                        .iter()
                        .map(|(abbreviation, replacement)| {
                            let scope = if self.text_expansion.mappings.contains_key(abbreviation) {
                                "project"
                            } else {
                                "user"
                            };
                            format!("{abbreviation} → {replacement} [{scope}]")
                        })
                        .collect::<Vec<_>>()
                        .join(" · ");
                }
                _ => return Err("use text-expansion on|off|list".into()),
            }
        } else if cmd == "text-expand" {
            if self.expand_text_before_cursor("", "", true) {
                self.message = "Expanded abbreviation (undo available)".into();
            } else {
                self.message = "No matching abbreviation before the cursor".into();
            }
        } else if let Some(value) = cmd.strip_prefix("editor-preferences ") {
            let mut parts = value.split_whitespace();
            match parts
                .next()
                .ok_or("use editor-preferences show|line-ending|indentation|indent-width|date-format|custom-date-format|time-format|time-zone")?
            {
                "show" if parts.next().is_none() => {
                    let preview = format_insert_date_time(
                        time::OffsetDateTime::now_utc(),
                        &self.editor_preferences,
                        system_date_locale(),
                        time::UtcOffset::current_local_offset().ok(),
                        DateTimeInsertion::DateAndTime,
                    )
                    .unwrap_or_else(|_| "unavailable".into());
                    self.message = format!(
                        "line-ending={} · indentation={} · indent-width={} · date-format={} · custom-date-format={} · time-format={} · time-zone={} · preview={}",
                        self.editor_preferences.line_ending,
                        self.editor_preferences.indentation,
                        self.editor_preferences.indent_width,
                        self.editor_preferences.date_format,
                        self.editor_preferences.custom_date_format,
                        self.editor_preferences.time_format,
                        self.editor_preferences.time_zone,
                        preview,
                    );
                }
                "line-ending" => {
                    self.editor_preferences.line_ending =
                        parts.next().ok_or("choose lf or crlf")?.to_owned();
                }
                "indentation" => {
                    self.editor_preferences.indentation =
                        parts.next().ok_or("choose tabs or spaces")?.to_owned();
                }
                "indent-width" => {
                    self.editor_preferences.indent_width =
                        parts.next().ok_or("choose a width from 1 to 8")?.parse()?;
                }
                "date-format" => {
                    self.editor_preferences.date_format = parts
                        .next()
                        .ok_or("choose auto, en-GB, en-US, european, korean, iso, long or custom")?
                        .to_owned();
                }
                "custom-date-format" => {
                    let pattern = parts.clone().collect::<Vec<_>>().join(" ");
                    if pattern.is_empty() {
                        return Err("enter a pattern such as dd/MM/yyyy or d MMM yyyy".into());
                    }
                    validate_custom_date_format(&pattern)?;
                    self.editor_preferences.custom_date_format = pattern;
                    self.editor_preferences.date_format = "custom".into();
                    parts.by_ref().for_each(drop);
                }
                "time-format" => {
                    self.editor_preferences.time_format = parts
                        .next()
                        .ok_or("choose auto, 12-hour or 24-hour")?
                        .to_owned();
                }
                "time-zone" => {
                    self.editor_preferences.time_zone = parts
                        .next()
                        .ok_or("choose local or utc")?
                        .to_owned();
                }
                _ => {
                    return Err(
                        "use editor-preferences show|line-ending|indentation|indent-width|date-format|custom-date-format|time-format|time-zone".into(),
                    );
                }
            }
            if parts.next().is_some() {
                return Err("editor-preferences accepts one value per setting".into());
            }
            save_editor_preferences(self.app.project_root(), &self.editor_preferences)?;
            if !value.starts_with("show") {
                self.message = "Saved project editor preferences".into();
            }
        } else if self.handle_editor_navigation_legacy_command(cmd)? {
            return Ok(());
        } else if let Some(rest) = cmd.strip_prefix("macro ") {
            let operations = parse_macro_recipe(rest)?;
            self.apply_edit_macro(&operations)?;
            self.message = "Edit macro applied (undo available)".into();
        } else if let Some(rest) = cmd.strip_prefix("project-template-save ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let id = parts.next().unwrap_or_default();
            let output = parts
                .next()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or("usage: project-template-save <template-id> <new-output.toml>")?;
            let name = id.replace('-', " ");
            let template = self.app.project_template_from_current(id, &name)?;
            let encoded = toml::to_string_pretty(&template)?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?;
            io::Write::write_all(&mut file, encoded.as_bytes())?;
            file.sync_all()?;
            self.message = format!(
                "Saved template {id} to {output}; manuscript prose and project-specific records were excluded"
            );
        } else if cmd == "story-template-list" {
            self.message = self
                .app
                .list_story_bible_templates()?
                .into_iter()
                .map(|template| {
                    format!(
                        "{} · {} · {} fields · {}",
                        template.id,
                        template.entity_kind.as_str(),
                        template.fields.len(),
                        template.name
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(file) = cmd.strip_prefix("story-template-import ") {
            let template: story_core::StoryBibleTemplate =
                toml::from_str(&fs::read_to_string(file.trim())?)?;
            self.app.save_story_bible_template(&template)?;
            self.message = format!("Imported Story Bible template {}", template.id);
        } else if let Some(rest) = cmd.strip_prefix("story-profile-show ") {
            let mut parts = rest.split_whitespace();
            let kind = parse_story_bible_kind(parts.next().ok_or("missing entity kind")?)?;
            let id = parts.next().ok_or("missing entity UUID")?;
            let profile = self.app.load_story_bible_profile(kind, id)?;
            self.message = serde_json::to_string(&profile)?;
        } else if let Some(file) = cmd.strip_prefix("story-profile-import ") {
            let profile: story_core::StoryBibleProfile =
                serde_json::from_slice(&fs::read(file.trim())?)?;
            self.app.save_story_bible_profile(&profile)?;
            self.message = format!(
                "Stored profile for {} {}",
                profile.entity_kind.as_str(),
                profile.entity_id
            );
        } else if writing_goal_workflow::handle(self, cmd)? {
            return Ok(());
        } else if publication_command_workflow::handle(self, cmd)? {
            return Ok(());
        } else if cmd == "board-back" {
            self.planning_board_id = None;
            self.planning_connector_source = None;
            self.planning_board_view = None;
            self.selected = 0;
            self.message = "Planning board list".into();
        } else if let Some(value) = cmd.strip_prefix("board-open ") {
            let id = story_core::PlanningBoardId(value.trim().parse()?);
            if !self
                .app
                .list_planning_boards()?
                .iter()
                .any(|board| board.id == id)
            {
                return Err("planning board no longer exists".into());
            }
            self.planning_board_id = Some(id);
            self.planning_connector_source = None;
            self.planning_board_view = None;
            self.selected = 0;
            self.switch(Workspace::PlanningBoards);
            self.message = format!("Opened planning board {id} · Ctrl+arrows move cards");
        } else if let Some(title) = cmd.strip_prefix("board ") {
            let id = self.app.create_planning_board(title.trim())?;
            self.planning_board_id = Some(id);
            self.planning_connector_source = None;
            self.planning_board_view = None;
            self.selected = 0;
            self.switch(Workspace::PlanningBoards);
            self.message = format!("Created planning board {id}");
        } else if let Some(rest) = cmd.strip_prefix("board-list ") {
            let board = story_core::PlanningBoardId(rest.trim().parse()?);
            self.message = self
                .app
                .list_planning_board_items(board)?
                .into_iter()
                .map(|item| {
                    format!(
                        "{} · {} {} at ({}, {})",
                        item.id, item.entity_kind, item.entity_id, item.x, item.y
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("board-export ") {
            let board = story_core::PlanningBoardId(rest.trim().parse()?);
            let title = self
                .app
                .list_planning_boards()?
                .into_iter()
                .find(|candidate| candidate.id == board)
                .ok_or("planning board not found")?
                .title;
            self.message =
                format_planning_board_markdown(&title, &self.app.list_planning_board_items(board)?);
        } else if let Some(rest) = cmd.strip_prefix("board-export-svg ") {
            let board = story_core::PlanningBoardId(rest.trim().parse()?);
            let bytes = self.app.planning_board_svg(board)?;
            let output = write_board_svg_export(
                self.app.project_root(),
                &format!("board-{board}.svg"),
                bytes.as_bytes(),
            )?;
            self.message = format!("Exported SVG planning board to {}", output.display());
        } else if let Some(rest) = cmd.strip_prefix("board-move ") {
            let mut parts = rest.split_whitespace();
            let item = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing board item UUID")?.parse()?,
            );
            let x = parts.next().ok_or("missing x coordinate")?.parse()?;
            let y = parts.next().ok_or("missing y coordinate")?.parse()?;
            self.app.move_planning_board_item(item, x, y)?;
            self.message = format!("Moved planning card to ({x}, {y})");
        } else if let Some(rest) = cmd.strip_prefix("board-resize ") {
            let mut parts = rest.split_whitespace();
            let item = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing board item UUID")?.parse()?,
            );
            let width = parts.next().ok_or("missing width")?.parse()?;
            let height = parts.next().ok_or("missing height")?.parse()?;
            self.app.resize_planning_board_item(item, width, height)?;
            self.message = format!("Resized planning card to {width:.1}×{height:.1}");
        } else if let Some(rest) = cmd.strip_prefix("board-connect ") {
            let mut parts = rest.split_whitespace();
            let board =
                story_core::PlanningBoardId(parts.next().ok_or("missing board UUID")?.parse()?);
            let source = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing source item UUID")?.parse()?,
            );
            let target = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing target item UUID")?.parse()?,
            );
            let label = parts.next().unwrap_or("");
            let id = self
                .app
                .connect_planning_board_items(board, source, target, label)?;
            self.message = format!("Added board connector {id}");
        } else if let Some(rest) = cmd.strip_prefix("board-add ") {
            let mut parts = rest.split_whitespace();
            let board =
                story_core::PlanningBoardId(parts.next().ok_or("missing board UUID")?.parse()?);
            let kind = parts.next().ok_or("missing entity kind")?;
            let entity = parts.next().ok_or("missing entity UUID")?;
            let x: f64 = parts.next().ok_or("missing x coordinate")?.parse()?;
            let y: f64 = parts.next().ok_or("missing y coordinate")?.parse()?;
            let note = parts.collect::<Vec<_>>().join(" ");
            let id = self
                .app
                .add_planning_board_item(board, kind, entity, x, y, &note)?;
            self.message = format!("Placed {kind} on planning board as {id}");
        } else if external_review_workflow::handle(self, cmd)? {
            return Ok(());
        } else if let Some(rest) = cmd.strip_prefix("scratchpad ") {
            let (title, body) = rest.split_once('|').unwrap_or((rest, ""));
            let id = self.app.create_scratchpad_note(title.trim(), body.trim())?;
            self.message = format!("Captured scratchpad note {id}");
        } else if cmd == "scratchpad-list" {
            self.message = self
                .app
                .list_scratchpad_notes(true)?
                .into_iter()
                .map(|note| {
                    format!(
                        "{}{} · {} · {}",
                        if note.pinned { "📌 " } else { "" },
                        note.title,
                        note.state,
                        note.body
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("scratchpad-pin ") {
            let mut parts = rest.split_whitespace();
            let id = story_core::ScratchpadId(parts.next().ok_or("missing note UUID")?.parse()?);
            let pinned = match parts.next().ok_or("use on or off")? {
                "on" => true,
                "off" => false,
                _ => return Err("pin value must be on or off".into()),
            };
            let note = self
                .app
                .list_scratchpad_notes(true)?
                .into_iter()
                .find(|note| note.id == id)
                .ok_or("scratchpad note not found")?;
            self.app
                .update_scratchpad_note(id, &note.title, &note.body, pinned)?;
            self.message = if pinned {
                "Scratchpad note pinned"
            } else {
                "Scratchpad note unpinned"
            }
            .into();
        } else if let Some(rest) = cmd.strip_prefix("scratchpad-promote ") {
            let mut parts = rest.split_whitespace();
            let id = story_core::ScratchpadId(parts.next().ok_or("missing note UUID")?.parse()?);
            let kind = parts.next().ok_or("missing destination kind")?;
            let destination = parts.next().ok_or("missing destination UUID")?;
            self.app.promote_scratchpad_note(id, kind, destination)?;
            self.message =
                format!("Promoted note {id} to {kind} {destination}; source text retained");
        } else if let Some(rest) = cmd.strip_prefix("entity-mentions ") {
            let mut parts = rest.split_whitespace();
            let kind = match parts
                .next()
                .ok_or("use entity-mentions character|location|object UUID")?
            {
                "character" => story_core::MentionEntityKind::Character,
                "location" => story_core::MentionEntityKind::Location,
                "object" => story_core::MentionEntityKind::Object,
                _ => return Err("kind must be character, location, or object".into()),
            };
            let id = parts.next().ok_or("missing entity UUID")?;
            let rows = self.app.confirmed_entity_mention_appearances(kind, id)?;
            if self
                .editor
                .dirty_buffer_ids()
                .iter()
                .any(|identity| identity.starts_with("scene:"))
            {
                return Err("save changed scenes before navigating to indexed mentions".into());
            }
            self.search_locations.clear();
            self.search_result_rows.clear();
            let mut stale = 0usize;
            let mut titles = Vec::new();
            for row in rows {
                let (text, hash) = self.app.load_scene_text(row.scene_id)?;
                if self
                    .editor
                    .get_buffer(&format!("scene:{}", row.scene_id))
                    .is_some_and(|buffer| buffer.saved_hash != hash)
                {
                    stale += 1;
                    continue;
                }
                let stored_start = usize::try_from(row.mention.start_byte)?;
                let stored_end = usize::try_from(row.mention.end_byte)?;
                let start = text
                    .get(stored_start..stored_end)
                    .filter(|quote| *quote == row.mention.quote)
                    .map(|_| stored_start)
                    .or_else(|| {
                        let mut matches = text.match_indices(&row.mention.quote);
                        let first = matches.next()?.0;
                        matches.next().is_none().then_some(first)
                    });
                let Some(start) = start else {
                    stale += 1;
                    continue;
                };
                let end = start + row.mention.quote.len();
                let Some((editor_start, editor_end)) = manuscript_editor_offset(&text, start)
                    .zip(manuscript_editor_offset(&text, end))
                else {
                    stale += 1;
                    continue;
                };
                self.search_locations.push((
                    row.scene_id,
                    editor_start,
                    editor_end,
                    search_source_fingerprint(&text.replace("\r\n", "\n")),
                ));
                self.search_result_rows.push(format_search_result_row(
                    &row.scene_title,
                    &text,
                    start,
                ));
                titles.push(row.scene_title);
            }
            if self.search_locations.is_empty() {
                self.message = if stale == 0 {
                    "No confirmed prose mentions for this entity".into()
                } else {
                    format!("No safe jump: {stale} confirmed mention(s) are stale or ambiguous")
                };
            } else {
                self.search_location_index = self.search_locations.len() - 1;
                self.navigate_search_match(true)?;
                self.message = format!(
                    "{} confirmed textual mention(s) in {}; narrative participation is tracked separately{}",
                    self.search_locations.len(),
                    titles.join(", "),
                    if stale == 0 {
                        String::new()
                    } else {
                        format!(" · skipped {stale} stale/ambiguous mention(s)")
                    }
                );
            }
        } else if cmd == "mentions" {
            let scene = self
                .focused_scene_id()
                .or_else(|| self.active_scene())
                .ok_or("open or select a scene first")?;
            self.message = self
                .app
                .list_scene_mentions(scene)?
                .into_iter()
                .map(|mention| {
                    let candidates = mention
                        .candidates
                        .iter()
                        .map(|candidate| {
                            format!(
                                "{}:{} ({})",
                                candidate.entity_kind, candidate.entity_id, candidate.matched_name
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(
                        "{} · {} · bytes {}..{} · {}",
                        mention.state,
                        mention.quote,
                        mention.start_byte,
                        mention.end_byte,
                        candidates
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if cmd == "mention-preview" {
            let scene = self
                .focused_scene_id()
                .or_else(|| self.active_scene())
                .ok_or("open or select a scene first")?;
            if self.scene_buffer_is_dirty(scene) {
                self.message =
                    "Save the scene before previewing indexed story-bible mentions".into();
                return Ok(());
            }
            let scene_buffer = self
                .editor
                .get_buffer(&format!("scene:{scene}"))
                .ok_or("the focused scene buffer is not loaded")?;
            let (cursor_row, cursor_column) = self
                .focused_registered_pane()
                .ok_or("the focused scene pane is not registered")?
                .cursor;
            let cursor = editor_position_byte(scene_buffer.lines(), cursor_row, cursor_column);
            let (text, hash) = self.app.load_scene_text(scene)?;
            if scene_buffer.saved_hash != hash {
                self.message = "Scene changed on disk · reload before previewing mentions".into();
                return Ok(());
            }
            let mentions = self.app.list_scene_mentions(scene)?;
            let editor_range = |mention: &story_storage::DetectedMentionRecord| {
                let start = usize::try_from(mention.start_byte).ok()?;
                let end = usize::try_from(mention.end_byte).ok()?;
                if text.get(start..end)? != mention.quote {
                    return None;
                }
                manuscript_editor_offset(&text, start).zip(manuscript_editor_offset(&text, end))
            };
            let mention = mentions
                .iter()
                .find(|mention| {
                    editor_range(mention)
                        .is_some_and(|(start, end)| start <= cursor && cursor < end)
                })
                .or_else(|| {
                    mentions.iter().find(|mention| {
                        editor_range(mention)
                            .is_some_and(|(start, end)| start <= cursor && cursor == end)
                    })
                });
            let Some(mention) = mention else {
                self.message = "No indexed story-bible mention at the cursor".into();
                return Ok(());
            };
            let mut details = Vec::new();
            if let (Some(kind), Some(id)) =
                (mention.entity_kind.as_deref(), mention.entity_id.as_deref())
            {
                let profile = match kind {
                    "character" => id
                        .parse()
                        .ok()
                        .and_then(|id| self.app.get_character(story_core::CharacterId(id)).ok())
                        .map(|entity| {
                            format!("{} · {}", entity.preferred_name, entity.description)
                        }),
                    "location" => id
                        .parse()
                        .ok()
                        .and_then(|id| self.app.get_location(story_core::LocationId(id)).ok())
                        .map(|entity| format!("{} · {}", entity.name, entity.description)),
                    "object" => self
                        .app
                        .list_story_objects()?
                        .into_iter()
                        .find(|entity| entity.id.to_string() == id)
                        .map(|entity| format!("{} · {}", entity.name, entity.description)),
                    _ => None,
                };
                if let Some(profile) = profile {
                    details.push(format!("confirmed {kind}: {profile}"));
                }
            } else {
                details.extend(mention.candidates.iter().map(|candidate| {
                    format!(
                        "{} candidate '{}' ({})",
                        candidate.entity_kind, candidate.matched_name, candidate.entity_id
                    )
                }));
            }
            self.message = format!(
                "{} · '{}' · {}{}",
                mention.state,
                mention.quote,
                if details.is_empty() {
                    "no current entity profile".to_owned()
                } else {
                    details.join("; ")
                },
                if mention.state == "confirmed" {
                    " · textual reference only; participation is separate"
                } else {
                    " · unconfirmed candidate; no story facts changed"
                }
            );
        } else if cmd == "typography-preview" {
            let scene_id = self
                .focused_scene_id()
                .or_else(|| self.active_scene())
                .ok_or("open or select a scene first")?;
            if self.scene_buffer_is_dirty(scene_id) {
                self.message = "Save the scene before previewing language typography".into();
                return Ok(());
            }
            let record = self.app.get_scene(scene_id)?;
            let project = self.app.get_project()?;
            let language = record.scene.effective_language_code(&project).to_owned();
            let (text, _) = self.app.load_scene_text(scene_id)?;
            let suggestions = story_analysis::typography_suggestions(&text, &language);
            self.message = if suggestions.is_empty() {
                format!("No typography suggestions for {language}")
            } else {
                suggestions
                    .into_iter()
                    .map(|suggestion| {
                        format!(
                            "{}..{} '{}' → '{}' ({})",
                            suggestion.byte_range.start,
                            suggestion.byte_range.end,
                            suggestion.original,
                            suggestion.replacement,
                            suggestion.message
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
            self.message
                .push_str(" · preview only; manuscript unchanged");
        } else if let Some(value) = cmd.strip_prefix("mention-jump ") {
            let mention_id = story_core::MentionId(value.trim().parse()?);
            let scene_id = self
                .focused_scene_id()
                .or_else(|| self.active_scene())
                .ok_or("open or select a scene first")?;
            if self.scene_buffer_is_dirty(scene_id) {
                return Err("save the scene before jumping to indexed mentions".into());
            }
            let mention = self
                .app
                .list_scene_mentions(scene_id)?
                .into_iter()
                .find(|mention| mention.id == mention_id)
                .ok_or("mention is not in the current scene")?;
            let (text, hash) = self.app.load_scene_text(scene_id)?;
            if self
                .editor
                .get_buffer(&format!("scene:{scene_id}"))
                .is_some_and(|buffer| buffer.saved_hash != hash)
            {
                return Err("scene changed on disk; reload before jumping to mentions".into());
            }
            let start = usize::try_from(mention.start_byte)?;
            let end = usize::try_from(mention.end_byte)?;
            if text.get(start..end) != Some(mention.quote.as_str()) {
                return Err("mention is stale; update the index before jumping".into());
            }
            let offset = manuscript_editor_offset(&text, start)
                .ok_or("mention offset is no longer a valid editor boundary")?;
            let cursor = editor_position_from_byte(&text.replace("\r\n", "\n"), offset)
                .ok_or("mention offset is no longer a valid editor position")?;
            self.open_scene(scene_id)?;
            self.cursor = cursor;
            self.message = format!("Jumped to {} · {}", mention.state, mention.quote);
        } else if let Some(rest) = cmd.strip_prefix("mention-appearances ") {
            let mut parts = rest.split_whitespace();
            let kind = parts.next().ok_or("missing entity kind")?;
            let entity = parts.next().ok_or("missing entity UUID")?;
            let mut appearances = Vec::new();
            for record in self.app.list_scenes(false)? {
                for mention in self.app.list_scene_mentions(record.scene.id)? {
                    if mention.state == "confirmed"
                        && mention.entity_kind.as_deref() == Some(kind)
                        && mention.entity_id.as_deref() == Some(entity)
                    {
                        appearances.push(format!("{} · {}", record.scene.title, mention.quote));
                    }
                }
            }
            self.message = appearances.join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("mention-confirm ") {
            let mut parts = rest.split_whitespace();
            let mention =
                story_core::MentionId(parts.next().ok_or("missing mention UUID")?.parse()?);
            let kind = match parts.next().ok_or("missing candidate kind")? {
                "character" => story_core::MentionEntityKind::Character,
                "location" => story_core::MentionEntityKind::Location,
                "object" => story_core::MentionEntityKind::Object,
                _ => return Err("candidate kind must be character, location or object".into()),
            };
            let entity = parts.next().ok_or("missing entity UUID")?;
            self.app.confirm_scene_mention(mention, kind, entity)?;
            self.message = "Mention confirmed; narrative participation was not changed".into();
        } else if let Some(value) = cmd.strip_prefix("mention-dismiss ") {
            let id = story_core::MentionId(value.trim().parse()?);
            self.app.dismiss_scene_mention(id)?;
            self.message = "Mention dismissed".into();
        } else if let Some(body) = cmd.strip_prefix("comment ") {
            let scene = self.focused_scene_id().ok_or("open a scene first")?;
            if self.scene_buffer_is_dirty(scene) {
                return Err("save the current scene before creating a passage comment".into());
            }
            let ((start_row, start_col), (end_row, end_col)) = self
                .selection_bounds()
                .ok_or("select manuscript text first")?;
            let quote = self.selected_text().ok_or("select manuscript text first")?;
            let editor_lines = self
                .focused_registered_buffer()
                .ok_or("the focused document buffer is unavailable")?
                .lines();
            let start = editor_position_byte(editor_lines, start_row, start_col);
            let end = editor_position_byte(editor_lines, end_row, end_col);
            let id = self.app.create_personal_comment(
                scene,
                start as u64,
                end as u64,
                &quote,
                body.trim(),
            )?;
            self.message = format!("Added personal comment {id} to selected passage");
            let _ = (start_row, start_col, end_row, end_col);
        } else if cmd == "comments" {
            let scene = self
                .focused_scene_id()
                .or_else(|| self.active_scene())
                .ok_or("open or select a scene first")?;
            self.message = self
                .app
                .list_scene_comments(scene)?
                .into_iter()
                .map(|comment| {
                    format!(
                        "{} · {} · {} · {}",
                        comment.state,
                        comment.anchor_state.as_deref().unwrap_or("orphaned"),
                        comment.quote.as_deref().unwrap_or("passage unavailable"),
                        comment.body
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("comment-state ") {
            let mut parts = rest.split_whitespace();
            let id =
                story_core::PersonalCommentId(parts.next().ok_or("missing comment UUID")?.parse()?);
            let state = parts.next().ok_or("use open or resolved")?;
            self.app.set_personal_comment_state(id, state)?;
            self.message = format!("Comment {id} marked {state}");
        } else if let Some(rest) = cmd.strip_prefix("object ") {
            let (name, description) = rest.split_once('|').unwrap_or((rest, ""));
            let id = self
                .app
                .create_story_object(name.trim(), description.trim())?;
            self.message = format!("Created story object {id}");
        } else if narrative_entity_command_workflow::handle(self, cmd)? {
            return Ok(());
        } else if self.handle_chronology_legacy_command(cmd)? {
            return Ok(());
        } else if self.handle_reference_legacy_command(cmd)? {
            return Ok(());
        } else if self.handle_outline_legacy_command(cmd)? {
            return Ok(());
        } else if self.handle_legacy_proposal_command(cmd)? {
            return Ok(());
        } else if project_git_workflow::handle(self, cmd)? {
            return Ok(());
        } else if let Some(label) = cmd.strip_prefix("snapshot ") {
            let scene = self
                .focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?;
            let label = label.trim();
            if label.is_empty() {
                return Err("enter a name for the snapshot".into());
            }
            let (text, expected_hash) = self.find_scope_text(scene, "open")?;
            self.app
                .create_snapshot_from_text(scene, label, &text, &expected_hash)?;
            self.message = format!("Snapshot created: {label}");
        } else if cmd == "history" {
            let scene = self
                .focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?;
            let snapshots = self.app.list_snapshots(scene)?;
            self.switch(Workspace::Revisions);
            if self.workspace == Workspace::Revisions {
                self.refresh()?;
                self.revision_index = revision_items(self)
                    .iter()
                    .position(|(id, _)| *id == scene)
                    .unwrap_or(0);
                self.message = if snapshots.is_empty() {
                    "No snapshots for this scene · create a named snapshot first".into()
                } else {
                    "Select a snapshot and press Enter to compare".into()
                };
            }
        } else if let Some(rest) = cmd.strip_prefix("diff ") {
            let scene = self
                .focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?;
            let id = story_core::SnapshotId(rest.parse()?);
            self.message = self
                .app
                .diff_snapshot(scene, id)?
                .into_iter()
                .filter(|line| line.kind != story_storage::SnapshotLineKind::Equal)
                .map(|line| {
                    format!(
                        "{} {}",
                        match line.kind {
                            story_storage::SnapshotLineKind::Added => '+',
                            story_storage::SnapshotLineKind::Removed => '-',
                            story_storage::SnapshotLineKind::Equal => ' ',
                        },
                        line.text.trim_end()
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("restore ") {
            let scene = self
                .focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?;
            let id = story_core::SnapshotId(rest.parse()?);
            let (_, hash) = self.app.load_scene_text(scene)?;
            self.app.restore_snapshot(scene, id, &hash)?;
            if self.editor.get_buffer(&format!("scene:{scene}")).is_some() {
                self.refresh_saved_scene_buffer(scene)?;
            }
            self.message = "Snapshot restored; prior text was snapshotted".into();
        } else if let Some(rest) = cmd.strip_prefix("restore-lines ") {
            let (id,ranges)=rest.split_once(' ').ok_or("use restore-lines <snapshot> <current-start>:<current-end> <snapshot-start>:<snapshot-end>")?;
            let mut parts = ranges.split_whitespace();
            let (cs, ce) = parts
                .next()
                .ok_or("missing current range")?
                .split_once(':')
                .ok_or("range must be start:end")?;
            let (ss, se) = parts
                .next()
                .ok_or("missing snapshot range")?
                .split_once(':')
                .ok_or("range must be start:end")?;
            let scene = self
                .focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?;
            let id = story_core::SnapshotId(id.parse()?);
            let (_, hash) = self.app.load_scene_text(scene)?;
            self.app.restore_snapshot_lines(
                scene,
                id,
                &hash,
                story_core::SnapshotRestoreSelection {
                    current_start: cs.parse()?,
                    current_end: ce.parse()?,
                    snapshot_start: ss.parse()?,
                    snapshot_end: se.parse()?,
                },
            )?;
            if self.editor.get_buffer(&format!("scene:{scene}")).is_some() {
                self.refresh_saved_scene_buffer(scene)?;
            }
            self.message = "Selected lines restored; prior text was snapshotted".into();
        } else if cmd == "annotations" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .list_reading_annotations(id)?
                .into_iter()
                .enumerate()
                .map(|(index, a)| format!("{index}: {} [{}] {}", a.kind, a.state, a.quote))
                .collect::<Vec<_>>()
                .join(" · ");
        } else if cmd == "bookmarks" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .list_reading_bookmarks(id)?
                .into_iter()
                .enumerate()
                .map(|(index, b)| format!("{index}: {} @{} [{}]", b.title, b.offset_byte, b.state))
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("annotation-jump ") {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            let index: usize = rest.parse()?;
            let annotation = self
                .app
                .list_reading_annotations(id)?
                .get(index)
                .cloned()
                .ok_or("annotation index is out of range")?;
            self.jump_reading(annotation.start_byte)?;
            self.message = format!("Jumped to annotation {index}: {}", annotation.quote);
        } else if let Some(rest) = cmd.strip_prefix("bookmark-jump ") {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            let index: usize = rest.parse()?;
            let bookmark = self
                .app
                .list_reading_bookmarks(id)?
                .get(index)
                .cloned()
                .ok_or("bookmark index is out of range")?;
            self.jump_reading(bookmark.offset_byte)?;
            self.message = format!("Jumped to bookmark {index}: {}", bookmark.title);
        } else if cmd == "terms" {
            let id = self
                .focused_reading_document()
                .ok_or("open a reading document first")?;
            self.message = self
                .app
                .list_reading_terms(id)?
                .into_iter()
                .map(|t| format!("{}: {} {}", t.kind, t.name, t.aliases))
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("jump ") {
            self.jump_reading(rest.parse()?)?;
        } else if let Some(rest) = cmd.strip_prefix("open ") {
            if let Some(i) = self.scenes.iter().position(|s| s.0.to_string() == rest) {
                self.selected = i;
                self.open_selected()?;
            } else {
                self.message = "Scene is not in the outline".into();
            }
        } else if let Some(rest) = cmd.strip_prefix("workspace ") {
            self.switch(
                Workspace::ALL
                    .into_iter()
                    .find(|w| w.title().eq_ignore_ascii_case(rest))
                    .ok_or("unknown workspace")?,
            );
        } else if let Some(code) = cmd.strip_prefix("project-language ") {
            self.app.set_project_language(code.trim())?;
            self.message = format!(
                "Project language set to {}",
                self.app.get_project()?.language_code
            );
        } else if let Some(rest) = cmd.strip_prefix("scene-language ") {
            let (id, language) = rest
                .split_once(' ')
                .ok_or("usage: scene-language <scene-uuid> <BCP-47-tag|inherit>")?;
            let scene = SceneId(id.parse()?);
            let language = language.trim();
            self.app
                .set_scene_language(scene, (language != "inherit").then_some(language))?;
            let project = self.app.get_project()?;
            let record = self.app.get_scene(scene)?;
            self.message = format!(
                "Scene language: {}{}",
                record.scene.effective_language_code(&project),
                if record.scene.language_code.is_some() {
                    " (override)"
                } else {
                    " (inherited)"
                }
            );
        } else if let Some(rest) = cmd.strip_prefix("content-language ") {
            let (id, language) = rest
                .split_once(' ')
                .ok_or("usage: content-language <content-unit-uuid> <BCP-47-tag|inherit>")?;
            let content = story_core::ContentUnitId(id.parse()?);
            let language = language.trim();
            self.app
                .set_content_unit_language(content, (language != "inherit").then_some(language))?;
            let project = self.app.get_project()?;
            let record = self.app.get_content_unit(content)?;
            self.message = format!(
                "Document language: {}{}",
                record.effective_language_code(&project),
                if record.language_code.is_some() {
                    " (override)"
                } else {
                    " (inherited)"
                }
            );
        } else if let Some(rest) = cmd.strip_prefix("scene-word-count-policy ") {
            let (id, value) = rest
                .split_once(' ')
                .ok_or("usage: scene-word-count-policy <scene-uuid> <policy|inherit>")?;
            let scene = SceneId(id.parse()?);
            let mut record = self.app.get_scene(scene)?;
            record.scene.word_count_policy = if value.trim() == "inherit" {
                None
            } else {
                Some(
                    story_core::WordCountPolicy::parse(value.trim())
                        .ok_or("policy must be unicode-words, script-graphemes, or inherit")?,
                )
            };
            self.app.update_scene_metadata(&record.scene)?;
            self.refresh()?;
            let project = self.app.get_project()?;
            self.message = format!(
                "Scene word-count policy: {}",
                record.scene.effective_word_count_policy(&project).as_str()
            );
        } else if let Some(rest) = cmd.strip_prefix("passage-language ") {
            let mut parts = rest.split_whitespace();
            let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
            let start: u64 = parts.next().ok_or("missing start byte")?.parse()?;
            let end: u64 = parts.next().ok_or("missing end byte")?.parse()?;
            let language = parts.next().ok_or("missing BCP-47 language tag")?;
            if parts.next().is_some() {
                return Err(
                    "usage: passage-language <scene-uuid> <start-byte> <end-byte> <tag>".into(),
                );
            }
            let anchor = self.app.tag_passage_language(scene, start, end, language)?;
            self.message = format!("Passage tagged {language} · anchor {anchor}");
        } else if let Some(rest) = cmd.strip_prefix("passage-languages ") {
            let scene = SceneId(rest.trim().parse()?);
            self.message = self
                .app
                .list_passage_language_tags(scene)?
                .into_iter()
                .map(|tag| {
                    format!(
                        "{} [{}..{}] {} · {}",
                        tag.language_code,
                        tag.anchor.start_byte,
                        tag.anchor.end_byte,
                        tag.anchor.state,
                        tag.anchor.quote
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(policy) = cmd.strip_prefix("project-word-count-policy ") {
            let policy = story_core::WordCountPolicy::parse(policy.trim())
                .ok_or("policy must be unicode-words or script-graphemes")?;
            self.app.set_project_word_count_policy(policy)?;
            self.refresh()?;
            self.message = format!("Project word-count policy set to {}", policy.as_str());
        } else if let Some(id) = cmd.strip_prefix("reference-scene ") {
            let id = SceneId(id.parse()?);
            let row = self.app.get_scene(id)?;
            let (content, _) = self.app.load_scene_text(id)?;
            let source_key = format!("scene:{id}");
            let editor_pane = self.focused_registered_pane().map(|pane| pane.pane_id);
            self.open_reference_buffer(source_key.clone(), Some(id), row.scene.title, content);
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("reference scene did not open in a registered pane")?;
            if let Some(editor_pane) = editor_pane {
                self.focus_manual_pane(editor_pane);
            }
            self.message = format!(
                "Reference opened in pane {pane_number} · :reference-next/prev switches buffers"
            );
        } else if let Some(id) = cmd.strip_prefix("reference-research ") {
            let id = story_core::ResearchId(id.parse()?);
            let row = self
                .app
                .list_research_items()?
                .into_iter()
                .find(|row| row.id == id)
                .ok_or("research reference not found")?;
            let content = self.app.load_research_text(id)?;
            let source_key = format!("research:{id}");
            self.open_reference_buffer(source_key.clone(), None, row.title, content);
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("research reference did not open in a registered pane")?;
            self.focus_editor_pane();
            self.message = format!(
                "Reference opened in pane {pane_number} · :reference-next/prev switches buffers"
            );
        } else if let Some(id) = cmd.strip_prefix("reference-character ") {
            let id = story_core::CharacterId(id.parse()?);
            let character = self.app.get_character(id)?;
            let source_key = format!("character:{id}");
            self.open_reference_buffer(
                source_key.clone(),
                None,
                character.preferred_name.clone(),
                format_character_reference(&character),
            );
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("character reference did not open in a registered pane")?;
            self.focus_editor_pane();
            self.message = format!("Character reference opened in pane {pane_number}");
        } else if let Some(id) = cmd.strip_prefix("reference-location ") {
            let id = story_core::LocationId(id.parse()?);
            let location = self.app.get_location(id)?;
            let source_key = format!("location:{id}");
            self.open_reference_buffer(
                source_key.clone(),
                None,
                location.name.clone(),
                format_location_reference(&location),
            );
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("location reference did not open in a registered pane")?;
            self.focus_editor_pane();
            self.message = format!("Location reference opened in pane {pane_number}");
        } else if let Some(id) = cmd.strip_prefix("reference-plotline ") {
            let id = story_core::PlotlineId(id.parse()?);
            let row = self
                .app
                .list_plotlines()?
                .into_iter()
                .find(|row| row.id == id)
                .ok_or("plotline reference not found")?;
            let source_key = format!("plotline:{id}");
            self.open_reference_buffer(
                source_key.clone(),
                None,
                row.name.clone(),
                format!("Plotline: {}\nScenes: {}", row.name, row.scene_count),
            );
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("plotline reference did not open in a registered pane")?;
            self.focus_editor_pane();
            self.message = format!("Plotline reference opened in pane {pane_number}");
        } else if let Some(id) = cmd.strip_prefix("reference-event ") {
            let id = story_core::EventId(id.parse()?);
            let row = self
                .app
                .list_events()?
                .into_iter()
                .find(|row| row.id == id)
                .ok_or("event reference not found")?;
            let characters = self
                .app
                .event_characters(id)?
                .into_iter()
                .map(|item| {
                    let name = self
                        .app
                        .list_characters()
                        .ok()
                        .and_then(|items| {
                            items
                                .into_iter()
                                .find(|x| x.id == item.character_id)
                                .map(|x| x.name)
                        })
                        .unwrap_or_else(|| item.character_id.to_string());
                    format!("{name} ({})", item.role.as_str())
                })
                .collect::<Vec<_>>()
                .join(", ");
            let locations = self
                .app
                .event_locations(id)?
                .into_iter()
                .map(|item| {
                    let name = self
                        .app
                        .list_locations()
                        .ok()
                        .and_then(|items| {
                            items
                                .into_iter()
                                .find(|x| x.id == item.location_id)
                                .map(|x| x.name)
                        })
                        .unwrap_or_else(|| item.location_id.to_string());
                    format!("{name} ({})", item.role.as_str())
                })
                .collect::<Vec<_>>()
                .join(", ");
            let source_key = format!("event:{id}");
            self.open_reference_buffer(
                source_key.clone(),
                None,
                row.title.clone(),
                format!(
                    "Event: {}\nSource time: {}\nStart: {:?}\nEnd: {:?}\nCharacters: {}\nLocations: {}",
                    row.title, row.source_time, row.start, row.end,
                    if characters.is_empty() { "none" } else { &characters },
                    if locations.is_empty() { "none" } else { &locations }
                ),
            );
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("event reference did not open in a registered pane")?;
            self.focus_editor_pane();
            self.message = format!("Event reference opened in pane {pane_number}");
        } else if let Some(id) = cmd.strip_prefix("reference-object ") {
            let id = story_core::StoryObjectId(id.parse()?);
            let row = self
                .app
                .list_story_objects()?
                .into_iter()
                .find(|row| row.id == id)
                .ok_or("object reference not found")?;
            let source_key = format!("object:{id}");
            self.open_reference_buffer(
                source_key.clone(),
                None,
                row.name.clone(),
                format!("Object: {}\n{}", row.name, row.description),
            );
            let pane_number = self
                .focused_pane_number_for_source(&source_key)
                .ok_or("object reference did not open in a registered pane")?;
            self.focus_editor_pane();
            self.message = format!("Object reference opened in pane {pane_number}");
        } else if cmd == "reference-scene-metadata" {
            self.open_scene_metadata_pane()?;
        } else if cmd == "reference-outline" {
            self.open_reference_buffer(
                "outline:project".into(),
                None,
                "Outline".into(),
                outline_reference_text(&self.app)?,
            );
            self.focus_other_pane();
            self.record_tutorial_action("reference-open");
        } else if cmd == "reference-timeline" {
            self.open_reference_buffer(
                "timeline:project".into(),
                None,
                "Story Timeline".into(),
                timeline_reference_text(&self.app),
            );
            self.focus_other_pane();
        } else if cmd == "reference-diagnostics" {
            self.open_reference_buffer(
                "diagnostics:project".into(),
                None,
                "Compile Diagnostics".into(),
                compile_diagnostics_reference_text(&self.app)?,
            );
            self.focus_other_pane();
        } else if cmd == "compile-next" {
            self.navigate_compile_diagnostic(true)?;
        } else if cmd == "compile-previous" {
            self.navigate_compile_diagnostic(false)?;
        } else if cmd == "compile-preview" || cmd == "compile-open-directory" {
            let artifact = latest_compile_output(&self.app)?;
            let target = if cmd == "compile-preview" {
                artifact.clone()
            } else {
                artifact
                    .parent()
                    .map(Path::to_path_buf)
                    .ok_or("Compile output has no containing directory")?
            };
            open_with_system_viewer(&target)?;
            self.message = if cmd == "compile-preview" {
                format!("Opened Compile preview: {}", target.display())
            } else {
                format!("Opened Compile output directory: {}", target.display())
            };
        } else if let Some(index) = cmd.strip_prefix("compile-jump ") {
            let index = index
                .trim()
                .parse::<usize>()
                .map_err(|_| "compile diagnostic index must be a positive integer")?;
            if index == 0 {
                return Err("compile diagnostic indices start at 1".into());
            }
            let diagnostics = self.app.compile_diagnostics()?;
            let diagnostic = diagnostics
                .get(index - 1)
                .cloned()
                .ok_or("compile diagnostic index is no longer present")?;
            let cursor_pane_id = self
                .pane_states
                .panes
                .iter()
                .find(|pane| pane.source_key == "diagnostics:project")
                .map_or(self.focused_pane_id(), |pane| pane.pane_id);
            if let Some(pane) = self.pane_states.get_mut(cursor_pane_id) {
                pane.last_compile_diagnostic = Some(index - 1);
            }
            self.navigate_to_compile_diagnostic(diagnostic)?;
        } else if let Some(terms) = cmd.strip_prefix("reference-search ") {
            let terms = terms.trim();
            if terms.is_empty() {
                return Err("search terms cannot be empty".into());
            }
            self.open_reference_buffer(
                format!("search:{}", encode_hex(terms)),
                None,
                format!("Search: {terms}"),
                search_reference_text(&self.app, terms)?,
            );
            self.focus_other_pane();
        } else if cmd == "reference-follow-card" {
            self.follow_active_scene_card()?;
            self.message =
                "Scene card follows the active scene · :reference-pin to keep it here".into();
        } else if cmd == "reference-pin" {
            if let Some(pane) = self.focused_registered_pane_mut() {
                pane.follow_context = false;
                pane.ownership = PaneOwnership::Author;
                self.message = format!("Pinned reference: {}", pane.title);
                self.save_session()?;
            } else {
                self.message = "No reference pane is open".into();
            }
        } else if cmd == "reference-return" {
            let editor_pane = self
                .pane_states
                .panes
                .iter()
                .find(|pane| {
                    pane.workspace == Workspace::Editor && is_editable_buffer_key(&pane.source_key)
                })
                .map(|pane| pane.pane_id);
            if let Some(editor_pane) = editor_pane.filter(|pane_id| {
                self.pane_layout
                    .as_ref()
                    .is_none_or(|layout| layout.panes().contains(pane_id))
            }) {
                self.focus_manual_pane(editor_pane);
                self.save_session()?;
            } else {
                self.switch_view_in_focused_window(Workspace::Editor)?;
            }
            self.message = "Manuscript editor focused".into();
        } else if cmd == "reference-next" {
            self.cycle_reference(true);
            self.message = "Next reference buffer".into();
        } else if cmd == "reference-prev" {
            self.cycle_reference(false);
            self.message = "Previous reference buffer".into();
        } else if cmd == "reference-move-earlier" {
            self.message = if self.move_focused_pane_order(false)? {
                "Pane moved earlier in the split order".into()
            } else {
                "Pane is already first".into()
            };
            self.save_session()?;
        } else if cmd == "reference-move-later" {
            self.message = if self.move_focused_pane_order(true)? {
                "Pane moved later in the split order".into()
            } else {
                "Pane is already last".into()
            };
            self.save_session()?;
        } else if cmd == "window-swap" {
            if self.pane_states.panes.len() <= 1 {
                return Err("open a reference pane before swapping window sides".into());
            }
            if self.restore_pane_layout.is_some() {
                return Err("restore the pane layout before swapping sides".into());
            }
            self.ensure_manual_pane_layout()?;
            let layout = self
                .pane_layout
                .as_mut()
                .ok_or("the workspace has no pane layout")?;
            let panes = layout.panes();
            if panes.len() != 2 {
                return Err(
                    "swap sides currently requires two panes; use Move Earlier or Move Later"
                        .into(),
                );
            }
            layout.swap_positions(panes[0], panes[1])?;
            self.message = "Pane sides swapped".into();
            self.save_session()?;
        } else if cmd == "window-maximize" {
            self.toggle_focused_window_maximize()?;
        } else if cmd == "window-restore" {
            if let Some(layout) = self.restore_pane_layout.take() {
                self.pane_layout = Some(layout);
                self.pane_states.restore_maximized_scroll_positions();
                self.focus_manual_pane(self.pane_states.focused_id());
            }
            self.editor_focus_mode = false;
            self.message = "Window layout restored".into();
            self.save_session()?;
        } else if cmd == "reference-close" {
            self.close_focused_window()?;
            self.message = "Focused pane closed · other panes and buffers remain open".into();
        } else if let Some(value) = cmd.strip_prefix("outline-collapse ") {
            let node = story_core::NodeId(value.trim().parse()?);
            if !self.collapsed_outline_nodes.contains(&node) {
                self.toggle_outline_node(node)?;
            }
        } else if let Some(value) = cmd.strip_prefix("outline-expand ") {
            let node = story_core::NodeId(value.trim().parse()?);
            if self.collapsed_outline_nodes.contains(&node) {
                self.toggle_outline_node(node)?;
            }
        } else if cmd == "narrow-selected" {
            let node = self
                .selected_outline_branch()
                .ok_or("select a chapter or section heading first")?;
            self.execute_legacy_palette_command(&format!("narrow {node}"))?;
        } else if let Some(node) = cmd
            .strip_prefix("narrow ")
            .or_else(|| cmd.strip_prefix("hoist "))
        {
            let node = story_core::NodeId(node.parse()?);
            let title = self
                .app
                .list_structural_nodes()?
                .into_iter()
                .find(|candidate| candidate.id == node)
                .ok_or("the selected outline branch no longer exists")?
                .title;
            self.refresh_scene_catalog()?;
            self.focused_registered_pane_mut()
                .ok_or("the focused Outline pane is unavailable")?
                .outline_root = Some(node);
            self.collapsed_outline_nodes.remove(&node);
            self.selected = 0;
            self.selected_card_chapter = None;
            self.message =
                format!("Outline narrowed to “{title}” · Widen Outline restores the manuscript");
        } else if cmd == "narrow-passage" {
            let Some(((start_row, start_col), (end_row, end_col))) = self.selection_bounds() else {
                return Err("select a passage first, then use narrow-passage".into());
            };
            let editor_lines = self
                .focused_registered_buffer()
                .ok_or("the focused document buffer is unavailable")?
                .lines();
            let start = editor_position_byte(editor_lines, start_row, start_col);
            let end = editor_position_byte(editor_lines, end_row, end_col);
            if start >= end {
                return Err("the selected passage is empty".into());
            }
            self.narrowed_passage = Some((start, end));
            self.cursor = (start_row, start_col);
            self.editor_selection = None;
            self.extra_cursors.clear();
            self.scroll = 0;
            self.message =
                "Editing view narrowed to selected passage · :widen restores the scene".into();
        } else if cmd == "widen" || cmd == "outline-widen" {
            if self.narrowed_passage.take().is_some() {
                self.message = "Full scene view restored".into();
            }
            let selected_key = outliner_selection_key(self);
            let selected_scene = selected_scene_for_workspace(self);
            if let Some(pane) = self.focused_registered_pane_mut() {
                pane.outline_root = None;
            }
            if self.workspace == Workspace::Outline {
                self.selected = selected_key
                    .and_then(|key| {
                        outline_rows(self)
                            .iter()
                            .position(|row| outline_row_selection_key(row) == key)
                    })
                    .unwrap_or(0);
            } else if self.workspace == Workspace::Cards {
                self.selected = selected_scene
                    .and_then(|id| scene_card_ids(self).iter().position(|scene| *scene == id))
                    .unwrap_or(0);
            }
            self.message = if self.message == "Full scene view restored" {
                "Full scene and outline restored".into()
            } else {
                "Full outline restored".into()
            };
        } else if cmd == "proofread" || cmd.starts_with("proofread ") {
            let mut scope = "current";
            let mut severities = None;
            for argument in cmd.split_whitespace().skip(1) {
                if let Some(filter) = argument.strip_prefix("severity=") {
                    let values = filter.split(',').collect::<std::collections::BTreeSet<_>>();
                    if values.is_empty()
                        || values
                            .iter()
                            .any(|value| !matches!(*value, "error" | "warning" | "information"))
                    {
                        return Err(
                            "severity filter must contain error, warning, or information".into(),
                        );
                    }
                    severities = Some(values);
                } else {
                    scope = argument;
                }
            }
            let target = self.focused_scene_id().or(self.active_scene());
            let records = self.app.list_scenes(false)?;
            let chapter_id = scope
                .strip_prefix("chapter:")
                .map(|value| {
                    uuid::Uuid::parse_str(value)
                        .map(story_core::NodeId)
                        .map_err(|_| "invalid chapter scope UUID")
                })
                .transpose()?;
            let scene_id = if scope == "all" || chapter_id.is_some() {
                None
            } else if scope == "current" {
                Some(target.ok_or("select a scene first")?)
            } else {
                let value = scope.strip_prefix("scene:").unwrap_or(scope);
                Some(
                    uuid::Uuid::parse_str(value)
                        .map(story_core::SceneId)
                        .map_err(|_| "scope must be current, all, scene:UUID, or chapter:UUID")?,
                )
            };
            if let Some(chapter) = chapter_id
                && !self
                    .app
                    .list_structural_nodes()?
                    .iter()
                    .any(|node| node.id == chapter && node.kind == "chapter")
            {
                return Err("chapter scope does not identify a chapter".into());
            }
            let records = records
                .into_iter()
                .filter(|record| {
                    scope == "all"
                        || scene_id == Some(record.scene.id)
                        || chapter_id.is_some_and(|chapter| Some(chapter) == record.chapter_id)
                })
                .collect::<Vec<_>>();
            let mut rows = Vec::new();
            for record in records {
                let (text, _) = self.app.load_scene_text(record.scene.id)?;
                for finding in self.app.proofread_text(&text)? {
                    if severities
                        .as_ref()
                        .is_some_and(|values| !values.contains(finding.severity.as_str()))
                    {
                        continue;
                    }
                    rows.push(format!(
                        "{} {}..{} {} {} · {}",
                        record.scene.title,
                        finding.byte_range.start,
                        finding.byte_range.end,
                        finding.category,
                        finding.severity,
                        finding.message
                    ));
                }
            }
            self.message = if rows.is_empty() {
                "No mechanical proofreading suggestions".into()
            } else {
                rows.join(" | ")
            };
        } else if cmd == "grammar-rules" {
            self.open_grammar_rules_dialog()?;
            return Ok(());
        } else if cmd == "grammar-settings" || cmd.starts_with("grammar-settings ") {
            let mut config = self.app.proofreading_config()?;
            let mut parts = cmd.split_whitespace().skip(1);
            let Some(category) = parts.next() else {
                self.open_grammar_provider_dialog()?;
                return Ok(());
            };
            let category = category.to_owned();
            let Some(action) = parts.next() else {
                return Err("usage: grammar-settings CATEGORY on|off|severity LEVEL | grammar-settings exclude add|remove TERM".into());
            };
            if category == "engine" {
                config.grammar.provider = match action {
                    "harper" => story_analysis::GrammarProviderKind::Harper,
                    "languagetool" => story_analysis::GrammarProviderKind::LanguageTool,
                    _ => return Err("use grammar-settings engine harper|languagetool".into()),
                };
                self.app.save_proofreading_config(&config)?;
                self.message = match config.grammar.provider {
                    story_analysis::GrammarProviderKind::Harper => {
                        "Grammar provider set to embedded Harper".into()
                    }
                    story_analysis::GrammarProviderKind::LanguageTool => format!(
                        "Grammar provider set to local LanguageTool at {} · manuscript text stays on this computer",
                        config.grammar.language_tool_endpoint
                    ),
                };
            } else if category == "endpoint" {
                let endpoint = action;
                story_analysis::LanguageToolGrammarProvider::new(endpoint)?;
                config.grammar.language_tool_endpoint = endpoint.to_owned();
                self.app.save_proofreading_config(&config)?;
                self.message = format!("Local LanguageTool endpoint saved: {endpoint}");
            } else if category == "rule" {
                let rule = action.to_owned();
                let enabled = match parts.next() {
                    Some("on") => true,
                    Some("off") => false,
                    _ => return Err("use grammar-settings rule RULE_ID on|off".into()),
                };
                if config.grammar.provider == story_analysis::GrammarProviderKind::Harper
                    && !story_analysis::harper_rule_names().contains(&rule)
                {
                    return Err(format!("unknown Harper rule: {rule}").into());
                }
                config.grammar.rule_overrides.insert(rule.clone(), enabled);
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Harper rule {rule} {}",
                    if enabled { "enabled" } else { "disabled" }
                );
            } else if category == "background" {
                config.grammar.background_enabled = match action {
                    "on" => true,
                    "off" => false,
                    _ => return Err("use grammar-settings background on|off".into()),
                };
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Background grammar checks {} · run after a scene is saved",
                    if config.grammar.background_enabled {
                        "on"
                    } else {
                        "off"
                    }
                );
            } else if category == "compile" {
                config.grammar.compile_enabled = match action {
                    "on" => true,
                    "off" => false,
                    _ => return Err("use grammar-settings compile on|off".into()),
                };
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Compile-time grammar checks {}",
                    if config.grammar.compile_enabled {
                        "on"
                    } else {
                        "off"
                    }
                );
            } else if category == "exclude" {
                let operation = action;
                let term = parts.collect::<Vec<_>>().join(" ");
                if term.trim().is_empty() {
                    return Err("excluded term cannot be empty".into());
                }
                match operation {
                    "add" => {
                        config.grammar.excluded_terms.insert(term.clone());
                    }
                    "remove" => {
                        config
                            .grammar
                            .excluded_terms
                            .retain(|existing| !existing.eq_ignore_ascii_case(&term));
                    }
                    _ => return Err("operation must be add or remove".into()),
                }
                self.app.save_proofreading_config(&config)?;
                self.message = format!("Proofreading exclusion {}: {term}", operation);
            } else {
                let setting = config
                    .grammar
                    .categories
                    .get_mut(&category)
                    .ok_or_else(|| format!("unknown grammar category: {category}"))?;
                match action {
                    "on" => setting.enabled = true,
                    "off" => setting.enabled = false,
                    "severity" => {
                        let level = parts.next().ok_or(
                            "provide severity: error, warning, information, suggestion, or off",
                        )?;
                        if !matches!(
                            level,
                            "error" | "warning" | "information" | "suggestion" | "off"
                        ) {
                            return Err("invalid severity".into());
                        }
                        setting.severity = level.to_owned();
                        if level == "off" {
                            setting.enabled = false;
                        }
                    }
                    _ => return Err("action must be on, off, or severity".into()),
                }
                let enabled = setting.enabled;
                let severity = setting.severity.clone();
                self.app.save_proofreading_config(&config)?;
                self.message = format!(
                    "Grammar category {category}: {} ({}) · saved",
                    if enabled { "on" } else { "off" },
                    severity
                );
            }
        } else if cmd == "grammar-check" || cmd.starts_with("grammar-check ") {
            let scope = cmd.split_whitespace().nth(1).unwrap_or("current");
            let chapter_id = scope
                .strip_prefix("chapter:")
                .map(|value| {
                    uuid::Uuid::parse_str(value)
                        .map(story_core::NodeId)
                        .map_err(|_| "invalid chapter scope UUID")
                })
                .transpose()?;
            let continuous_sources = (scope == "current")
                .then(|| {
                    self.focused_registered_pane()
                        .and_then(|pane| pane.continuous_edit.as_ref())
                        .map(|view| view.sources.clone())
                })
                .flatten();
            let target = self.focused_scene_id().or(self.active_scene());
            let scene_id = if scope == "all" || chapter_id.is_some() || continuous_sources.is_some()
            {
                None
            } else if scope == "current" {
                Some(target.ok_or("select a scene first")?)
            } else {
                let value = scope.strip_prefix("scene:").unwrap_or(scope);
                Some(
                    uuid::Uuid::parse_str(value)
                        .map(story_core::SceneId)
                        .map_err(|_| "scope must be current, all, scene:UUID, or chapter:UUID")?,
                )
            };
            let project = self.app.get_project()?;
            let mut documents = Vec::new();
            if let Some(sources) = continuous_sources {
                for source in sources {
                    if self
                        .editor
                        .get_buffer(&source.key)
                        .is_some_and(|buffer| buffer.dirty)
                    {
                        return Err("save the continuous manuscript before running Grammar Check so suggestions match the saved source".into());
                    }
                    if let Some(identity) = source.key.strip_prefix("scene:") {
                        let id = story_core::SceneId(uuid::Uuid::parse_str(identity)?);
                        let record = self.app.get_scene(id)?;
                        let (source_text, _) = self.app.load_scene_text(id)?;
                        documents.push(UnicodeReviewDocument {
                            title: source.title,
                            language: record.scene.effective_language_code(&project).to_owned(),
                            source_text,
                            scene_id: Some(id),
                            content_unit_id: None,
                        });
                    } else if let Some(identity) = source.key.strip_prefix("content-unit:") {
                        let id = story_core::ContentUnitId(uuid::Uuid::parse_str(identity)?);
                        let unit = self.app.get_content_unit(id)?;
                        let (source_text, _) = self.app.load_content_unit_text(id)?;
                        documents.push(UnicodeReviewDocument {
                            title: source.title,
                            language: unit.language_code.unwrap_or(project.language_code.clone()),
                            source_text,
                            scene_id: None,
                            content_unit_id: Some(id),
                        });
                    } else {
                        return Err(format!(
                            "continuous manuscript has unsupported source identity {}",
                            source.key
                        )
                        .into());
                    }
                }
            } else {
                let records = self.app.list_scenes(false)?;
                for record in records.into_iter().filter(|record| {
                    scope == "all"
                        || scene_id == Some(record.scene.id)
                        || chapter_id.is_some_and(|chapter| Some(chapter) == record.chapter_id)
                }) {
                    if self.scene_buffer_is_dirty(record.scene.id) {
                        return Err("save the manuscript before running Grammar Check so suggestions match the saved source".into());
                    }
                    let (source_text, _) = self.app.load_scene_text(record.scene.id)?;
                    let language = record.scene.effective_language_code(&project).to_owned();
                    documents.push(UnicodeReviewDocument {
                        title: record.scene.title,
                        language,
                        source_text,
                        scene_id: Some(record.scene.id),
                        content_unit_id: None,
                    });
                }
            }
            if documents.is_empty() {
                return Err("no manuscript documents matched the grammar-check scope".into());
            }
            let mut findings = Vec::new();
            let mut unsupported = Vec::new();
            for document in documents {
                let (text, source_hash) = match (document.scene_id, document.content_unit_id) {
                    (Some(scene), None) => self.app.load_scene_text(scene)?,
                    (None, Some(unit)) => self.app.load_content_unit_text(unit)?,
                    _ => return Err("grammar document has no unique source identity".into()),
                };
                let language_tags = match document.scene_id {
                    Some(scene) => self.app.list_passage_language_tags(scene)?,
                    None => Vec::new(),
                };
                let stale_tags = language_tags
                    .iter()
                    .filter(|tag| tag.anchor.state != "current")
                    .count();
                let overrides = language_tags
                    .iter()
                    .filter(|tag| tag.anchor.state == "current")
                    .map(|tag| {
                        let start = usize::try_from(tag.anchor.start_byte)
                            .map_err(|_| std::io::Error::other("passage start offset overflow"))?;
                        let end = usize::try_from(tag.anchor.end_byte)
                            .map_err(|_| std::io::Error::other("passage end offset overflow"))?;
                        Ok((start..end, tag.language_code.clone()))
                    })
                    .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
                let config = self.app.proofreading_config()?;
                match story_analysis::grammar_check_with_passage_languages_and_config(
                    &text,
                    &document.language,
                    &overrides,
                    &config.grammar,
                ) {
                    Ok(grammar_report) => {
                        for localized in grammar_report.findings {
                            let finding = localized.finding;
                            let expected_text = text[finding.byte_range.clone()].to_owned();
                            let (context_before, context_after) =
                                Self::proofreading_context(&text, finding.byte_range.clone())
                                    .ok_or("Grammar finding has an invalid source range")?;
                            findings.push(ProofreadingAction {
                                scene_id: document.scene_id,
                                content_unit_id: document.content_unit_id,
                                scene_title: document.title.clone(),
                                language: localized.language,
                                source_hash: source_hash.clone(),
                                byte_range: finding.byte_range,
                                expected_text,
                                context_before,
                                context_after,
                                suggestion: finding.suggestions.into_iter().next(),
                                accepted_text: None,
                                category: finding.category,
                                severity: finding.severity,
                                message: finding.message,
                                status: ProofreadingActionStatus::Pending,
                            });
                        }
                        for unsupported_language in grammar_report.unsupported_languages {
                            unsupported.push(format!(
                                "{} [{unsupported_language}]: offline grammar is unavailable; use local spelling tools",
                                document.title,
                            ));
                        }
                        if stale_tags > 0 {
                            unsupported.push(format!(
                                "{}: skipped {stale_tags} passage language tag(s) that need re-anchoring",
                                document.title
                            ));
                        }
                    }
                    Err(error) => unsupported.push(format!("{}: {error}", document.title)),
                }
            }
            let finding_count = findings.len();
            let review = ProofreadingReview {
                findings,
                selected: 0,
                notes: unsupported,
            };
            let body = proofreading_review_text(&review);
            self.open_temporary_activity_buffer(
                "review-language-tools",
                format!("grammar:{}", scope),
                None,
                "Offline Grammar Check".into(),
                body,
            );
            if let Some(pane) = self.focused_registered_pane_mut() {
                pane.proofreading = Some(review);
            }
            self.focus_other_pane();
            self.message = format!(
                "Grammar check complete · {finding_count} finding(s) · A applies a suggestion, I ignores once · manuscript unchanged"
            );
        } else if cmd == "spellcheck"
            || cmd.starts_with("spellcheck ")
            || cmd == "spellcheck-hunspell"
            || cmd.starts_with("spellcheck-hunspell ")
        {
            let hunspell = cmd.starts_with("spellcheck-hunspell");
            let mut parts = cmd.split_whitespace().skip(1);
            let language = parts.next().unwrap_or("en");
            let dictionary = parts.next();
            let executable = parts
                .next()
                .unwrap_or(if hunspell { "hunspell" } else { "aspell" });
            let engine = if hunspell {
                story_document::SpellcheckEngine::Hunspell
            } else {
                story_document::SpellcheckEngine::Aspell
            };
            let findings = spellcheck_terminal_project_with_engine(
                &self.app, language, dictionary, executable, engine,
            )?;
            self.message = if findings.is_empty() {
                "No spelling candidates found; manuscript unchanged".into()
            } else {
                findings
                    .iter()
                    .take(8)
                    .map(|finding| {
                        format!(
                            "{} {}: {}",
                            finding.entity_kind,
                            finding.title,
                            finding
                                .candidates
                                .iter()
                                .map(|(word, count)| format!("{word}×{count}"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            };
        } else if cmd == "thesaurus" || cmd.starts_with("thesaurus ") {
            let word = cmd.strip_prefix("thesaurus").unwrap_or_default().trim();
            if word.is_empty() {
                self.message = "Enter a word to look up; Esc cancels".into();
                return Ok(());
            }
            let language = self.app.get_project()?.language_code.clone();
            let (dictionary_path, fallback_note) = thesaurus_data_path(&language)
                .ok_or_else(|| format!("No local thesaurus data is installed for {language}; set WIDE_THESAURUS_DATA to a local MyThes .dat file"))?;
            let bytes = fs::read(&dictionary_path)?;
            let thesaurus = story_analysis::OfflineThesaurus::parse_mythes_bytes(&bytes)?;
            let senses = thesaurus.lookup(word);
            let source_buffer_id = self.focused_registered_buffer_identity().map(str::to_owned);
            let source_text = self
                .focused_registered_buffer()
                .map(|buffer| buffer.lines().join("\n"))
                .unwrap_or_default();
            let selected_range = self
                .focused_registered_buffer()
                .and_then(|buffer| {
                    self.selection_bounds().map(|(start, end)| {
                        editor_position_byte(buffer.lines(), start.0, start.1)
                            ..editor_position_byte(buffer.lines(), end.0, end.1)
                    })
                })
                .filter(|range| {
                    source_text
                        .get(range.clone())
                        .is_some_and(|text| !text.trim().is_empty())
                })
                .or_else(|| self.word_range_at_cursor());
            let selected_word = selected_range
                .as_ref()
                .and_then(|range| source_text.get(range.clone()))
                .unwrap_or_default()
                .to_owned();
            let selected_range = (selected_word.trim() == word)
                .then_some(selected_range)
                .flatten();
            let mut first_suggestion = None;
            let mut synonyms = Vec::new();
            let mut body = format!(
                "Thesaurus — {word}\nTerm: {word}\nLanguage: {language}\nSource: {}\n\n",
                dictionary_path.display()
            );
            if let Some(note) = fallback_note.as_deref() {
                body.push_str(&format!("{note}\n\n"));
            }
            match senses {
                Some(senses) if !senses.is_empty() => {
                    for sense in senses {
                        body.push_str(sense.part_of_speech.as_deref().unwrap_or("Related terms"));
                        body.push_str(":\n");
                        for synonym in &sense.synonyms {
                            body.push_str("  • ");
                            body.push_str(synonym);
                            body.push('\n');
                            if !synonyms.contains(synonym) {
                                synonyms.push(synonym.clone());
                            }
                            if first_suggestion.is_none() {
                                first_suggestion = Some(synonym.clone());
                            }
                        }
                        body.push('\n');
                    }
                }
                _ => body.push_str("No thesaurus entry was found for this term.\n"),
            }
            if selected_range.is_some() && self.workspace == Workspace::Editor {
                let source_buffer_id = source_buffer_id
                    .ok_or("selected manuscript text has no document-buffer identity")?;
                self.ensure_manual_pane_layout()?;
                let source_key = format!("thesaurus:{}", word.to_lowercase());
                self.open_temporary_activity_buffer(
                    "review-language-tools",
                    source_key,
                    None,
                    format!("Thesaurus · {word}"),
                    body,
                );
                if let Some(pane) = self.focused_registered_pane_mut() {
                    pane.thesaurus = Some(ThesaurusReview {
                        buffer_id: source_buffer_id,
                        source_text,
                        selected_range,
                        selected_word,
                        replacement: first_suggestion,
                        synonyms,
                        selected_synonym: 0,
                    });
                }
                self.focus_other_pane();
            } else {
                self.workspace = Workspace::Reading;
                self.set_focused_reading_document(None)?;
                self.set_reading_text(body);
                self.scroll = 0;
            }
            self.message = if fallback_note.is_some() {
                "Offline thesaurus opened using an available English variant; results are suggestions only".into()
            } else {
                "Offline thesaurus opened; results are suggestions only and manuscript text is unchanged".into()
            };
        } else if cmd == "query-list" {
            self.message = self
                .app
                .list_saved_queries()?
                .into_iter()
                .map(|query| format!("{} {}", query.id, query.name))
                .collect::<Vec<_>>()
                .join(" · ");
        } else if cmd == "query-clear" {
            self.query_view = None;
            self.search_hits.clear();
            self.focused_registered_pane_mut()
                .ok_or("the focused Search pane is unavailable")?
                .scene_search_ids = None;
            self.selected = 0;
            self.message = "Saved query view cleared".into();
        } else if let Some(rest) = cmd.strip_prefix("query-assert-save ") {
            let mut parts = rest.split_whitespace();
            let query = story_core::QueryId(
                parts
                    .next()
                    .ok_or("use query-assert-save QUERY-UUID RULE...")?
                    .parse()?,
            );
            let assertions = parts
                .map(parse_terminal_query_assertion)
                .collect::<Result<Vec<_>, _>>()?;
            self.app.set_query_assertions(query, &assertions)?;
            self.message = format!("Saved {} query assertion(s)", assertions.len());
        } else if let Some(value) = cmd.strip_prefix("query-assert-check ") {
            let query = story_core::QueryId(value.trim().parse()?);
            let assertions = self.app.get_query_assertions(query)?;
            if assertions.is_empty() {
                return Err("query has no saved assertions".into());
            }
            let actual = self.app.run_scene_query(query)?.len();
            let results = assertions
                .iter()
                .map(|assertion| story_analysis::evaluate_query_assertion(actual, assertion))
                .collect::<Vec<_>>();
            self.message = results
                .iter()
                .map(|result| {
                    format!(
                        "{} {} (actual {})",
                        if result.passed { "PASS" } else { "FAIL" },
                        result.expectation,
                        result.actual
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("query-evidence ") {
            let mut parts = rest.split_whitespace();
            let query = story_core::QueryId(
                parts
                    .next()
                    .ok_or("use query-evidence QUERY-UUID SCENE-UUID")?
                    .parse()?,
            );
            let scene = story_core::SceneId(
                parts
                    .next()
                    .ok_or("use query-evidence QUERY-UUID SCENE-UUID")?
                    .parse()?,
            );
            let evidence = self.app.explain_scene_query_match(query, scene)?;
            self.message = evidence
                .iter()
                .map(|fact| {
                    let range = fact
                        .passage_bytes
                        .map(|(start, end)| format!(" [{start}..{end} bytes]"))
                        .or_else(|| {
                            fact.field_bytes.as_ref().map(|(field, start, end)| {
                                format!(" [{field} {start}..{end} bytes]")
                            })
                        })
                        .unwrap_or_default();
                    format!(
                        "{} {}{} · {}",
                        fact.source_kind, fact.source_id, range, fact.detail
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("event-dependency-add ") {
            let mut parts = rest.splitn(4, ' ');
            let predecessor = story_core::EventId(parts.next().ok_or("use event-dependency-add BEFORE-EVENT AFTER-EVENT precedes|requires [NOTES]")?.parse()?);
            let successor = story_core::EventId(
                parts
                    .next()
                    .ok_or("missing successor event UUID")?
                    .parse()?,
            );
            let kind = parts.next().ok_or("missing precedes|requires")?;
            let notes = parts.next().unwrap_or_default().trim();
            self.app
                .add_event_dependency(&story_core::StoryEventDependency {
                    predecessor,
                    successor,
                    kind: kind.into(),
                    notes: notes.into(),
                })?;
            self.message = "Added event dependency".into();
        } else if let Some(rest) = cmd.strip_prefix("event-characters-set ") {
            let (event, specification) = rest.split_once(' ').ok_or("use event-characters-set EVENT-UUID UUID=participant|witness|cause|affected,... (or none)")?;
            let event = story_core::EventId(event.parse()?);
            let participants = parse_event_character_specification(specification)?;
            self.app.set_event_characters(event, &participants)?;
            self.message = format!("Saved {} event character relationships", participants.len());
        } else if let Some(rest) = cmd.strip_prefix("event-locations-set ") {
            let (event, specification) = rest.split_once(' ').ok_or("use event-locations-set EVENT-UUID UUID=occurred_at|starts_at|ends_at,... (or none)")?;
            let event = story_core::EventId(event.parse()?);
            let locations = parse_event_location_specification(specification)?;
            self.app.set_event_locations(event, &locations)?;
            self.message = format!("Saved {} event location relationships", locations.len());
        } else if let Some(rest) = cmd.strip_prefix("event-relationships ") {
            let event = story_core::EventId(rest.trim().parse()?);
            self.message = format!(
                "Characters: {:?} · Locations: {:?}",
                self.app.event_characters(event)?,
                self.app.event_locations(event)?
            );
        } else if cmd == "event-dependency-list" {
            self.message = self
                .app
                .list_event_dependencies()?
                .iter()
                .map(|dep| {
                    format!(
                        "{} {} {} · {}",
                        dep.predecessor, dep.kind, dep.successor, dep.notes
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            if self.message.is_empty() {
                self.message = "No event dependencies".into();
            }
        } else if let Some(rest) = cmd.strip_prefix("event-dependency-update ") {
            let mut parts = rest.splitn(4, ' ');
            let predecessor = story_core::EventId(
                parts
                    .next()
                    .ok_or("use event-dependency-update BEFORE-EVENT AFTER-EVENT KIND NOTES")?
                    .parse()?,
            );
            let successor = story_core::EventId(
                parts
                    .next()
                    .ok_or("missing successor event UUID")?
                    .parse()?,
            );
            let kind = parts.next().ok_or("missing dependency kind")?;
            let notes = parts.next().unwrap_or_default().trim();
            self.app
                .update_event_dependency(&story_core::StoryEventDependency {
                    predecessor,
                    successor,
                    kind: kind.into(),
                    notes: notes.into(),
                })?;
            self.message = "Updated event dependency".into();
        } else if let Some(rest) = cmd.strip_prefix("event-dependency-remove ") {
            let mut parts = rest.split_whitespace();
            let predecessor = story_core::EventId(
                parts
                    .next()
                    .ok_or("use event-dependency-remove BEFORE-EVENT AFTER-EVENT KIND")?
                    .parse()?,
            );
            let successor = story_core::EventId(
                parts
                    .next()
                    .ok_or("missing successor event UUID")?
                    .parse()?,
            );
            let kind = parts.next().ok_or("missing dependency kind")?;
            self.app
                .remove_event_dependency(predecessor, successor, kind)?;
            self.message = "Removed event dependency".into();
        } else if cmd == "event-dependency-check" {
            self.message = self
                .app
                .inspect_event_dependencies()?
                .iter()
                .map(|(dep, result)| {
                    format!(
                        "{:?} {} {} {} · {}",
                        result.status,
                        dep.predecessor,
                        dep.kind,
                        dep.successor,
                        result.evidence.join(", ")
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            if self.message.is_empty() {
                self.message = "No event dependency assertions".into();
            }
        } else if let Some(rest) = cmd.strip_prefix("location-rule-add ") {
            let mut parts = rest.splitn(3, ' ');
            let first_location = story_core::LocationId(
                parts
                    .next()
                    .ok_or("use location-rule-add LOCATION-A LOCATION-B DESCRIPTION")?
                    .parse()?,
            );
            let second_location = story_core::LocationId(
                parts
                    .next()
                    .ok_or("use location-rule-add LOCATION-A LOCATION-B DESCRIPTION")?
                    .parse()?,
            );
            let description = parts.next().unwrap_or_default().trim();
            if description.is_empty() {
                return Err("location rule description cannot be empty".into());
            }
            let rule = story_core::LocationIncompatibilityRule {
                id: story_core::ContinuityRuleId::new(),
                first_location,
                second_location,
                description: description.into(),
                enabled: true,
            };
            self.app.add_location_incompatibility_rule(&rule)?;
            self.message = format!("Added location conflict rule {}", rule.id);
        } else if cmd == "location-rule-list" {
            self.message = self
                .app
                .list_location_incompatibility_rules()?
                .iter()
                .map(|rule| {
                    format!(
                        "{} {} ↔ {} · {}{}",
                        rule.id,
                        rule.first_location,
                        rule.second_location,
                        rule.description,
                        if rule.enabled { "" } else { " (disabled)" }
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("location-rule-update ") {
            let mut parts = rest.splitn(3, ' ');
            let id = story_core::ContinuityRuleId(
                parts
                    .next()
                    .ok_or("use location-rule-update RULE-UUID enabled|disabled DESCRIPTION")?
                    .parse()?,
            );
            let enabled = match parts.next().ok_or("missing enabled|disabled")? {
                "enabled" => true,
                "disabled" => false,
                _ => return Err("rule state must be enabled or disabled".into()),
            };
            let description = parts.next().unwrap_or_default().trim();
            let mut rule = self
                .app
                .list_location_incompatibility_rules()?
                .into_iter()
                .find(|rule| rule.id == id)
                .ok_or("unknown location rule")?;
            rule.enabled = enabled;
            rule.description = description.into();
            self.app.update_location_incompatibility_rule(&rule)?;
            self.message = format!("Updated location rule {id}");
        } else if let Some(id) = cmd.strip_prefix("location-rule-remove ") {
            let id = story_core::ContinuityRuleId(id.trim().parse()?);
            self.app.remove_location_incompatibility_rule(id)?;
            self.message = format!("Removed location rule {id}");
        } else if cmd == "location-rule-check" {
            self.message = self
                .app
                .inspect_location_incompatibilities()?
                .iter()
                .map(|finding| {
                    let status = match finding.status {
                        story_analysis::LocationRuleFindingStatus::DefiniteConflict => "CONFLICT",
                        story_analysis::LocationRuleFindingStatus::PossibleConflict => "POSSIBLE",
                        story_analysis::LocationRuleFindingStatus::Unverified => "UNVERIFIED",
                    };
                    format!(
                        "{status} {} {} ↔ {} · {}",
                        finding.rule_id,
                        finding.first_scene_id,
                        finding.second_scene_id,
                        finding.description
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
            if self.message.is_empty() {
                self.message = "No location-rule findings".into();
            }
        } else if let Some(rest) = cmd.strip_prefix("coverage-add ") {
            let mut parts = rest.splitn(5, ' ');
            let id = parts.next().unwrap_or_default().trim();
            let dimension = parts.next().unwrap_or_default().trim();
            let entity_id = parts.next().unwrap_or_default().trim();
            let minimum_scenes = parts
                .next()
                .ok_or("use coverage-add ID character|plotline|pov|location|event ENTITY-UUID MIN LABEL")?
                .parse::<usize>()?;
            let label = parts.next().unwrap_or_default().trim();
            if id.is_empty()
                || label.is_empty()
                || entity_id.is_empty()
                || !matches!(
                    dimension,
                    "character" | "plotline" | "pov" | "location" | "event"
                )
            {
                return Err("coverage requires a unique ID, supported dimension, entity UUID, minimum and label".into());
            }
            let root = self.app.project_root();
            let mut config = load_coverage_config(root)?;
            if config.requirements.iter().any(|entry| entry.id == id) {
                return Err(
                    format!("coverage requirement {id} already exists; remove it first").into(),
                );
            }
            config.requirements.push(CoverageConfigEntry {
                id: id.into(),
                label: label.into(),
                entity_id: entity_id.into(),
                dimension: dimension.into(),
                minimum_scenes,
            });
            save_coverage_config(root, &config)?;
            self.message = format!("Added coverage requirement {id}");
        } else if let Some(id) = cmd.strip_prefix("coverage-remove ") {
            let root = self.app.project_root();
            let mut config = load_coverage_config(root)?;
            let before = config.requirements.len();
            config.requirements.retain(|entry| entry.id != id.trim());
            if config.requirements.len() == before {
                return Err(format!("unknown coverage requirement {}", id.trim()).into());
            }
            save_coverage_config(root, &config)?;
            self.message = format!("Removed coverage requirement {}", id.trim());
        } else if cmd == "coverage-list" {
            let root = self.app.project_root();
            let config = load_coverage_config(root)?;
            self.message = if config.requirements.is_empty() {
                "No configured coverage requirements".into()
            } else {
                config
                    .requirements
                    .into_iter()
                    .map(|entry| {
                        format!(
                            "{} {} {} ≥{}",
                            entry.id, entry.dimension, entry.label, entry.minimum_scenes
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" · ")
            };
        } else if cmd == "coverage-check" {
            let root = self.app.project_root();
            let data = self.app.analytics_dataset()?;
            self.message = coverage_report_rows(root, &data).join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("link ") {
            let mut parts = rest.splitn(6, ' ');
            let source_kind = parts.next().ok_or("missing source kind")?;
            let source_id = parts.next().ok_or("missing source UUID")?;
            let target_kind = parts.next().ok_or("missing target kind")?;
            let target_id = parts.next().ok_or("missing target UUID")?;
            let link_kind = parse_terminal_link_kind(parts.next().ok_or("missing link kind")?)?;
            let label = parts.next().unwrap_or("").trim();
            self.app.create_story_link(&story_core::StoryLink {
                id: story_core::LinkId::new(),
                source: parse_entity(source_kind, source_id)?,
                source_anchor: None,
                target: parse_entity(target_kind, target_id)?,
                target_anchor: None,
                kind: link_kind,
                label: label.into(),
            })?;
            self.message = "Story link saved".into();
        } else if let Some(rest) = cmd.strip_prefix("outgoing ") {
            let (kind, id) = rest
                .split_once(' ')
                .ok_or("use outgoing <entity-kind> <UUID>")?;
            self.message = self
                .app
                .outgoing_links(parse_entity(kind, id)?)?
                .into_iter()
                .map(|link| {
                    format!(
                        "{} {} → {}:{}",
                        link.kind.as_str(),
                        link.id,
                        link.target.kind(),
                        link.target.id()
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("backlinks ") {
            let (kind, id) = rest
                .split_once(' ')
                .ok_or("use backlinks <entity-kind> <UUID>")?;
            self.message = self
                .app
                .backlinks(parse_entity(kind, id)?)?
                .into_iter()
                .map(|link| {
                    format!(
                        "{} {} ← {}:{}",
                        link.kind.as_str(),
                        link.id,
                        link.source.kind(),
                        link.source.id()
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if cmd == "broken-links" {
            self.message = self
                .app
                .broken_links()?
                .into_iter()
                .map(|broken| format!("{} {}", broken.link_id, broken.reason))
                .collect::<Vec<_>>()
                .join(" · ");
        } else if cmd == "anchors" {
            let scene = self
                .focused_scene_id()
                .or(self.active_scene())
                .ok_or("select a scene first")?;
            self.message = self
                .app
                .list_passage_anchors(scene)?
                .into_iter()
                .map(|a| {
                    format!(
                        "{} {}..{} [{}] {}",
                        a.id, a.start_byte, a.end_byte, a.state, a.quote
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
        } else if let Some(rest) = cmd.strip_prefix("anchor-move ") {
            let mut parts = rest.split_whitespace();
            let anchor = story_core::AnchorId(parts.next().ok_or("missing anchor UUID")?.parse()?);
            let start = parts.next().ok_or("missing start byte")?.parse()?;
            let end = parts.next().ok_or("missing end byte")?.parse()?;
            self.app.reanchor_passage(anchor, start, end)?;
            self.message = format!("Reattached passage anchor {anchor}");
        } else if let Some(rest) = cmd.strip_prefix("transclude ") {
            let scene = SceneId(rest.parse()?);
            self.message = self
                .app
                .expand_scene_transclusions(scene)?
                .into_iter()
                .map(|passage| format!("{}{}", "  ".repeat(passage.depth), passage.text))
                .collect::<Vec<_>>()
                .join("\n");
        } else if let Some(rest) = cmd.strip_prefix("query-save ") {
            let mut parts = rest.split_whitespace();
            let name = parts
                .next()
                .ok_or("use query-save <name> [status=...|character=UUID|present=UUID|mentioned=UUID|absent=UUID|location=UUID|event=UUID|chapter=UUID|text=TERM|plotline=UUID|meta-exists=FIELD|meta-text=FIELD:TEXT|meta-number=FIELD:OP:int|decimal:VALUE|before=TICK|after=TICK|issue=unresolved]")?;
            let mut filters = Vec::new();
            for filter in parts {
                let (key, value) = filter
                    .split_once('=')
                    .ok_or("query filters use key=value")?;
                filters.push(match key {
                    "status" => story_core::SceneQueryFilter::Status(parse_terminal_status(value)?),
                    "not-status" => {
                        story_core::SceneQueryFilter::ExcludeStatus(parse_terminal_status(value)?)
                    }
                    "character" => story_core::SceneQueryFilter::Character(
                        story_core::CharacterId(value.parse()?),
                    ),
                    "present" => story_core::SceneQueryFilter::CharacterPresent(
                        story_core::CharacterId(value.parse()?),
                    ),
                    "mentioned" => story_core::SceneQueryFilter::CharacterMentioned(
                        story_core::CharacterId(value.parse()?),
                    ),
                    "absent" => story_core::SceneQueryFilter::CharacterAbsent(
                        story_core::CharacterId(value.parse()?),
                    ),
                    "location" => story_core::SceneQueryFilter::Location(story_core::LocationId(
                        value.parse()?,
                    )),
                    "event" => {
                        story_core::SceneQueryFilter::Event(story_core::EventId(value.parse()?))
                    }
                    "assembly" => story_core::SceneQueryFilter::Assembly(story_core::AssemblyId(
                        value.parse()?,
                    )),
                    "issue-status" => story_core::SceneQueryFilter::IssueStatus(value.into()),
                    "before-definitely" => {
                        story_core::SceneQueryFilter::TimeBeforeDefinitely(value.parse()?)
                    }
                    "before-possibly" => {
                        story_core::SceneQueryFilter::TimeBeforePossibly(value.parse()?)
                    }
                    "after-definitely" => {
                        story_core::SceneQueryFilter::TimeAfterDefinitely(value.parse()?)
                    }
                    "after-possibly" => {
                        story_core::SceneQueryFilter::TimeAfterPossibly(value.parse()?)
                    }
                    "chapter" => story_core::SceneQueryFilter::Chapter(value.into()),
                    "text" => story_core::SceneQueryFilter::TextContains(value.into()),
                    "meta" => {
                        let (field_id, raw_value) = value
                            .split_once(':')
                            .ok_or("meta filter uses meta=FIELD-UUID:VALUE")?;
                        let field_id = story_core::FieldId(field_id.parse()?);
                        let value = if let Some(value) = raw_value.strip_prefix("int:") {
                            story_core::FieldValue::Integer(value.parse()?)
                        } else if let Some(value) = raw_value.strip_prefix("decimal:") {
                            story_core::FieldValue::Decimal(value.into())
                        } else if let Some(value) = raw_value.strip_prefix("bool:") {
                            story_core::FieldValue::Boolean(value.parse()?)
                        } else if let Some(value) = raw_value.strip_prefix("datetime:") {
                            story_core::FieldValue::DateTime(value.into())
                        } else if let Some(value) = raw_value.strip_prefix("enum:") {
                            story_core::FieldValue::Enum(value.into())
                        } else if let Some(value) = raw_value.strip_prefix("entity:") {
                            story_core::FieldValue::EntityRef(value.into())
                        } else {
                            story_core::FieldValue::Text(raw_value.into())
                        };
                        story_core::SceneQueryFilter::CustomMetadataEquals { field_id, value }
                    }
                    "meta-contains" => {
                        let mut parts = value.splitn(3, ':');
                        let field_id = story_core::FieldId(
                            parts
                                .next()
                                .ok_or("meta-contains uses FIELD-UUID:KIND:ENTITY-UUID")?
                                .parse()?,
                        );
                        let target_kind = parts
                            .next()
                            .ok_or("meta-contains uses FIELD-UUID:KIND:ENTITY-UUID")?
                            .to_owned();
                        let target_id = parts
                            .next()
                            .ok_or("meta-contains uses FIELD-UUID:KIND:ENTITY-UUID")?
                            .to_owned();
                        story_core::SceneQueryFilter::CustomMetadataContainsEntity {
                            field_id,
                            target_kind,
                            target_id,
                        }
                    }
                    "meta-exists" => story_core::SceneQueryFilter::CustomMetadataExists {
                        field_id: story_core::FieldId(value.parse()?),
                    },
                    "meta-text" => {
                        let (field_id, text) = value
                            .split_once(':')
                            .ok_or("meta-text uses FIELD-UUID:TEXT")?;
                        story_core::SceneQueryFilter::CustomMetadataTextContains {
                            field_id: story_core::FieldId(field_id.parse()?),
                            text: text.to_owned(),
                        }
                    }
                    "meta-number" => {
                        let mut parts = value.splitn(4, ':');
                        let field_id = story_core::FieldId(
                            parts
                                .next()
                                .ok_or("meta-number uses FIELD-UUID:OP:int|decimal:VALUE")?
                                .parse()?,
                        );
                        let comparison = match parts.next().ok_or("missing numeric comparison")? {
                            "lt" => story_core::MetadataComparison::LessThan,
                            "lte" => story_core::MetadataComparison::LessThanOrEqual,
                            "eq" => story_core::MetadataComparison::Equal,
                            "ne" => story_core::MetadataComparison::NotEqual,
                            "gte" => story_core::MetadataComparison::GreaterThanOrEqual,
                            "gt" => story_core::MetadataComparison::GreaterThan,
                            _ => {
                                return Err(
                                    "numeric comparison must be lt, lte, eq, ne, gte, or gt".into(),
                                );
                            }
                        };
                        let raw = parts.next().ok_or("missing numeric metadata type")?;
                        let value = parts.next().ok_or("missing numeric metadata value")?;
                        let value = match raw {
                            "int" => story_core::FieldValue::Integer(value.parse()?),
                            "decimal" => story_core::FieldValue::Decimal(value.to_owned()),
                            _ => return Err("numeric metadata type must be int or decimal".into()),
                        };
                        story_core::SceneQueryFilter::CustomMetadataNumberCompare {
                            field_id,
                            comparison,
                            value,
                        }
                    }
                    "character-any" => story_core::SceneQueryFilter::AnyCharacter(
                        value
                            .split(',')
                            .map(|id| id.parse().map(story_core::CharacterId))
                            .collect::<Result<Vec<_>, _>>()?,
                    ),
                    "plotline" => story_core::SceneQueryFilter::Plotline(story_core::PlotlineId(
                        value.parse()?,
                    )),
                    "plotline-any" => story_core::SceneQueryFilter::AnyPlotline(
                        value
                            .split(',')
                            .map(|id| id.parse().map(story_core::PlotlineId))
                            .collect::<Result<Vec<_>, _>>()?,
                    ),
                    "before" => story_core::SceneQueryFilter::TimeBefore(value.parse()?),
                    "after" => story_core::SceneQueryFilter::TimeAfter(value.parse()?),
                    "issue" if value == "unresolved" => {
                        story_core::SceneQueryFilter::UnresolvedIssue
                    }
                    _ => return Err(format!("unsupported query filter: {filter}").into()),
                });
            }
            let query = story_core::SavedSceneQuery {
                id: story_core::QueryId::new(),
                name: name.into(),
                description: String::new(),
                filters,
            };
            self.app.save_scene_query(&query)?;
            self.message = format!("Saved query {} ({})", query.name, query.id);
        } else if let Some(rest) = cmd.strip_prefix("query ") {
            let id = story_core::QueryId(rest.parse()?);
            let saved_queries = self.app.list_saved_queries()?;
            let query = saved_queries
                .iter()
                .find(|query| query.id == id)
                .ok_or("saved query does not exist")?;
            let query_name = query.name.clone();
            self.refresh_scene_catalog()?;
            self.focused_registered_pane_mut()
                .ok_or("the focused Search pane is unavailable")?
                .scene_search_ids = None;
            self.query_view = Some(id);
            self.search_hits.clear();
            self.selected = 0;
            self.workspace = Workspace::Search;
            self.message = format!("{query_name} · dynamic collection");
        } else if let Some(rest) = cmd.strip_prefix("character-absence ") {
            let mut parts = rest.splitn(3, ' ');
            let scene = SceneId(parts.next().ok_or("missing scene UUID")?.parse()?);
            let character =
                story_core::CharacterId(parts.next().ok_or("missing character UUID")?.parse()?);
            let notes = parts.next().unwrap_or("");
            self.app.record_character_absence(scene, character, notes)?;
            self.message = "Explicit character absence recorded".into();
        } else if let Some(rest) = cmd.strip_prefix("query-expression-set ") {
            let (id, source) = rest
                .split_once(' ')
                .ok_or("use query-expression-set QUERY-UUID JSON|clear")?;
            let id = story_core::QueryId(id.parse()?);
            if source == "clear" {
                self.app.set_scene_query_expression(id, None)?;
            } else {
                let expression: story_core::QueryExpression = serde_json::from_str(source)?;
                self.app.set_scene_query_expression(id, Some(&expression))?;
            }
            self.message = format!("Updated query expression {id}");
        } else if let Some(terms) = cmd.strip_prefix("search-all ") {
            self.search_hits = self.app.search_project(terms, 200)?;
            self.focused_registered_pane_mut()
                .ok_or("the focused Search pane is unavailable")?
                .scene_search_ids = Some(Vec::new());
            self.query_view = None;
            self.selected = 0;
            self.switch(Workspace::Search);
            self.message = format!("{} project-wide matches", self.search_hits.len());
        } else if let Some(query) = cmd.strip_prefix("occur ") {
            self.run_named_text_search(query, "current")?;
        } else if let Some(query) = cmd.strip_prefix("grep ") {
            self.run_named_text_search(query, "all")?;
        } else if let Some(query) = cmd.strip_prefix("tags ") {
            self.search_symbol_definitions(query)?;
        } else if let Some(query) = cmd.strip_prefix("refs ") {
            let query = query.trim();
            if query.is_empty() {
                return Err("use refs <name or alias>".into());
            }
            self.remember_editor_location();
            self.find_panel = Some(FindPanel {
                replacing: false,
                mode: story_core::FindMode::Normal,
                case_sensitive: false,
                whole_word: true,
                accent_sensitive: false,
                scope: "all".into(),
                pattern: query.into(),
                replacement: String::new(),
                pattern_cursor: query.graphemes(true).count(),
                replacement_cursor: 0,
                scope_cursor: 3,
                field: FindPanelField::Pattern,
                history_position: None,
                history_draft: None,
                format_filter: None,
                last_enter_search_signature: None,
            });
            self.run_find_panel_search()?;
            self.message = format!(
                "{} raw textual reference(s) for ‘{query}’; text matches do not imply character presence",
                self.search_locations.len()
            );
        } else if self.handle_find_replace_legacy_command(cmd)? {
            return Ok(());
        } else if cmd == "help" {
            self.show_context_help();
        } else {
            self.message =
                "Command not recognised. Open Help or Command Search to find an action.".into();
        }
        Ok(())
    }

    fn apply_edit_macro(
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
    fn macro_selection(&self) -> std::ops::Range<usize> {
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
    fn preview_edit_macro(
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
    fn record_macro_op(&mut self, operation: story_core::EditMacroOp) {
        if let Some((_, operations)) = &mut self.recording_macro {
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
    fn jump_reading(&mut self, offset: u64) -> Result<(), Box<dyn std::error::Error>> {
        let byte = usize::try_from(offset)?;
        let text = self.reading_text();
        let scroll = text
            .get(..byte)
            .ok_or("reading position is outside the text or splits a UTF-8 character")?
            .matches('\n')
            .count();
        self.set_reading_offset(offset);
        self.set_reading_scroll(scroll);
        self.set_reading_focus(true);
        self.switch(Workspace::Reading);
        Ok(())
    }
    fn picture_alt_edit_target(&self) -> Option<(String, std::ops::Range<usize>)> {
        let buffer = self.focused_registered_buffer()?;
        let source = buffer.lines().join("\n");
        let source_offset = if self.renders_manuscript_markdown() {
            let projection =
                story_document::SemanticDocument::parse(source.clone()).editable_projection();
            self.rendered_source_offset_for_cursor(&projection, self.cursor)?
        } else {
            editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1)
        };
        let document = story_document::SemanticDocument::parse(source.clone());
        let range = document.nodes.iter().find_map(|node| {
            (matches!(node.kind, story_document::SemanticKind::Image { .. })
                && node.source.start <= source_offset
                && source_offset <= node.source.end)
                .then(|| markdown_image_alt_range(&source, node))
                .flatten()
        })?;
        Some((source, range))
    }

    fn start_picture_alt_text_edit(&mut self) {
        if self.workspace != Workspace::Editor
            || self.focused_registered_buffer_identity().is_none()
        {
            self.message =
                "Focus a manuscript editor before editing picture alternative text".into();
            return;
        }
        let Some((source, range)) = self.picture_alt_edit_target() else {
            self.message = "Place the manuscript cursor on an inserted picture first".into();
            return;
        };
        self.mode = Some('i');
        self.prompt = source[range]
            .replace("\\[", "[")
            .replace("\\]", "]")
            .replace("\\\\", "\\");
        self.prompt_cursor = grapheme_count(&self.prompt);
        self.prompt_selection_anchor = None;
        self.message =
            "Picture alternative text · edit description · Enter applies · Esc cancels".into();
    }

    fn set_picture_alt_text(&mut self, text: &str) {
        let Some((source, range)) = self.picture_alt_edit_target() else {
            self.message =
                "The picture is no longer at the cursor · alternative text unchanged".into();
            return;
        };
        let replacement = escape_markdown_image_alt_text(text);
        if source.get(range.clone()) == Some(replacement.as_str()) {
            self.message = "Picture alternative text is unchanged".into();
            return;
        }
        self.replace_editor_range(
            range.start,
            range.end,
            &replacement,
            "Picture alternative text updated",
        );
    }

    fn picture_replacement_target(&self) -> Option<PictureReplacementTarget> {
        let buffer_id = self.focused_registered_buffer_identity()?.to_owned();
        let buffer = self.editor.get_buffer(&buffer_id)?;
        let source = buffer.lines().join("\n");
        let source_offset = if self.renders_manuscript_markdown() {
            let projection =
                story_document::SemanticDocument::parse(source.clone()).editable_projection();
            self.rendered_source_offset_for_cursor(&projection, self.cursor)?
        } else {
            editor_position_byte(buffer.lines(), self.cursor.0, self.cursor.1)
        };
        let document = story_document::SemanticDocument::parse(source.clone());
        let image = document.nodes.iter().find(|node| {
            matches!(node.kind, story_document::SemanticKind::Image { .. })
                && node.source.start <= source_offset
                && source_offset <= node.source.end
        })?;
        let alt_range = markdown_image_alt_range(&source, image)?;
        let title = match &image.kind {
            story_document::SemanticKind::Image { title, .. } if !title.is_empty() => {
                Some(title.clone())
            }
            _ => None,
        };
        Some(PictureReplacementTarget {
            buffer_id,
            range: image.source.start..image.source.end,
            original: source[image.source.start..image.source.end].to_owned(),
            alt_text: source[alt_range]
                .replace("\\[", "[")
                .replace("\\]", "]")
                .replace("\\\\", "\\"),
            title,
        })
    }

    fn create_reading_selection(
        &mut self,
        kind: &str,
        body: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let id = self
            .focused_reading_document()
            .ok_or("open a reading document first")?;
        let start = self
            .reading_selection_start()
            .ok_or("press v at the passage start first")?;
        let reading_offset = self.reading_offset();
        let a = start.min(reading_offset) as usize;
        let b = start.max(reading_offset) as usize;
        if a == b {
            return Err("move the reading cursor to select a non-empty passage".into());
        }
        let text = self.reading_text();
        let quote = text
            .get(a..b)
            .ok_or("selection does not align with UTF-8 text boundaries")?
            .to_owned();
        self.app.create_reading_annotation(
            id,
            &story_core::ReadingAnnotationDraft {
                kind: kind.into(),
                start_byte: a as u64,
                end_byte: b as u64,
                quote,
                body: body.into(),
                prefix_context: String::new(),
                suffix_context: String::new(),
            },
        )?;
        self.set_reading_selection_start(None);
        self.message = format!("{kind} saved for selected passage");
        Ok(())
    }

    fn request_revision_hunk_restore(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let diff = self.app.diff_snapshot(scene, snapshot)?;
        let hunks = revision_hunks(&diff);
        if self.revision_hunk >= hunks.len() {
            return Err("the selected snapshot has no changed hunk".into());
        }
        let snapshot_label = self
            .app
            .list_snapshots(scene)?
            .into_iter()
            .find(|entry| entry.id == snapshot)
            .map(|entry| entry.label)
            .unwrap_or_else(|| "selected snapshot".into());
        self.mode = Some('V');
        self.prompt = format!(
            "Restore hunk {}/{} from ‘{}’? Enter/y confirms · Esc cancels",
            self.revision_hunk + 1,
            hunks.len(),
            snapshot_label
        );
        self.message =
            "Only the highlighted hunk will be replaced; current text is preserved in a new snapshot"
                .into();
        Ok(())
    }

    fn confirm_revision_hunk_restore(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let diff = self.app.diff_snapshot(scene, snapshot)?;
        let hunk = revision_hunks(&diff)
            .get(self.revision_hunk)
            .cloned()
            .ok_or("the selected snapshot has no changed hunk")?;
        let (_, expected_hash) = self.app.load_scene_text(scene)?;
        self.app
            .restore_snapshot_lines(scene, snapshot, &expected_hash, hunk.selection)?;
        if self.editor.get_buffer(&format!("scene:{scene}")).is_some() {
            self.refresh_saved_scene_buffer(scene)?;
        }
        if self.focused_scene_id() == Some(scene) {
            self.cursor = (0, 0);
            self.editor_selection = None;
        }
        self.mode = None;
        self.prompt.clear();
        self.revision_diff = None;
        self.revision_hunk = 0;
        self.refresh()?;
        self.message = "Selected revision hunk restored; previous text was snapshotted".into();
        Ok(())
    }

    fn request_revision_document_restore(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let record = self
            .app
            .list_snapshots(scene)?
            .into_iter()
            .find(|entry| entry.id == snapshot)
            .ok_or("the selected snapshot is no longer available")?;
        let (_, current) = self.app.load_scene_text(scene)?;
        let (_, snapshot_text) = self.app.load_snapshot(snapshot)?;
        self.mode = Some('W');
        self.prompt = format!(
            "Replace the entire document with ‘{}’? Enter/y confirms · Esc cancels",
            record.label
        );
        self.message = format!(
            "This replaces {} current characters with {} snapshot characters; current text will be saved as a new snapshot",
            current.chars().count(),
            snapshot_text.chars().count()
        );
        Ok(())
    }

    fn confirm_revision_document_restore(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.revision_scene.ok_or("open a snapshot diff first")?;
        let snapshot = self.revision_diff.ok_or("open a snapshot diff first")?;
        if self.revision_scene_buffer_is_dirty() {
            return Err(
                "save the selected scene's unsaved edits before restoring a revision".into(),
            );
        }
        let (_, expected_hash) = self.app.load_scene_text(scene)?;
        self.app.restore_snapshot(scene, snapshot, &expected_hash)?;
        if self.editor.get_buffer(&format!("scene:{scene}")).is_some() {
            self.refresh_saved_scene_buffer(scene)?;
        }
        if self.focused_scene_id() == Some(scene) {
            self.cursor = (0, 0);
            self.editor_selection = None;
        }
        self.mode = None;
        self.prompt.clear();
        self.revision_diff = None;
        self.revision_hunk = 0;
        self.refresh()?;
        self.message =
            "Entire document restored from snapshot; previous text was snapshotted".into();
        Ok(())
    }
}

fn open_default_manuscript_if_unrestored(
    state: &mut AppState,
    has_saved_session: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !has_saved_session {
        if let Some(scene) = state.scenes.first().map(|scene| scene.0) {
            state.open_scene(scene)?;
        } else if let Some(unit) = state
            .app
            .list_content_units(false)?
            .first()
            .map(|unit| unit.id)
        {
            state.open_content_unit(unit)?;
        } else {
            state.switch(match state.app.get_project()?.book_type {
                story_core::BookType::Fiction => Workspace::Cards,
                story_core::BookType::Nonfiction | story_core::BookType::Custom => {
                    Workspace::Outline
                }
            });
        }
    }
    Ok(())
}

fn handle_interactive_key(state: &mut AppState, key: KeyEvent) -> bool {
    let diagnostic_started = diagnostics::enabled().then(Instant::now);
    let prefix_was_active = state.window_prefix_active;
    let result = handle(state, key);
    if let Some(started) = diagnostic_started {
        diagnostics::completed(result.is_err(), started.elapsed());
    }
    // Prefix chords are workspace commands, not editor movement. In
    // particular, Ctrl+Backslash and its following key must not scroll the
    // focused document back to the caret merely because the global wrapper
    // normally keeps the caret visible after input.
    if !prefix_was_active
        && !state.window_prefix_active
        && !matches!(key.code, KeyCode::PageUp | KeyCode::PageDown)
    {
        state.ensure_editor_cursor_visible();
    }
    handle_interactive_result(state, result)
}

/// Opt-in PTY-only trace for the backup-failure choice path. It records no
/// manuscript text or general printable keys; the trace exists to distinguish
/// a missing terminal event from a modal-dispatch failure in a flaky test.
fn trace_backup_choice_key(
    stage: &str,
    state: &AppState,
    key: KeyEvent,
    pending_transition: Option<backup_policy::PendingBackupTransition>,
    transition_bypass: bool,
) {
    let backup_choice = matches!(
        key.code,
        KeyCode::Esc | KeyCode::Char('r' | 'R' | 'x' | 'X')
    );
    let menu_key = matches!(key.code, KeyCode::F(10) | KeyCode::Char('/'));
    let quit_request =
        key.code == KeyCode::Char('q') && key.modifiers.contains(KeyModifiers::CONTROL);
    if (!backup_choice && !quit_request && !menu_key)
        || (state.mode != Some('b') && !matches!(stage, "handled") && !quit_request)
    {
        return;
    }
    let Some(path) = env::var_os("WIDE_TEST_BACKUP_KEY_TRACE").map(PathBuf::from) else {
        return;
    };
    use std::io::Write;
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "{stage} code={:?} modifiers={:?} mode={:?} close_prompt={} quit_requested={} pending={pending_transition:?} bypass={transition_bypass}",
            key.code,
            key.modifiers,
            state.mode,
            state.prompt.contains("Close Anyway"),
            state.quit_requested
        );
    }
}

fn trace_test_menu_enter(menu: MenuState, entries: &[CommandSpec]) {
    let Some(path) = env::var_os("WIDE_TEST_MENU_TRACE").map(PathBuf::from) else {
        return;
    };
    let command_id = entries
        .get(menu.selected)
        .map_or("<no-command>", |spec| spec.id);
    use std::io::Write;
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "enter menu_index={} selected={} command={command_id}",
            menu.top, menu.selected
        );
    }
}

fn trace_test_menu_input(stage: &str, state: &AppState, key: KeyEvent) {
    if !matches!(key.code, KeyCode::Enter | KeyCode::Esc | KeyCode::F(10)) {
        return;
    }
    let Some(path) = env::var_os("WIDE_TEST_MENU_TRACE").map(PathBuf::from) else {
        return;
    };
    let menu = state
        .menu
        .map(|menu| format!("{}/{}", menu.top, menu.selected))
        .unwrap_or_else(|| "closed".into());
    use std::io::Write;
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "key stage={stage} code={:?} menu={menu} mode={:?} file_browser={} close_prompt={}",
            key.code,
            state.mode,
            state.file_browser.is_some(),
            state.prompt.contains("Close Anyway")
        );
    }
}

fn trace_backup_transition(stage: &str, state: &AppState, elapsed: Option<Duration>) {
    let Some(path) = env::var_os("WIDE_TEST_BACKUP_KEY_TRACE").map(PathBuf::from) else {
        return;
    };
    use std::io::Write;
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let elapsed_us =
            elapsed.map_or_else(|| "pending".to_owned(), |time| time.as_micros().to_string());
        let _ = writeln!(
            file,
            "{stage} elapsed_us={elapsed_us} mode={:?} close_prompt={} message={}",
            state.mode,
            state.prompt.contains("Close Anyway"),
            state.message.replace(['\n', '\r'], " ")
        );
    }
}

fn handle_interactive_result(
    state: &mut AppState,
    result: Result<bool, Box<dyn std::error::Error>>,
) -> bool {
    match result {
        Ok(should_quit) => should_quit || std::mem::take(&mut state.quit_requested),
        Err(error) => {
            state.message = format!("Action could not be completed: {error}");
            false
        }
    }
}

struct RawModeGuard {
    enabled: bool,
}

impl RawModeGuard {
    fn enable() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self { enabled: true })
    }

    fn suspend(&mut self) -> io::Result<()> {
        if self.enabled {
            disable_raw_mode()?;
            self.enabled = false;
        }
        Ok(())
    }

    fn resume(&mut self) -> io::Result<()> {
        if !self.enabled {
            enable_raw_mode()?;
            self.enabled = true;
        }
        Ok(())
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        if self.enabled {
            let _ = disable_raw_mode();
        }
    }
}

fn main() -> std::process::ExitCode {
    match run_with_diagnostics() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("WIDE: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run_with_diagnostics() -> Result<(), Box<dyn std::error::Error>> {
    let arguments = env::args_os().skip(1).collect::<Vec<_>>();
    if arguments
        .first()
        .is_some_and(|argument| argument == "--extract-session-recovery")
    {
        if arguments.len() != 3 {
            return Err(
                "Usage: writers-ide-terminal --extract-session-recovery SESSION_JSON NEW_DIRECTORY"
                    .into(),
            );
        }
        let destination = Path::new(&arguments[2]);
        let count = session_recovery::extract(Path::new(&arguments[1]), destination)?;
        println!(
            "Recovered {count} buffer(s) to {}. Original files were not changed.",
            destination.display()
        );
        return Ok(());
    }
    let debug = env::args()
        .any(|argument| matches!(argument.as_str(), "--debug" | "--diagnose-input"))
        || env::var_os("WIDE_PANE_NAV_DIAGNOSTIC_LOG").is_some();
    if debug {
        let path = diagnostics::enable()?;
        eprintln!("DEBUG ACTIVE · Diagnostic log: {}", path.display());
    }
    let result = diagnostics::observe("application-session", run_application);
    diagnostics::lifecycle("shutdown", if result.is_ok() { "ok" } else { "error" });
    let diagnostic_log = diagnostics::log_path();
    diagnostics::shutdown();
    if let Some(path) = diagnostic_log {
        eprintln!(
            "Diagnostic log: {} (completed segments are compressed)",
            path.display()
        );
    }
    result
}

fn run_application() -> Result<(), Box<dyn std::error::Error>> {
    // Enter raw mode before project recovery/opening. ASCII 0x1C is the
    // configured VQUIT byte in cooked mode; cfmakeraw clears ISIG so it is
    // buffered as input rather than terminating WIDE while a project opens.
    let mut _raw_mode = RawModeGuard::enable()?;
    let arguments = env::args().skip(1);
    let incomplete_cleanup_failures = cleanup_incomplete_staged_projects();
    let discard_cleanup_failures = cleanup_staged_project_discards();
    let (completed_promotions, promotion_conflicts) = reconcile_staged_promotions();
    let recoverable_stages = recoverable_staged_projects();
    let arguments = arguments.collect::<Vec<_>>();
    let explicit_project = arguments
        .into_iter()
        .find(|argument| !matches!(argument.as_str(), "--debug" | "--diagnose-input"))
        .map(Into::into);
    let onboarding_path = user_tutorial_preferences_path();
    let startup_preferences = onboarding::load(&onboarding_path).unwrap_or_default();
    let recent_projects_path = user_recent_projects_path();
    let recent_last_project = load_recent_projects(&recent_projects_path)
        .unwrap_or_default()
        .into_iter()
        .find(|path| path.join("project.toml").is_file() && path.join("story.db").is_file());
    let mut show_startup_chooser = startup_preferences.startup_chooser_enabled();
    if explicit_project.is_none()
        && !startup_preferences.startup_chooser_enabled()
        && recent_last_project.is_none()
        && recoverable_stages.is_empty()
        && completed_promotions.is_empty()
    {
        // Without an existing project there is nothing safe to auto-resume.
        // Fall back to the project chooser instead of opening disposable work.
        show_startup_chooser = true;
    }
    let (project_path, startup_scratch) = if explicit_project.is_none() {
        if let Some(path) = completed_promotions.last() {
            (path.clone(), None)
        } else if recoverable_stages.is_empty()
            && !show_startup_chooser
            && let Some(path) = recent_last_project.as_ref()
        {
            (path.clone(), None)
        } else {
            prepare_startup_project(None)?
        }
    } else {
        prepare_startup_project(explicit_project)?
    };
    let (function_bindings, function_warning) = load_bindings_or_default(&project_path);
    let (command_bindings, command_warning) = load_command_bindings_or_default(&project_path);
    let (context_command_bindings, context_command_warning) =
        load_context_command_bindings_or_default(&project_path);
    let mut app = match diagnostics::observe("project-open-and-recovery", || {
        WriterApp::open_project(&project_path)
    }) {
        Ok(app) => app,
        Err(error) => {
            drop(_raw_mode);
            eprintln!(
                "WIDE could not open the project at {}: {error}",
                project_path.display()
            );
            eprintln!(
                "If another WIDE session is using this project, close that session and try again."
            );
            return Err(error.into());
        }
    };
    diagnostics::observe("writing-challenge-recovery", || {
        app.recover_interrupted_writing_challenges()
    })?;
    let mut state = AppState::new(app, function_bindings);
    state.workspace = default_authoring_workspace(state.app.get_project()?.book_type);
    state.temporary_project = startup_scratch.is_some() || is_staged_project(&project_path);
    state.recent_projects_path = Some(recent_projects_path.clone());
    state.command_bindings = command_bindings;
    state.context_command_bindings = context_command_bindings;
    state.message = [function_warning, command_warning, context_command_warning]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    if startup_scratch.is_none()
        && let Err(error) = remember_recent_project(&recent_projects_path, &project_path)
    {
        state.message = [
            state.message.clone(),
            format!("Recent-project history was not saved: {error}"),
        ]
        .into_iter()
        .filter(|message| !message.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    }
    if startup_scratch.is_none() && is_staged_project(&project_path) {
        for staged in recoverable_stages.iter().rev() {
            if let Err(error) = remember_recent_project(&recent_projects_path, staged) {
                state.message = format!(
                    "Recovered work is open; another staged project could not be added to Recent Projects: {error}"
                );
                break;
            }
        }
        if state.message.is_empty() {
            state.message = "Recovered your temporary working project · it is saved locally and can be continued or saved to a permanent location".into();
        } else {
            state.message = format!(
                "Recovered your temporary working project · {}",
                state.message
            );
        }
    }
    if !discard_cleanup_failures.is_empty() {
        state.message = format!(
            "{} · A previously discarded temporary project could not be removed: {}",
            state.message,
            discard_cleanup_failures.join("; ")
        );
    }
    if !incomplete_cleanup_failures.is_empty() {
        state.message = format!(
            "{} · Incomplete temporary work could not be cleaned up: {}",
            state.message,
            incomplete_cleanup_failures.join("; ")
        )
        .trim_start_matches(" · ")
        .to_owned();
    }
    if !completed_promotions.is_empty() {
        let path = completed_promotions.last().expect("non-empty above");
        state.message = format!(
            "Recovered a completed Save As at {} · the permanent copy is open",
            path.display()
        );
    }
    if !promotion_conflicts.is_empty() {
        state.message = format!("{} · {}", state.message, promotion_conflicts.join(" · "))
            .trim_start_matches(" · ")
            .to_owned();
    }
    let has_saved_session = state.session_path().exists();
    state.restore_session()?;
    state.refresh()?;
    open_default_manuscript_if_unrestored(&mut state, has_saved_session)?;
    match onboarding::load(&onboarding_path) {
        Ok(preferences) if show_startup_chooser => {
            state.help_panel = Some(welcome_panel(preferences.active_tutorial.is_some()));
            state.message =
                "Start screen · choose Resume, New, Open, Recent, Import, or a tutorial".into();
        }
        Ok(preferences) if is_staged_project(&project_path) => {
            if let Some(progress) = preferences.active_tutorial.as_ref() {
                state.help_panel = Some(tutorial_panel_at(
                    progress.track,
                    progress.step,
                    &onboarding_path,
                ));
            }
        }
        Ok(preferences) if !preferences.welcome_seen || preferences.active_tutorial.is_some() => {
            state.help_panel = Some(welcome_panel(preferences.active_tutorial.is_some()));
        }
        Ok(_) => {}
        Err(error) => {
            state.message = format!("{} · Tutorial progress unavailable: {error}", state.message)
                .trim_start_matches(" · ")
                .to_owned();
        }
    }
    show_recovered_manuscript_notice(&mut state);
    state.scratch_guard = startup_scratch;
    diagnostics::refresh(&state);
    let mut terminal = setup()?;
    let result = run(&mut terminal, &mut state, &mut _raw_mode);
    restore(&mut terminal)?;
    drop(state);
    for failure in cleanup_staged_project_discards() {
        eprintln!("Could not remove discarded temporary project: {failure}");
    }
    result
}

fn is_window_prefix_key(key: KeyEvent) -> bool {
    (matches!(key.code, KeyCode::Char('4' | '\\')) && key.modifiers == KeyModifiers::CONTROL)
        || (key.code == KeyCode::Char('\u{1c}') && key.modifiers.is_empty())
}

fn is_window_prefix_followup(key: KeyEvent) -> bool {
    match key.code {
        KeyCode::Tab | KeyCode::BackTab | KeyCode::Esc => {
            key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT
        }
        KeyCode::Char(
            '1'..='4' | 'h' | 'H' | 'v' | 'V' | 'x' | 'X' | 'm' | 'M' | 'p' | 'P' | '?',
        ) => key.modifiers.is_empty() || key.modifiers == KeyModifiers::SHIFT,
        _ => false,
    }
}

fn pane_navigation_key_event(key: KeyEvent) -> serde_json::Value {
    serde_json::json!({
        "code": format!("{:?}", key.code),
        "modifiers": format!("{:?}", key.modifiers),
        "kind": format!("{:?}", key.kind),
        "state": format!("{:?}", key.state),
    })
}

fn pane_navigation_focus_identity(state: &AppState) -> serde_json::Value {
    let pane_id = state
        .pane_layout
        .as_ref()
        .map(|_| state.pane_states.focused_id());
    let pane = pane_id
        .and_then(|id| state.pane_states.get(id))
        .or_else(|| state.pane_states.get(state.pane_states.focused_id()));
    serde_json::json!({
        "pane_id": pane.map(|pane| pane.pane_id),
    })
}

fn pane_navigation_debug_key_label(key: KeyEvent) -> String {
    if key.code == KeyCode::Char('\\') && key.modifiers == KeyModifiers::CONTROL {
        return r"Ctrl+\".into();
    }
    if key.code == KeyCode::Char('\u{1c}') && key.modifiers.is_empty() {
        return "FS".into();
    }
    if key.code == KeyCode::Char('4') && key.modifiers == KeyModifiers::CONTROL {
        return "Ctrl+4".into();
    }
    format_key_event(key)
}

fn pane_navigation_modal_state(state: &AppState) -> Vec<&'static str> {
    let mut active = Vec::new();
    if state.menu.is_some() {
        active.push("menu");
    }
    if state.file_browser.is_some() {
        active.push("file-browser");
    }
    if state.mode.is_some() {
        active.push("mode");
    }
    if state.help_panel.is_some() {
        active.push("help-panel");
    }
    if state.find_panel.is_some() {
        active.push("find-panel");
    }
    if state.keybinding_manager.is_some() {
        active.push("keybinding-manager");
    }
    if state.editor_preferences_dialog.is_some() {
        active.push("editor-preferences");
    }
    macro_rules! modal {
        ($($field:ident),* $(,)?) => {
            $(if state.$field.is_some() { active.push(stringify!($field)); })*
        };
    }
    modal!(
        command_palette,
        recent_project_picker,
        series_form,
        scene_open_picker,
        structural_conversion,
        bulk_node_insert,
        scene_status_picker,
        unicode_scope_picker,
        unicode_paste_review,
        unicode_policy_dialog,
        manuscript_status_settings,
        macro_preview,
        multi_replace_preview,
        snippet_preview,
        snippet_chooser,
        special_character_picker,
        window_layout_picker,
    );
    active
}

fn pane_navigation_dispatch_probe(state: &AppState, key: KeyEvent) -> serde_json::Value {
    if state.window_prefix_active {
        return serde_json::json!({
            "route": "global-window-prefix-handler",
            "command_id": null,
        });
    }
    if let Some((_, command_id)) = state
        .command_bindings
        .iter()
        .find(|(event, _)| same_keycode(event.code, key.code) && event.modifiers == key.modifiers)
    {
        return serde_json::json!({
            "route": "global-command-binding",
            "command_id": command_id,
        });
    }
    let context = active_keybinding_context(state);
    if let Some(binding) = state.context_command_bindings.iter().find(|binding| {
        binding.context == context
            && binding.sequence.first().is_some_and(|event| {
                same_keycode(event.code, key.code) && event.modifiers == key.modifiers
            })
    }) {
        return serde_json::json!({
            "route": if binding.sequence.len() == 1 {
                "contextual-command-binding"
            } else {
                "contextual-sequence-prefix"
            },
            "command_id": binding.command_id,
        });
    }
    if let Some(command) = registered_global_command_for_key(state, key) {
        return serde_json::json!({
            "route": "registered-global-command",
            "command_id": command.id,
        });
    }
    serde_json::json!({
        "route": "modal-or-workspace-handler",
        "command_id": null,
    })
}

fn prepare_startup_project(
    explicit_path: Option<std::path::PathBuf>,
) -> Result<(std::path::PathBuf, Option<tempfile::TempDir>), Box<dyn std::error::Error>> {
    if let Some(path) = explicit_path {
        return Ok((path, None));
    }
    if let Some(path) = recoverable_staged_projects().into_iter().next() {
        return Ok((path, None));
    }
    let scratch = tempfile::Builder::new()
        .prefix("writers-ide-startup-")
        .tempdir()?;
    let path = scratch.path().join("Temporary Start Project");
    WriterApp::create_project(&path, "Temporary Start Project")?;
    Ok((path, Some(scratch)))
}
fn setup() -> Result<Terminal<CrosstermBackend<io::Stdout>>, io::Error> {
    enable_raw_mode()?;
    let mut out = io::stdout();
    execute!(
        out,
        EnterAlternateScreen,
        crossterm::event::EnableBracketedPaste,
        crossterm::event::PushKeyboardEnhancementFlags(
            crossterm::event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
        )
    )?;
    Terminal::new(CrosstermBackend::new(out))
}

fn restore(t: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(
        t.backend_mut(),
        LeaveAlternateScreen,
        crossterm::event::DisableMouseCapture,
        crossterm::event::DisableBracketedPaste,
        crossterm::event::PopKeyboardEnhancementFlags
    )?;
    t.show_cursor()
}

/// Invalidate Ratatui's diff buffers and clear the fullscreen view without
/// asking the terminal emulator for its physical cursor position. Some SSH
/// clients and busy terminals omit or delay CPR replies; screen transitions
/// and resizes must remain independent of that optional terminal query.
fn clear_terminal_for_redraw(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), io::Error> {
    let size = terminal.size()?;
    terminal.resize(Rect::new(0, 0, size.width, size.height))
}

fn run(
    t: &mut Terminal<CrosstermBackend<io::Stdout>>,
    s: &mut AppState,
    raw_mode: &mut RawModeGuard,
) -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(unix)]
    let (shutdown_signal, _hangup_registration, _terminate_registration) = {
        let shutdown_signal = Arc::new(AtomicBool::new(false));
        let hangup = signal_hook::flag::register(
            signal_hook::consts::signal::SIGHUP,
            Arc::clone(&shutdown_signal),
        )?;
        let terminate = signal_hook::flag::register(
            signal_hook::consts::signal::SIGTERM,
            Arc::clone(&shutdown_signal),
        )?;
        (shutdown_signal, hangup, terminate)
    };
    s.repair_focused_pane_identity();
    let mut autosave_deadline: Option<Instant> = None;
    let mut autosave_max_deadline: Option<Instant> = None;
    let mut session_save_deadline: Option<Instant> = None;
    let mut session_save_max_deadline: Option<Instant> = None;
    let mut diagnostic_iteration = diagnostics::enabled().then(Instant::now);
    let mut pending_terminal_event = None;
    let mut needs_redraw = true;
    let render_trace_path = env::var_os("WIDE_RENDER_TRACE").map(PathBuf::from);
    let mut pending_key_render: Option<(Instant, Duration, String)> = None;
    let mut key_render_samples = Vec::new();
    let mut persistence_samples = Vec::new();
    let mut auto_snapshot_check = Instant::now();
    let mut automatic_backup_project = s.app.project_root().to_path_buf();
    let mut automatic_backup_due = Instant::now()
        + Duration::from_secs(u64::from(s.editor_preferences.backup_interval_minutes) * 60);
    let mut automatic_backup_interval_minutes = s.editor_preferences.backup_interval_minutes;
    let mut automatic_backups_enabled = s.editor_preferences.automatic_backups;
    let mut automatic_backup_job: Option<Receiver<backup_policy::BackupWorkerCompletion>> = None;
    let mut automatic_backup_started: Option<Instant> = None;
    let mut backup_transition_timeout_shown = false;
    let mut automatic_backup_retry_at: Option<Instant> = None;
    let mut signal_shutdown_error: Option<String> = None;
    let mut last_author_activity = Instant::now();
    let mut pending_backup_transition: Option<backup_policy::PendingBackupTransition> = None;
    let mut backup_transition_ready = false;
    let mut backup_job_transition: Option<backup_policy::PendingBackupTransition> = None;
    let mut backup_transition_bypass = false;
    let mut mouse_capture_enabled = false;
    let mut pending_plugin_worker: Option<PendingPluginWorker> = None;
    let mut pending_plugin_ai_worker: Option<PendingPluginAiWorker> = None;
    loop {
        let initial_message = s.message.clone();
        if s.poll_pending_project_close_check() {
            needs_redraw = true;
        }
        if s.poll_pending_close_start_screen() {
            needs_redraw = true;
        }
        if s.poll_pending_system_print() {
            needs_redraw = true;
        }
        if let Some(preview) = s.pending_plugin_ai_request.take() {
            if pending_plugin_ai_worker.is_some() {
                s.message =
                    "A local AI request is already running; the additional request was not sent"
                        .into();
            } else {
                match launch_plugin_ai_worker(preview) {
                    Ok(worker) => {
                        pending_plugin_ai_worker = Some(worker);
                        needs_redraw = true;
                    }
                    Err(error) => {
                        s.message = format!("Local AI request could not start: {error}");
                        needs_redraw = true;
                    }
                }
            }
        }
        let completed_plugin_ai = pending_plugin_ai_worker
            .as_ref()
            .and_then(|worker| match worker.receiver.try_recv() {
                Ok(completion) => Some(Ok(completion)),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                Err(mpsc::TryRecvError::Empty) => None,
            });
        if let Some(completed_plugin_ai) = completed_plugin_ai {
            let response_dismissed = pending_plugin_ai_worker
                .as_ref()
                .is_some_and(|worker| worker.dismissed.load(AtomicOrdering::Relaxed));
            if let Some(mut worker) = pending_plugin_ai_worker.take()
                && let Some(join) = worker.join.take()
            {
                let _ = join.join();
            }
            if !response_dismissed {
                match completed_plugin_ai {
                    Ok(completion) => match completion.result {
                        Ok(text) if text.len() <= 64 * 1024 => {
                            s.help_panel = Some(plugin_ai_result_panel(&completion.preview, &text));
                            s.message =
                                "AI result is read-only · Esc closes it · manuscript unchanged"
                                    .into();
                        }
                        Ok(_) => {
                            s.message = "Local AI result exceeded the 64 KiB display limit · manuscript unchanged".into();
                        }
                        Err(error) => {
                            s.message =
                                format!("Local AI provider failed · manuscript unchanged: {error}");
                        }
                    },
                    Err(()) => {
                        s.message =
                            "Local AI request ended unexpectedly · WIDE remains available".into();
                    }
                }
            }
            needs_redraw = true;
        }
        let completed_plugin =
            pending_plugin_worker
                .as_ref()
                .and_then(|worker| match worker.receiver.try_recv() {
                    Ok(completion) => Some(Ok(completion)),
                    Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                    Err(mpsc::TryRecvError::Empty) => None,
                });
        if let Some(completed_plugin) = completed_plugin {
            pending_plugin_worker = None;
            match completed_plugin {
                Ok(completion) => match completion.result {
                    Ok(execution) => {
                        match finish_external_plugin(s, completion.prepared, execution) {
                            Ok(execution) => s.message = plugin_execution_status(&execution),
                            Err(error) => {
                                s.message = format!("Plugin proposal was rejected safely: {error}")
                            }
                        }
                    }
                    Err(error) => s.message = format!("Plugin command failed safely: {error}"),
                },
                Err(()) => {
                    s.message = "Plugin worker ended unexpectedly; WIDE remains available".into()
                }
            }
            needs_redraw = true;
        }
        if let Some(previous) = diagnostic_iteration.as_mut() {
            diagnostics::loop_delay(previous.elapsed());
            *previous = Instant::now();
        }
        #[cfg(unix)]
        if shutdown_signal.load(AtomicOrdering::Relaxed) && automatic_backup_job.is_none() {
            let started = Instant::now();
            let failures = s.checkpoint_for_signal_shutdown();
            let failure_message = (!failures.is_empty()).then(|| failures.join("; "));
            persistence_samples.push(serde_json::json!({
                "operation": "signal_shutdown_checkpoint",
                "duration_us": started.elapsed().as_micros(),
                "failures": failures,
            }));
            signal_shutdown_error = failure_message.map(|failures| format!(
                "WIDE received SIGHUP/SIGTERM and attempted a recovery checkpoint, but: {failures}"
            ));
            diagnostics::lifecycle(
                "signal_shutdown_checkpoint",
                if signal_shutdown_error.is_some() {
                    "error"
                } else {
                    "ok"
                },
            );
            break;
        }
        // Keep the terminal mouse protocol active in every workspace so pane
        // focus and supported view interactions receive their events. Views
        // that have no mouse action simply ignore them.
        let needs_mouse_capture = true;
        if needs_mouse_capture != mouse_capture_enabled {
            if needs_mouse_capture {
                execute!(t.backend_mut(), crossterm::event::EnableMouseCapture)?;
            } else {
                execute!(t.backend_mut(), crossterm::event::DisableMouseCapture)?;
            }
            mouse_capture_enabled = needs_mouse_capture;
        }
        s.poll_background_grammar()?;
        if auto_snapshot_check.elapsed() >= Duration::from_secs(10) {
            auto_snapshot_check = Instant::now();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs() as i64;
            match s.app.git_auto_snapshot_if_due(now) {
                Ok(Some(commit)) => {
                    s.message = format!("Automatic project snapshot created: {commit}")
                }
                Ok(None) => {}
                Err(error) => s.message = format!("Automatic project snapshot failed: {error}"),
            }
        }
        let current_project = s.app.project_root().to_path_buf();
        if current_project != automatic_backup_project {
            automatic_backup_project = current_project;
            automatic_backup_due = Instant::now()
                + Duration::from_secs(u64::from(s.editor_preferences.backup_interval_minutes) * 60);
            automatic_backup_retry_at = None;
        }
        if automatic_backup_interval_minutes != s.editor_preferences.backup_interval_minutes
            || automatic_backups_enabled != s.editor_preferences.automatic_backups
        {
            automatic_backup_interval_minutes = s.editor_preferences.backup_interval_minutes;
            automatic_backups_enabled = s.editor_preferences.automatic_backups;
            automatic_backup_due = Instant::now()
                + Duration::from_secs(u64::from(automatic_backup_interval_minutes) * 60);
            automatic_backup_retry_at = None;
        }
        if s.mode == Some('z') {
            pending_backup_transition = Some(if s.pending_project_open.is_some() {
                backup_policy::PendingBackupTransition::OpenProject
            } else {
                backup_policy::PendingBackupTransition::CloseProject
            });
        }
        let completed_backup = automatic_backup_job
            .as_ref()
            .and_then(|job| match job.try_recv() {
                Ok(result) => Some(Ok(result)),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(())),
                Err(mpsc::TryRecvError::Empty) => None,
            });
        if let Some(completed_backup) = completed_backup {
            automatic_backup_job = None;
            automatic_backup_started = None;
            backup_transition_timeout_shown = false;
            let completed_transition = backup_job_transition.take();
            let backup_policy::BackupWorkerCompletion {
                state_file,
                mut previous_state,
                result,
            } = match completed_backup {
                Ok(completed) => completed,
                Err(()) => {
                    s.message = "Automatic project backup worker ended unexpectedly; existing backups were preserved".into();
                    if let Some(transition) = completed_transition
                        && pending_backup_transition == Some(transition)
                    {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_failure_prompt(transition).into();
                    } else if completed_transition.is_none() {
                        automatic_backup_retry_at = Some(Instant::now() + Duration::from_secs(60));
                    }
                    needs_redraw = true;
                    diagnostics::refresh(s);
                    continue;
                }
            };
            match result {
                Ok(backup_policy::BackupTaskResult::Unchanged { fingerprint }) => {
                    previous_state.last_fingerprint = Some(fingerprint);
                    if let Ok(value) = serde_json::to_value(previous_state)
                        && let Err(error) = write_json_atomically(&state_file, &value)
                    {
                        s.message = format!(
                            "Automatic backup check completed, but its state could not be recorded: {error}"
                        );
                    }
                    if completed_transition.is_some()
                        && completed_transition == pending_backup_transition
                    {
                        backup_transition_ready = true;
                    }
                }
                Ok(backup_policy::BackupTaskResult::Created {
                    fingerprint,
                    archive,
                    cleanup_notice,
                }) => {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs();
                    let state = backup_policy::AutomaticBackupState {
                        last_fingerprint: Some(fingerprint),
                        last_archive: Some(archive.clone()),
                        last_success_unix: Some(now),
                    };
                    let state_write = serde_json::to_value(state)
                        .map_err(|error| io::Error::other(error.to_string()))
                        .and_then(|value| {
                            write_json_atomically(&state_file, &value)
                                .map_err(|error| io::Error::other(error.to_string()))
                        });
                    s.message = match (cleanup_notice, state_write) {
                        (Some(cleanup), Err(error)) => format!(
                            "Verified automatic backup created at {}. {cleanup}; backup state could not be recorded: {error}",
                            archive.display()
                        ),
                        (Some(cleanup), Ok(())) => format!(
                            "Verified automatic backup created at {}. {cleanup}",
                            archive.display()
                        ),
                        (None, Err(error)) => format!(
                            "Verified automatic backup created at {}; its success state could not be recorded: {error}",
                            archive.display()
                        ),
                        (None, Ok(())) => {
                            format!("Verified automatic backup created at {}", archive.display())
                        }
                    };
                    if completed_transition.is_some()
                        && completed_transition == pending_backup_transition
                    {
                        backup_transition_ready = true;
                    }
                }
                Err(error) => {
                    s.message = format!(
                        "Automatic project backup failed; previous backups were preserved: {error}"
                    );
                    if let Some(transition) = completed_transition
                        && pending_backup_transition == Some(transition)
                    {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_failure_prompt(transition).into();
                    } else if completed_transition.is_none() {
                        automatic_backup_retry_at = Some(Instant::now() + Duration::from_secs(60));
                    }
                }
            }
            needs_redraw = true;
        }
        if automatic_backup_job.is_some()
            && !backup_transition_timeout_shown
            && let Some(transition) = pending_backup_transition
            && automatic_backup_started
                .is_some_and(|started| started.elapsed() >= backup_policy::transition_wait_limit())
        {
            s.mode = Some('b');
            s.prompt = backup_policy::transition_stalled_prompt(transition).into();
            s.message = "No verified backup is available yet. The background operation remains active; cancel the transition or explicitly continue without its backup.".into();
            backup_transition_timeout_shown = true;
            needs_redraw = true;
        }
        if backup_transition_ready {
            backup_transition_ready = false;
            if let Some(transition) = pending_backup_transition.take() {
                match transition {
                    backup_policy::PendingBackupTransition::CloseProject
                    | backup_policy::PendingBackupTransition::OpenProject => {
                        s.complete_project_close_transition()?
                    }
                    backup_policy::PendingBackupTransition::QuitApplication {
                        discard_temporary,
                    } => {
                        s.prepare_to_quit(discard_temporary)?;
                        break;
                    }
                }
            }
        }
        let backup_interval =
            Duration::from_secs(u64::from(s.editor_preferences.backup_interval_minutes) * 60);
        let transition_backup_due = pending_backup_transition.is_some()
            && automatic_backup_job.is_none()
            && !matches!(s.mode, Some('b'));
        let periodic_backup_due = s.editor_preferences.automatic_backups
            && automatic_backup_job.is_none()
            && !s.temporary_project
            && s.active_challenge.is_none()
            && last_author_activity.elapsed() >= Duration::from_secs(3)
            && (automatic_backup_retry_at.is_some_and(|deadline| Instant::now() >= deadline)
                || (automatic_backup_retry_at.is_none() && Instant::now() >= automatic_backup_due));
        if transition_backup_due || periodic_backup_due {
            let transition = transition_backup_due
                .then_some(pending_backup_transition)
                .flatten();
            if transition.is_some() {
                trace_backup_transition("required-backup-preparation-start", s, None);
            }
            backup_job_transition = transition;
            automatic_backup_due = Instant::now() + backup_interval;
            automatic_backup_retry_at = None;
            let preparation_started = Instant::now();
            let preparation = (|| -> Result<(), Box<dyn std::error::Error>> {
                if transition.is_none() {
                    // A periodic backup includes the current authoring buffers,
                    // so persist those before taking its snapshot. Required
                    // close/open/quit backups only run after the corresponding
                    // transition has resolved dirty buffers. Do not perform a
                    // second synchronous session checkpoint or explicit-save
                    // snapshot here: both can fsync the project while the UI
                    // thread is handling the very backup failure/cancel/exit
                    // decision that must remain available on slow or stalled
                    // storage. Model changes are transactionally persisted;
                    // the verified backup worker takes a consistent SQLite
                    // snapshot, and successful transitions checkpoint the
                    // workspace through their normal close/switch/quit path.
                    s.save_all_dirty_buffers()?;
                    let assembly_buffers = s
                        .editor
                        .dirty_buffer_ids()
                        .into_iter()
                        .filter(|id| id.starts_with("assembly-draft:"))
                        .collect::<Vec<_>>();
                    for id in assembly_buffers {
                        s.save_assembly_buffer(&id)?;
                    }
                    s.save_session()?;
                    s.app.save_project_state()?;
                }
                Ok(())
            })();
            if transition.is_some() {
                trace_backup_transition(
                    "required-backup-preparation-finished",
                    s,
                    Some(preparation_started.elapsed()),
                );
            }
            if let Err(error) = preparation {
                s.message = format!(
                    "Automatic backup could not prepare a consistent project snapshot: {error}"
                );
                if let Some(transition) = transition {
                    s.mode = Some('b');
                    s.prompt = backup_policy::transition_failure_prompt(transition).into();
                    backup_job_transition = None;
                } else {
                    automatic_backup_retry_at = Some(Instant::now() + Duration::from_secs(60));
                }
            } else {
                let project_root = s.app.project_root().to_path_buf();
                let project_id = s.app.get_project()?.id.to_string();
                let destination_dir = if s.editor_preferences.backup_destination.trim().is_empty() {
                    backup_policy::default_destination(&project_id)?
                } else {
                    PathBuf::from(s.editor_preferences.backup_destination.trim())
                };
                if let Err(error) =
                    validate_backup_destination(&project_root, &destination_dir.to_string_lossy())
                {
                    s.message = format!("Automatic backup destination is not safe: {error}");
                    if let Some(transition) = transition {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_failure_prompt(transition).into();
                        backup_job_transition = None;
                    }
                } else {
                    let state_file = backup_policy::state_path(&destination_dir, &project_id);
                    let prior = backup_policy::load_state(&destination_dir, &project_id)
                        .unwrap_or_default();
                    let prior_fingerprint = s
                        .editor_preferences
                        .backup_changed_only
                        .then(|| prior.last_fingerprint.clone())
                        .flatten();
                    let retention = s.editor_preferences.backup_retention;
                    let (sender, receiver) = mpsc::channel();
                    thread::spawn(move || {
                        #[cfg(debug_assertions)]
                        if let Ok(delay) = env::var("WIDE_TEST_BACKUP_WORKER_DELAY_MS")
                            && let Ok(delay) = delay.parse::<u64>()
                        {
                            thread::sleep(Duration::from_millis(delay));
                        }
                        let result = backup_policy::run_backup_task(
                            &project_root,
                            &destination_dir,
                            &project_id,
                            retention,
                            prior_fingerprint.as_deref(),
                        );
                        let _ = sender.send(backup_policy::BackupWorkerCompletion {
                            state_file,
                            previous_state: prior,
                            result,
                        });
                    });
                    automatic_backup_job = Some(receiver);
                    automatic_backup_started = Some(Instant::now());
                    backup_transition_timeout_shown = false;
                    s.message = if transition.is_some() {
                        "Verifying a whole-project backup before transition…".into()
                    } else {
                        "Creating a verified whole-project backup in the background…".into()
                    };
                    if let Some(transition) = transition {
                        s.mode = Some('b');
                        s.prompt = backup_policy::transition_progress_prompt(transition).into();
                    }
                }
            }
        }
        diagnostics::refresh(s);
        let diagnostic_render = diagnostics::enabled().then(Instant::now);
        let render_started = render_trace_path.as_ref().map(|_| Instant::now());
        if needs_redraw {
            t.draw(|f| draw(f, s))?;
        }
        if needs_redraw && let Some(started) = diagnostic_render {
            diagnostics::rendered(started.elapsed());
        }
        if let (Some((input_started, handler_time, event)), Some(render_started)) =
            (pending_key_render.take(), render_started)
        {
            key_render_samples.push(serde_json::json!({
                "event": event,
                "input_to_render_us": input_started.elapsed().as_micros(),
                "handler_us": handler_time.as_micros(),
                "draw_us": render_started.elapsed().as_micros(),
            }));
        }
        let (terminal_event, coalesced, queue_ready) =
            match event_queue::next(&mut pending_terminal_event) {
                Ok(event) => event,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            };
        diagnostics::queue_pressure(coalesced, queue_ready);
        needs_redraw = terminal_event.is_some() || coalesced == 0;
        if terminal_event
            .as_ref()
            .is_some_and(|event| matches!(event, Event::Key(_) | Event::Mouse(_) | Event::Paste(_)))
        {
            last_author_activity = Instant::now();
        }
        if let Some(terminal_event) = terminal_event {
            match terminal_event {
                Event::Key(k) => {
                    diagnostics::key(s, k);
                    trace_test_menu_input("received", s, k);
                    let previous_mode = s.mode;
                    let discard_temporary = matches!(s.mode, Some('q' | 'c'))
                        && matches!(k.code, KeyCode::Char('d' | 'D'))
                        && is_staged_project(s.app.project_root());
                    let previous_render_context = render_context_key(s);
                    let input_started = render_trace_path.as_ref().map(|_| Instant::now());
                    trace_backup_choice_key(
                        "received",
                        s,
                        k,
                        pending_backup_transition,
                        backup_transition_bypass,
                    );
                    let should_quit = if k.code == KeyCode::Esc
                        && pending_plugin_ai_worker.is_some()
                    {
                        if let Some(worker) = pending_plugin_ai_worker.as_ref() {
                            worker.dismissed.store(true, AtomicOrdering::Relaxed);
                        }
                        if let Some(worker) = pending_plugin_worker.as_ref() {
                            worker.cancellation.cancel();
                        }
                        s.help_panel = None;
                        s.message =
                            "Dismissed local AI response · any in-flight provider request may finish in the background".into();
                        false
                    } else if k.code == KeyCode::Esc
                        && let Some(worker) = pending_plugin_worker.as_ref()
                    {
                        worker.cancellation.cancel();
                        s.message = "Cancelling plugin command · WIDE remains available".into();
                        false
                    } else {
                        handle_interactive_key(s, k)
                    };
                    if let Some(request) = s.pending_plugin_run.take() {
                        if request.terminal_access {
                            let outcome = invoke_external_plugin(t, s, raw_mode, request);
                            mouse_capture_enabled = false;
                            s.message = match outcome {
                                Ok(execution) => plugin_execution_status(&execution),
                                Err(error) => {
                                    format!("Plugin command failed safely: {error}")
                                }
                            };
                        } else if pending_plugin_worker.is_some() {
                            s.message =
                                "A plugin command is already running · wait or press Esc to cancel"
                                    .into();
                        } else {
                            match prepare_external_plugin_invocation(s, request) {
                                Ok(prepared) => {
                                    if let Some(host) = s.plugin_host.as_ref().cloned() {
                                        pending_plugin_worker =
                                            Some(launch_external_plugin_worker(host, prepared));
                                        s.message = "Plugin command running · continue authoring · Esc cancels".into();
                                    } else {
                                        s.message =
                                            s.plugin_host_error.clone().unwrap_or_else(|| {
                                                "Plugin host became unavailable".into()
                                            });
                                    }
                                }
                                Err(error) => {
                                    s.message = format!("Plugin command could not start: {error}");
                                }
                            }
                        }
                        needs_redraw = true;
                    }
                    trace_test_menu_input("handled", s, k);
                    if previous_mode == Some('b') {
                        match k.code {
                            KeyCode::Esc => {
                                pending_backup_transition = None;
                                backup_transition_timeout_shown = false;
                                if s.pending_project_open.take().is_some() {
                                    s.message =
                                        "Project switch cancelled; the current project remains open"
                                            .into();
                                }
                            }
                            KeyCode::Char('r' | 'R') => {
                                automatic_backup_retry_at = Some(Instant::now());
                            }
                            KeyCode::Char('x' | 'X')
                                if should_quit
                                    || matches!(
                                        pending_backup_transition,
                                        Some(
                                            backup_policy::PendingBackupTransition::CloseProject
                                                | backup_policy::PendingBackupTransition::OpenProject
                                        )
                                    ) =>
                            {
                                backup_transition_bypass = true
                            }
                            _ => {}
                        }
                    }
                    trace_backup_choice_key(
                        "handled",
                        s,
                        k,
                        pending_backup_transition,
                        backup_transition_bypass,
                    );
                    if let Some(input_started) = input_started {
                        pending_key_render =
                            Some((input_started, input_started.elapsed(), format!("{k:?}")));
                    }
                    if let Some(text) = s.pending_terminal_clipboard.take() {
                        if let Some(sequence) = terminal_clipboard_sequence(&text) {
                            execute!(t.backend_mut(), crossterm::style::Print(sequence))?;
                        } else {
                            s.message = format!(
                                "Copied to Writer's IDE clipboard; terminal clipboard skipped because its encoded passage exceeds {} KiB",
                                MAX_OSC52_PAYLOAD_BYTES / 1024
                            );
                        }
                    }
                    if render_context_key(s) != previous_render_context {
                        // Clear the physical terminal as well as Ratatui's diff buffers when
                        // changing screens. This prevents stale pane contents on terminals
                        // that miss or defer partial cell updates.
                        clear_terminal_for_redraw(t)?;
                    }
                    if s.active_challenge.is_some() {
                        let checkpoint_started = render_trace_path.as_ref().map(|_| Instant::now());
                        s.persist_challenge_draft()?;
                        if let Some(started) = checkpoint_started {
                            persistence_samples.push(serde_json::json!({
                                "operation": "challenge_draft_checkpoint",
                                "duration_us": started.elapsed().as_micros(),
                            }));
                        }
                    }
                    let now = Instant::now();
                    if s.editor.has_dirty_manuscript_buffers() {
                        let maximum =
                            *autosave_max_deadline.get_or_insert(now + Duration::from_secs(2));
                        autosave_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                    } else {
                        autosave_deadline = None;
                        autosave_max_deadline = None;
                    }
                    // Cursor and viewport state are non-critical session data.
                    // Checkpoint them at a bounded rate rather than syncing a
                    // project-wide snapshot on every keystroke.
                    let maximum =
                        *session_save_max_deadline.get_or_insert(now + Duration::from_secs(2));
                    session_save_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                    if backup_transition_bypass {
                        backup_transition_bypass = false;
                        match pending_backup_transition.take() {
                            Some(
                                backup_policy::PendingBackupTransition::CloseProject
                                | backup_policy::PendingBackupTransition::OpenProject,
                            ) => {
                                let transition_started = Instant::now();
                                trace_backup_transition("close-transition-start", s, None);
                                if let Err(error) = s.complete_project_close_transition() {
                                    s.message = format!(
                                        "Project remains open; close/open transition failed after the explicit backup override: {error}"
                                    );
                                    needs_redraw = true;
                                }
                                trace_backup_transition(
                                    "close-transition-finished",
                                    s,
                                    Some(transition_started.elapsed()),
                                );
                                continue;
                            }
                            Some(backup_policy::PendingBackupTransition::QuitApplication {
                                discard_temporary,
                            }) => {
                                let session_exit_started =
                                    render_trace_path.as_ref().map(|_| Instant::now());
                                if let Err(error) = s.prepare_to_quit(discard_temporary) {
                                    s.message = format!(
                                        "Could not quit; the project and buffers remain open. Changes may already have been saved or discarded: {error}"
                                    );
                                    s.quit_requested = false;
                                    needs_redraw = true;
                                    continue;
                                }
                                if let Some(started) = session_exit_started {
                                    persistence_samples.push(serde_json::json!({
                                        "operation": "exit_session",
                                        "duration_us": started.elapsed().as_micros(),
                                    }));
                                }
                                break;
                            }
                            None => {}
                        }
                    }
                    if should_quit {
                        if pending_backup_transition.is_none()
                            && s.editor_preferences.backup_on_exit
                            && !s.abandon_unsaved_project_changes
                            && !discard_temporary
                        {
                            if s.active_challenge.is_some() {
                                s.finish_active_challenge("quit")?;
                            }
                            pending_backup_transition =
                                Some(backup_policy::PendingBackupTransition::QuitApplication {
                                    discard_temporary,
                                });
                            s.quit_requested = false;
                            s.message = "Verifying a whole-project backup before exit…".into();
                            needs_redraw = true;
                            continue;
                        }
                        let session_exit_started =
                            render_trace_path.as_ref().map(|_| Instant::now());
                        if let Err(error) = s.prepare_to_quit(discard_temporary) {
                            s.message = format!(
                                "Could not quit; the project and buffers remain open. Changes may already have been saved or discarded: {error}"
                            );
                            s.quit_requested = false;
                            needs_redraw = true;
                            continue;
                        }
                        if let Some(started) = session_exit_started {
                            persistence_samples.push(serde_json::json!({
                                "operation": "exit_session",
                                "duration_us": started.elapsed().as_micros(),
                            }));
                        }
                        break;
                    }
                }
                Event::Paste(text) if s.file_browser.is_some() => {
                    // File-browser and New Project fields own their text in
                    // FileBrowserState rather than the command prompt. Route
                    // terminal bracketed-paste events to the visibly focused
                    // field so desktop paste works there as it does in other
                    // author-facing text inputs.
                    let pasted = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
                    let mut field_name = None;
                    if let Some(browser) = s.file_browser.as_mut() {
                        if let Some(dialog) = browser.new_folder_dialog.as_mut() {
                            if dialog.focus == 0 {
                                single_line_replace_selection(
                                    &mut dialog.name,
                                    &mut dialog.cursor,
                                    &mut dialog.selection_anchor,
                                    &pasted,
                                );
                                field_name = Some("folder name");
                            }
                        } else if browser.path_editing {
                            single_line_replace_selection(
                                &mut browser.path_input,
                                &mut browser.path_cursor,
                                &mut browser.path_selection_anchor,
                                &pasted,
                            );
                            field_name = Some("path");
                        } else if browser.focus == 2 {
                            single_line_replace_selection(
                                &mut browser.name,
                                &mut browser.name_cursor,
                                &mut browser.name_selection_anchor,
                                &pasted,
                            );
                            if browser.purpose == FileBrowserPurpose::NewProject
                                && !browser.folder_name_overridden
                            {
                                browser.folder_name = safe_filename(&browser.name);
                            }
                            browser.overwrite_confirmed = false;
                            field_name =
                                Some(if browser.purpose == FileBrowserPurpose::NewProject {
                                    "project title"
                                } else {
                                    "file name"
                                });
                        } else if browser.purpose == FileBrowserPurpose::NewProject
                            && browser.focus == 3
                        {
                            browser.folder_name.push_str(&pasted);
                            browser.folder_name_overridden = true;
                            field_name = Some("project folder name");
                        }
                    }
                    s.message = field_name.map_or_else(
                        || "Paste ignored; focus an editable text field first".into(),
                        |field| format!("Pasted text into {field}"),
                    );
                }
                Event::Paste(text) if s.mode == Some('Y') => {
                    // Bracketed desktop paste is a terminal event, not a run
                    // of key presses. Keep paragraph breaks in multiline
                    // synopsis and long-text metadata edits.
                    let pasted = text.replace("\r\n", "\n").replace('\r', "\n");
                    s.prompt_history.begin_if_needed(&s.prompt);
                    let before = s.prompt.clone();
                    single_line_replace_selection(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        &pasted,
                    );
                    s.prompt_history.record(before, &s.prompt);
                    let field_kind = multiline_editor_context_label(s);
                    s.message = format!("Pasted {field_kind} · Enter new paragraph · Ctrl+S saves");
                }
                Event::Paste(text) if s.workspace == Workspace::Editor => {
                    if s.focused_scene_id().is_none()
                        && s.focused_content_unit_id().is_none()
                        && s.focused_assembly_draft_id().is_none()
                        && s.active_challenge.is_none()
                        && !s.focused_pane_is_scratch_buffer()
                    {
                        s.message = "No document is selected; paste was ignored. Create or open a manuscript document first".into();
                    } else {
                        s.push_undo();
                        s.paste_text(&text);
                        s.ensure_editor_cursor_visible();
                    }
                    if s.active_challenge.is_some() {
                        s.persist_challenge_draft()?;
                    }
                    let now = Instant::now();
                    if s.editor.has_dirty_manuscript_buffers() {
                        let maximum =
                            *autosave_max_deadline.get_or_insert(now + Duration::from_secs(2));
                        autosave_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                    }
                    let maximum =
                        *session_save_max_deadline.get_or_insert(now + Duration::from_secs(2));
                    session_save_deadline = Some((now + Duration::from_millis(500)).min(maximum));
                }
                Event::Paste(text) if s.mode.is_some() => {
                    // Conventional terminal paste in other author text fields
                    // is treated as text, with line breaks collapsed because
                    // those fields are single-line values.
                    let pasted = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
                    single_line_replace_selection(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        &pasted,
                    );
                    s.message = "Pasted text into the current field".into();
                }
                Event::Paste(_) => {
                    // Paste into non-editable views is intentionally ignored.
                }
                Event::Resize(_, _) => {
                    s.pause_challenge_inactivity();
                    clear_terminal_for_redraw(t)?;
                }
                Event::Mouse(mouse) => {
                    let workspace = diagnostics::workspace_area(Rect::new(
                        0,
                        0,
                        t.size()?.width,
                        t.size()?.height,
                    ));
                    if diagnostics::enabled()
                        && !workspace
                            .contains(ratatui::layout::Position::new(mouse.column, mouse.row))
                    {
                        continue;
                    }
                    diagnostics::handler("mouse", "handle_author_mouse");
                    let checkpoint_view = !matches!(mouse.kind, MouseEventKind::Moved);
                    if let Err(error) = handle_author_mouse(s, mouse)
                        .and_then(|()| handle_planning_board_mouse(s, mouse))
                    {
                        s.message = error.to_string();
                    }
                    if checkpoint_view {
                        let now = Instant::now();
                        let maximum =
                            *session_save_max_deadline.get_or_insert(now + Duration::from_secs(2));
                        session_save_deadline =
                            Some((now + Duration::from_millis(500)).min(maximum));
                    }
                }
                _ => {}
            }
        }
        s.tick_challenge()?;
        if s.pending_close_start_screen.is_some() {
            // The close decision has already chosen which recovery state is
            // retained. A periodic checkpoint of the old AppState while the
            // start screen is prepared could recreate a draft explicitly
            // discarded moments earlier.
            autosave_deadline = None;
            autosave_max_deadline = None;
            session_save_deadline = None;
            session_save_max_deadline = None;
        }
        // A backup worker verifies the copied files against the live project.
        // Keep scheduled writes out of that window so autosave cannot mutate
        // a manuscript or session file after the worker has copied it.
        if s.pending_close_start_screen.is_none()
            && automatic_backup_job.is_none()
            && autosave_deadline.is_some_and(|deadline| Instant::now() >= deadline)
        {
            autosave_deadline = None;
            let previous_persistence_failure = s.project_persistence_failed;
            let previous_message = std::mem::take(&mut s.message);
            let save_started = render_trace_path.as_ref().map(|_| Instant::now());
            let diagnostic_save = diagnostics::enabled().then(Instant::now);
            let save_result = diagnostics::observe("autosave", || s.save_all_dirty_buffers());
            if let Some(started) = diagnostic_save {
                diagnostics::persistence(
                    "autosave",
                    started,
                    &save_result,
                    s.editor.has_dirty_manuscript_buffers(),
                );
            }
            if let Some(started) = save_started {
                persistence_samples.push(serde_json::json!({
                    "operation": "autosave",
                    "duration_us": started.elapsed().as_micros(),
                }));
            }
            if let Err(error) = save_result {
                autosave_max_deadline = Some(Instant::now() + Duration::from_secs(2));
                s.message = autosave_failure_message(error.as_ref());
            } else if s.editor.has_dirty_manuscript_buffers() {
                autosave_max_deadline = Some(Instant::now() + Duration::from_secs(2));
                s.message = format!(
                    "Autosave could not save every document. Some changes may already be written; unresolved edits remain open. Press Ctrl+Q for quit choices or Ctrl+S to retry. {}",
                    s.message
                );
            } else {
                autosave_max_deadline = None;
                s.message = if previous_message.is_empty()
                    || previous_message == initial_message
                    || previous_persistence_failure
                {
                    "Autosaved".into()
                } else {
                    previous_message
                };
                let session_started = render_trace_path.as_ref().map(|_| Instant::now());
                let diagnostic_save = diagnostics::enabled().then(Instant::now);
                let session_result = s.save_session();
                if let Some(started) = diagnostic_save {
                    diagnostics::persistence("autosave-session", started, &session_result, false);
                }
                if let Some(started) = session_started {
                    persistence_samples.push(serde_json::json!({
                        "operation": "autosave_session",
                        "duration_us": started.elapsed().as_micros(),
                    }));
                }
                if let Err(error) = session_result {
                    s.message =
                        format!("Saved manuscript; session state could not be saved: {error}");
                }
            }
        }
        if s.pending_close_start_screen.is_none()
            && automatic_backup_job.is_none()
            && session_save_deadline.is_some_and(|deadline| Instant::now() >= deadline)
        {
            session_save_deadline = None;
            session_save_max_deadline = None;
            let session_started = render_trace_path.as_ref().map(|_| Instant::now());
            let diagnostic_save = diagnostics::enabled().then(Instant::now);
            let session_result = s.save_session();
            if let Some(started) = diagnostic_save {
                diagnostics::persistence("session-checkpoint", started, &session_result, false);
            }
            if let Some(started) = session_started {
                persistence_samples.push(serde_json::json!({
                    "operation": "session_checkpoint",
                    "duration_us": started.elapsed().as_micros(),
                }));
            }
            if let Err(error) = session_result {
                s.message = format!("Session state could not be saved: {error}");
            }
        }
    }
    diagnostics::lifecycle("shutdown_initiated", "ok");
    // An explicit Exit Anyway decision after a required backup failure is a
    // deliberate choice to leave the project as-is and terminate without
    // further project I/O. In particular, do not start the optional Git exit
    // snapshot here: it writes into the same project and could block shutdown
    // on the filesystem condition that prevented the requested backup.
    if !s.abandon_unsaved_project_changes {
        let snapshot_exit_started = render_trace_path.as_ref().map(|_| Instant::now());
        diagnostics::observe("shutdown-git-snapshot", || {
            s.app.git_auto_snapshot_on_exit()
        })?;
        if let Some(started) = snapshot_exit_started {
            persistence_samples.push(serde_json::json!({
                "operation": "exit_snapshot",
                "duration_us": started.elapsed().as_micros(),
            }));
        }
    }
    if let Some(path) = render_trace_path {
        fs::write(
            path,
            serde_json::to_vec_pretty(&serde_json::json!({
                "samples": key_render_samples,
                "persistence": persistence_samples,
            }))?,
        )?;
    }
    diagnostics::lifecycle("shutdown_authoring_completed", "ok");
    if let Some(error) = signal_shutdown_error {
        return Err(io::Error::other(error).into());
    }
    Ok(())
}
fn write_board_svg_export(
    project_root: &Path,
    filename: &str,
    bytes: &[u8],
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    if Path::new(filename)
        .file_name()
        .and_then(|name| name.to_str())
        != Some(filename)
    {
        return Err("board export filename must be a simple file name".into());
    }
    let root = project_root.canonicalize()?;
    let exports = root.join("exports");
    match fs::symlink_metadata(&exports) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err("project exports path must be a real directory".into());
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir(&exports)?,
        Err(error) => return Err(error.into()),
    }
    let parent = exports.canonicalize()?;
    if !parent.starts_with(&root) {
        return Err("board export directory escapes the project".into());
    }
    let output = parent.join(filename);
    if fs::symlink_metadata(&output).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return Err("board export target cannot be a symlink".into());
    }
    let mut temporary = tempfile::NamedTempFile::new_in(&parent)?;
    std::io::Write::write_all(&mut temporary, bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(&output)?;
    fs::File::open(&parent)?.sync_all()?;
    Ok(output)
}

fn editor_grapheme_is_mentioned(byte_offset: u64, byte_len: u64, ranges: &[(u64, u64)]) -> bool {
    let Some(end) = byte_offset.checked_add(byte_len) else {
        return false;
    };
    ranges
        .iter()
        .any(|(start, finish)| *start < end && *finish > byte_offset)
}

fn ensure_project_managed_directory(
    project_root: &Path,
    directory: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if !directory.starts_with(project_root) {
        return Err("recovery directory escapes the project".into());
    }
    match fs::symlink_metadata(directory) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err("recovery path must be a real directory".into());
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => fs::create_dir(directory)?,
        Err(error) => return Err(error.into()),
    }
    if !directory.canonicalize()?.starts_with(project_root) {
        return Err("recovery directory resolves outside the project".into());
    }
    Ok(())
}

fn format_search_result_row(title: &str, text: &str, byte_offset: usize) -> String {
    if byte_offset > text.len() || !text.is_char_boundary(byte_offset) {
        return format!("{title} · unknown line");
    }
    let line_start = text[..byte_offset]
        .rfind('\n')
        .map_or(0, |position| position + 1);
    let line_end = text[byte_offset..]
        .find('\n')
        .map_or(text.len(), |position| byte_offset + position);
    let line_number = text[..line_start]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1;
    let excerpt = text[line_start..line_end].trim();
    let excerpt = excerpt.chars().take(100).collect::<String>();
    format!("{title}:{line_number}: {excerpt}")
}

fn menu_bar_items(state: &AppState) -> Vec<MenuBarItem> {
    visible_menu_category_indices(state)
        .into_iter()
        .map(|index| MenuBarItem {
            index,
            label: menu_category_label(state, index).to_owned(),
            shortcut: effective_shortcut_label(state, MENU_CATEGORY_COMMAND_IDS[index], ""),
        })
        .collect()
}

fn menu_bar_line(state: &AppState, width: usize) -> Line<'static> {
    let menu_key = effective_shortcut_label(state, "menu.main", "F10");
    let menu_key = menu_key.split(" or ").next().unwrap_or("F10");
    menu_render::render_bar(
        &menu_bar_items(state),
        state.menu.map(|menu| menu.top),
        width,
        menu_key,
    )
}

#[cfg(test)]
fn menu_category_x(state: &AppState, category_index: usize, width: usize) -> u16 {
    menu_render::category_x(&menu_bar_items(state), category_index, width)
}

#[cfg(test)]
fn menu_dropdown_rect(area: Rect, state: &AppState, menu: MenuState, entry_count: usize) -> Rect {
    menu_render::dropdown_rect(area, &menu_bar_items(state), menu.top, entry_count)
}

fn effective_shortcut_label(state: &AppState, command_id: &str, fallback: &str) -> String {
    command_by_id(command_id)
        .map(|command| effective_command_shortcuts(state, command).join(" or "))
        .filter(|shortcuts| !shortcuts.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

fn display_shortcut_label(label: String) -> String {
    label.replace("Ctrl+/", "hold Ctrl, press /")
}

fn workspace_action_hint(state: &AppState) -> String {
    match state.workspace {
        Workspace::Cards => {
            if state.removed_scenes_list {
                "Removed Scenes · ↑/↓ select · Outline > Restore Selected Scene · View commands switch views".into()
            } else {
                format!(
                    "{}: Include/Exclude · ↑↓ select · ←→ move/place · ⇧↑↓ chapter · ⇧←→ move chapter · ⇧Ins new chapter · Tab columns · Outline > Move Scene to Removed",
                    effective_shortcut_label(state, "scene.toggle-inclusion", "Space")
                )
            }
        }
        Workspace::Outline if state.removed_content_units_list => "Removed Prose Documents · ↑/↓ select · Outline > Restore Selected Prose Document · Outline > Show Removed Prose Documents returns".into(),
        Workspace::Outline => {
            format!("↑↓ select · Enter open · Ins scene · ⇧Ins chapter · Ctrl⇧Ins section · ⇧↑↓ move · ⇧←→ nest · Ctrl+R rename · {} include · Del remove", effective_shortcut_label(state, "scene.toggle-inclusion", "Space"))
        }
        Workspace::Editor => "Esc cancels pending action · idle Esc keeps this view".into(),
        _ => r"Ctrl+\ then Tab: next pane · Ctrl+\ then 1–4: focus pane · click pane to focus".into(),
    }
}

fn detail_panel_title(state: &AppState) -> &'static str {
    if state.scrivener_import.is_some() {
        "Import Details"
    } else if state.workspace == Workspace::Dashboard && state.scenes.is_empty() {
        "Welcome"
    } else if state.workspace == Workspace::Outline {
        "Selected outline item"
    } else if state.workspace == Workspace::Research && state.proposal_review_active {
        "Proposed story information"
    } else if state.workspace == Workspace::Characters
        && state
            .focused_registered_pane()
            .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
    {
        "Selected directional relationship"
    } else {
        match state.workspace {
            Workspace::Characters => "Selected character",
            Workspace::StoryBible => "Selected story record",
            Workspace::Issues => "Selected issue",
            Workspace::Research => "Selected research item",
            _ if state.scenes.get(state.selected).is_some() => "Selected scene",
            _ => state.workspace.title(),
        }
    }
}

#[cfg(test)]
fn selected_outline_detail(state: &AppState) -> String {
    outline_inspector::selected_outline_detail_for_pane(state, state)
}

fn outline_word_budget_badge(
    app: &WriterApp,
    owner: story_core::WordBudgetOwner,
    actual: u64,
) -> String {
    let planned = app.word_budget_allocation(owner).ok();
    let target = planned
        .and_then(|allocation| {
            allocation.target_words.map(|words| {
                let prefix = if allocation.mode == story_core::WordBudgetMode::Calculated {
                    "~"
                } else {
                    ""
                };
                format!("{prefix}{words}")
            })
        })
        .unwrap_or_else(|| "—".into());
    format!("[{actual} / {target}]")
}

fn draw_search_workspace(
    frame: &mut ratatui::Frame<'_>,
    state: &AppState,
    pane: &PaneState,
    area: Rect,
) {
    let vertical = pane_direction(area.width as usize) == Direction::Vertical;
    let ratio = if vertical {
        state.vertical_split_ratio
    } else {
        state.horizontal_split_ratio
    };
    let body = Layout::default()
        .direction(if vertical {
            Direction::Vertical
        } else {
            Direction::Horizontal
        })
        .constraints([
            Constraint::Percentage(ratio),
            Constraint::Percentage(100 - ratio),
        ])
        .split(area);
    let rows = search_workspace_items_for_pane(state, pane);
    let mut selection = ListState::default().with_offset(pane.scroll).with_selected(
        (!rows.is_empty()).then_some(pane.selected.min(rows.len().saturating_sub(1))),
    );
    frame.render_stateful_widget(
        List::new(rows.into_iter().map(ListItem::new))
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().add_modifier(Modifier::BOLD))
            .block(Block::default().title("Search").borders(Borders::ALL)),
        body[0],
        &mut selection,
    );
    let detail = if let Some(hit) = state.search_hits.get(pane.selected) {
        format!(
            "{}\n\n{}\n\nEnter opens this result.",
            hit.title, hit.excerpt
        )
    } else if let Some(scene) = selected_scene_for_pane(state, pane)
        .and_then(|id| state.scenes.iter().find(|row| row.0 == id))
    {
        let statuses = state.app.list_manuscript_statuses().unwrap_or_default();
        format!(
            "Scene: {}\nStatus: {}\nWords: {}\n\nEnter opens the manuscript editor.",
            scene.1,
            manuscript_status_label(scene.2, &statuses),
            state.displayed_scene_words(scene.0, scene.3)
        )
    } else {
        "No matching scenes.".into()
    };
    frame.render_widget(
        Paragraph::new(detail).wrap(Wrap { trim: false }).block(
            Block::default()
                .title("Selected Result")
                .borders(Borders::ALL),
        ),
        body[1],
    );
}

fn editor_pane_title(pane: &PaneState) -> String {
    if pane.source_key == "manuscript-editor"
        || pane.source_key.starts_with("scene:")
        || pane.source_key.starts_with("content-unit:")
        || pane.source_key.starts_with("assembly-draft:")
        || pane.source_key.starts_with("challenge:")
    {
        format!(
            "Editor — {} · {}",
            pane.title,
            if pane.display.rendered_markdown {
                "rendered"
            } else {
                "source"
            }
        )
    } else {
        pane.title.clone()
    }
}

fn single_line_field_line(
    text: &str,
    cursor: usize,
    anchor: Option<usize>,
    prefix: &str,
    focused: bool,
    available_width: usize,
) -> Line<'static> {
    let mut spans = vec![Span::raw(prefix.to_owned())];
    let cursor = single_line_cursor(text, cursor);
    let selection = single_line_selection(text, cursor, anchor);
    let graphemes = text.graphemes(true).collect::<Vec<_>>();
    let prefix_width = UnicodeWidthStr::width(prefix);
    let content_width = available_width.saturating_sub(prefix_width).max(1);
    let widths = graphemes
        .iter()
        .map(|grapheme| UnicodeWidthStr::width(*grapheme).max(1))
        .collect::<Vec<_>>();
    let cursor_cell = widths.iter().take(cursor).sum::<usize>();
    let target_left = content_width.saturating_mul(2) / 3;
    let target_start = cursor_cell.saturating_sub(target_left);
    let mut start = 0usize;
    let mut start_cell = 0usize;
    while start < cursor && start_cell.saturating_add(widths[start]) <= target_start {
        start_cell = start_cell.saturating_add(widths[start]);
        start += 1;
    }
    if start > 0 {
        spans.push(Span::raw("…"));
    }
    let mut end = start;
    let mut shown_width = 0usize;
    let window_width = content_width.saturating_sub(usize::from(start > 0));
    while end < graphemes.len() && shown_width.saturating_add(widths[end]) <= window_width {
        shown_width = shown_width.saturating_add(widths[end]);
        end += 1;
    }
    for (index, grapheme) in graphemes.iter().enumerate().take(end).skip(start) {
        let selected = selection.is_some_and(|(start, end)| start <= index && index < end);
        let mut style = if selected {
            Style::default().fg(Color::Black).bg(Color::Cyan)
        } else {
            Style::default()
        };
        if focused && index == cursor {
            style = style.add_modifier(Modifier::REVERSED);
        }
        spans.push(Span::styled((*grapheme).to_owned(), style));
    }
    if focused && cursor == end {
        spans.push(Span::styled(
            " ",
            Style::default().add_modifier(Modifier::REVERSED),
        ));
    }
    if end < graphemes.len() {
        spans.push(Span::raw("…"));
    }
    Line::from(spans)
}

fn draw(f: &mut ratatui::Frame<'_>, s: &mut AppState) {
    s.repair_focused_pane_identity();
    draw_workspace(f, s);
    diagnostics::draw(f);
}

fn project_save_indicator(s: &AppState) -> (&'static str, Color) {
    if s.project_persistence_failed
        || s.message.starts_with("Save conflict/error:")
        || s.message.starts_with("Autosave failed")
        || s.message.starts_with("Autosave could not save")
    {
        ("[SAVE FAILED]", Color::Red)
    } else if s.project_has_unsaved_changes() {
        ("[UNSAVED]", Color::Yellow)
    } else if s
        .app
        .project_has_external_file_divergence()
        .unwrap_or(false)
    {
        ("[FILES CHANGED]", Color::Yellow)
    } else if s.temporary_project {
        ("[TEMPORARY]", Color::Yellow)
    } else {
        ("[SAVED]", Color::Green)
    }
}

fn active_insertion_format_label(s: &AppState) -> Option<String> {
    let pane = s
        .focused_registered_pane()
        .filter(|pane| pane.workspace == Workspace::Editor && pane_is_authoring_view(pane))?;
    let format = pane.insertion_format;
    if !format.armed {
        return None;
    }
    let mut active = Vec::new();
    if format.bold {
        active.push("B");
    }
    if format.italic {
        active.push("I");
    }
    if format.underline {
        active.push("U");
    }
    if format.strikethrough {
        active.push("S");
    }
    Some(if active.is_empty() {
        "[plain]".into()
    } else {
        format!("[{}]", active.join(" "))
    })
}

fn draw_synopsis_editor_overlay(frame: &mut ratatui::Frame<'_>, state: &AppState) {
    let area = diagnostics::workspace_area(frame.area());
    let width = area.width.saturating_sub(4).min(84);
    let height = area.height.saturating_sub(4).min(16);
    if width < 28 || height < 7 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, popup);
    let title = if state.workspace == Workspace::Characters {
        " Character details · Shift select · Ctrl+Z/Y undo/redo · Ctrl+S save · Esc "
    } else if state.pending_scene_custom_field.is_some() {
        " Custom metadata · Shift select · Ctrl+Z/Y undo/redo · Ctrl+S save · Esc "
    } else {
        " Synopsis · Shift select · Ctrl+Z/Y undo/redo · Ctrl+S save · Esc "
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);
    let width = inner.width as usize;
    let (cursor_row, cursor_column) = {
        let (_, row, column) =
            wrap_multiline_editor_text(&state.prompt, state.prompt_cursor, width);
        (row, column)
    };
    let mut visual_lines = wrap_multiline_editor_selection(
        &state.prompt,
        state.prompt_cursor,
        state.prompt_selection_anchor,
        width,
    );
    while visual_lines.len() <= cursor_row {
        visual_lines.push(Line::from(""));
    }
    let scroll = cursor_row.saturating_sub(inner.height.saturating_sub(1) as usize);
    frame.render_widget(
        Paragraph::new(visual_lines).scroll((scroll.min(u16::MAX as usize) as u16, 0)),
        inner,
    );
    let x = inner
        .x
        .saturating_add(cursor_column.min(inner.width.saturating_sub(1) as usize) as u16);
    let y = inner.y.saturating_add(
        cursor_row
            .saturating_sub(scroll)
            .min(inner.height.saturating_sub(1) as usize) as u16,
    );
    frame.set_cursor_position((x, y));
}

fn wrap_multiline_editor_selection(
    text: &str,
    cursor: usize,
    anchor: Option<usize>,
    width: usize,
) -> Vec<Line<'static>> {
    let width = width.max(1);
    let selection = single_line_selection(text, cursor, anchor);
    let mut lines = vec![Vec::<Span<'static>>::new()];
    let (mut row, mut column, mut offset) = (0usize, 0usize, 0usize);
    let selected_style = Style::default().fg(Color::White).bg(Color::Blue);
    let cursor_style = Style::default()
        .fg(Color::Black)
        .bg(Color::Yellow)
        .add_modifier(Modifier::BOLD);
    let (_, cursor_row, cursor_column) = wrap_multiline_editor_text(text, cursor, width);

    let logical_lines = text.split('\n').collect::<Vec<_>>();
    for (line_index, logical_line) in logical_lines.iter().enumerate() {
        for grapheme in logical_line.graphemes(true) {
            let cells = UnicodeWidthStr::width(grapheme).min(width);
            if column > 0 && column.saturating_add(cells) > width {
                lines.push(Vec::new());
                row += 1;
                column = 0;
            }
            let style = if offset == cursor || (row == cursor_row && column == cursor_column) {
                cursor_style
            } else if selection.is_some_and(|(start, end)| offset >= start && offset < end) {
                selected_style
            } else {
                Style::default()
            };
            lines[row].push(Span::styled(grapheme.to_owned(), style));
            column = column.saturating_add(cells);
            offset += 1;
        }
        if line_index + 1 < logical_lines.len() {
            lines.push(Vec::new());
            row += 1;
            column = 0;
            offset += 1;
        }
    }

    while lines.len() <= cursor_row {
        lines.push(Vec::new());
    }
    let occupied = lines[cursor_row]
        .iter()
        .map(|span| UnicodeWidthStr::width(span.content.as_ref()))
        .sum::<usize>();
    if occupied <= cursor_column {
        for _ in occupied..cursor_column {
            lines[cursor_row].push(Span::raw(" "));
        }
        lines[cursor_row].push(Span::styled(" ", cursor_style));
    }

    lines.into_iter().map(Line::from).collect()
}

/// Wrap editable multiline text by terminal display cells and return the
/// cursor position in that exact rendered representation. This keeps the
/// caret visible for long Character dossier fields and synopses, including
/// combining and double-width Unicode graphemes.
fn wrap_multiline_editor_text(
    text: &str,
    cursor: usize,
    width: usize,
) -> (Vec<String>, usize, usize) {
    let width = width.max(1);
    let logical_lines = text.split('\n').collect::<Vec<_>>();
    let mut visual_lines = vec![String::new()];
    let (mut row, mut column, mut consumed) = (0usize, 0usize, 0usize);
    let mut cursor_position = (0usize, 0usize);
    let mut cursor_mapped = false;

    for (line_index, line) in logical_lines.iter().enumerate() {
        for grapheme in line.graphemes(true) {
            let cells = UnicodeWidthStr::width(grapheme).min(width);
            if column > 0 && column.saturating_add(cells) > width {
                visual_lines.push(String::new());
                row += 1;
                column = 0;
            }
            if consumed == cursor && !cursor_mapped {
                cursor_position = (row, column);
                cursor_mapped = true;
            }
            visual_lines[row].push_str(grapheme);
            column = column.saturating_add(cells);
            consumed += 1;
        }

        if consumed == cursor && !cursor_mapped {
            if column >= width {
                // A terminal cursor cannot sit just beyond the right edge.
                // Place it at the start of the next wrapped row, creating an
                // empty row when the text ends exactly on the boundary.
                if line_index + 1 == logical_lines.len() {
                    visual_lines.push(String::new());
                }
                cursor_position = (row + 1, 0);
            } else {
                cursor_position = (row, column);
            }
            cursor_mapped = true;
        }
        if line_index + 1 < logical_lines.len() {
            visual_lines.push(String::new());
            row += 1;
            column = 0;
            consumed += 1;
            if consumed == cursor && !cursor_mapped {
                cursor_position = (row, 0);
                cursor_mapped = true;
            }
        }
    }

    if !cursor_mapped {
        if column >= width {
            visual_lines.push(String::new());
            cursor_position = (row + 1, 0);
        } else {
            cursor_position = (row, column);
        }
    }
    (visual_lines, cursor_position.0, cursor_position.1)
}

fn draw_structural_conversion_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = &s.structural_conversion else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(68);
    let height = area.height.saturating_sub(4).min(13);
    if width < 28 || height < 7 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Change Outline Type ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let options = dialog
        .choices
        .iter()
        .map(|kind| {
            ListItem::new(format!(
                "{} {}",
                convertible_kind_label(*kind),
                if *kind == ConvertibleOutlineKind::Chapter {
                    "· contains scenes and prose"
                } else {
                    "· organisational container"
                }
            ))
        })
        .collect::<Vec<_>>();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(format!(
            "{} · currently {}",
            dialog.title,
            convertible_kind_label(dialog.current)
        )),
        chunks[0],
    );
    f.render_stateful_widget(
        List::new(options)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        chunks[1],
        &mut ListState::default().with_selected(Some(dialog.selected)),
    );
    f.render_widget(
        Paragraph::new(
            "↑/↓ choose · Enter convert · Esc cancel · invalid conversions leave the item unchanged",
        ),
        chunks[2],
    );
}

fn draw_bulk_node_insert_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = &s.bulk_node_insert else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(72);
    let height = area.height.saturating_sub(2).min(15);
    if width < 32 || height < 9 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Insert Multiple Outline Items ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    let labels = [
        format!("Item type: {}", dialog.kind.label()),
        format!("Quantity: {}", dialog.count),
        format!("Name pattern: {}", dialog.pattern),
        format!("Starting number: {}", dialog.first_number),
        format!("Scenes per chapter: {}", dialog.scenes_per_chapter),
        format!("Scene name pattern: {}", dialog.scene_pattern),
    ];
    for (index, label) in labels.iter().enumerate() {
        let style = if dialog.focus == index {
            Style::default().fg(Color::White).bg(Color::Blue)
        } else {
            Style::default()
        };
        f.render_widget(Paragraph::new(label.as_str()).style(style), chunks[index]);
    }
    f.render_widget(
        Paragraph::new(
            "Use {n} in either pattern; 0 scenes keeps ordinary single-level insertion.",
        ),
        chunks[6],
    );
    f.render_widget(
        Paragraph::new("Tab fields · ↑/↓ or Space changes type · Enter inserts · Esc cancels"),
        chunks[7],
    );
}

fn draw_scene_open_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = &s.scene_open_picker else {
        return;
    };
    let terminal = diagnostics::workspace_area(f.area());
    let width = terminal.width.saturating_sub(4).min(65);
    let height = terminal.height.saturating_sub(4).min(18);
    let area = Rect::new(
        terminal.x + terminal.width.saturating_sub(width) / 2,
        terminal.y + terminal.height.saturating_sub(height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, area);
    let items = picker
        .scenes
        .iter()
        .map(|(_, title)| ListItem::new(title.clone()))
        .collect::<Vec<_>>();
    let list = List::new(items)
        .highlight_symbol("▸ ")
        .highlight_style(Style::default().add_modifier(Modifier::BOLD))
        .block(
            Block::default()
                .title("Open Scene in Focused Pane · Enter opens · Esc cancels")
                .borders(Borders::ALL),
        );
    let mut selection = ListState::default().with_selected(Some(
        picker.selected.min(picker.scenes.len().saturating_sub(1)),
    ));
    f.render_stateful_widget(list, area, &mut selection);
}

fn draw_scene_status_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = &s.scene_status_picker else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(58);
    let height = (picker.choices.len() as u16 + 5).min(area.height.saturating_sub(2));
    if width < 28 || height < 6 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(format!(" Status · {} ", picker.title))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let mut lines = picker
        .choices
        .iter()
        .enumerate()
        .map(|(index, definition)| {
            let selected = index == picker.selected;
            let style = if selected {
                Style::default().fg(Color::White).bg(Color::Blue)
            } else {
                Style::default()
            };
            Line::from(Span::styled(
                format!("{} {}", if selected { "▸" } else { " " }, definition.label),
                style,
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from("↑/↓ choose · Enter set · Esc cancel"));
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_character_choice_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = &s.character_choice_picker else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.clamp(24, 54);
    let height = (picker.choices.len() as u16 + 4).min(area.height.saturating_sub(2));
    if height < 4 {
        return;
    }
    let popup = Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let title = match picker.field {
        CharacterChoiceField::Role => " Character role · Enter select · Esc cancel ",
        CharacterChoiceField::PrimaryPlotline => " Primary plotline · Enter select · Esc cancel ",
        CharacterChoiceField::Gender => " Character gender · Enter select · Esc cancel ",
    };
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let items = picker
        .choices
        .iter()
        .map(|(label, _)| ListItem::new(label.clone()))
        .collect::<Vec<_>>();
    let mut state = ListState::default().with_selected(Some(picker.selected));
    f.render_stateful_widget(List::new(items).highlight_symbol("› "), inner, &mut state);
}

fn draw_editor_preferences_dialog_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(dialog) = &s.editor_preferences_dialog else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(74);
    let height = 20.min(area.height.saturating_sub(2));
    if width < 36 || height < 12 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(if dialog.selected >= 10 {
            " Automatic Backup Preferences "
        } else {
            " Editor Preferences "
        })
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let p = &dialog.staged;
    let destination = if dialog.editing_backup_destination {
        let byte = p
            .backup_destination
            .grapheme_indices(true)
            .nth(dialog.backup_destination_cursor)
            .map(|(byte, _)| byte)
            .unwrap_or(p.backup_destination.len());
        format!(
            "{}│{}",
            &p.backup_destination[..byte],
            &p.backup_destination[byte..]
        )
    } else if p.backup_destination.is_empty() {
        "Default per-project application data folder".into()
    } else {
        p.backup_destination.clone()
    };
    let values = [
        format!("Line endings: {}", p.line_ending.to_uppercase()),
        format!(
            "Indentation: {}",
            if p.indentation == "tabs" {
                "Tabs"
            } else {
                "Spaces"
            }
        ),
        format!("Indent width: {}", p.indent_width),
        format!(
            "Formatting marks (this and new panes): {}",
            if p.show_formatting_marks { "Yes" } else { "No" }
        ),
        format!(
            "Display (this and new panes): {}",
            if p.rendered_markdown {
                "Formatted"
            } else {
                "Markdown source"
            }
        ),
        format!("Date format: {}", p.date_format),
        format!(
            "Custom date pattern: {}{}",
            p.custom_date_format,
            if dialog.editing_custom_date {
                "  ← type pattern, Enter accepts"
            } else {
                ""
            }
        ),
        format!("Time format: {}", p.time_format),
        format!("Time zone: {}", p.time_zone),
        format!(
            "Contextual help: {}",
            if p.contextual_help { "On" } else { "Off" }
        ),
        format!(
            "Periodic project backups: {}",
            if p.automatic_backups { "On" } else { "Off" }
        ),
        format!("Backup interval: {} minutes", p.backup_interval_minutes),
        format!("Retain managed backups: {}", p.backup_retention),
        format!("Backup destination: {destination}"),
        format!(
            "Verified backup on normal application exit: {}",
            if p.backup_on_exit { "On" } else { "Off" }
        ),
        format!(
            "Verified backup on project close: {}",
            if p.backup_on_close { "On" } else { "Off" }
        ),
        format!(
            "Create backup only when project data changed: {}",
            if p.backup_changed_only { "On" } else { "Off" }
        ),
    ];
    let mut lines = values
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            Line::from(Span::styled(
                format!(
                    "{} {value}",
                    if index == dialog.selected { "▸" } else { " " }
                ),
                if index == dialog.selected {
                    Style::default().fg(Color::White).bg(Color::Blue)
                } else {
                    Style::default()
                },
            ))
        })
        .collect::<Vec<_>>();
    lines.push(Line::from(if dialog.editing_custom_date {
        "Type pattern · Enter accepts · Esc cancels edit"
    } else if dialog.editing_backup_destination {
        "Type an absolute directory · Enter accepts · Esc cancels edit"
    } else {
        "↑/↓ select · ←/→ or Space change · Enter edit/save · Esc cancel"
    }));
    f.render_widget(Paragraph::new(lines), inner);
}

fn publication_profile_presentation_lines(recipe: &story_document::EditionRecipe) -> Vec<String> {
    vec![
        format!(
            "Section headings: {}",
            if recipe.presentation.include_section_titles {
                "Show"
            } else {
                "Hide"
            }
        ),
        format!(
            "Chapter headings: {}",
            if recipe.presentation.include_chapter_titles {
                "Show"
            } else {
                "Hide"
            }
        ),
        format!(
            "Scene headings: {}",
            if recipe.presentation.include_scene_titles {
                "Show"
            } else {
                "Hide"
            }
        ),
        format!(
            "Contents page: {}",
            if recipe.presentation.include_table_of_contents {
                "Include"
            } else {
                "Omit"
            }
        ),
        format!(
            "Generated cross-references: {}",
            if recipe.presentation.include_cross_references {
                "Include"
            } else {
                "Omit"
            }
        ),
        format!(
            "Imported group headings: {}",
            if recipe.presentation.include_group_titles {
                "Show"
            } else {
                "Hide"
            }
        ),
        format!(
            "Front/back matter titles: {}",
            if recipe.presentation.include_matter_titles {
                "Show"
            } else {
                "Hide"
            }
        ),
        format!(
            "Publication replacement rules: {} · Enter to manage",
            recipe.presentation.replacement_rules.len()
        ),
        format!(
            "Notes: {}",
            if recipe.presentation.endnotes {
                "Endnotes"
            } else {
                "Footnotes"
            }
        ),
    ]
}

fn publication_replacement_lines(recipe: &story_document::EditionRecipe) -> Vec<String> {
    let mut lines = vec!["Add replacement rule…".into()];
    for (index, rule) in recipe.presentation.replacement_rules.iter().enumerate() {
        lines.push(format!(
            "Rule {} · Edit ‘{}’ → ‘{}’",
            index + 1,
            rule.pattern,
            rule.replacement
        ));
        lines.push(format!(
            "  Pattern: {}",
            if rule.regular_expression {
                "Regular expression"
            } else {
                "Literal text"
            }
        ));
        lines.push(format!(
            "  Case-sensitive: {}",
            if rule.case_sensitive { "Yes" } else { "No" }
        ));
        lines.push(format!(
            "  Whole word: {}",
            if rule.whole_word { "Yes" } else { "No" }
        ));
        lines.push(format!(
            "  Target format: {}",
            rule.target_format
                .map(|format| format!("{format:?}"))
                .unwrap_or_else(|| "All formats".into())
        ));
        lines.push(format!("  Remove rule {}…", index + 1));
    }
    lines
}

fn publication_item_presentation_lines(
    recipe: &story_document::EditionRecipe,
    identity: &str,
) -> Vec<String> {
    let heading = recipe
        .presentation
        .heading_overrides
        .get(identity)
        .copied()
        .unwrap_or_default();
    let heading = match heading {
        story_document::HeadingVisibility::Inherit => "Inherit profile",
        story_document::HeadingVisibility::Show => "Show",
        story_document::HeadingVisibility::Hide => "Hide",
    };
    let toc = recipe
        .presentation
        .toc_overrides
        .get(identity)
        .copied()
        .unwrap_or(true);
    let inclusion = if identity.starts_with("unit:") || identity.starts_with("group:") {
        recipe
            .presentation
            .item_inclusion_overrides
            .get(identity)
            .map(|included| if *included { "Include" } else { "Exclude" })
            .unwrap_or("Inherit parent/profile setting")
    } else {
        "Choose a manuscript item to override"
    };
    vec![
        format!("Heading visibility: {heading}"),
        format!("Contents entry: {}", if toc { "Include" } else { "Omit" }),
        format!("This publication: {inclusion}"),
    ]
}

fn is_welcome_choice(line: &str) -> bool {
    [
        "New Project",
        "Resume Last Project",
        "Open Project",
        "Recent Projects",
        "Import Scrivener Project",
        "Guided Tour",
        "Quick Start",
        "Skip",
        "Don't show this again",
        "Resume Tutorial",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn draw_macro_preview_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(preview) = &s.macro_preview else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.min(110);
    let height = area.height.min(26);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(format!(
            " Macro Preview · {} × {} · Enter apply · Esc cancel ",
            preview.name, preview.repetitions
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);
    f.render_widget(
        Paragraph::new(preview.source.as_str())
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Current manuscript")
                    .borders(Borders::ALL),
            ),
        panes[0],
    );
    f.render_widget(
        Paragraph::new(preview.proposed.as_str())
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Proposed macro result")
                    .borders(Borders::ALL),
            ),
        panes[1],
    );
}

fn draw_multi_replace_preview_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(preview) = &s.multi_replace_preview else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.min(110);
    let height = area.height.min(26);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(format!(
            " Multi-selection Preview · {} matches · Enter apply · Esc cancel ",
            preview.ranges.len()
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);
    f.render_widget(
        Paragraph::new(preview.source.as_str())
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Current manuscript")
                    .borders(Borders::ALL),
            ),
        panes[0],
    );
    f.render_widget(
        Paragraph::new(preview.proposed.as_str())
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Proposed replacement")
                    .borders(Borders::ALL),
            ),
        panes[1],
    );
}

fn draw_snippet_preview_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(preview) = &s.snippet_preview else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.min(100);
    let height = area.height.min(20);
    let popup = Rect {
        x: area.x + area.width.saturating_sub(width) / 2,
        y: area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    };
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(format!(
            " Snippet Preview · {} [{}] · Enter insert · Esc cancel ",
            preview.name, preview.scope
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(inner);
    f.render_widget(
        Paragraph::new(preview.source.as_str())
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Current buffer")
                    .borders(Borders::ALL),
            ),
        panes[0],
    );
    f.render_widget(
        Paragraph::new(preview.proposed.as_str())
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title("Expanded snippet")
                    .borders(Borders::ALL),
            ),
        panes[1],
    );
}

fn draw_snippet_chooser_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(chooser) = &s.snippet_chooser else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(72);
    let height = area.height.saturating_sub(4).min(18);
    if width < 24 || height < 6 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Insert Snippet · choose a source and snippet ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(inner);
    let items = chooser
        .choices
        .iter()
        .map(|choice| {
            ListItem::new(format!(
                "{}  [{}]",
                choice.name,
                if choice.personal {
                    "Personal"
                } else {
                    "Project"
                }
            ))
        })
        .collect::<Vec<_>>();
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        chunks[0],
        &mut ListState::default().with_selected(Some(chooser.selected)),
    );
    f.render_widget(
        Paragraph::new("↑/↓ choose · Enter continue · Esc cancel"),
        chunks[1],
    );
}

fn draw_special_character_picker_overlay(f: &mut ratatui::Frame<'_>, s: &AppState) {
    let Some(picker) = &s.special_character_picker else {
        return;
    };
    let area = diagnostics::workspace_area(f.area());
    let width = area.width.saturating_sub(4).min(72);
    let height = area.height.saturating_sub(4).min(20);
    if width < 24 || height < 7 {
        return;
    }
    let popup = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    );
    f.render_widget(Clear, popup);
    let block = Block::default()
        .title(" Insert Special Character ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = block.inner(popup);
    f.render_widget(block, popup);
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(inner);
    f.render_widget(
        Paragraph::new(format!("Search or code point: {}", picker.query)),
        chunks[0],
    );
    let choices = s.special_character_choices(&picker.query);
    let items = choices
        .iter()
        .map(|choice| {
            ListItem::new(format!(
                "{}   {}   U+{:04X}{}",
                choice.character,
                choice.name,
                choice.character as u32,
                if choice.recent { "  Recent" } else { "" }
            ))
        })
        .collect::<Vec<_>>();
    f.render_stateful_widget(
        List::new(items)
            .highlight_symbol("▸ ")
            .highlight_style(Style::default().bg(Color::Blue).fg(Color::White)),
        chunks[1],
        &mut ListState::default().with_selected((!choices.is_empty()).then_some(picker.selected)),
    );
    f.render_widget(
        Paragraph::new("Type to search · U+XXXX enters a code point · Enter inserts · Esc cancels"),
        chunks[2],
    );
}

fn handle_external_reference_key(
    state: &mut AppState,
    key: KeyEvent,
) -> Result<(), Box<dyn std::error::Error>> {
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    if control && key.code == KeyCode::Char('a') {
        let text = state
            .focused_registered_pane()
            .and_then(|pane| state.editor.get_buffer(&pane.source_key))
            .map(|buffer| buffer.join("\n"))
            .unwrap_or_default();
        let Some(pane) = state.focused_registered_pane_mut() else {
            return Ok(());
        };
        let lines = text.split('\n').collect::<Vec<_>>();
        pane.text_selection_anchor = Some((0, 0));
        pane.cursor = (
            lines.len().saturating_sub(1),
            grapheme_count(lines.last().copied().unwrap_or_default()),
        );
        pane.selection_anchor = None;
        return Ok(());
    }
    if control && key.code == KeyCode::Char('c') {
        let text = state
            .focused_registered_pane()
            .and_then(|pane| state.editor.get_buffer(&pane.source_key))
            .map(|buffer| buffer.join("\n"))
            .unwrap_or_default();
        let Some(pane) = state.focused_registered_pane() else {
            return Ok(());
        };
        let Some(range) = reference_selection_byte_range(pane, &text) else {
            state.message = "Select text in the read-only reference before copying".into();
            return Ok(());
        };
        let Some(text) = text.get(range).map(str::to_owned) else {
            state.message = "The selected reference text could not be copied".into();
            return Ok(());
        };
        if text.is_empty() {
            state.message = "Select text in the read-only reference before copying".into();
            return Ok(());
        }
        state.clipboard = text.clone();
        state.pending_terminal_clipboard = Some(text.clone());
        state.remember_kill(text.clone())?;
        state.message = format!(
            "Copied {} characters to WIDE's clipboard",
            text.chars().count()
        );
        return Ok(());
    }
    if control && matches!(key.code, KeyCode::Char('v' | 'x')) {
        state.message =
            "External reference files are read-only; paste or cut is unavailable here".into();
        return Ok(());
    }
    if matches!(
        key.code,
        KeyCode::Left
            | KeyCode::Right
            | KeyCode::Up
            | KeyCode::Down
            | KeyCode::Home
            | KeyCode::End
            | KeyCode::PageUp
            | KeyCode::PageDown
    ) {
        let area = focused_external_reference_area(state);
        let viewport_height = area.map_or(18, |area| area.height.saturating_sub(2).max(1) as usize);
        let text = state
            .focused_registered_pane()
            .and_then(|pane| state.editor.get_buffer(&pane.source_key))
            .map(|buffer| buffer.join("\n"))
            .unwrap_or_default();
        if let Some(pane) = state.focused_registered_pane_mut() {
            move_external_reference_cursor(pane, &text, key.code, key.modifiers);
            if pane.cursor.0 < pane.scroll {
                pane.scroll = pane.cursor.0;
            } else if pane.cursor.0 >= pane.scroll.saturating_add(viewport_height) {
                pane.scroll = pane
                    .cursor
                    .0
                    .saturating_add(1)
                    .saturating_sub(viewport_height);
            }
        }
        if let Some((title, row, column)) = state
            .focused_registered_pane()
            .map(|pane| (pane.title.clone(), pane.cursor.0 + 1, pane.cursor.1 + 1))
        {
            state.message = format!("{} · line {}, column {} · read-only", title, row, column);
        }
        return Ok(());
    }
    if key.code == KeyCode::Enter
        || key.code == KeyCode::Backspace
        || key.code == KeyCode::Delete
        || key.code == KeyCode::Tab
        || matches!(key.code, KeyCode::Char(_))
            && !key.modifiers.contains(KeyModifiers::CONTROL)
            && !key.modifiers.contains(KeyModifiers::ALT)
    {
        state.message =
            "External reference is read-only · use the selection keys and Ctrl+C to copy".into();
    }
    Ok(())
}

/// Route mouse clicks through the shared pane tree before the focused view
/// handles them. The unified Outline uses the same row ordering as its
/// keyboard navigation, so a click changes the selected authoring item
/// without bypassing the view's normal commands or persistence paths.
fn format_conflict_review(
    conflicts: &[story_import::MergeConflict],
    terminal_width: usize,
) -> String {
    let column_width = (terminal_width / 6).clamp(10, 28);
    let format_cell = |value: &str| {
        let text = value
            .lines()
            .next()
            .unwrap_or_default()
            .chars()
            .take(column_width.saturating_sub(1))
            .collect::<String>();
        format!("{text:<width$}", width = column_width)
    };
    let mut output = String::new();
    for (index, conflict) in conflicts.iter().enumerate() {
        output.push_str(&format!(
            "Conflict {} · base lines {}–{}\n",
            index + 1,
            conflict.base_start_line + 1,
            conflict.base_end_line.max(conflict.base_start_line + 1)
        ));
        output.push_str(&format!(
            "{} │ {} │ {}\n",
            format_cell("BASE"),
            format_cell("LOCAL"),
            format_cell("REVIEWED")
        ));
        let columns = [
            conflict.base.lines().collect::<Vec<_>>(),
            conflict.local.lines().collect::<Vec<_>>(),
            conflict.external.lines().collect::<Vec<_>>(),
        ];
        let row_count = columns.iter().map(Vec::len).max().unwrap_or_default();
        for row in 0..row_count {
            let cells = columns
                .iter()
                .map(|column| format_cell(column.get(row).copied().unwrap_or("")))
                .collect::<Vec<_>>();
            output.push_str(&format!("{} │ {} │ {}\n", cells[0], cells[1], cells[2]));
        }
        output.push('\n');
    }
    output
}

fn format_planning_board_markdown(
    title: &str,
    items: &[story_storage::PlanningBoardItemRecord],
) -> String {
    let escape = |value: &str| value.replace('|', "\\|").replace('\n', " ");
    let mut output = format!(
        "# {}\n\n| Entity | ID | X | Y | Width | Height | Note |\n|---|---|---:|---:|---:|---:|---|\n",
        escape(title)
    );
    for item in items {
        output.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            escape(&item.entity_kind),
            item.entity_id,
            item.x,
            item.y,
            item.width,
            item.height,
            escape(&item.note),
        ));
    }
    output
}

fn pane_direction(width: usize) -> Direction {
    if width < 100 {
        Direction::Vertical
    } else {
        Direction::Horizontal
    }
}

fn default_split_ratio() -> u16 {
    40
}

fn default_focused_pane_id() -> u64 {
    1
}

/// Deterministic manuscript scene-length measurements. These are objective
/// counts, not a language-dependent readability grade or pacing judgment.

struct AnalyticsReadabilityDocument {
    title: String,
    kind: &'static str,
    parent: Option<story_core::NodeId>,
    language: String,
    text: String,
}

/// Build an outline-shaped word-budget report from the same structural
/// identities used by the manuscript. Actual counts include prose owned by
/// each container and all descendants; targets retain their manual or
/// calculated allocation mode.

fn open_find_panel(s: &mut AppState, replacing: bool) {
    if let Some(panel) = &mut s.find_panel {
        panel.replacing |= replacing;
        panel.field = if replacing {
            FindPanelField::Pattern
        } else {
            panel.field
        };
    } else {
        let session = load_find_panel_session(s.app.project_root());
        let pattern_cursor = session.pattern.graphemes(true).count();
        let replacement_cursor = session.replacement.graphemes(true).count();
        s.find_panel = Some(FindPanel {
            replacing,
            mode: story_core::FindMode::Normal,
            scope: "current".into(),
            pattern: session.pattern,
            replacement: session.replacement,
            pattern_cursor,
            replacement_cursor,
            scope_cursor: "current".graphemes(true).count(),
            case_sensitive: session.case_sensitive,
            whole_word: session.whole_word,
            accent_sensitive: session.accent_sensitive,
            field: FindPanelField::Pattern,
            history_position: None,
            history_draft: None,
            format_filter: None,
            last_enter_search_signature: None,
        });
    }
    s.mode = None;
    s.prompt.clear();
}

fn handle(s: &mut AppState, k: KeyEvent) -> Result<bool, Box<dyn std::error::Error>> {
    if let Some(pending) = s.pending_project_close_check.as_ref()
        && !pending.cancelled
    {
        match (k.code, k.modifiers) {
            (KeyCode::Esc, _) => s.cancel_project_close_check(),
            (KeyCode::Char('q' | 'Q'), modifiers) if modifiers.contains(KeyModifiers::CONTROL) => {
                s.exit_during_project_close_check();
            }
            _ => {}
        }
        return Ok(false);
    }
    if s.pending_close_start_screen.is_some() {
        match (k.code, k.modifiers) {
            (KeyCode::Esc, _) => s.cancel_pending_project_close(),
            (KeyCode::Char('q' | 'Q'), modifiers) if modifiers.contains(KeyModifiers::CONTROL) => {
                s.exit_while_project_close_pending();
            }
            _ => {}
        }
        return Ok(false);
    }
    // Backup failure choices are application-level safety controls. They must
    // remain operable even if a transient pane identity needs repair; these
    // keys cannot edit a fallback document.
    if s.mode == Some('b') {
        s.pane_states.take_repaired_focus_key_guard();
        let key = normalize_standard_terminal_key(s, k);
        return Ok(handle_backup_failure_key(s, key));
    }
    if s.pane_states.take_repaired_focus_key_guard() {
        s.message =
            "Workspace focus was recovered · key discarded to protect the other document".into();
        return Ok(false);
    }
    // Never reinterpret a key that arrived while the focused pane identity was
    // stale. Repair the visible focus, then discard this event: it may have
    // been intended for the now-missing document and must not edit a fallback.
    if !s.pane_states.has_valid_focus() {
        s.repair_focused_pane_identity();
        return Ok(false);
    }
    let k = normalize_standard_terminal_key(s, k);
    if s.window_prefix_active {
        handle_window_prefix_key(s, k)?;
        return Ok(false);
    }
    // Find is a modal overlay on the active manuscript pane. Route its
    // navigation and field-control keys before other workspace/dialog
    // handlers so shortcuts such as Alt+N and F3 cannot be consumed by the
    // global Navigate menu or an inactive underlying activity.
    if s.find_panel.is_some() && is_find_panel_control_key(k) {
        handle_find_panel_key(s, k)?;
        return Ok(false);
    }
    if s.unicode_paste_review.is_some() {
        diagnostics::handler("modal", "handle_unicode_paste_review_key");
        s.handle_unicode_paste_review_key(k);
        return Ok(false);
    }
    if s.unicode_policy_dialog.is_some() {
        diagnostics::handler("modal", "handle_unicode_policy_dialog_key");
        s.handle_unicode_policy_dialog_key(k)?;
        return Ok(false);
    }
    if s.editor_preferences_dialog.is_some() {
        diagnostics::handler("modal", "handle_editor_preferences_dialog_key");
        s.handle_editor_preferences_dialog_key(k)?;
        return Ok(false);
    }
    if s.grammar_provider_dialog.is_some() {
        diagnostics::handler("modal", "handle_grammar_provider_dialog_key");
        s.handle_grammar_provider_dialog_key(k)?;
        return Ok(false);
    }
    if s.analytics_export_picker.is_some() {
        match k.code {
            KeyCode::Esc => {
                s.analytics_export_picker = None;
                s.message = "Analysis export cancelled · no file written".into();
            }
            KeyCode::Up | KeyCode::Down | KeyCode::Tab | KeyCode::BackTab => {
                if let Some(picker) = s.analytics_export_picker.as_mut() {
                    picker.selected = if k.code == KeyCode::Up || k.code == KeyCode::BackTab {
                        (picker.selected + 11) % 12
                    } else {
                        (picker.selected + 1) % 12
                    };
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => s.finish_analytics_export_picker()?,
            _ => {}
        }
        return Ok(false);
    }
    if analytics_report_dialog::handle_key(s, k)? {
        return Ok(false);
    }
    if s.manuscript_status_settings.is_some() {
        return manuscript_status_dialog::handle_key(s, k);
    }

    if selection_dialogs::handle_picker_key(s, k)? {
        return Ok(false);
    }
    if writing_challenge::handle_dialog_key(s, k)? {
        return Ok(false);
    }
    if outline_operations::handle_bulk_insert_key(s, k)? {
        return Ok(false);
    }
    if let Some(picker) = s.window_layout_picker.as_mut() {
        match k.code {
            KeyCode::Esc => {
                s.window_layout_picker = None;
                s.message =
                    "Workspace layout selection cancelled · current arrangement unchanged".into();
            }
            KeyCode::Up => picker.selected = picker.selected.saturating_sub(1),
            KeyCode::Down => {
                picker.selected = (picker.selected + 1).min(picker.names.len().saturating_sub(1));
            }
            KeyCode::Enter => {
                let name = picker.names.get(picker.selected).cloned();
                s.window_layout_picker = None;
                if let Some(name) = name {
                    match s.load_named_window_layout(&name) {
                        Ok(()) => s.message = format!("Loaded workspace layout ‘{name}’"),
                        Err(error) => {
                            s.message = format!("Workspace layout was not changed: {error}")
                        }
                    }
                }
            }
            KeyCode::Char(' ') => {
                let name = picker.names.get(picker.selected).cloned();
                s.window_layout_picker = None;
                if let Some(name) = name {
                    match s.load_named_window_layout(&name) {
                        Ok(()) => s.message = format!("Loaded workspace layout ‘{name}’"),
                        Err(error) => {
                            s.message = format!("Workspace layout was not changed: {error}")
                        }
                    }
                }
            }
            _ => {}
        }
        return Ok(false);
    }
    if outline_operations::handle_structural_conversion_key(s, k)? {
        return Ok(false);
    }
    let k = if k.code == KeyCode::Char(' ')
        && (s.pending_series_book_removal.is_some()
            || s.pending_structural_node_removal.is_some()
            || s.pending_content_unit_removal.is_some()
            || s.pending_scene_removal.is_some()
            || s.pending_reading_removal.is_some())
    {
        KeyEvent::new(KeyCode::Enter, k.modifiers)
    } else {
        k
    };
    if destructive_action_dialogs::handle_pending_removal_key(s, k)? {
        return Ok(false);
    }
    if let Some(result) = tutorial_workflow::handle_tutorial_key(s, k)? {
        return Ok(result);
    }
    let tutorial_has_focus = s
        .help_panel
        .as_ref()
        .is_some_and(|panel| panel.title.starts_with("Tutorial ·"));
    if s.file_browser.is_some() {
        let previous_browser = s.file_browser.clone();
        if let Err(error) = s.handle_file_browser_key(k) {
            s.file_browser = previous_browser;
            s.message = format!("File browser error: {error}");
        }
        return Ok(false);
    }
    // Application-created panes represent scoped activities (proofreading,
    // Unicode review, and similar tools). Resolve Escape centrally so every
    // activity uses the same lifecycle rule before its view handler sees the
    // key. Modal controls and menus retain their own cancellation semantics.
    if k.code == KeyCode::Esc
        && k.modifiers.is_empty()
        && s.menu.is_none()
        && s.mode.is_none()
        && s.help_panel.is_none()
        && s.command_palette.is_none()
        && s.keybinding_manager.is_none()
        && s.find_panel.is_none()
        && !s.focused_registered_pane().is_some_and(|pane| {
            pane.unicode
                .as_ref()
                .is_some_and(|review| review.preview.is_some())
                || pane
                    .spelling
                    .as_ref()
                    .is_some_and(|review| review.choosing_scope || review.choosing_suggestion)
        })
        && s.dismiss_focused_temporary_activity()?
    {
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && s.menu.is_none()
        && s.find_panel.is_none()
        && s.mode.is_none()
        && s.keybinding_manager.is_none()
        && s.help_panel.is_none()
        && effective_editor_keymap_profile(s.app.project_root()) == EditorKeymapProfile::WordStar
        // Application-wide commands (notably Ctrl+S Save) take precedence
        // over editor-profile defaults. Profiles may customise manuscript
        // editing, but cannot shadow the shared application command layer.
        && registered_global_command_for_key(s, k).is_none()
        && !s
            .command_bindings
            .iter()
            .any(|(event, _)| same_keycode(event.code, k.code) && event.modifiers == k.modifiers)
        && handle_wordstar_editor_key(s, k)?
    {
        return Ok(false);
    }
    if outline_operations::handle_outline_clipboard_key(s, k)? {
        return Ok(false);
    }
    // The multiline synopsis/metadata editor is an active text field with its
    // own prompt selection. Route its clipboard chords to that field editor
    // instead of the global manuscript-buffer commands; outside this modal,
    // Ctrl+C/X/V keep their normal application-wide meaning.
    let field_clipboard_key = s.mode == Some('Y')
        && k.modifiers == KeyModifiers::CONTROL
        && matches!(k.code, KeyCode::Char('c' | 'x' | 'v'));
    if !field_clipboard_key && let Some(command) = registered_global_command_for_key(s, k) {
        if matches!(
            command.action,
            CommandAction::OpenMainMenu | CommandAction::OpenMenuCategory(_)
        ) && !tutorial_has_focus
        {
            s.help_panel = None;
        }
        dispatch_key_command(s, command)?;
        if matches!(command.action, CommandAction::OpenMenuCategory(_))
            && s.menu.is_some()
            && s.context_command_bindings.iter().any(|binding| {
                binding.context == "menu"
                    && binding.sequence.len() > 1
                    && key_sequence_starts_with(&binding.sequence, &[k])
            })
        {
            s.pending_command_sequence = Some(PendingCommandSequence {
                context: "menu".into(),
                sequence: vec![k],
                started: Instant::now(),
            });
        }
        return Ok(false);
    }
    if !field_clipboard_key
        && s.help_panel.is_none()
        && s.menu.is_none()
        && let Some(choice) = s.plugin_command_for_shortcut(k)
    {
        s.plugin_command_choices = vec![choice];
        s.help_panel = Some(HelpPanel {
            title: "Plugin Commands".into(),
            lines: vec![s.plugin_command_choices[0].label.clone()],
            scroll: 0,
        });
        s.handle_plugin_command_picker_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE))?;
        return Ok(false);
    }
    if s.help_panel.is_some() && !tutorial_has_focus {
        let panel_title = s.help_panel.as_ref().map(|panel| panel.title.as_str());
        if panel_title.is_some_and(|title| {
            title == "Plugin Manager" || title.starts_with("Review Plugin Permissions · ")
        }) {
            s.handle_plugin_manager_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Commands") {
            s.handle_plugin_command_picker_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Proposed Change") {
            s.handle_plugin_proposal_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Proposed Character") {
            s.handle_plugin_character_proposal_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Proposed Character Update") {
            s.handle_plugin_character_update_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Proposed Metadata Update") {
            s.handle_plugin_custom_metadata_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Proposed Character Association") {
            s.handle_plugin_character_association_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Proposed Outline Item") {
            s.handle_plugin_outline_proposal_preview_key(k)?;
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some(
                "Plugin Proposed Outline Movement"
                    | "Plugin Proposed Outline Duplication"
                    | "Plugin Proposed Outline Conversion"
            )
        ) {
            s.handle_plugin_outline_move_preview_key(k)?;
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some(
                "Plugin Proposed Character Relationship"
                    | "Plugin Proposed Character Relationships"
            )
        ) {
            s.handle_plugin_relationship_proposal_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin AI Request") {
            s.handle_plugin_ai_request_preview_key(k)?;
            return Ok(false);
        }
        if panel_title == Some("Plugin Shortcuts") {
            s.handle_plugin_shortcut_key(k)?;
            return Ok(false);
        }
        if panel_title.is_some_and(|title| {
            title == "Local AI Model"
                || title.starts_with("Plugin Parameters · ")
                || title.starts_with("Plugin Configuration · ")
        }) {
            s.handle_plugin_parameter_dialog_key(k)?;
            return Ok(false);
        }
        if let Some(title) = panel_title
            .filter(|title| {
                *title == "Semantic Index Entries"
                    || title.starts_with("Confirm Index Entry Removal · ")
            })
            .map(str::to_owned)
        {
            s.handle_semantic_index_manager_key(k, &title)?;
            return Ok(false);
        }
        if let Some(title) = panel_title
            .filter(|title| {
                title.starts_with("Manuscript Notes · ")
                    || title.starts_with("Confirm Note Removal · ")
            })
            .map(str::to_owned)
        {
            s.handle_manuscript_note_manager_key(k, &title)?;
            return Ok(false);
        }
        if let Some(title) = panel_title
            .filter(|title| {
                *title == "Publication Profiles"
                    || title.starts_with("Publication Profiles · Item ")
                    || title.starts_with("Edit Publication Profile · ")
                    || title.starts_with("Edit Item Publication · ")
                    || title.starts_with("Publication Replacement Rules · ")
                    || title.starts_with("Confirm Publication Replacement Removal · ")
            })
            .map(str::to_owned)
        {
            s.handle_publication_presentation_dialog_key(k, &title)?;
            return Ok(false);
        }
        let save_query_filter_picker = panel_title == Some("Save Scene Query Filter");
        let save_query_enum_choice_picker = panel_title == Some("Query by Enum Choice");
        let save_query_condition_picker = panel_title == Some("Save Scene Query Conditions");
        let save_query_entity_kind = panel_title
            .and_then(|title| title.strip_prefix("Query by "))
            .map(str::to_owned);
        if save_query_filter_picker
            || save_query_enum_choice_picker
            || save_query_condition_picker
            || save_query_entity_kind.is_some()
        {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.pending_scene_query_name = None;
                    s.pending_scene_query_custom_field = None;
                    s.pending_scene_query_filters.clear();
                    s.message = "Scene-query creation cancelled · no query was saved".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    let selected = s.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                    if save_query_filter_picker {
                        s.select_save_scene_query_filter(selected)?;
                    } else if save_query_enum_choice_picker {
                        s.select_save_scene_query_enum_choice(selected)?;
                    } else if save_query_condition_picker {
                        s.select_save_scene_query_condition(selected)?;
                    } else {
                        s.select_save_scene_query_entity(
                            selected,
                            save_query_entity_kind.as_deref().unwrap_or_default(),
                        )?;
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some("Set POV Character" | "Set Start Location" | "Set End Location")
        ) {
            match k.code {
                KeyCode::Esc => {
                    s.pending_bulk_scene_association = None;
                    s.help_panel = None;
                    s.message = "POV unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    let selected = s.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                    s.apply_selected_scenes_pov(selected)?;
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Sort Scene Rows") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Scene ordering unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 1 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1).max(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                    s.apply_scene_presentation_sort(selected);
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Filter Outline") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Outline filter unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                    s.apply_outline_filter_selection(selected);
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Outliner Columns") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Outliner column choices retained for this workspace".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Char(' ') => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if selected >= 4 {
                        s.toggle_outliner_column(selected - 4);
                    }
                }
                KeyCode::Left | KeyCode::Right => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if selected >= 4 {
                        s.move_outliner_column(
                            selected - 4,
                            if k.code == KeyCode::Left { -1 } else { 1 },
                        );
                    }
                }
                KeyCode::Char('[') | KeyCode::Char(']') => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if selected >= 4 {
                        s.adjust_outliner_column_width(
                            selected - 4,
                            if k.code == KeyCode::Char('[') { -1 } else { 1 },
                        );
                    }
                }
                KeyCode::Backspace => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if selected >= 4 {
                        s.reset_outliner_column_width(selected - 4);
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if selected < 3 {
                        s.set_outliner_column_preset(selected);
                    } else if selected >= 4 {
                        s.toggle_outliner_column(selected - 4);
                        s.message = "Column choice applied; press Esc to close".into();
                        return Ok(false);
                    }
                    s.help_panel = None;
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Saved Outliner Views") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Outliner view unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 1 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1).max(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map_or(0, |panel| panel.scroll);
                    if let Err(error) = s.apply_saved_outliner_view(selected) {
                        s.message = format!("Outliner view was not applied: {error}");
                        s.help_panel = None;
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some("Delete Custom Field?" | "Restore Deleted Custom Field")
        ) {
            let restoring = panel_title == Some("Restore Deleted Custom Field");
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.pending_scene_custom_field = None;
                    s.pending_owner_custom_field_management = None;
                    s.message = "Custom metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        panel.scroll = if k.code == KeyCode::Up {
                            (panel.scroll + count - 1) % count
                        } else {
                            (panel.scroll + 1) % count
                        };
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.help_panel = None;
                    if restoring {
                        let fields = s.app.list_archived_custom_field_definitions()?;
                        if let Some(field) = fields.get(selected) {
                            match s.app.restore_custom_field(field.id) {
                                Ok(()) => {
                                    s.refresh()?;
                                    s.message = format!("Restored custom field {}", field.name);
                                }
                                Err(error) => {
                                    s.message = format!("Custom field was not restored: {error}")
                                }
                            }
                        } else {
                            s.message = "No deleted custom field selected".into();
                        }
                    } else if selected == 1 {
                        if let Some((_, field)) = s.pending_scene_custom_field.take() {
                            match s.app.archive_custom_field(field) {
                                Ok(()) => {
                                    s.refresh()?;
                                    s.message =
                                        "Custom field deleted; restore it from Edit Metadata"
                                            .into();
                                }
                                Err(error) => {
                                    s.message = format!("Custom field was not deleted: {error}")
                                }
                            }
                        } else if let Some((_, field)) =
                            s.pending_owner_custom_field_management.take()
                        {
                            match s.app.archive_custom_field(field) {
                                Ok(()) => {
                                    s.refresh()?;
                                    s.message = "Custom field deleted; restore it from the selected item metadata panel".into();
                                }
                                Err(error) => {
                                    s.message = format!("Custom field was not deleted: {error}")
                                }
                            }
                        }
                    } else {
                        s.pending_scene_custom_field = None;
                        s.pending_owner_custom_field_management = None;
                        s.message = "Custom metadata unchanged".into();
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Edit Custom Metadata Value") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.pending_scene_custom_field = None;
                    s.message = "Custom metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        panel.scroll = if k.code == KeyCode::Up {
                            (panel.scroll + count - 1) % count
                        } else {
                            (panel.scroll + 1) % count
                        };
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.help_panel = None;
                    s.handle_scene_custom_field_action(selected)?;
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Scene Custom Metadata") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Custom metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                (panel.scroll + count - 1) % count
                            } else {
                                (panel.scroll + 1) % count
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let Some(scene_id) = selected_scene_for_workspace(s) else {
                        s.help_panel = None;
                        s.message = "Select a scene first · custom metadata unchanged".into();
                        return Ok(false);
                    };
                    let fields = s.app.scene_custom_field_values(scene_id)?;
                    let empty_offset = usize::from(fields.is_empty());
                    if fields.is_empty() && selected == 0 {
                        s.message = "No custom field selected · choose Add Custom Field…".into();
                    } else if selected < fields.len() + empty_offset {
                        let field_id = fields[selected - empty_offset].0.id;
                        s.help_panel = None;
                        s.open_scene_custom_field_actions(scene_id, field_id)?;
                    } else if selected == fields.len() + empty_offset {
                        s.help_panel = None;
                        s.open_scene_custom_field_type_picker(scene_id);
                    } else {
                        let archived = s.app.list_archived_custom_field_definitions()?;
                        if archived.is_empty() {
                            s.message = "No deleted custom fields to restore".into();
                        } else {
                            s.help_panel = Some(HelpPanel {
                                title: "Restore Deleted Custom Field".into(),
                                lines: archived.into_iter().map(|field| field.name).collect(),
                                scroll: 0,
                            });
                            s.message =
                                "Choose a deleted field to restore · Enter restores · Esc cancels"
                                    .into();
                        }
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Custom Metadata") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Custom metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let Some(owner) = s.selected_custom_metadata_owner() else {
                        s.help_panel = None;
                        s.message = "The selected outline item changed · metadata unchanged".into();
                        return Ok(false);
                    };
                    let fields = s.app.custom_field_values_for_owner(owner)?;
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let empty_offset = usize::from(fields.is_empty());
                    s.help_panel = None;
                    if fields.is_empty() && selected == 0 {
                        s.open_owner_custom_field_type_picker(owner);
                    } else if selected < fields.len() + empty_offset {
                        let field = &fields[selected - empty_offset];
                        s.pending_owner_custom_field = Some((owner, field.0.id));
                        if field.0.field_type == story_core::FieldType::Enum {
                            let mut lines = field.0.enum_values.clone();
                            if !field.0.required {
                                lines.push("Clear value".into());
                            }
                            let current = match field.1.as_ref() {
                                Some(story_core::FieldValue::Enum(value)) => field
                                    .0
                                    .enum_values
                                    .iter()
                                    .position(|choice| choice == value),
                                _ => None,
                            };
                            s.help_panel = Some(HelpPanel {
                                title: "Choose Custom Metadata Value".into(),
                                lines,
                                scroll: current.unwrap_or(0),
                            });
                            s.message = format!(
                                "{} · ↑/↓ choose a value · Enter applies · Esc cancels",
                                field.0.name
                            );
                        } else {
                            s.prompt = custom_field_prompt_value(s, &field.0, field.1.clone());
                            s.prompt_cursor = grapheme_count(&s.prompt);
                            s.mode = Some('E');
                            s.message =
                                format!("Edit {} · Enter saves · Esc cancels", field.0.name);
                        }
                    } else if selected == fields.len() + empty_offset {
                        s.open_owner_custom_field_type_picker(owner);
                    } else if selected == fields.len() + empty_offset + 1 {
                        if fields.is_empty() {
                            s.message = "No custom fields are available to manage".into();
                        } else {
                            s.help_panel = Some(HelpPanel {
                                title: "Select Custom Field".into(),
                                lines: fields
                                    .iter()
                                    .map(|(definition, _)| definition.name.clone())
                                    .collect(),
                                scroll: 0,
                            });
                            s.message = "Choose a project field to rename or remove · Enter selects · Esc cancels".into();
                        }
                    } else {
                        let archived = s.app.list_archived_custom_field_definitions()?;
                        if archived.is_empty() {
                            s.message = "No deleted custom fields to restore".into();
                        } else {
                            s.help_panel = Some(HelpPanel {
                                title: "Restore Deleted Custom Field".into(),
                                lines: archived.into_iter().map(|field| field.name).collect(),
                                scroll: 0,
                            });
                            s.message =
                                "Choose a deleted field to restore · Enter restores · Esc cancels"
                                    .into();
                        }
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Group Characters By") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Character grouping unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected_character = s
                        .focused_registered_pane()
                        .and_then(|pane| character_workspace_selected_id(s, pane, pane.selected));
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let selected = s
                        .app
                        .custom_field_definitions_for_owner(
                            story_core::CustomFieldOwnerKind::Character,
                        )?
                        .into_iter()
                        .filter(|definition| {
                            matches!(
                                definition.field_type,
                                story_core::FieldType::Text | story_core::FieldType::Enum
                            )
                        })
                        .nth(selected)
                        .map(|definition| definition.id);
                    if let Some(field) = selected {
                        s.help_panel = None;
                        if let Some(pane) = s.focused_registered_pane_mut() {
                            pane.source_key = "workspace:characters".into();
                            pane.character_group_by = format!("field:{field}");
                            pane.character_collapsed_groups.clear();
                            pane.selected = 0;
                            pane.outline_detail_focused = false;
                        }
                        s.selected = 0;
                        if let Some(character) = selected_character {
                            s.restore_character_selection(character);
                        }
                        s.message = "Cast grouped by the selected character category · missing values remain under Unassigned".into();
                    } else {
                        s.help_panel = None;
                        s.message = "Character grouping field is no longer available".into();
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Choose Custom Metadata Value") {
            match k.code {
                KeyCode::Esc => {
                    s.pending_owner_custom_field = None;
                    s.help_panel = None;
                    s.message = "Custom metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let Some((owner, field_id)) = s.pending_owner_custom_field else {
                        s.help_panel = None;
                        s.message = "Custom metadata selection expired · unchanged".into();
                        return Ok(false);
                    };
                    let character_to_restore = match owner {
                        story_core::CustomFieldOwner::Character(id) => Some(id),
                        _ => None,
                    };
                    let definition = s
                        .app
                        .custom_field_values_for_owner(owner)?
                        .into_iter()
                        .find(|(definition, _)| definition.id == field_id)
                        .map(|(definition, _)| definition);
                    let Some(definition) = definition else {
                        s.pending_owner_custom_field = None;
                        s.help_panel = None;
                        s.message = "Custom metadata field is unavailable · unchanged".into();
                        return Ok(false);
                    };
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if selected < definition.enum_values.len() {
                        let value =
                            story_core::FieldValue::Enum(definition.enum_values[selected].clone());
                        s.app.set_custom_field_for_owner(owner, field_id, &value)?;
                    } else if !definition.required && selected == definition.enum_values.len() {
                        s.app.clear_custom_field_for_owner(owner, field_id)?;
                    } else {
                        s.message = "Select a listed value · custom metadata unchanged".into();
                        return Ok(false);
                    }
                    s.pending_owner_custom_field = None;
                    s.help_panel = None;
                    s.refresh()?;
                    if let Some(character) = character_to_restore {
                        s.restore_character_selection(character);
                        if let Some(pane) = s.focused_registered_pane_mut() {
                            pane.outline_detail_focused = true;
                            pane.outline_detail_field = CHARACTER_PROFILE_CUSTOM_METADATA_FIELD;
                        }
                    }
                    s.message = format!("{} saved", definition.name);
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Select Custom Field") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Custom field definitions unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                panel.scroll.saturating_sub(1)
                            } else {
                                (panel.scroll + 1).min(count - 1)
                            };
                        }
                    }
                }
                KeyCode::Enter => {
                    let Some(owner) = s.selected_custom_metadata_owner() else {
                        s.help_panel = None;
                        s.message =
                            "The selected outline item changed · no metadata changed".into();
                        return Ok(false);
                    };
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let fields = s.app.custom_field_values_for_owner(owner)?;
                    let Some((definition, _)) = fields.get(selected) else {
                        s.help_panel = None;
                        s.message = "Custom field is no longer available · unchanged".into();
                        return Ok(false);
                    };
                    let field_id = definition.id;
                    let field_name = definition.name.clone();
                    s.pending_owner_custom_field_management = Some((owner, field_id));
                    let mut lines = vec!["Rename field…".into()];
                    if definition.field_type == story_core::FieldType::Enum {
                        lines.push("Edit choices…".into());
                    }
                    lines.push("Delete field…".into());
                    s.help_panel = Some(HelpPanel {
                        title: "Manage Custom Field".into(),
                        lines,
                        scroll: 0,
                    });
                    s.message = format!(
                        "Manage {field_name} · changes apply to all configured owner types"
                    );
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Manage Custom Field") {
            match k.code {
                KeyCode::Esc => {
                    s.pending_owner_custom_field_management = None;
                    s.help_panel = None;
                    s.message = "Custom field unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = if k.code == KeyCode::Up {
                            panel.scroll.saturating_sub(1)
                        } else {
                            (panel.scroll + 1).min(panel.lines.len().saturating_sub(1))
                        };
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let Some((owner, field_id)) = s.pending_owner_custom_field_management else {
                        s.help_panel = None;
                        s.message = "Custom field selection expired · no change made".into();
                        return Ok(false);
                    };
                    let definition = s
                        .app
                        .custom_field_values_for_owner(owner)?
                        .into_iter()
                        .find(|(definition, _)| definition.id == field_id)
                        .map(|(definition, _)| definition);
                    let Some(definition) = definition else {
                        s.pending_owner_custom_field_management = None;
                        s.help_panel = None;
                        s.message = "Custom field no longer applies to the selected item".into();
                        return Ok(false);
                    };
                    let choices_index =
                        usize::from(definition.field_type == story_core::FieldType::Enum);
                    let delete_index = 1 + choices_index;
                    match selected {
                        0 => {
                            s.pending_custom_field_definition =
                                Some(PendingCustomFieldDefinition {
                                    scene_id: SceneId::new(),
                                    owner: Some(owner),
                                    applicable_owners: None,
                                    field_id: Some(field_id),
                                    field_type: Some(definition.field_type),
                                    name: None,
                                    enum_values: definition.enum_values.clone(),
                                    reference_kind: definition.reference_kind.clone(),
                                    stage: CustomFieldDefinitionStage::Rename,
                                });
                            s.prompt.clear();
                            s.prompt_cursor = 0;
                            s.mode = Some('D');
                            s.help_panel = None;
                            s.message =
                                format!("Rename {} · Enter saves · Esc cancels", definition.name);
                        }
                        index if index == choices_index && choices_index == 1 => {
                            s.pending_custom_field_definition =
                                Some(PendingCustomFieldDefinition {
                                    scene_id: SceneId::new(),
                                    owner: Some(owner),
                                    applicable_owners: None,
                                    field_id: Some(field_id),
                                    field_type: Some(story_core::FieldType::Enum),
                                    name: Some(definition.name.clone()),
                                    enum_values: definition.enum_values.clone(),
                                    reference_kind: None,
                                    stage: CustomFieldDefinitionStage::EditChoices,
                                });
                            s.mode = Some('D');
                            s.prompt = definition.enum_values.join("; ");
                            s.prompt_cursor = grapheme_count(&s.prompt);
                            s.prompt_selection_anchor = None;
                            s.help_panel = None;
                            s.message = format!(
                                "Edit choices for {} · separate choices with semicolons · Enter saves · Esc cancels",
                                definition.name
                            );
                        }
                        index if index == delete_index => {
                            s.help_panel = Some(HelpPanel {
                                title: "Delete Custom Field?".into(),
                                lines: vec!["Cancel".into(), "Delete field (recoverable)".into()],
                                scroll: 0,
                            });
                            s.message = format!(
                                "Delete {} from this project? Values can be restored · Enter chooses · Esc cancels",
                                definition.name
                            );
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Custom Metadata Applicability") {
            const KINDS: [story_core::CustomFieldOwnerKind; 5] = [
                story_core::CustomFieldOwnerKind::Book,
                story_core::CustomFieldOwnerKind::Section,
                story_core::CustomFieldOwnerKind::Chapter,
                story_core::CustomFieldOwnerKind::Scene,
                story_core::CustomFieldOwnerKind::Character,
            ];
            match k.code {
                KeyCode::Esc => {
                    s.pending_custom_field_definition = None;
                    s.help_panel = None;
                    s.message = "Custom metadata field creation cancelled · unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = if k.code == KeyCode::Up {
                            panel.scroll.saturating_sub(1)
                        } else {
                            (panel.scroll + 1).min(KINDS.len() - 1)
                        };
                    }
                }
                KeyCode::Char(' ') => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    if let Some(kind) = KINDS.get(selected).copied()
                        && let Some(pending) = s.pending_custom_field_definition.as_mut()
                        && let Some(owners) = pending.applicable_owners.as_mut()
                    {
                        if owners.contains(&kind) {
                            owners.retain(|owner| *owner != kind);
                        } else {
                            owners.push(kind);
                        }
                        if let Some(panel) = s.help_panel.as_mut() {
                            panel.lines = KINDS
                                .iter()
                                .map(|kind| {
                                    format!(
                                        "[{}] {}",
                                        if owners.contains(kind) { "x" } else { " " },
                                        custom_field_owner_label(*kind)
                                    )
                                })
                                .collect();
                        }
                    }
                }
                KeyCode::Enter => {
                    let selected_count = s
                        .pending_custom_field_definition
                        .as_ref()
                        .and_then(|pending| pending.applicable_owners.as_ref())
                        .map_or(0, Vec::len);
                    if selected_count == 0 {
                        s.message = "Select at least one manuscript type for this field".into();
                    } else {
                        if let Some(pending) = s.pending_custom_field_definition.as_mut() {
                            pending.stage = CustomFieldDefinitionStage::Name;
                        }
                        s.help_panel = None;
                        s.mode = Some('D');
                        s.prompt.clear();
                        s.message =
                            "Name the optional custom metadata field · Enter saves · Esc cancels"
                                .into();
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some("Choose Custom Metadata Type" | "Choose Custom Metadata Reference Type")
        ) {
            let picker = panel_title.unwrap_or_default().to_owned();
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.pending_custom_field_definition = None;
                    s.message = "Custom metadata field creation cancelled · unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        panel.scroll = if k.code == KeyCode::Up {
                            (panel.scroll + count - 1) % count
                        } else {
                            (panel.scroll + 1) % count
                        };
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.help_panel = None;
                    if picker == "Choose Custom Metadata Type" {
                        s.select_scene_custom_field_type(selected);
                    } else {
                        s.select_scene_custom_field_reference_kind(selected)?;
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some("Choose POV Character" | "Choose Start Location" | "Choose End Location")
        ) {
            let picker = panel_title.unwrap_or_default().to_owned();
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Scene metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        panel.scroll = if k.code == KeyCode::Up {
                            (panel.scroll + count - 1) % count
                        } else {
                            (panel.scroll + 1) % count
                        };
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.help_panel = None;
                    let scene_id = selected_scene_for_workspace(s);
                    let entity_count = match picker.as_str() {
                        "Choose POV Character" => s.app.list_characters()?.len(),
                        "Choose Start Location" | "Choose End Location" => {
                            s.app.list_locations()?.len()
                        }
                        _ => 0,
                    };
                    if selected == entity_count + 1 {
                        if let Some(scene_id) = scene_id {
                            let creation = match picker.as_str() {
                                "Choose POV Character" => {
                                    SceneAssociationCreation::PovCharacter(scene_id)
                                }
                                "Choose Start Location" => {
                                    SceneAssociationCreation::StartLocation(scene_id)
                                }
                                _ => SceneAssociationCreation::EndLocation(scene_id),
                            };
                            s.begin_scene_association_creation(creation);
                        } else {
                            s.message = "Select a scene before creating an association".into();
                        }
                        return Ok(false);
                    }
                    s.save_scene_metadata_entity_choice(&picker, selected)?;
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Edit Scene Plotlines") {
            match k.code {
                KeyCode::Esc => {
                    let created_inline = s
                        .pending_scene_plotline_edit
                        .as_ref()
                        .is_some_and(|edit| edit.inline_created);
                    s.pending_scene_plotline_edit = None;
                    s.help_panel = None;
                    s.message = if created_inline {
                        "Pending plotline edits cancelled · inline-created plotlines remain associated".into()
                    } else {
                        "Plotline association edit cancelled · scene unchanged".into()
                    };
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                (panel.scroll + count - 1) % count
                            } else {
                                (panel.scroll + 1) % count
                            };
                            if let Some(edit) = s.pending_scene_plotline_edit.as_mut() {
                                edit.selected = panel.scroll;
                            }
                        }
                    }
                }
                KeyCode::Char(' ') => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.toggle_pending_scene_plotline(selected);
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let Some(edit) = s.pending_scene_plotline_edit.as_ref() else {
                        s.message = "Plotline editor expired · no associations changed".into();
                        return Ok(false);
                    };
                    let create_index = if edit.choices.is_empty() {
                        1
                    } else {
                        edit.choices.len()
                    };
                    let scenes = edit.scenes.clone();
                    if selected == create_index {
                        s.begin_scene_association_creation(SceneAssociationCreation::Plotline(
                            scenes,
                        ));
                    } else {
                        s.save_pending_scene_plotlines()?;
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Edit Scene Characters") {
            match k.code {
                KeyCode::Esc => {
                    let created_inline = s
                        .pending_scene_character_edit
                        .as_ref()
                        .is_some_and(|edit| edit.inline_created);
                    s.pending_scene_character_edit = None;
                    s.help_panel = None;
                    s.message = if created_inline {
                        "Pending character edits cancelled · inline-created characters remain associated".into()
                    } else {
                        "Character participation edit cancelled · scene unchanged".into()
                    };
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        if count > 0 {
                            panel.scroll = if k.code == KeyCode::Up {
                                (panel.scroll + count - 1) % count
                            } else {
                                (panel.scroll + 1) % count
                            };
                            if let Some(edit) = s.pending_scene_character_edit.as_mut() {
                                edit.selected = panel.scroll;
                            }
                        }
                    }
                }
                KeyCode::Char(' ') => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.toggle_pending_scene_character(selected);
                }
                KeyCode::Char('r' | 'R') => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    s.cycle_pending_scene_character_role(selected);
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let Some(edit) = s.pending_scene_character_edit.as_ref() else {
                        s.message = "Character editor expired · participation unchanged".into();
                        return Ok(false);
                    };
                    let create_index = if edit.choices.is_empty() {
                        1
                    } else {
                        edit.choices.len()
                    };
                    let scenes = edit.scenes.clone();
                    if selected == create_index {
                        s.begin_scene_association_creation(SceneAssociationCreation::Participant(
                            scenes,
                        ));
                    } else {
                        s.save_pending_scene_characters()?;
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Edit Scene Metadata") {
            match k.code {
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message = "Planning field edit cancelled · scene metadata unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let count = panel.lines.len();
                        panel.scroll = if k.code == KeyCode::Up {
                            (panel.scroll + count - 1) % count
                        } else {
                            (panel.scroll + 1) % count
                        };
                    }
                }
                KeyCode::Enter => {
                    let selected = s
                        .help_panel
                        .as_ref()
                        .and_then(|panel| panel.lines.get(panel.scroll))
                        .map(String::as_str)
                        .unwrap_or("Synopsis");
                    let selected_index = s
                        .help_panel
                        .as_ref()
                        .map(|panel| panel.scroll)
                        .unwrap_or_default();
                    if selected_index == 8 {
                        s.help_panel = None;
                        s.open_scene_plotline_association_picker()?;
                        return Ok(false);
                    }
                    if selected_index == 9 {
                        s.help_panel = None;
                        s.open_scene_character_picker()?;
                        return Ok(false);
                    }
                    if selected_index >= 10 {
                        let Some(scene_id) = selected_scene_for_workspace(s) else {
                            s.help_panel = None;
                            s.message =
                                "Select a scene in the Outline first · metadata unchanged".into();
                            return Ok(false);
                        };
                        let fields = s.app.scene_custom_field_values(scene_id)?;
                        let field_index = selected_index - 10;
                        if field_index == fields.len() {
                            s.help_panel = None;
                            s.open_scene_custom_field_type_picker(scene_id);
                            return Ok(false);
                        }
                        if field_index == fields.len() + 1 {
                            let archived = s.app.list_archived_custom_field_definitions()?;
                            if archived.is_empty() {
                                s.help_panel = None;
                                s.message = "No deleted custom fields to restore".into();
                            } else {
                                s.help_panel = Some(HelpPanel {
                                    title: "Restore Deleted Custom Field".into(),
                                    lines: archived.into_iter().map(|field| field.name).collect(),
                                    scroll: 0,
                                });
                                s.message = "Choose a deleted field to restore · Enter restores · Esc cancels".into();
                            }
                            return Ok(false);
                        }
                        let Some((definition, _)) = fields.get(field_index) else {
                            s.help_panel = None;
                            s.message =
                                "That custom metadata field is no longer available · unchanged"
                                    .into();
                            return Ok(false);
                        };
                        let field_id = definition.id;
                        s.help_panel = None;
                        s.open_scene_custom_field_actions(scene_id, field_id)?;
                        return Ok(false);
                    }
                    let (mode, field) = match selected {
                        "Purpose" => ('A', "purpose"),
                        // B and C are reserved by the global close-buffer
                        // dialog. Keep these metadata modes distinct so the
                        // standard Edit Metadata path reaches the same field
                        // editors as the Selected Outline Item panel.
                        "Goal" => ('G', "goal"),
                        "Outcome" => ('O', "outcome"),
                        "Target words" => ('Q', "target_words"),
                        "POV character" => {
                            s.help_panel = None;
                            s.open_scene_metadata_entity_picker("pov_character")?;
                            return Ok(false);
                        }
                        "Start location" => {
                            s.help_panel = None;
                            s.open_scene_metadata_entity_picker("start_location")?;
                            return Ok(false);
                        }
                        "End location" => {
                            s.help_panel = None;
                            s.open_scene_metadata_entity_picker("end_location")?;
                            return Ok(false);
                        }
                        _ => ('Y', "synopsis"),
                    };
                    s.help_panel = None;
                    s.start_scene_planning_edit(mode, field);
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Welcome to Writer's IDE") {
            match k.code {
                KeyCode::Esc => {
                    s.mark_welcome_seen(true)?;
                    s.help_panel = None;
                    s.message = "Welcome skipped · reopen it from the Help menu".into();
                }
                KeyCode::Up => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.scroll.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let max = panel
                            .lines
                            .iter()
                            .filter(|line| is_welcome_choice(line))
                            .count()
                            .saturating_sub(1);
                        panel.scroll = (panel.scroll + 1).min(max);
                    }
                }
                KeyCode::Enter => {
                    let selected = s
                        .help_panel
                        .as_ref()
                        .and_then(|panel| {
                            panel
                                .lines
                                .iter()
                                .filter(|line| is_welcome_choice(line))
                                .nth(panel.scroll)
                        })
                        .cloned()
                        .unwrap_or_default();
                    match selected.split('·').next().unwrap_or_default().trim() {
                        "Resume Last Project" => {
                            s.mark_welcome_seen(false)?;
                            s.help_panel = None;
                            let last = s
                                .recent_projects_path
                                .as_deref()
                                .map(load_recent_projects)
                                .transpose()?
                                .unwrap_or_default()
                                .into_iter()
                                .find(|path| {
                                    path.join("project.toml").is_file()
                                        && path.join("story.db").is_file()
                                });
                            if let Some(path) = last {
                                s.switch_to_project(path, "Resumed the last project".into())?;
                            } else {
                                s.message = "There is no recent project to resume · choose Open Project or New Project".into();
                                s.help_panel = Some(welcome_panel(false));
                            }
                        }
                        "New Project" => {
                            s.mark_welcome_seen(false)?;
                            s.help_panel = None;
                            s.dispatch_registered_command_id("file.new-project")?;
                        }
                        "Open Project" => {
                            s.mark_welcome_seen(false)?;
                            s.help_panel = None;
                            s.dispatch_registered_command_id("file.open-project")?;
                        }
                        "Recent Projects" => {
                            s.mark_welcome_seen(false)?;
                            s.help_panel = None;
                            s.open_recent_project_picker();
                        }
                        "Import Scrivener Project" => {
                            s.mark_welcome_seen(false)?;
                            s.help_panel = None;
                            s.dispatch_registered_command_id("file.import-scrivener")?;
                        }
                        "Guided Tour" => s.begin_tutorial(onboarding::TutorialTrack::GuidedTour)?,
                        "Quick Start" => s.begin_tutorial(onboarding::TutorialTrack::QuickStart)?,
                        "Skip" => {
                            s.mark_welcome_seen(true)?;
                            s.help_panel = None;
                            s.message =
                                "Tutorial skipped · Help remains available from the Help menu"
                                    .into();
                        }
                        "Don't show this again" => s.dismiss_startup_chooser_and_resume()?,
                        "Resume Tutorial" => s.resume_tutorial()?,
                        _ => {}
                    }
                }
                KeyCode::F(1) => s.close_context_help(),
                _ => {}
            }
            return Ok(false);
        }
        if matches!(
            panel_title,
            Some("Compile Configurations" | "Choose Compile Preset")
        ) {
            let choosing_preset = panel_title == Some("Choose Compile Preset");
            match k.code {
                KeyCode::Esc => {
                    if choosing_preset {
                        s.open_compile_configurations()?;
                    } else {
                        s.help_panel = None;
                        s.message = "Compile configuration selection cancelled".into();
                    }
                }
                KeyCode::Up | KeyCode::Down | KeyCode::Home | KeyCode::End => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = match k.code {
                            KeyCode::Up => panel.scroll.saturating_sub(1),
                            KeyCode::Down => {
                                (panel.scroll + 1).min(panel.lines.len().saturating_sub(1))
                            }
                            KeyCode::Home => 0,
                            KeyCode::End => panel.lines.len().saturating_sub(1),
                            _ => unreachable!(),
                        };
                    }
                }
                KeyCode::Enter => {
                    let panel = s.help_panel.as_ref().unwrap();
                    let selected = panel.scroll;
                    if choosing_preset {
                        let (preset, _) = COMPILE_CONFIGURATION_PRESETS
                            .get(selected)
                            .ok_or("selected Compile preset is unavailable")?;
                        match s.app.create_builtin_compile_configuration(preset, preset) {
                            Ok(_) => {
                                s.open_compile_configurations()?;
                                s.message = format!(
                                    "Created configuration {preset} · select it to compile"
                                );
                            }
                            Err(error) => {
                                s.message =
                                    format!("Configuration {preset} was not created: {error}");
                            }
                        }
                    } else if selected == 0 {
                        s.help_panel = Some(HelpPanel {
                            title: "Choose Compile Preset".into(),
                            lines: COMPILE_CONFIGURATION_PRESETS
                                .iter()
                                .map(|(name, label)| format!("{label} · name: {name}"))
                                .collect(),
                            scroll: 0,
                        });
                        s.message = "Choose a built-in preset · its name will be used for the configuration · existing configurations are not replaced".into();
                    } else {
                        let name = panel
                            .lines
                            .get(selected)
                            .and_then(|line| line.strip_prefix("Run · "))
                            .ok_or("selected Compile configuration is unavailable")?
                            .to_owned();
                        if let Err(error) = s.save_all_before_transition("Compile") {
                            s.message =
                                format!("Compile not started; resolve unsaved changes: {error}");
                        } else {
                            s.help_panel = None;
                            s.execute_legacy_palette_command(&format!(
                                "compile-config run {name}"
                            ))?;
                        }
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title == Some("Choose Scrivener Layout") {
            match k.code {
                KeyCode::Esc | KeyCode::F(1) => {
                    s.help_panel = None;
                    s.message = "Layout selection cancelled · manuscript unchanged".into();
                }
                KeyCode::Up => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.scroll.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        let max = panel.lines.len().saturating_sub(1);
                        panel.scroll = (panel.scroll + 1).min(max);
                    }
                }
                KeyCode::PageUp | KeyCode::Home => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = 0;
                    }
                }
                KeyCode::PageDown | KeyCode::End => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.lines.len().saturating_sub(1);
                    }
                }
                KeyCode::Enter => {
                    let selected = s.help_panel.as_ref().map(|panel| panel.scroll).unwrap_or(0);
                    let profiles = s.app.list_scrivener_edition_profiles()?;
                    if let Some(profile) = profiles.get(selected).cloned() {
                        s.help_panel = None;
                        s.start_file_browser(FileBrowserPurpose::Compile(
                            story_document::CompileFormat::Docx,
                        ))?;
                        let title = s
                            .app
                            .get_project()
                            .map(|project| safe_filename(&project.title))
                            .unwrap_or_else(|_| "Manuscript".into());
                        if let Some(browser) = s.file_browser.as_mut() {
                            browser.compile_profile = Some(profile.clone());
                            browser.name =
                                format!("{title} - {}.docx", safe_filename(&profile.display_name));
                        }
                        s.message = format!(
                            "Compile with {} · Alt+F changes output format · choose a destination",
                            profile.display_name
                        );
                    } else {
                        s.help_panel = None;
                        s.message = "That imported layout is no longer available; refresh the project and try again.".into();
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if panel_title.is_some_and(|title| title.starts_with("Tutorial ·")) {
            match k.code {
                KeyCode::Char('q' | 'Q') if s.workspace != Workspace::Editor => {
                    s.exit_tutorial()?;
                    return Ok(false);
                }
                KeyCode::Esc => {
                    s.help_panel = None;
                    s.message =
                        "Tutorial lesson hidden · choose Help > Resume Tutorial to continue".into();
                    return Ok(false);
                }
                _ => s.help_panel = None,
            }
            if s.help_panel.is_none() {
                // Let ordinary editor and workspace keys continue to the application.
            } else {
                return Ok(false);
            }
        } else {
            match k.code {
                KeyCode::Esc | KeyCode::F(1) => s.close_context_help(),
                KeyCode::Up => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.scroll.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.scroll.saturating_add(1);
                    }
                }
                KeyCode::PageUp => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.scroll.saturating_sub(10);
                    }
                }
                KeyCode::PageDown => {
                    if let Some(panel) = s.help_panel.as_mut() {
                        panel.scroll = panel.scroll.saturating_add(10);
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
    }
    if s.menu.is_some() {
        // Explicit modified shortcuts continue to work while a menu is open.
        // Do not let their character component fall through as an unmodified
        // menu/category mnemonic (for example Ctrl+N must stay New Project).
        if !k.modifiers.is_empty()
            && let Some(command) = command_for_effective_shortcut(s, k)
        {
            dispatch_key_command(s, command)?;
            return Ok(false);
        }
        if let Some((_, command_id)) = s
            .command_bindings
            .iter()
            .find(|(event, _)| same_keycode(event.code, k.code) && event.modifiers == k.modifiers)
            && command_id.starts_with("menu.")
        {
            let command_id = command_id.clone();
            s.dispatch_registered_command_id(&command_id)?;
            return Ok(false);
        }
        if !s.handle_context_command_key(k, "menu")? {
            s.handle_menu_key(k)?;
        }
        return Ok(false);
    }
    if s.snippet_chooser.is_some() {
        s.handle_snippet_chooser_key(k);
        return Ok(false);
    }
    if s.special_character_picker.is_some() {
        s.handle_special_character_picker_key(k);
        return Ok(false);
    }
    if s.command_palette.is_some() {
        handle_command_palette_key(s, k)?;
        return Ok(false);
    }
    if s.recent_project_picker.is_some() {
        s.handle_recent_project_picker_key(k)?;
        return Ok(false);
    }
    if let Some(preview) = s.snippet_preview.clone() {
        match k.code {
            KeyCode::Enter => {
                s.snippet_preview = None;
                let current = s
                    .editor
                    .get_buffer(&preview.buffer_id)
                    .map(|buffer| buffer.lines().join("\n"));
                let cursor_byte = s
                    .editor
                    .get_buffer(&preview.buffer_id)
                    .map(|buffer| editor_position_byte(buffer.lines(), s.cursor.0, s.cursor.1));
                if current.as_deref() != Some(preview.source.as_str())
                    || cursor_byte != Some(preview.cursor_byte)
                    || s.focused_registered_buffer_identity() != Some(preview.buffer_id.as_str())
                {
                    s.message =
                        "Snippet preview expired because the active buffer or cursor changed"
                            .into();
                    return Ok(false);
                }
                s.insert_text_at_cursor(&preview.proposed)?;
                let buffer = s
                    .editor
                    .get_buffer(&preview.buffer_id)
                    .ok_or("focused manuscript buffer is unavailable")?;
                let text = buffer.lines().join("\n");
                if let Some(position) = editor_position_from_byte(
                    &text,
                    preview.cursor_byte + preview.expansion_cursor_byte,
                ) {
                    s.cursor = position;
                }
                s.message = format!("Inserted {} snippet {}", preview.scope, preview.name);
            }
            KeyCode::Esc => {
                s.snippet_preview = None;
                s.message = "Cancelled snippet preview; manuscript unchanged".into();
            }
            _ => {}
        }
        return Ok(false);
    }
    if let Some(preview) = s.multi_replace_preview.clone() {
        match k.code {
            KeyCode::Enter => {
                s.multi_replace_preview = None;
                let current = s
                    .editor
                    .get_buffer(&preview.buffer_id)
                    .map(|buffer| buffer.lines().join("\n"));
                if current.as_deref() != Some(preview.source.as_str())
                    || s.focused_registered_buffer_identity() != Some(preview.buffer_id.as_str())
                {
                    s.message =
                        "Multi-selection preview expired because the active document changed"
                            .into();
                    return Ok(false);
                }
                if preview.proposed != preview.source {
                    let snapshot = if preview.ranges.len() > 1 {
                        if s.editor
                            .get_buffer(&preview.buffer_id)
                            .is_some_and(|buffer| buffer.dirty)
                        {
                            s.save()?;
                            if s.editor
                                .get_buffer(&preview.buffer_id)
                                .is_some_and(|buffer| buffer.dirty)
                            {
                                s.message = "Multi-selection replacement cancelled because the source could not be saved safely".into();
                                return Ok(false);
                            }
                        }
                        s.app
                            .git_snapshot("Before simultaneous selection replacement")?
                    } else {
                        None
                    };
                    s.push_undo();
                    let mut lines = preview
                        .proposed
                        .lines()
                        .map(str::to_owned)
                        .collect::<Vec<_>>();
                    if lines.is_empty() {
                        lines.push(String::new());
                    }
                    let buffer = s
                        .editor
                        .get_buffer_mut(&preview.buffer_id)
                        .ok_or("multi-selection source buffer is not loaded")?;
                    buffer.replace_lines(lines);
                    buffer.dirty = true;
                    let first = preview.ranges.first().expect("preview has matches");
                    s.cursor =
                        editor_position_from_byte(&preview.proposed, first.start).unwrap_or((0, 0));
                    s.editor_selection = None;
                    s.extra_cursors.clear();
                    s.update_narrowed_passage_with_text(&preview.source, &preview.proposed);
                    s.message = format!(
                        "Applied {} exact match replacements as one undoable edit{}",
                        preview.ranges.len(),
                        snapshot
                            .map(|_| " · pre-change project snapshot created")
                            .unwrap_or("")
                    );
                } else {
                    s.message = "Preview contained no content changes".into();
                }
            }
            KeyCode::Esc => {
                s.multi_replace_preview = None;
                s.message = "Cancelled multi-selection replacement; manuscript unchanged".into();
            }
            _ => {}
        }
        return Ok(false);
    }
    if let Some(preview) = s.macro_preview.clone() {
        match k.code {
            KeyCode::Enter => {
                if s.focused_registered_buffer_identity() != Some(preview.buffer_id.as_str()) {
                    s.macro_preview = None;
                    s.message =
                        "Macro preview expired because the focused document buffer changed".into();
                    return Ok(false);
                }
                s.execute_legacy_palette_command(&format!(
                    "macro-run {} {}",
                    preview.name, preview.repetitions
                ))?;
            }
            KeyCode::Esc => {
                s.macro_preview = None;
                s.message = format!("Cancelled preview for macro {}", preview.name);
            }
            _ => {}
        }
        return Ok(false);
    }
    if s.book_type_dialog.is_some() {
        match k.code {
            KeyCode::Esc => {
                s.book_type_dialog = None;
                s.message = "Book type unchanged".into();
            }
            KeyCode::Up | KeyCode::Down => {
                let types = [
                    story_core::BookType::Fiction,
                    story_core::BookType::Nonfiction,
                    story_core::BookType::Custom,
                ];
                let current = s.book_type_dialog.unwrap_or(story_core::BookType::Fiction);
                let index = types.iter().position(|kind| *kind == current).unwrap_or(0);
                let next = if k.code == KeyCode::Up {
                    (index + types.len() - 1) % types.len()
                } else {
                    (index + 1) % types.len()
                };
                s.book_type_dialog = Some(types[next]);
            }
            KeyCode::Enter => {
                if let Some(book_type) = s.book_type_dialog.take() {
                    match s.app.set_project_book_type(book_type) {
                        Ok(()) => {
                            s.message = format!(
                                "Book type set to {} · manuscript structure and content were preserved",
                                book_type_label(book_type)
                            );
                        }
                        Err(error) => {
                            s.book_type_dialog = Some(book_type);
                            s.message = format!("Book type was not changed: {error}");
                        }
                    }
                }
            }
            _ => {}
        }
        return Ok(false);
    }
    if s.keybinding_manager.is_some() {
        s.handle_keybinding_manager_key(k)?;
        return Ok(false);
    }
    if s.series_form.is_some() {
        if s.handle_context_command_key(k, "dialog")? {
            return Ok(false);
        }
        s.handle_series_form_key(k)?;
        return Ok(false);
    }
    let context = if s.find_panel.is_some() || s.mode.is_some() {
        "dialog"
    } else if s.workspace == Workspace::Editor {
        "editor"
    } else {
        "navigation"
    };
    if !matches!(
        s.mode,
        Some('a' | 'b' | 'q' | 'Q' | 'R' | 'K' | 'X' | 'D' | 'E' | 'w' | 'j' | 'z' | 'I')
    ) && s.handle_context_command_key(k, context)?
    {
        return Ok(false);
    }
    if s.find_panel.is_some() {
        handle_find_panel_key(s, k)?;
        return Ok(false);
    }
    if s.pending_semantic_index_entry.is_some() && s.mode == Some('E') {
        match k.code {
            KeyCode::Esc => {
                s.pending_semantic_index_entry = None;
                s.mode = None;
                s.prompt.clear();
                s.prompt_selection_anchor = None;
                s.message = "Index entry cancelled · manuscript unchanged".into();
            }
            KeyCode::Enter => s.command()?,
            _ => match edit_single_line(
                &mut s.prompt,
                &mut s.prompt_cursor,
                &mut s.prompt_selection_anchor,
                k,
                &mut s.clipboard,
            ) {
                SingleLineEditResult::Copied => s.message = "Index term copied".into(),
                SingleLineEditResult::Cut => s.message = "Index term cut".into(),
                SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
            },
        }
        return Ok(false);
    }
    if s.pending_publication_replacement.is_some() && s.mode == Some('E') {
        match k.code {
            KeyCode::Esc => {
                let profile = s
                    .pending_publication_replacement
                    .take()
                    .map(|pending| pending.profile);
                s.mode = None;
                s.prompt.clear();
                s.prompt_selection_anchor = None;
                if let Some(profile) = profile {
                    s.open_publication_replacement_manager(&profile)?;
                    s.message =
                        "Publication replacement edit cancelled · manuscript unchanged".into();
                }
            }
            KeyCode::Enter => s.command()?,
            _ => {
                let _ = edit_single_line(
                    &mut s.prompt,
                    &mut s.prompt_cursor,
                    &mut s.prompt_selection_anchor,
                    k,
                    &mut s.clipboard,
                );
            }
        }
        return Ok(false);
    }
    if s.pending_book_publication_field.is_some() && s.mode == Some('E') {
        match k.code {
            KeyCode::Esc => {
                s.pending_book_publication_field = None;
                s.mode = None;
                s.prompt.clear();
                s.prompt_selection_anchor = None;
                s.message = "Book publication detail edit cancelled · unchanged".into();
            }
            KeyCode::Enter => s.command()?,
            _ => match edit_single_line(
                &mut s.prompt,
                &mut s.prompt_cursor,
                &mut s.prompt_selection_anchor,
                k,
                &mut s.clipboard,
            ) {
                SingleLineEditResult::Copied => {
                    s.message = "Selected Book metadata text copied to WIDE's clipboard".into()
                }
                SingleLineEditResult::Cut => {
                    s.message = "Selected Book metadata text cut to WIDE's clipboard".into()
                }
                SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
            },
        }
        return Ok(false);
    }
    if s.mode == Some('I') {
        match k.code {
            KeyCode::Esc => {
                s.mode = None;
                s.prompt.clear();
                s.prompt_selection_anchor = None;
                s.message = "Scene chronology edit cancelled · unchanged".into();
            }
            KeyCode::Enter => s.command()?,
            _ => match edit_single_line(
                &mut s.prompt,
                &mut s.prompt_cursor,
                &mut s.prompt_selection_anchor,
                k,
                &mut s.clipboard,
            ) {
                SingleLineEditResult::Copied => {
                    s.message = "Selected chronology text copied to WIDE's clipboard".into()
                }
                SingleLineEditResult::Cut => {
                    s.message = "Selected chronology text cut to WIDE's clipboard".into()
                }
                SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
            },
        }
        return Ok(false);
    }
    if s.mode == Some('i') {
        match k.code {
            KeyCode::Esc => {
                s.mode = None;
                s.prompt.clear();
                s.prompt_selection_anchor = None;
                s.message = "Picture alternative text edit cancelled · unchanged".into();
            }
            KeyCode::Enter => s.command()?,
            _ => match edit_single_line(
                &mut s.prompt,
                &mut s.prompt_cursor,
                &mut s.prompt_selection_anchor,
                k,
                &mut s.clipboard,
            ) {
                SingleLineEditResult::Copied => {
                    s.message = "Selected picture description copied to WIDE's clipboard".into()
                }
                SingleLineEditResult::Cut => {
                    s.message = "Selected picture description cut to WIDE's clipboard".into()
                }
                SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
            },
        }
        return Ok(false);
    }
    if s.mode.is_some() {
        if s.mode == Some('Y') {
            s.prompt_history.begin_if_needed(&s.prompt);
            let prompt_before = s.prompt.clone();
            let history_navigation = k.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(k.code, KeyCode::Char('z' | 'y'));
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.prompt_selection_anchor = None;
                    s.prompt_history.finish();
                    if s.pending_scene_custom_field.take().is_some() {
                        s.pending_scene_custom_field_targets.clear();
                        s.message = "Custom metadata edit cancelled · value unchanged".into();
                    } else {
                        s.message = "Synopsis edit cancelled · outline metadata unchanged".into();
                    }
                }
                KeyCode::Char('s' | 'S') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    s.command()?
                }
                KeyCode::Char('z') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    if let Some(previous) = s.prompt_history.undo(&s.prompt) {
                        s.prompt = previous;
                        s.prompt_cursor = s.prompt_cursor.min(grapheme_count(&s.prompt));
                        s.prompt_selection_anchor = None;
                        s.message = "Field edit undone · Ctrl+Y redoes".into();
                    } else {
                        s.message = "No field edits to undo".into();
                    }
                }
                KeyCode::Char('y') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    if let Some(next) = s.prompt_history.redo(&s.prompt) {
                        s.prompt = next;
                        s.prompt_cursor = s.prompt_cursor.min(grapheme_count(&s.prompt));
                        s.prompt_selection_anchor = None;
                        s.message = "Field edit redone · Ctrl+Z undoes".into();
                    } else {
                        s.message = "No field edits to redo".into();
                    }
                }
                KeyCode::Enter if k.modifiers.contains(KeyModifiers::CONTROL) => s.command()?,
                // Character search is a single-line filter prompt. Its UI
                // explicitly advertises Enter to apply the query, while the
                // generic field editor uses Enter for a newline and Ctrl+Enter
                // to submit. Keep this short author-facing search workflow
                // consistent with its visible instruction.
                KeyCode::Enter if s.mode == Some('/') => s.command()?,
                KeyCode::Enter => {
                    single_line_replace_selection(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        "\n",
                    );
                }
                KeyCode::Up => {
                    let cursor = s.prompt_cursor;
                    s.prompt_cursor =
                        move_prompt_cursor_vertical(&s.prompt, s.prompt_cursor, false);
                    if k.modifiers.contains(KeyModifiers::SHIFT) {
                        s.prompt_selection_anchor.get_or_insert(cursor);
                    } else {
                        s.prompt_selection_anchor = None;
                    }
                }
                KeyCode::Down => {
                    let cursor = s.prompt_cursor;
                    s.prompt_cursor = move_prompt_cursor_vertical(&s.prompt, s.prompt_cursor, true);
                    if k.modifiers.contains(KeyModifiers::SHIFT) {
                        s.prompt_selection_anchor.get_or_insert(cursor);
                    } else {
                        s.prompt_selection_anchor = None;
                    }
                }
                _ => {
                    match edit_single_line(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        k,
                        &mut s.clipboard,
                    ) {
                        SingleLineEditResult::Copied => {
                            s.message = format!(
                                "Selected {} copied to WIDE's clipboard",
                                multiline_editor_context_label(s)
                            )
                        }
                        SingleLineEditResult::Cut => {
                            s.message = format!(
                                "Selected {} cut to WIDE's clipboard",
                                multiline_editor_context_label(s)
                            )
                        }
                        SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
                    }
                }
            }
            if !history_navigation {
                s.prompt_history.record(prompt_before, &s.prompt);
            }
            return Ok(false);
        }
        if s.mode == Some('X') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    if s.pending_project_browser.take().is_some() {
                        s.message =
                            "Project change cancelled · current working state retained".into();
                    } else if s.pending_project_open.take().is_some() {
                        s.message =
                            "Open Project cancelled · your current project remains open".into();
                    } else {
                        s.message = "Close Project cancelled · the project remains open".into();
                    }
                }
                KeyCode::Char('s' | 'S') => {
                    if s.temporary_project {
                        s.close_after_project_save = true;
                        if let Err(error) = s.start_save_project_as() {
                            s.close_after_project_save = false;
                            s.message = format!("Project remains open; it was not saved: {error}");
                        }
                    } else {
                        match s.save_project() {
                            Ok(()) if !s.editor.has_dirty_manuscript_buffers() => {
                                s.mode = None;
                                s.prompt.clear();
                                if let Some(purpose) = s.pending_project_browser.take() {
                                    s.start_file_browser(purpose)?;
                                } else if s.pending_project_open.is_some() {
                                    if let Err(error) = s.request_project_close_after_confirmation()
                                    {
                                        s.message =
                                            format!("Current project remains open: {error}");
                                    }
                                } else if let Err(error) =
                                    s.request_project_close_after_confirmation()
                                {
                                    s.message = format!("Project remains open: {error}");
                                }
                            }
                            Ok(()) => {
                                s.message =
                                    "Project remains open because the manuscript is still unsaved"
                                        .into();
                            }
                            Err(error) => {
                                s.message = format!("Project remains open; save failed: {error}");
                            }
                        }
                    }
                }
                KeyCode::Char('d' | 'D') => {
                    if s.pending_project_browser.is_some() {
                        if s.editor.dirty_scratch_buffer_count() > 0 {
                            s.mode = Some('k');
                            s.prompt = QUIT_SCRATCH_RESOLUTION_PROMPT.into();
                            let count = s.editor.dirty_scratch_buffer_count();
                            s.message = format!(
                                "Resolve {count} modified Scratch buffer{} before discarding project changes. Save each buffer, explicitly discard its text, or press Esc to cancel the project change.",
                                if count == 1 { "" } else { "s" }
                            );
                        } else {
                            s.finish_close_after_scratch_resolution()?;
                        }
                        return Ok(false);
                    }
                    if s.editor.dirty_scratch_buffer_count() > 0 {
                        s.mode = Some('k');
                        s.prompt = QUIT_SCRATCH_RESOLUTION_PROMPT.into();
                        let count = s.editor.dirty_scratch_buffer_count();
                        s.message = format!(
                            "Resolve {count} modified Scratch buffer{} before closing this project. Save each buffer, explicitly discard its text, or press Esc to cancel closing.",
                            if count == 1 { "" } else { "s" }
                        );
                        return Ok(false);
                    }
                    // The author explicitly chose Discard and Close. Bypass
                    // automatic close backup/session persistence so a backup
                    // conflict cannot trap the author after this choice.
                    // Storage restore is still attempted when safe; if it is
                    // refused, the existing disk copy is preserved.
                    s.abandon_unsaved_project_changes = true;
                    let discard_error = s.discard_project_changes().err();
                    if let Some(error) = discard_error {
                        // The explicit Discard-and-Close choice cannot safely
                        // restore the saved baseline when external files have
                        // diverged. Keep the external files and finish closing
                        // without reloading discarded manuscript/assembly
                        // recovery from the session on a later reopen.
                        s.abandon_unsaved_project_changes = true;
                        match s.save_session_without_project_buffer_recovery() {
                            Ok(()) => {
                                s.message = format!(
                                    "The saved version could not be restored safely, so no further manuscript or asset writes were made. The discarded manuscript draft will not be restored from this session; separate Scratch recovery is retained. Closing with existing disk versions preserved: {error}"
                                );
                            }
                            Err(session_error) => {
                                s.message = format!(
                                    "The saved version could not be restored safely, so no further manuscript or asset writes were made. The session recovery file could not be updated, so previously recorded recovery data was preserved. Closing with existing disk versions preserved: {error}; session update failed: {session_error}"
                                );
                            }
                        }
                    }
                    s.mode = None;
                    s.prompt.clear();
                    if s.pending_project_open.is_some() {
                        if let Err(error) = s.request_project_close_after_confirmation() {
                            s.message = format!("Project remains open: {error}");
                        }
                    } else if let Err(error) = s.request_project_close_after_confirmation() {
                        s.message = format!("Project remains open: {error}");
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if s.mode == Some('e') {
            match (k.code, k.modifiers) {
                (KeyCode::Esc, _) => {
                    s.mode = None;
                    s.prompt.clear();
                    s.message = "Close cancelled · the project remains open and unchanged".into();
                }
                (KeyCode::Char('x' | 'X'), _) => {
                    s.abandon_unsaved_project_changes = true;
                    s.mode = None;
                    s.prompt.clear();
                    s.message =
                        "Closing without further writes; existing project files are preserved"
                            .into();
                    if let Err(error) = s.request_project_close_after_confirmation() {
                        s.message = format!("Project remains open: {error}");
                    }
                }
                (KeyCode::Char('q' | 'Q'), modifiers)
                    if modifiers.contains(KeyModifiers::CONTROL) =>
                {
                    s.exit_during_project_close_check();
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(s.mode, Some('a' | 'g')) && k.code == KeyCode::Esc {
            s.mode = None;
            s.prompt.clear();
            s.prompt_selection_anchor = None;
            s.pending_scene_query_name = None;
            s.pending_scene_query_custom_field = None;
            s.pending_scene_query_filters.clear();
            s.message = "Scene-query creation cancelled · no query was saved".into();
            return Ok(false);
        }
        if s.mode == Some('E') && k.code == KeyCode::Esc {
            s.mode = None;
            s.prompt.clear();
            if s.pending_book_publication_field.take().is_some() {
                s.message = "Book publication detail edit cancelled · unchanged".into();
                return Ok(false);
            }
            if let Some(creation) = s.pending_scene_association_creation.take() {
                if matches!(creation, SceneAssociationCreation::Participant(_))
                    && s.pending_scene_character_edit.is_some()
                {
                    s.restore_pending_scene_character_editor();
                    s.message = "Entity creation cancelled · pending character edits retained · Enter saves · Esc cancels edits".into();
                    return Ok(false);
                }
                if matches!(creation, SceneAssociationCreation::Plotline(_))
                    && s.pending_scene_plotline_edit.is_some()
                {
                    s.restore_pending_scene_plotline_editor();
                    s.message = "Plotline creation cancelled · pending associations retained · Enter saves · Esc cancels edits".into();
                    return Ok(false);
                }
                s.message = "Entity creation cancelled · scene metadata unchanged".into();
                return Ok(false);
            }
            if s.pending_owner_custom_field.take().is_some() {
                s.message = "Custom metadata edit cancelled · value unchanged".into();
                return Ok(false);
            }
            s.pending_scene_custom_field = None;
            s.message = "Custom metadata unchanged".into();
            return Ok(false);
        }
        if s.mode == Some('D') && k.code == KeyCode::Esc {
            let stage = s
                .pending_custom_field_definition
                .as_ref()
                .map(|pending| pending.stage);
            s.mode = None;
            s.prompt.clear();
            s.pending_custom_field_definition = None;
            s.pending_scene_custom_field = None;
            s.help_panel = None;
            s.message = match stage {
                Some(CustomFieldDefinitionStage::Rename) => {
                    "Custom field rename cancelled · unchanged".into()
                }
                Some(CustomFieldDefinitionStage::EditChoices) => {
                    "Choice editing cancelled · unchanged".into()
                }
                Some(CustomFieldDefinitionStage::EditDefault) => {
                    "Default editing cancelled · unchanged".into()
                }
                _ => "Custom metadata field creation cancelled · unchanged".into(),
            };
            return Ok(false);
        }
        if s.mode == Some('M') {
            if let Some(moving) = s.prose_move_target {
                let destinations = s.content_unit_move_destinations(moving)?;
                match k.code {
                    KeyCode::Esc => {
                        s.prose_move_target = None;
                        s.mode = None;
                        s.prompt.clear();
                        s.selected = outline_rows(s)
                            .iter()
                            .position(|row| *row == OutlineRow::ContentUnit(moving))
                            .unwrap_or(s.selected);
                        s.message = "Move cancelled · prose stayed in its original place".into();
                    }
                    KeyCode::Up if !destinations.is_empty() => {
                        s.selected = s.selected.saturating_sub(1);
                        s.message = format!(
                            "Move prose to ‘{}’ · Enter moves · Esc cancels",
                            destinations[s.selected].1
                        );
                    }
                    KeyCode::Down if !destinations.is_empty() => {
                        s.selected = (s.selected + 1).min(destinations.len() - 1);
                        s.message = format!(
                            "Move prose to ‘{}’ · Enter moves · Esc cancels",
                            destinations[s.selected].1
                        );
                    }
                    KeyCode::Enter if !destinations.is_empty() => {
                        if let Err(error) = s.commit_prose_move_to_selected_destination() {
                            s.prose_move_target = None;
                            s.mode = None;
                            s.prompt.clear();
                            s.message = format!("Prose document was not moved: {error}");
                        }
                    }
                    _ => {}
                }
                return Ok(false);
            }
            if s.structural_move_target.is_some() {
                let moving = s.structural_move_target.unwrap();
                let destinations = s.author_structural_move_destinations(moving)?;
                match k.code {
                    KeyCode::Esc => {
                        s.structural_move_target = None;
                        s.mode = None;
                        s.prompt.clear();
                        s.message = "Move cancelled · outline structure was not changed".into();
                    }
                    KeyCode::Up if !destinations.is_empty() => {
                        s.selected = s.selected.saturating_sub(1);
                        let label = &destinations[s.selected].1;
                        s.message =
                            format!("Move branch into “{label}” · Enter moves · Esc cancels");
                    }
                    KeyCode::Down if !destinations.is_empty() => {
                        s.selected = (s.selected + 1).min(destinations.len() - 1);
                        let label = &destinations[s.selected].1;
                        s.message =
                            format!("Move branch into “{label}” · Enter moves · Esc cancels");
                    }
                    KeyCode::Enter if !destinations.is_empty() => {
                        if let Err(error) = s.commit_structural_move_to_selected_destination() {
                            s.message = format!("Outline item was not moved: {error}");
                        }
                    }
                    _ => {}
                }
                return Ok(false);
            }
            let destinations = s
                .scene_move_target
                .map(|scene| s.author_scene_move_destinations(scene))
                .transpose()?
                .unwrap_or_default();
            match k.code {
                KeyCode::Esc => {
                    let target = s.scene_move_target.take();
                    s.mode = None;
                    s.prompt.clear();
                    if let Some(scene) = target {
                        s.selected = scene_selection_index(s, scene).unwrap_or(s.selected);
                    }
                    s.message = "Move Scene cancelled · the scene was not changed".into();
                }
                KeyCode::Up if !destinations.is_empty() => {
                    s.selected = s.selected.saturating_sub(1);
                    s.message = format!(
                        "Move scene to outline item: {} · {}/{}",
                        destinations[s.selected].1,
                        s.selected + 1,
                        destinations.len()
                    );
                }
                KeyCode::Down if !destinations.is_empty() => {
                    s.selected = (s.selected + 1).min(destinations.len() - 1);
                    s.message = format!(
                        "Move scene to outline item: {} · {}/{}",
                        destinations[s.selected].1,
                        s.selected + 1,
                        destinations.len()
                    );
                }
                KeyCode::Enter if !destinations.is_empty() => {
                    if let (Some(scene), Some((destination, label))) =
                        (s.scene_move_target, destinations.get(s.selected))
                        && s.app.get_scene(scene)?.parent_scene_id
                            == match destination {
                                OutlineDestination::Scene(id) => Some(*id),
                                _ => None,
                            }
                        && match destination {
                            OutlineDestination::Book => {
                                let record = s.app.get_scene(scene)?;
                                record.chapter_id.is_none() && record.parent_scene_id.is_none()
                            }
                            OutlineDestination::Structural(id) => {
                                s.app.get_scene(scene)?.chapter_id == Some(*id)
                            }
                            OutlineDestination::Scene(id) => {
                                s.app.get_scene(scene)?.parent_scene_id == Some(*id)
                            }
                        }
                    {
                        let scene_title = s.app.get_scene(scene)?.scene.title;
                        s.scene_move_target = None;
                        s.mode = None;
                        s.prompt.clear();
                        s.message = format!(
                            "‘{scene_title}’ is already in ‘{}’ · use Move Earlier/Later to reorder",
                            label
                        );
                        return Ok(false);
                    }
                    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                        let scene = s.scene_move_target.ok_or("no scene selected for moving")?;
                        let destination = destinations
                            .get(s.selected)
                            .ok_or("no destination outline item selected")?;
                        let parent = destination.0;
                        let position =
                            s.outline_destination_insertion_position(parent, None, Some(scene))?;
                        match parent {
                            OutlineDestination::Book => {
                                s.app.move_scene_to_book(scene, position)?
                            }
                            OutlineDestination::Structural(parent) => {
                                s.app.move_scene(scene, parent, position)?
                            }
                            OutlineDestination::Scene(parent) => {
                                s.app.move_scene_to_scene(scene, parent, position)?
                            }
                        }
                        s.refresh()?;
                        s.selected = scene_selection_index(s, scene).unwrap_or(s.selected);
                        s.message = format!("Moved scene to {}", destination.1);
                        Ok(())
                    })();
                    s.scene_move_target = None;
                    s.mode = None;
                    s.prompt.clear();
                    if let Err(error) = result {
                        s.message = format!("Scene was not moved: {error}");
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(s.mode, Some('T' | 'J' | 'U')) {
            s.handle_title_field_key(k)?;
            return Ok(false);
        }
        if s.mode == Some('V') {
            match k.code {
                KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                    if let Err(error) = s.confirm_revision_hunk_restore() {
                        s.message = format!(
                            "Revision was not restored; your current manuscript remains unchanged: {error}"
                        );
                    }
                }
                KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                    s.mode = None;
                    s.prompt.clear();
                    s.message = "Revision restore cancelled; manuscript unchanged".into();
                }
                _ => {}
            }
            return Ok(false);
        }
        if s.mode == Some('W') {
            match k.code {
                KeyCode::Enter | KeyCode::Char('y' | 'Y') => {
                    if let Err(error) = s.confirm_revision_document_restore() {
                        s.message = format!(
                            "Document was not restored; your current manuscript remains unchanged: {error}"
                        );
                    }
                }
                KeyCode::Esc | KeyCode::Char('n' | 'N') => {
                    s.mode = None;
                    s.prompt.clear();
                    s.message = "Document restore cancelled; manuscript unchanged".into();
                }
                _ => {}
            }
            return Ok(false);
        }
        if s.mode == Some('R') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.message = "Conflict review cancelled; both versions remain unchanged".into();
                }
                KeyCode::Char('r' | 'R') => {
                    let Some(text) = s.focused_registered_buffer_text() else {
                        s.message =
                            "Focused document buffer is unavailable; no recovery copy was created"
                                .into();
                        return Ok(false);
                    };
                    match s.write_recovery_text(&text) {
                        Ok(path) => {
                            s.mode = None;
                            s.message = format!(
                                "Saved an independent recovery copy to {}. The on-disk manuscript was not changed.",
                                path.display()
                            );
                        }
                        Err(error) => {
                            s.message = format!(
                                "Could not save the recovery copy; your editor buffer and on-disk manuscript are unchanged: {error}"
                            )
                        }
                    }
                }
                KeyCode::Char('v' | 'V') => {
                    let loaded = if let Some(scene) = s.focused_scene_id() {
                        s.app.read_external_scene_text(scene)
                    } else if let Some(unit) = s.focused_content_unit_id() {
                        s.app.read_external_content_unit_text(unit)
                    } else {
                        s.message =
                            "Open a scene or chapter document before reviewing a save conflict"
                                .into();
                        return Ok(false);
                    };
                    match loaded {
                        Ok((disk_text, disk_hash)) => {
                            let in_memory_text = s
                                .focused_registered_buffer_text()
                                .ok_or("focused document buffer is unavailable")?;
                            let content = format!(
                                "On disk · {disk_hash}\n------------------------------\n{disk_text}\n\nIn memory · unsaved\n------------------------------\n{in_memory_text}"
                            );
                            let key = format!(
                                "save-conflict:{}",
                                s.focused_scene_id()
                                    .map(|id| id.to_string())
                                    .or_else(|| s
                                        .focused_content_unit_id()
                                        .map(|id| id.to_string()))
                                    .unwrap_or_default()
                            );
                            s.open_temporary_activity_buffer(
                                "save-conflict",
                                key,
                                None,
                                format!("Save Conflict · {}", s.selected_scene()),
                                content,
                            );
                            s.focus_other_pane();
                            s.mode = None;
                            s.message = "Reviewing both copies. The manuscript remains unsaved; return here to choose an action.".into();
                        }
                        Err(error) => {
                            s.message = format!("Could not read the on-disk manuscript: {error}")
                        }
                    }
                }
                KeyCode::Char('u' | 'U') => {
                    let observed = if let Some(scene) = s.focused_scene_id() {
                        s.app.read_external_scene_text(scene)
                    } else if let Some(unit) = s.focused_content_unit_id() {
                        s.app.read_external_content_unit_text(unit)
                    } else {
                        s.message =
                            "Open a scene or chapter document before using the saved version"
                                .into();
                        return Ok(false);
                    };
                    match observed.and_then(|(observed_text, observed_hash)| {
                        if let Some(scene) = s.focused_scene_id() {
                            let expected_project_hash = s.app.get_scene(scene)?.content_hash;
                            s.app.accept_external_scene_text(
                                scene,
                                &expected_project_hash,
                                &observed_hash,
                            )
                        } else if let Some(unit) = s.focused_content_unit_id() {
                            let expected_project_hash = s.app.get_content_unit(unit)?.content_hash;
                            s.app.accept_external_content_unit_text(
                                unit,
                                &expected_project_hash,
                                &observed_hash,
                            )
                        } else {
                            Ok((observed_text, observed_hash))
                        }
                    }) {
                        Ok((text, hash)) => {
                            let project = s.app.get_project()?;
                            let language = if let Some(scene) = s.focused_scene_id() {
                                s.app
                                    .get_scene(scene)?
                                    .scene
                                    .effective_language_code(&project)
                                    .to_owned()
                            } else if let Some(unit) = s.focused_content_unit_id() {
                                s.app
                                    .get_content_unit(unit)?
                                    .effective_language_code(&project)
                                    .to_owned()
                            } else {
                                project.language_code.clone()
                            };
                            let findings =
                                story_core::unicode_hygiene::inspect(&text, Some(&language));
                            let policy = s
                                .app
                                .unicode_hygiene_policy()?
                                .policy_for_language(Some(&language));
                            let mut adopted = text.clone();
                            let mut normalised = 0usize;
                            if policy == story_core::unicode_hygiene::UnicodeInputPolicy::Normalise
                            {
                                let ranges = findings
                                    .iter()
                                    .filter(|finding| finding.suggested_replacement.is_some())
                                    .map(|finding| finding.byte_range.clone())
                                    .collect::<Vec<_>>();
                                normalised = ranges.len();
                                adopted = story_core::unicode_hygiene::apply_selected(
                                    &text, &findings, &ranges,
                                )?;
                            }
                            let buffer_id = s
                                .focused_registered_buffer_identity()
                                .ok_or("focused document buffer is unavailable")?
                                .to_owned();
                            let buffer = s
                                .editor
                                .get_buffer_mut(&buffer_id)
                                .ok_or("focused document buffer is unavailable")?;
                            let replacement = if normalised > 0 { &adopted } else { &text };
                            let lines = manuscript_editor_lines(replacement);
                            buffer.replace_lines(lines);
                            buffer.saved_hash = hash;
                            buffer.undo_stack.clear();
                            buffer.redo_stack.clear();
                            buffer.dirty = normalised > 0;
                            s.cursor = (0, 0);
                            s.editor_selection = None;
                            s.mode = None;
                            s.message = if normalised > 0 {
                                format!(
                                    "Loaded the saved copy and normalised {normalised} unambiguous whitespace occurrence(s) under the {language} policy. The source file is unchanged until you save."
                                )
                            } else if findings.is_empty() {
                                "Loaded the saved copy; unsaved in-memory edits were discarded by your explicit choice".into()
                            } else {
                                format!(
                                    "Loaded the saved copy unchanged; {} Unicode item(s) need review under the {language} policy. Use Tools > Inspect Unicode. The source file is unchanged.",
                                    findings.len()
                                )
                            };
                        }
                        Err(error) => {
                            s.message = format!("Could not load the saved manuscript: {error}")
                        }
                    }
                }
                KeyCode::Char('k' | 'K') => {
                    s.mode = Some('K');
                    s.prompt = "Keep My Changes? The current on-disk copy will first be saved separately. y confirms · Esc cancels".into();
                    s.message = "Confirm only after reviewing both versions".into();
                }
                _ => {}
            }
            return Ok(false);
        }
        if s.mode == Some('K') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = Some('R');
                    s.prompt = "Review Versions (v) · Save Recovery Copy (r) · Use Saved Version (u) · Keep My Changes (k) · Cancel (Esc)".into();
                    s.message = "Keep My Changes cancelled; neither version was replaced".into();
                }
                KeyCode::Char('y' | 'Y') => match s.keep_conflicted_memory_version() {
                    Ok(recovery) => {
                        s.mode = None;
                        s.message = format!(
                            "Kept your changes. The previous on-disk version is preserved at {}",
                            recovery.display()
                        );
                    }
                    Err(error) => {
                        s.mode = Some('R');
                        s.prompt = "Review Versions (v) · Save Recovery Copy (r) · Use Saved Version (u) · Keep My Changes (k) · Cancel (Esc)".into();
                        s.message = format!("Could not safely keep your changes: {error}");
                    }
                },
                _ => {}
            }
            return Ok(false);
        }
        if matches!(s.mode, Some('B' | 'C')) {
            let close_pane = s.mode == Some('C');
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.message =
                        "Buffer close cancelled; its content and panes remain unchanged".into();
                }
                KeyCode::Char('d' | 'D') => {
                    s.finish_close_buffer(close_pane, true)?;
                }
                KeyCode::Char('s' | 'S') => {
                    let buffer_id = s
                        .pane_states
                        .get(s.pane_states.focused_id())
                        .map(|pane| pane.source_key.clone())
                        .ok_or("the focused pane is no longer registered")?;
                    if let Err(error) = s.save_buffer(false) {
                        s.message =
                            format!("Buffer remains open and unsaved; save failed: {error}");
                        return Ok(false);
                    }
                    if let Some(browser) = s.file_browser.as_mut() {
                        browser.close_buffer_after_save = Some(close_pane);
                        return Ok(false);
                    }
                    if s.editor
                        .get_buffer(&buffer_id)
                        .is_some_and(|buffer| buffer.dirty)
                    {
                        s.message = format!(
                            "Buffer remains open because it is still unsaved. {}",
                            s.message
                        );
                        return Ok(false);
                    }
                    s.finish_close_buffer(close_pane, false)?;
                }
                _ => {}
            }
            return Ok(false);
        }
        if matches!(s.mode, Some('w' | 'j' | 'k')) {
            match k.code {
                KeyCode::Esc => {
                    let closing_project = s.mode == Some('k');
                    let replacing_project = closing_project && s.pending_project_browser.is_some();
                    if replacing_project {
                        s.pending_project_browser = None;
                    }
                    s.mode = None;
                    s.prompt.clear();
                    s.message = if replacing_project {
                        "Project change cancelled; manuscript and Scratch remain open".into()
                    } else if closing_project {
                        "Project close cancelled; project and Scratch text remain open".into()
                    } else {
                        "Quit cancelled; return to authoring with the Scratch text unchanged".into()
                    };
                }
                KeyCode::Char('s' | 'S') => {
                    let scratch_id = s
                        .editor
                        .dirty_buffer_ids()
                        .into_iter()
                        .find(|id| id.starts_with("scratch-buffer:"));
                    let Some(scratch_id) = scratch_id else {
                        if s.mode == Some('k') {
                            s.finish_close_after_scratch_resolution()?;
                            return Ok(false);
                        }
                        s.finish_quit_after_scratch_resolution()?;
                        return Ok(true);
                    };
                    let pane_id = s
                        .pane_states
                        .panes
                        .iter()
                        .find(|pane| pane.source_key == scratch_id)
                        .map(|pane| pane.pane_id);
                    let Some(pane_id) = pane_id else {
                        s.message = "Modified Scratch text has no visible pane; Cancel and restore its buffer before quitting".into();
                        return Ok(false);
                    };
                    if !s.focus_manual_pane(pane_id) {
                        s.message =
                            "Could not focus the modified Scratch buffer; it remains unchanged"
                                .into();
                        return Ok(false);
                    }
                    if let Err(error) = s.save_buffer(false) {
                        s.message =
                            format!("Scratch was not saved; its text remains unchanged: {error}");
                        return Ok(false);
                    }
                    if s.file_browser.is_none() && s.editor.dirty_scratch_buffer_count() == 0 {
                        if s.mode == Some('k') {
                            s.finish_close_after_scratch_resolution()?;
                            return Ok(false);
                        }
                        s.finish_quit_after_scratch_resolution()?;
                        return Ok(true);
                    }
                    if s.file_browser.is_none() {
                        if s.mode == Some('k') {
                            s.prompt = QUIT_SCRATCH_RESOLUTION_PROMPT.into();
                        } else {
                            s.enter_quit_scratch_resolution(s.mode == Some('j'));
                        }
                    }
                }
                KeyCode::Char('d' | 'D') => {
                    if s.mode == Some('k') {
                        s.clear_dirty_scratch_buffers()?;
                        s.finish_close_after_scratch_resolution()?;
                        return Ok(false);
                    }
                    if s.mode == Some('j') {
                        s.clear_dirty_scratch_buffers()?;
                        s.finish_quit_after_scratch_resolution()?;
                        return Ok(true);
                    }
                    s.clear_dirty_scratch_buffers()?;
                    s.finish_quit_after_scratch_resolution()?;
                    return Ok(true);
                }
                KeyCode::Char('k' | 'K') => {
                    if s.mode == Some('k') {
                        let replacing_project = s.pending_project_browser.take().is_some();
                        s.mode = None;
                        s.prompt.clear();
                        s.message = if replacing_project {
                            "Project change cancelled; Scratch remains unchanged".into()
                        } else {
                            "Project close cancelled; Scratch remains unchanged".into()
                        };
                        return Ok(false);
                    }
                    if s.mode == Some('j') {
                        s.finish_quit_after_scratch_resolution()?;
                        return Ok(true);
                    }
                    s.finish_quit_after_scratch_resolution()?;
                    return Ok(true);
                }
                _ => {}
            }
            return Ok(false);
        }
        if s.mode == Some('q') {
            if s.prompt == QUIT_INSPECTION_FAILED_PROMPT
                && !matches!(k.code, KeyCode::Esc | KeyCode::Char('k' | 'K' | 'd' | 'D'))
            {
                return Ok(false);
            }
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.message = "Quit cancelled; returned to editing".into();
                    return Ok(false);
                }
                KeyCode::Char('s' | 'S') => {
                    if s.temporary_project {
                        s.quit_after_project_save = true;
                        if let Err(error) = s.start_save_project_as() {
                            s.quit_after_project_save = false;
                            s.message = format!("Project was not saved; it remains open. {error}");
                        }
                        return Ok(false);
                    }
                    if let Err(error) = s.save_project() {
                        s.prompt = "Keep Work (k) · Retry (s) · Review (v) · Recovery Copy (r) · Quit Without Saving (d) · Edit (Esc)".into();
                        s.message = format!(
                            "Project Save failed: some changes may already be written while others remain unsaved. The last explicit Save may not reflect your working changes. Review your documents and the error, make a recovery copy if needed, or return to editing before retrying or discarding: {error}. {}",
                            s.save_conflict_context()
                        );
                        return Ok(false);
                    }
                    if s.editor.has_dirty_manuscript_buffers() {
                        let reason = s.message.clone();
                        s.prompt = "Keep Work (k) · Retry (s) · Review (v) · Recovery Copy (r) · Quit Without Saving (d) · Edit (Esc)".into();
                        s.message = format!(
                            "Some document buffers remain unsaved; other changes may already be written. Review your documents, make a recovery copy if needed, or return to editing before retrying or discarding. {reason} {}",
                            s.save_conflict_context()
                        );
                        return Ok(false);
                    }
                    if s.editor.dirty_scratch_buffer_count() > 0 {
                        s.enter_quit_scratch_resolution(false);
                        return Ok(false);
                    }
                    s.mode = None;
                    return Ok(true);
                }
                KeyCode::Char('k' | 'K') => {
                    if s.editor.dirty_unattached_buffer_count() > 0 {
                        s.message = "Cannot keep work while an unattached editor buffer is unsaved; save or resolve it before quitting".into();
                        return Ok(false);
                    }
                    s.mode = None;
                    s.message = "Keeping working state and recovery copies; project changes are not explicitly saved".into();
                    return Ok(true);
                }
                KeyCode::Char('d' | 'D') => {
                    if s.editor.dirty_scratch_buffer_count() > 0 {
                        s.enter_quit_scratch_resolution(true);
                        return Ok(false);
                    }
                    // Restore the last explicit baseline when conflict checks
                    // allow it. If storage refuses because a file changed
                    // externally, the explicit discard still exits without
                    // overwriting that file or retaining discarded recovery.
                    s.discard_project_for_exit(ScratchDiscardPolicy::RequireResolution);
                    s.mode = None;
                    s.prompt.clear();
                    return Ok(true);
                }
                KeyCode::Char('r' | 'R') => {
                    let Some(text) = s.focused_registered_buffer_text() else {
                        s.message =
                            "Focused document buffer is unavailable; no recovery copy was created"
                                .into();
                        return Ok(false);
                    };
                    match s.write_recovery_text(&text) {
                        Ok(path) => {
                            s.prompt = "Keep Work (k) · Retry (s) · Review (v) · Quit Without Saving (d) · Edit (Esc)".into();
                            s.message = format!(
                                "A separate recovery copy of your in-memory text was saved to {}. The on-disk manuscript was not changed; the editor remains unsaved.",
                                path.display()
                            );
                        }
                        Err(error) => {
                            s.message = format!(
                                "Could not save the separate recovery copy: {error}. Your in-memory text remains open and unsaved; the on-disk manuscript was not changed. Press r to retry, d to quit without saving, or Esc to return to editing. {}",
                                s.save_conflict_context()
                            );
                        }
                    }
                    return Ok(false);
                }
                KeyCode::Char('v' | 'V') => {
                    s.mode = Some('R');
                    s.prompt = "Review Versions (v) · Save Recovery Copy (r) · Use Saved Version (u) · Keep My Changes (k) · Cancel (Esc)".into();
                    s.message = format!(
                        "Conflict review opened from the quit dialogue. Your in-memory text remains available. {}",
                        s.save_conflict_context()
                    );
                    return Ok(false);
                }
                _ => return Ok(false),
            }
        }
        if s.mode == Some('c') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.message = "Challenge continues".into();
                }
                KeyCode::Char('s') | KeyCode::Char('S') => {
                    s.persist_challenge_draft()?;
                    s.finish_active_challenge("quit")?;
                    s.mode = Some('q');
                    if s.temporary_project {
                        s.quit_after_project_save = true;
                        s.start_save_project_as()?;
                        return Ok(false);
                    }
                    s.save_project()?;
                    return Ok(true);
                }
                KeyCode::Char('d') | KeyCode::Char('D') => {
                    let challenge_id = s
                        .active_challenge
                        .as_ref()
                        .ok_or("no active challenge")?
                        .id
                        .clone();
                    s.finish_active_challenge("quit")?;
                    let path = challenge_draft_path(
                        &s.app.project_root().join(".writers-ide/recovery"),
                        &challenge_id,
                    );
                    if path.exists() {
                        fs::remove_file(path)?;
                    }
                    s.mode = Some('q');
                    s.discard_project_changes()?;
                    return Ok(true);
                }
                _ => {}
            }
            return Ok(false);
        }
        if s.mode == Some('Q') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.prompt_cursor = 0;
                    s.prompt_selection_anchor = None;
                    s.message = "Planned word target unchanged".into();
                }
                KeyCode::Enter => s.command()?,
                _ => match edit_single_line(
                    &mut s.prompt,
                    &mut s.prompt_cursor,
                    &mut s.prompt_selection_anchor,
                    k,
                    &mut s.clipboard,
                ) {
                    SingleLineEditResult::Copied => {
                        s.message = "Text copied to WIDE's clipboard".into();
                    }
                    SingleLineEditResult::Cut => {
                        s.message = "Text cut to WIDE's clipboard".into();
                    }
                    SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
                },
            }
            return Ok(false);
        }
        if s.mode == Some('G') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.prompt_cursor = 0;
                    s.prompt_selection_anchor = None;
                    s.message = "Outline grouping cancelled · hierarchy unchanged".into();
                }
                KeyCode::Enter => s.command()?,
                _ => {
                    let _ = edit_single_line(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        k,
                        &mut s.clipboard,
                    );
                }
            }
            return Ok(false);
        }
        if s.mode == Some('#') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.prompt_cursor = 0;
                    s.prompt_selection_anchor = None;
                    s.message = "Scene merge cancelled · all documents unchanged".into();
                }
                KeyCode::Enter => s.command()?,
                _ => {
                    let _ = edit_single_line(
                        &mut s.prompt,
                        &mut s.prompt_cursor,
                        &mut s.prompt_selection_anchor,
                        k,
                        &mut s.clipboard,
                    );
                }
            }
            return Ok(false);
        }
        if s.mode == Some('S') {
            match k.code {
                KeyCode::Esc => {
                    s.mode = None;
                    s.prompt.clear();
                    s.prompt_cursor = 0;
                    s.prompt_selection_anchor = None;
                    s.pending_scene_split = None;
                    s.message = "Scene split cancelled · manuscript unchanged".into();
                }
                KeyCode::Enter => s.command()?,
                _ => match edit_single_line(
                    &mut s.prompt,
                    &mut s.prompt_cursor,
                    &mut s.prompt_selection_anchor,
                    k,
                    &mut s.clipboard,
                ) {
                    SingleLineEditResult::Copied | SingleLineEditResult::Cut => {
                        s.message = "Title text edited".into();
                    }
                    SingleLineEditResult::Handled | SingleLineEditResult::Unhandled => {}
                },
            }
            return Ok(false);
        }
        match k.code {
            KeyCode::Esc => {
                s.mode = None;
                s.prompt.clear();
                s.hidden_command_prefix_len = None;
            }
            KeyCode::Enter => s.command()?,
            KeyCode::Backspace => {
                if s.prompt.len() > s.hidden_command_prefix_len.unwrap_or(0) {
                    s.prompt.pop();
                }
            }
            KeyCode::Char(c) if k.modifiers.is_empty() || k.modifiers == KeyModifiers::SHIFT => {
                s.prompt.push(c)
            }
            _ => {}
        }
        return Ok(false);
    }
    if s.workspace == Workspace::Reading && matches!(k.code, KeyCode::Delete | KeyCode::Backspace) {
        if s.reading_has_focus() {
            s.message =
                "Reference text is read-only · focus the list with h before removing an item"
                    .into();
        } else {
            s.begin_reading_removal(false)?;
        }
        return Ok(false);
    }
    if k.code == KeyCode::Delete && k.modifiers.is_empty() {
        match focused_workspace(s) {
            Workspace::Cards if !s.removed_scenes_list => {
                s.begin_scene_removal(false)?;
                return Ok(false);
            }
            Workspace::Cards => {
                s.message =
                    "Removed scenes can be restored; permanent deletion is unavailable".into();
                return Ok(false);
            }
            Workspace::Outline => {
                match focused_outline_row(s).as_ref() {
                    Some(OutlineRow::Section { .. } | OutlineRow::Chapter { .. }) => {
                        s.begin_structural_node_removal(false)?;
                    }
                    Some(OutlineRow::Scene(_)) => s.begin_scene_removal(false)?,
                    Some(OutlineRow::ContentUnit(_)) => s.begin_content_unit_removal(false)?,
                    Some(OutlineRow::Book(_)) => {
                        s.message = "The Book root cannot be deleted".into()
                    }
                    None => {
                        s.message = "Select an outline item to move to Removed Documents".into()
                    }
                }
                return Ok(false);
            }
            Workspace::Series if !s.series_reference_view && !s.series_removed_books_view => {
                if let Err(error) = s.execute_legacy_palette_command("series-remove-selected-book")
                {
                    s.message = error.to_string();
                }
                return Ok(false);
            }
            Workspace::Series if s.series_removed_books_view => {
                s.message = "Removed books can be restored; the book project is preserved".into();
                return Ok(false);
            }
            _ => {}
        }
    }
    if k.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(k.code, KeyCode::Char('f' | 'F' | 'h' | 'H'))
    {
        open_find_panel(s, matches!(k.code, KeyCode::Char('h' | 'H')));
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && s.focused_registered_pane()
            .is_some_and(|pane| pane.source_key.starts_with("external-text:"))
        && ((k.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(k.code, KeyCode::Char('a' | 'c' | 'v' | 'x')))
            || matches!(
                k.code,
                KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Up
                    | KeyCode::Down
                    | KeyCode::Home
                    | KeyCode::End
                    | KeyCode::PageUp
                    | KeyCode::PageDown
            ))
    {
        // Route the focused reference's selection, clipboard and movement
        // keys before profile bindings so they cannot be misdirected into the
        // manuscript editor behind that pane.
        handle_external_reference_key(s, k)?;
        return Ok(false);
    }
    let spell_check_owns_escape = k.code == KeyCode::Esc
        && s.focused_registered_pane()
            .is_some_and(|pane| pane.spelling.is_some());
    if !spell_check_owns_escape {
        if let Some((_, id)) = s
            .command_bindings
            .iter()
            .find(|(event, _)| same_keycode(event.code, k.code) && event.modifiers == k.modifiers)
        {
            if let Some(command) = command_by_id(id) {
                dispatch_key_command(s, command)?;
            }
            return Ok(false);
        }
        if let Some(command) = command_for_effective_shortcut(s, k) {
            dispatch_key_command(s, command)?;
            return Ok(false);
        }
    }
    if s.workspace == Workspace::Editor && k.code == KeyCode::F(3) {
        s.navigate_search_match(!k.modifiers.contains(KeyModifiers::SHIFT))?;
        return Ok(false);
    }
    if s.workspace == Workspace::Reading {
        match k.code {
            KeyCode::Esc => {
                // Escape cancels an active interaction. It is not an implicit
                // buffer close or workspace-history command: the selected
                // reference and its reading position remain available until
                // the author explicitly switches this pane's view.
                s.message = "Use View > Switch View… to leave the Reference Library".into();
            }
            KeyCode::Char('h') => s.set_reading_focus(false),
            KeyCode::Char('l') => s.set_reading_focus(true),
            KeyCode::Up | KeyCode::Char('k') if s.reading_has_focus() => {
                let scroll = s.reading_scroll().saturating_sub(1);
                s.set_reading_scroll(scroll);
            }
            KeyCode::Down | KeyCode::Char('j') if s.reading_has_focus() => {
                let scroll = s.reading_scroll().saturating_add(1);
                s.set_reading_scroll(scroll);
            }
            KeyCode::PageUp if s.reading_has_focus() => {
                let scroll = s.reading_scroll().saturating_sub(20);
                s.set_reading_scroll(scroll);
            }
            KeyCode::PageDown if s.reading_has_focus() => {
                let scroll = s.reading_scroll().saturating_add(20);
                s.set_reading_scroll(scroll);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                let selected = s.reading_list_selection().saturating_sub(1);
                s.set_reading_list_selection(selected);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let n = s.listed_reading_documents()?.len();
                if n > 0 {
                    let selected = (s.reading_list_selection() + 1).min(n - 1);
                    s.set_reading_list_selection(selected);
                }
            }
            KeyCode::Delete | KeyCode::Backspace if !s.reading_has_focus() => {
                s.begin_reading_removal(false)?;
            }
            KeyCode::Enter if !s.reading_has_focus() => s.open_reading_selected()?,
            KeyCode::Enter if s.reading_has_focus() => {
                if let Some(id) = s.focused_reading_document() {
                    s.app.set_reading_checkpoint(id, s.reading_offset())?;
                    s.message = "Checkpoint saved".into();
                }
            }
            KeyCode::Char('v') if s.reading_has_focus() => {
                let offset = s.reading_offset();
                s.set_reading_selection_start(Some(offset));
                s.message = format!("Selection start marked at byte {offset}");
            }
            KeyCode::Char('a') if s.reading_has_focus() => {
                if let Err(error) = s.create_reading_selection("highlight", "") {
                    s.message = error.to_string();
                }
            }
            KeyCode::Char('n') if s.reading_has_focus() => {
                s.mode = Some('n');
                s.prompt.clear();
            }
            KeyCode::Char('b') if s.reading_has_focus() => {
                if let Some(id) = s.focused_reading_document() {
                    let offset = s.reading_offset();
                    s.app
                        .create_reading_bookmark(id, &format!("At byte {offset}"), offset)?;
                    s.message = "Bookmark saved".into();
                }
            }
            KeyCode::Char('c') if s.reading_has_focus() => {
                if let Some(id) = s.focused_reading_document() {
                    s.app.set_reading_checkpoint(id, s.reading_offset())?;
                    s.message = "Reading checkpoint saved".into();
                }
            }
            _ => {}
        }
        if !matches!(k.code, KeyCode::Tab | KeyCode::BackTab) {
            if s.reading_has_focus() {
                let reading_text = s.reading_text();
                let offset = reading_text
                    .split_inclusive('\n')
                    .take(s.reading_scroll())
                    .map(str::len)
                    .sum::<usize>() as u64;
                s.set_reading_offset(offset);
            }
            return Ok(false);
        }
    }
    if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('s') {
        if let Some(command) = command_by_id("file.save") {
            s.dispatch_registered(command.action)?;
        }
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && k.modifiers.contains(KeyModifiers::CONTROL)
        && k.code == KeyCode::Tab
        && s.pane_layout
            .as_ref()
            .is_some_and(|layout| layout.pane_count() > 1)
    {
        s.focus_window_next(false)?;
        s.message = "Next pane focused".into();
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && s.pane_layout
            .as_ref()
            .is_some_and(|layout| layout.pane_count() > 1)
        && k.modifiers.contains(KeyModifiers::CONTROL)
        && matches!(k.code, KeyCode::PageUp | KeyCode::PageDown)
    {
        s.cycle_reference(k.code == KeyCode::PageDown);
        s.message = if k.code == KeyCode::PageDown {
            "Next reference window"
        } else {
            "Previous reference window"
        }
        .into();
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && s.focused_registered_pane()
            .is_some_and(|pane| pane.thesaurus.is_some())
        && matches!(k.code, KeyCode::Char('[' | ']'))
    {
        s.cycle_thesaurus_synonym(k.code == KeyCode::Char(']'));
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && s.focused_registered_pane()
            .is_some_and(|pane| pane.thesaurus.is_some())
        && matches!(k.code, KeyCode::Char('r' | 'R'))
    {
        s.replace_thesaurus_selection()?;
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && s.focused_registered_pane()
            .is_some_and(|pane| pane.unicode.is_some())
    {
        let preview = s
            .focused_registered_pane()
            .and_then(|pane| pane.unicode.as_ref())
            .is_some_and(|review| review.preview.is_some());
        if preview {
            match k.code {
                KeyCode::Esc => {
                    s.cancel_unicode_preview();
                    s.message = "Unicode normalisation cancelled · manuscript unchanged".into();
                }
                KeyCode::Enter => s.apply_unicode_preview()?,
                _ => {}
            }
            return Ok(false);
        }
        match k.code {
            KeyCode::Up | KeyCode::Down => {
                s.select_unicode_finding(k.code == KeyCode::Down);
                let selected = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.unicode.as_ref())
                    .map(|review| review.selected + 1)
                    .unwrap_or(0);
                s.message = format!(
                    "Unicode finding {selected} selected · Enter jump · N preview safe normalisation · Esc manuscript"
                );
                return Ok(false);
            }
            KeyCode::Enter => {
                s.jump_to_selected_unicode_finding()?;
                return Ok(false);
            }
            KeyCode::Char('n' | 'N') => {
                if s.preview_unicode_finding() {
                    s.message =
                        "Review one-occurrence preview · Enter applies · Esc cancels".into();
                } else {
                    s.message =
                        "This Unicode finding needs review; no safe automatic edit is available"
                            .into();
                }
                return Ok(false);
            }
            _ => {}
        }
    }
    if s.focused_registered_pane()
        .is_some_and(|pane| pane.spelling.is_some())
        && (!k
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            || (k.code == KeyCode::Char('i') && k.modifiers == KeyModifiers::CONTROL))
    {
        let choosing_suggestion = s
            .focused_registered_pane()
            .and_then(|pane| pane.spelling.as_ref())
            .is_some_and(|review| review.choosing_suggestion);
        if choosing_suggestion {
            match k.code {
                KeyCode::Esc => {
                    if let Some(review) = s
                        .focused_registered_pane_mut()
                        .and_then(|pane| pane.spelling.as_mut())
                    {
                        review.choosing_suggestion = false;
                        review.choosing_scope = false;
                    }
                    s.message = "Spelling correction cancelled · manuscript unchanged".into();
                }
                KeyCode::Up | KeyCode::Down => {
                    if let Some(review) = s
                        .focused_registered_pane_mut()
                        .and_then(|pane| pane.spelling.as_mut())
                        && !review.suggestions.is_empty()
                    {
                        review.selected_suggestion = if k.code == KeyCode::Up {
                            (review.selected_suggestion + review.suggestions.len() - 1)
                                % review.suggestions.len()
                        } else {
                            (review.selected_suggestion + 1) % review.suggestions.len()
                        };
                    }
                }
                KeyCode::Enter => {
                    let scope = s
                        .focused_registered_pane()
                        .and_then(|pane| pane.spelling.as_ref())
                        .filter(|review| review.choosing_scope)
                        .map(|review| match review.selected_suggestion {
                            1 => UnicodeInspectionScope::SelectedBranch,
                            2 => UnicodeInspectionScope::EntireManuscript,
                            _ => UnicodeInspectionScope::CurrentDocument,
                        });
                    if let Some(scope) = scope {
                        if let Err(error) = s.start_spelling_review(scope) {
                            let notice = format!("Could not check spelling: {error}");
                            s.set_spelling_review_notice(&notice);
                            s.message = notice;
                        }
                        return Ok(false);
                    }
                    let replacement = s
                        .focused_registered_pane()
                        .and_then(|pane| pane.spelling.as_ref())
                        .and_then(|review| review.suggestions.get(review.selected_suggestion))
                        .cloned();
                    if let Some(review) = s
                        .focused_registered_pane_mut()
                        .and_then(|pane| pane.spelling.as_mut())
                    {
                        review.choosing_suggestion = false;
                    }
                    if let Some(replacement) = replacement {
                        s.apply_selected_spelling_replacement(&replacement)?;
                    }
                }
                _ => {}
            }
            return Ok(false);
        }
        match k.code {
            KeyCode::Char('b' | 'B')
                if !k
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                if let Some(review) = s
                    .focused_registered_pane_mut()
                    .and_then(|pane| pane.spelling.as_mut())
                {
                    review.suggestions = vec![
                        "Current document".into(),
                        "Selected branch".into(),
                        "Entire manuscript".into(),
                    ];
                    review.selected_suggestion = 0;
                    review.choosing_scope = true;
                    review.choosing_suggestion = true;
                }
                return Ok(false);
            }
            KeyCode::Char('n' | 'N' | 'p' | 'P')
                if !k
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                s.select_spelling_document(matches!(k.code, KeyCode::Char('n' | 'N')));
                return Ok(false);
            }
            KeyCode::Esc => {
                let origin_workspace = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.spelling.as_ref())
                    .map(|review| review.origin_workspace);
                let (target, highlighted_pane, source_buffer_id) = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.spelling.as_ref())
                    .map(|review| {
                        (
                            review.origin_pane_id,
                            review.highlighted_pane_id.unwrap_or(review.origin_pane_id),
                            review
                                .scene_id
                                .map(|scene| format!("scene:{scene}"))
                                .or_else(|| {
                                    review
                                        .content_unit_id
                                        .map(|unit| format!("content-unit:{unit}"))
                                }),
                        )
                    })
                    .unwrap_or((s.pane_states.focused_id(), s.pane_states.focused_id(), None));
                if let Some(target) = s.pane_states.get(target).map(|pane| pane.pane_id) {
                    let clear_spell_highlight = |s: &mut AppState| {
                        if let Some(source) = s.pane_states.get_mut(highlighted_pane) {
                            source.proofreading_highlight = None;
                        }
                        // A document may be displayed in more than one pane.
                        // The diagnostic marker belongs to the shared source
                        // buffer, so clear it from every view of that buffer,
                        // even if pane restoration changed the registered pane
                        // identity while the temporary activity was closed.
                        if let Some(source_buffer_id) = source_buffer_id.as_deref() {
                            for pane in &mut s.pane_states.panes {
                                if pane.source_key == source_buffer_id {
                                    pane.proofreading_highlight = None;
                                }
                            }
                        }
                    };
                    clear_spell_highlight(s);
                    let temporary_review = s.focused_registered_pane().is_some_and(|pane| {
                        matches!(
                            &pane.ownership,
                            PaneOwnership::ApplicationTemporary { activity_id, .. }
                                if activity_id == "review-language-tools"
                        )
                    });
                    if temporary_review {
                        if let Some(restored) = s.restore_pane_layout.clone() {
                            let review_pane_id = s.pane_states.focused_id();
                            restored.validate_focus(review_pane_id).map_err(
                                |_| "The originating spell-check pane is no longer available",
                            )?;
                            s.pane_states.focus(review_pane_id)?;
                            s.pane_layout = Some(restored);
                            s.restore_pane_layout = None;
                            s.editor_focus_mode = false;
                        } else {
                            s.close_focused_window()?;
                        }
                    }
                    if !s.focus_manual_pane(target) {
                        s.message = "The originating manuscript pane is no longer available".into();
                    } else if let Some(workspace) = origin_workspace {
                        s.switch(workspace);
                        s.message = "Spell Check closed · returned to the originating pane".into();
                    }
                    // Closing the temporary pane can restore a layout snapshot
                    // and its pane state. Clear after that restoration too, so
                    // the activity's yellow marker cannot survive dismissal.
                    clear_spell_highlight(s);
                } else {
                    s.message = "The originating manuscript pane is no longer available".into();
                }
                return Ok(false);
            }
            KeyCode::Up | KeyCode::Down => {
                if s.select_spelling_occurrence(k.code == KeyCode::Down) {
                    // Selection in the review pane also follows the matching
                    // text in its originating manuscript pane. The follow
                    // operation restores focus to this activity, leaving the
                    // author free to continue reviewing without pane hops.
                    s.jump_to_selected_spelling_occurrence()?;
                }
                let selected = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.spelling.as_ref())
                    .map(|review| review.selected + 1)
                    .unwrap_or(0);
                s.message = format!(
                    "Spelling occurrence {selected} highlighted in manuscript · Enter follows · Esc closes"
                );
                return Ok(false);
            }
            KeyCode::Tab | KeyCode::BackTab => {
                cycle_spelling_review_action(s, k.code == KeyCode::Tab);
                return Ok(false);
            }
            KeyCode::Char('i') if k.modifiers == KeyModifiers::CONTROL => {
                cycle_spelling_review_action(s, true);
                return Ok(false);
            }
            KeyCode::Enter => {
                let selected_action = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.spelling.as_ref())
                    .map(|review| review.selected_action)
                    .unwrap_or(0);
                if selected_action == 0 {
                    s.jump_to_selected_spelling_occurrence()?;
                } else {
                    let action = match selected_action {
                        1 => 'c',
                        2 => 's',
                        3 => 'r',
                        4 => 'i',
                        5 => 'a',
                        6 => 'd',
                        7 => 'b',
                        _ => unreachable!("selected spelling action is in range"),
                    };
                    return handle(s, KeyEvent::new(KeyCode::Char(action), KeyModifiers::NONE));
                }
                return Ok(false);
            }
            KeyCode::Char('c' | 'C') => {
                s.correct_selected_spelling_occurrence()?;
                return Ok(false);
            }
            KeyCode::Char('s' | 'S') => {
                s.open_spelling_suggestions()?;
                return Ok(false);
            }
            KeyCode::Char('r' | 'R') => {
                let word = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.spelling.as_ref())
                    .and_then(|review| review.occurrences.get(review.selected))
                    .map(|occurrence| occurrence.word.clone());
                if let Some(word) = word {
                    s.mode = Some('Z');
                    s.prompt.clear();
                    s.message = format!("Replace ‘{word}’ with… · Enter applies · Esc cancels");
                }
                return Ok(false);
            }
            KeyCode::Char('i' | 'I') => {
                if s.ignore_selected_spelling_occurrence() {
                    let remaining = s
                        .focused_registered_pane()
                        .and_then(|pane| pane.spelling.as_ref())
                        .map(|review| review.occurrences.len())
                        .unwrap_or_default();
                    s.message = format!(
                        "Spelling occurrence ignored for this review · {remaining} remaining · manuscript unchanged"
                    );
                    let notice = s.message.clone();
                    s.set_spelling_review_notice(&notice);
                } else {
                    s.message = "No spelling occurrence to ignore · manuscript unchanged".into();
                }
                return Ok(false);
            }
            KeyCode::Char('a' | 'A')
                if !k
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                if s.ignore_all_selected_spelling_occurrences() {
                    s.message = "Matching spelling occurrences ignored for this review · manuscript unchanged".into();
                    s.set_spelling_review_notice(
                        "Ignored all matching occurrences for this review · manuscript unchanged",
                    );
                } else {
                    s.message = "No spelling occurrence to ignore · manuscript unchanged".into();
                }
                return Ok(false);
            }
            KeyCode::Char('d' | 'D') => {
                match s.add_selected_spelling_word_to_project_dictionary() {
                    Ok(true) => {
                        let remaining = s
                            .focused_registered_pane()
                            .and_then(|pane| pane.spelling.as_ref())
                            .map(|review| review.occurrences.len())
                            .unwrap_or_default();
                        s.message = format!(
                            "Word added to this project's dictionary · {remaining} unrelated occurrence(s) remain · prose unchanged"
                        );
                    }
                    Ok(false) => {
                        let notice = "Word is already in this project's dictionary, or no spelling result is selected. Manuscript unchanged.";
                        s.set_spelling_review_notice(notice);
                        s.message = notice.into();
                    }
                    Err(error) => {
                        let notice = format!("Could not update project dictionary: {error}");
                        s.set_spelling_review_notice(&notice);
                        s.message = notice;
                    }
                }
                return Ok(false);
            }
            _ => {}
        }
    }
    if s.workspace == Workspace::Editor
        && s.focused_registered_pane()
            .is_some_and(|pane| pane.proofreading.is_some())
    {
        match k.code {
            KeyCode::Up | KeyCode::Down => {
                s.select_proofreading_finding(k.code == KeyCode::Down);
                let selected = s
                    .focused_registered_pane()
                    .and_then(|pane| pane.proofreading.as_ref())
                    .map(|review| review.selected + 1)
                    .unwrap_or(0);
                s.message = format!(
                    "Proofreading finding {selected} selected · A apply · I ignore once · Esc manuscript"
                );
                return Ok(false);
            }
            KeyCode::Char('a' | 'A')
                if !k
                    .modifiers
                    .contains(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                s.accept_selected_proofreading_finding()?;
                return Ok(false);
            }
            KeyCode::Char('i' | 'I')
                if !k
                    .modifiers
                    .contains(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                if s.ignore_selected_proofreading_finding() {
                    s.message = "Finding ignored for this review · prose unchanged".into();
                }
                return Ok(false);
            }
            _ => {}
        }
    }
    if s.workspace == Workspace::Editor
        && s.focused_pane_shares_open_scene()
        && matches!(k.code, KeyCode::PageUp | KeyCode::PageDown)
    {
        let max_scroll = s
            .focused_registered_buffer()
            .map_or(0, |buffer| buffer.lines().len().saturating_sub(1));
        let mut active_scroll = s.scroll;
        if let Some(pane) = s.focused_registered_pane_mut() {
            pane.scroll = if k.code == KeyCode::PageUp {
                pane.scroll.saturating_sub(10)
            } else {
                pane.scroll.saturating_add(10).min(max_scroll)
            };
            active_scroll = pane.scroll;
        }
        s.scroll = active_scroll;
        return Ok(false);
    }
    if s.workspace == Workspace::Editor
        && k.modifiers.contains(KeyModifiers::CONTROL)
        && k.code == KeyCode::Char('g')
    {
        s.editor_focus_mode = !s.editor_focus_mode;
        if !s.editor_focus_mode
            && let Err(error) = s.ensure_editor_outline_pane(s.pane_bounds)
        {
            s.message = format!("Could not restore the manuscript Outline pane: {error}");
            return Ok(false);
        }
        s.message = if s.editor_focus_mode {
            "Focus mode enabled".into()
        } else {
            "Focus mode disabled".into()
        };
        if let Err(error) = s.save_session() {
            s.message = format!("Focus mode changed, but the session was not saved: {error}");
        }
        return Ok(false);
    }
    if s.workspace == Workspace::Editor && k.modifiers.contains(KeyModifiers::CONTROL) {
        let ratio = match k.code {
            KeyCode::Left => Some((&mut s.horizontal_split_ratio, -5i16)),
            KeyCode::Right => Some((&mut s.horizontal_split_ratio, 5)),
            KeyCode::Up => Some((&mut s.vertical_split_ratio, -5)),
            KeyCode::Down => Some((&mut s.vertical_split_ratio, 5)),
            _ => None,
        };
        if let Some((value, delta)) = ratio {
            *value = (*value as i16 + delta).clamp(20, 80) as u16;
            s.message = format!(
                "Split ratio updated: horizontal {}%, vertical {}%",
                s.horizontal_split_ratio, s.vertical_split_ratio
            );
            if let Err(error) = s.save_session() {
                s.message = format!("Split ratio changed, but the session was not saved: {error}");
            }
            return Ok(false);
        }
    }
    if s.workspace == Workspace::PlanningBoards
        && k.code == KeyCode::Char('0')
        && k.modifiers.is_empty()
    {
        s.planning_board_view = None;
        s.message = "Planning board view reset to fit all cards".into();
        return Ok(false);
    }
    if s.workspace == Workspace::PlanningBoards
        && k.code == KeyCode::Char('c')
        && k.modifiers.is_empty()
        && let Some(board) = s.planning_board_id
    {
        let items = s.app.list_planning_board_items(board)?;
        let Some(target) = items.get(s.selected) else {
            return Ok(false);
        };
        if let Some(source_id) = s.planning_connector_source.take() {
            if source_id == target.id {
                s.message = "Connector cancelled: choose a different target card".into();
            } else {
                s.app
                    .connect_planning_board_items(board, source_id, target.id, "related")?;
                s.message = "Connected selected planning cards with a related edge".into();
            }
        } else {
            s.planning_connector_source = Some(target.id);
            s.message = format!(
                "Connector source selected: {}; move to a target card and press c",
                target.entity_kind
            );
        }
        return Ok(false);
    }
    if s.workspace == Workspace::PlanningBoards
        && k.code == KeyCode::Esc
        && s.planning_connector_source.take().is_some()
    {
        s.message = "Connector drawing cancelled".into();
        return Ok(false);
    }
    if s.workspace == Workspace::PlanningBoards
        && let Some(board) = s.planning_board_id
        && k.modifiers.contains(KeyModifiers::CONTROL)
        && !k.modifiers.contains(KeyModifiers::SHIFT)
    {
        let delta = match k.code {
            KeyCode::Left => Some((-1.0, 0.0)),
            KeyCode::Right => Some((1.0, 0.0)),
            KeyCode::Up => Some((0.0, -1.0)),
            KeyCode::Down => Some((0.0, 1.0)),
            _ => None,
        };
        if let Some((dx, dy)) = delta {
            let items = s.app.list_planning_board_items(board)?;
            if let Some(item) = items.get(s.selected) {
                let item_id = item.id;
                s.app
                    .move_planning_board_item(item_id, item.x + dx, item.y + dy)?;
                if let Some(index) = s
                    .app
                    .list_planning_board_items(board)?
                    .iter()
                    .position(|card| card.id == item_id)
                {
                    s.selected = index;
                }
                s.message = format!(
                    "Moved {} card to ({:.1}, {:.1})",
                    item.entity_kind,
                    item.x + dx,
                    item.y + dy
                );
            }
            return Ok(false);
        }
    }
    if s.workspace == Workspace::PlanningBoards
        && let Some(board) = s.planning_board_id
        && k.modifiers
            .contains(KeyModifiers::CONTROL | KeyModifiers::SHIFT)
    {
        let resize = match k.code {
            KeyCode::Left => Some((-1.0, 0.0)),
            KeyCode::Right => Some((1.0, 0.0)),
            KeyCode::Up => Some((0.0, 1.0)),
            KeyCode::Down => Some((0.0, -1.0)),
            _ => None,
        };
        if let Some((dw, dh)) = resize
            && let Some(item) = s.app.list_planning_board_items(board)?.get(s.selected)
        {
            let item_id = item.id;
            let width = (item.width + dw).max(1.0);
            let height = (item.height + dh).max(1.0);
            s.app.resize_planning_board_item(item_id, width, height)?;
            s.message = format!("Resized planning card to {width:.1}×{height:.1}");
            return Ok(false);
        }
    }
    if s.workspace == Workspace::PlanningBoards && k.code == KeyCode::Esc {
        s.planning_board_id = None;
        s.selected = 0;
        s.message = "Planning board list".into();
        return Ok(false);
    }
    if k.modifiers.contains(KeyModifiers::ALT) && k.code == KeyCode::Left {
        if s.history_index > 0 {
            s.history_index -= 1;
            s.workspace = s.history[s.history_index];
        }
        return Ok(false);
    }
    if k.modifiers.contains(KeyModifiers::ALT) && k.code == KeyCode::Right {
        if s.history_index + 1 < s.history.len() {
            s.history_index += 1;
            s.workspace = s.history[s.history_index];
        }
        return Ok(false);
    }
    // `q` is a conventional quit key in navigation workspaces, but it is
    // ordinary prose input while a manuscript editor owns keyboard focus.
    // Ctrl+Q and the File > Quit menu remain available from every view.
    if k.code == KeyCode::Char('q') && k.modifiers.is_empty() && s.workspace != Workspace::Editor {
        s.request_quit();
        return Ok(s.quit_requested);
    }
    if s.workspace == Workspace::Editor && k.code == KeyCode::Esc && !spell_check_owns_escape {
        // Only Enter on an Outline/Scene Cards item sets this one-shot return.
        // Directly opening a prose document keeps the established idle-Esc
        // behavior and cannot infer a return target from generic history.
        if let Some(origin) = s.escape_return_context.take() {
            s.switch_view_in_focused_window(origin.workspace)?;
            if let Some(pane) = s.pane_states.get_mut(origin.pane_id) {
                pane.selected = origin.selected;
                pane.scroll = origin.scroll;
                pane.selected_card_chapter = origin.selected_card_chapter;
            }
            s.selected = origin.selected;
            s.scroll = origin.scroll;
            s.selected_card_chapter = origin.selected_card_chapter;
            s.save_session()?;
            s.message = format!(
                "Returned to {} · manuscript changes retained",
                origin.workspace.title()
            );
            return Ok(false);
        }
    }
    if s.workspace == Workspace::Editor && s.focused_external_text_pane().is_some() {
        handle_external_reference_key(s, k)?;
        return Ok(false);
    }
    let unattached_edit = matches!(
        k.code,
        KeyCode::Enter | KeyCode::Backspace | KeyCode::Delete | KeyCode::Tab
    ) || (matches!(k.code, KeyCode::Char(_))
        && (!k.modifiers.contains(KeyModifiers::CONTROL)
            && !k.modifiers.contains(KeyModifiers::ALT)
            || (k.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(k.code, KeyCode::Char('x' | 'v')))));
    if s.workspace == Workspace::Editor
        && s.focused_scene_id().is_none()
        && s.focused_content_unit_id().is_none()
        && s.focused_assembly_draft_id().is_none()
        && s.active_challenge.is_none()
        && !s.focused_pane_is_scratch_buffer()
        && s.pane_buffer_identity(s.focused_pane_id())
            .is_some_and(|identity| matches!(identity, "manuscript-editor" | "empty-editor"))
        && unattached_edit
    {
        if matches!(
            k.code,
            KeyCode::Char(_) | KeyCode::Enter | KeyCode::Backspace | KeyCode::Delete | KeyCode::Tab
        ) {
            s.message = "No document is selected; use the menu to create or open one. Nothing was typed into an unattached buffer".into();
        }
        return Ok(false);
    }
    if s.workspace == Workspace::Editor {
        if !s.focused_pane_shares_open_scene() && !s.focused_pane_is_editable_manuscript_buffer() {
            if k.code == KeyCode::Enter && s.navigate_compile_result_source_at_scroll()? {
                return Ok(false);
            }
            if k.modifiers.contains(KeyModifiers::CONTROL)
                && k.code == KeyCode::Char('c')
                && let Some(reference) = s.focused_registered_pane()
            {
                let current_line = reference.scroll;
                let anchor = reference.selection_anchor.unwrap_or(current_line);
                let start = anchor.min(current_line);
                let end = anchor.max(current_line);
                s.clipboard = reference
                    .content
                    .lines()
                    .skip(start)
                    .take(end.saturating_sub(start).saturating_add(1))
                    .collect::<Vec<_>>()
                    .join("\n");
                s.pending_terminal_clipboard = Some(s.clipboard.clone());
                let copied = s.clipboard.clone();
                s.remember_kill(copied)?;
                s.message = "Copied to WIDE's clipboard · Ctrl+V pastes WIDE text; use terminal paste (often Shift+Insert) for desktop clipboard text".into();
                return Ok(false);
            }
            if let Some(reference) = s.focused_registered_pane_mut() {
                match k.code {
                    KeyCode::Char('v') if k.modifiers.is_empty() => {
                        reference.selection_anchor = Some(reference.scroll);
                        s.message = "Reference passage start marked · move to the final line and press Ctrl+C".into();
                    }
                    KeyCode::Up => reference.scroll = reference.scroll.saturating_sub(1),
                    KeyCode::Down => {
                        reference.scroll = reference
                            .scroll
                            .saturating_add(1)
                            .min(reference.content.lines().count().saturating_sub(1))
                    }
                    KeyCode::PageUp => reference.scroll = reference.scroll.saturating_sub(10),
                    KeyCode::PageDown => {
                        reference.scroll = reference
                            .scroll
                            .saturating_add(10)
                            .min(reference.content.lines().count().saturating_sub(1))
                    }
                    _ => {}
                }
            }
            return Ok(false);
        }
        if matches!(k.code, KeyCode::PageUp | KeyCode::PageDown) {
            s.scroll = if k.code == KeyCode::PageUp {
                s.scroll.saturating_sub(10)
            } else {
                s.scroll
                    .saturating_add(10)
                    .min(s.visible_editor_line_count().saturating_sub(1))
            };
            return Ok(false);
        }
        if k.modifiers.contains(KeyModifiers::CONTROL)
            && !k.modifiers.contains(KeyModifiers::SHIFT)
            && k.code == KeyCode::Char('z')
        {
            if s.focused_undo_buffer()
                .is_none_or(|buffer| buffer.undo_stack.is_empty())
                && load_replace_undo(s.app.project_root())?.is_some()
            {
                if let Err(error) = s.undo_last_scoped_replace() {
                    s.message = error.to_string();
                }
            } else {
                s.undo_edit();
            }
            return Ok(false);
        }
        if k.modifiers.contains(KeyModifiers::CONTROL)
            && (k.code == KeyCode::Char('y')
                || (k.code == KeyCode::Char('z') && k.modifiers.contains(KeyModifiers::SHIFT)))
        {
            s.redo_edit();
            return Ok(false);
        }
        let table_navigation_key = match k.code {
            KeyCode::Tab => k.modifiers.is_empty(),
            KeyCode::BackTab => k.modifiers.is_empty() || k.modifiers == KeyModifiers::SHIFT,
            _ => false,
        };
        if table_navigation_key && s.move_table_cell(k.code == KeyCode::Tab) {
            return Ok(false);
        }
        let mutating = matches!(
            k.code,
            KeyCode::Enter | KeyCode::Backspace | KeyCode::Delete | KeyCode::Tab
        ) || (matches!(k.code, KeyCode::Char(_))
            && (!k.modifiers.contains(KeyModifiers::CONTROL)
                && !k.modifiers.contains(KeyModifiers::ALT)
                || (k.modifiers.contains(KeyModifiers::CONTROL)
                    && matches!(k.code, KeyCode::Char('x' | 'v')))));
        if matches!(k.code, KeyCode::Backspace | KeyCode::Delete)
            && s.delete_rendered_grapheme(k.code == KeyCode::Backspace)
        {
            return Ok(false);
        }
        if mutating {
            s.search_locations.clear();
            s.search_result_rows.clear();
            let selection_is_owned_by_edit = s.selection_bounds().is_some()
                || s.focused_registered_pane()
                    .and_then(|pane| pane.continuous_edit.as_ref())
                    .is_some_and(|context| context.selection_anchor.is_some());
            if !selection_is_owned_by_edit {
                s.push_undo();
            }
            s.normalize_rendered_cursor();
        }
        if k.modifiers.contains(KeyModifiers::CONTROL) {
            match k.code {
                KeyCode::Char('c') => {
                    if let Some(text) = s.selected_text() {
                        s.clipboard = text;
                        let copied = s.clipboard.clone();
                        s.remember_kill(copied)?;
                    }
                    return Ok(false);
                }
                KeyCode::Char('x') => {
                    if let Some(text) = s.selected_text() {
                        s.clipboard = text;
                        let cut = s.clipboard.clone();
                        s.remember_kill(cut)?;
                        s.delete_selection();
                    }
                    return Ok(false);
                }
                KeyCode::Char('v') => {
                    let text = s.clipboard.clone();
                    s.normalize_rendered_cursor();
                    s.paste_text(&text);
                    return Ok(false);
                }
                _ => {}
            }
        }
        let selecting = k.modifiers.contains(KeyModifiers::SHIFT);
        match k.code {
            KeyCode::Tab => s.insert('\t'),
            KeyCode::Enter => s.enter(),
            KeyCode::Backspace => s.backspace(),
            KeyCode::Delete => s.delete_forward(),
            KeyCode::Home => {
                s.record_macro_op(if selecting {
                    story_core::EditMacroOp::SelectLineStart
                } else {
                    story_core::EditMacroOp::MoveLineStart
                });
                s.move_editor_cursors_in_view(CursorMotion::Home, selecting)
            }
            KeyCode::End => {
                s.record_macro_op(if selecting {
                    story_core::EditMacroOp::SelectLineEnd
                } else {
                    story_core::EditMacroOp::MoveLineEnd
                });
                s.move_editor_cursors_in_view(CursorMotion::End, selecting)
            }
            KeyCode::Char('w') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                while s.cursor.1 > 0 {
                    let whitespace = s
                        .focused_registered_buffer()
                        .and_then(|buffer| buffer.lines().get(s.cursor.0))
                        .and_then(|line| line.graphemes(true).nth(s.cursor.1 - 1))
                        .is_some_and(|grapheme| grapheme.chars().all(char::is_whitespace));
                    if !whitespace {
                        break;
                    }
                    s.backspace();
                }
                while s.cursor.1 > 0 {
                    let non_whitespace = s
                        .focused_registered_buffer()
                        .and_then(|buffer| buffer.lines().get(s.cursor.0))
                        .and_then(|line| line.graphemes(true).nth(s.cursor.1 - 1))
                        .is_some_and(|grapheme| !grapheme.chars().all(char::is_whitespace));
                    if !non_whitespace {
                        break;
                    }
                    s.backspace();
                }
            }
            KeyCode::Left => {
                s.record_macro_op(if selecting {
                    story_core::EditMacroOp::SelectLeft
                } else {
                    story_core::EditMacroOp::MoveLeft
                });
                s.move_editor_cursors_in_view(CursorMotion::Left, selecting)
            }
            KeyCode::Right => {
                s.record_macro_op(if selecting {
                    story_core::EditMacroOp::SelectRight
                } else {
                    story_core::EditMacroOp::MoveRight
                });
                s.move_editor_cursors_in_view(CursorMotion::Right, selecting)
            }
            KeyCode::Up => {
                s.record_macro_op(if selecting {
                    story_core::EditMacroOp::SelectUp
                } else {
                    story_core::EditMacroOp::MoveUp
                });
                s.move_editor_cursors_in_view(CursorMotion::Up, selecting)
            }
            KeyCode::Down => {
                s.record_macro_op(if selecting {
                    story_core::EditMacroOp::SelectDown
                } else {
                    story_core::EditMacroOp::MoveDown
                });
                s.move_editor_cursors_in_view(CursorMotion::Down, selecting)
            }
            KeyCode::Char(c)
                if !k.modifiers.contains(KeyModifiers::CONTROL)
                    && !k.modifiers.contains(KeyModifiers::ALT) =>
            {
                s.insert(c)
            }
            _ => {}
        }
        return Ok(false);
    }
    if s.workspace == Workspace::Series && s.scrivener_import.is_some() {
        match k.code {
            KeyCode::Esc => {
                s.scrivener_import = None;
                s.selected = 0;
                s.message =
                    "Scrivener import preview cancelled; the source and series were not changed"
                        .into();
                return Ok(false);
            }
            KeyCode::Left => {
                if let Err(error) = s.cycle_scrivener_mapping(-1) {
                    s.message = error.to_string();
                }
                return Ok(false);
            }
            KeyCode::Right => {
                if let Err(error) = s.cycle_scrivener_mapping(1) {
                    s.message = error.to_string();
                }
                return Ok(false);
            }
            KeyCode::Char(' ') if k.modifiers.is_empty() => {
                if let Err(error) = s.toggle_scrivener_inclusion() {
                    s.message = error.to_string();
                }
                return Ok(false);
            }
            KeyCode::Enter if k.modifiers.contains(KeyModifiers::CONTROL) => {
                if let Err(error) = s.commit_scrivener_import() {
                    s.message = error.to_string();
                }
                return Ok(false);
            }
            KeyCode::Enter if s.scrivener_import.is_some() => {
                if let Err(error) = s.commit_scrivener_import() {
                    s.message = format!("Import could not be completed: {error}");
                }
                return Ok(false);
            }
            _ => {}
        }
    }
    match k.code {
        KeyCode::F(n) if (1..=14).contains(&n) => {
            if let Some((_, workspace)) =
                s.function_bindings.iter().find(|(number, _)| *number == n)
                && let Some(spec) = command_for_workspace(*workspace)
            {
                s.dispatch_registered(spec.action)?;
            }
        }
        KeyCode::Char(':') => {
            if let Some(command) = command_by_id("command.palette-open") {
                s.dispatch_registered(command.action)?;
            }
        }
        KeyCode::Char('/') => {
            s.mode = Some('/');
            s.prompt.clear();
        }
        KeyCode::Char('?') => {
            if let Some(command) = command_by_id("help.context") {
                s.dispatch_registered(command.action)?;
            }
        }
        KeyCode::Tab | KeyCode::BackTab if s.workspace == Workspace::Characters => {
            let focused = s
                .focused_registered_pane()
                .is_some_and(|pane| pane.outline_detail_focused);
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.outline_detail_focused = !focused;
                if !focused {
                    pane.outline_detail_field = 0;
                }
            }
            s.message = if focused {
                if s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
                {
                    "Relationship matrix focused · arrows choose a directional pair · Tab focuses details".into()
                } else {
                    "Cast list focused · ↑/↓ choose a character · Tab opens profile fields".into()
                }
            } else {
                "Details focused · ↑/↓ choose a field · Enter edits · Tab returns to the list"
                    .into()
            };
        }
        KeyCode::Insert
            if s.workspace == Workspace::Characters
                && k.modifiers.is_empty()
                && !s.focused_registered_pane().is_some_and(|pane| {
                    pane.outline_detail_focused
                        || pane.source_key == "workspace:character-matrix"
                        || pane.source_key.starts_with("workspace:character-scenes:")
                }) =>
        {
            if let Err(error) = s.dispatch_registered_command_id("character.create") {
                s.message = format!("Character was not created: {error}");
            }
        }
        KeyCode::Tab if s.workspace == Workspace::Cards => {
            let target_included = !selected_card_collection_is_included(s);
            s.selected_card_chapter = None;
            if let Some(scene) = scene_card_ids_for_inclusion(s, target_included)
                .first()
                .copied()
            {
                s.selected = scene_card_ids(s)
                    .iter()
                    .position(|candidate| *candidate == scene)
                    .unwrap_or(0);
                s.message = if target_included {
                    "Included scenes · Tab switches to Excluded".into()
                } else {
                    "Excluded scenes · Tab switches to Included".into()
                };
            } else {
                s.message = if target_included {
                    "No Included scenes · Space restores a selected Excluded scene".into()
                } else {
                    "No Excluded scenes · Space moves the selected scene here".into()
                };
            }
        }
        KeyCode::Tab if s.workspace == Workspace::Outline => {
            let metadata_only = s
                .focused_registered_pane()
                .is_some_and(is_scene_metadata_pane);
            if metadata_only {
                let initial_field = s
                    .focused_registered_pane()
                    .map(|pane| outline_detail_initial_field(s, pane))
                    .unwrap_or_default();
                let count = s
                    .focused_registered_pane()
                    .map(|pane| outline_detail_field_count(s, pane))
                    .unwrap_or_default();
                if let Some(pane) = s.focused_registered_pane_mut()
                    && count > 0
                {
                    if pane.outline_detail_focused {
                        pane.outline_detail_field = (pane.outline_detail_field + 1) % count;
                    } else {
                        pane.outline_detail_focused = true;
                        pane.outline_detail_field = initial_field;
                    }
                }
                s.message = "Scene Metadata · ↑/↓ choose a field · Enter edits · Tab next field · Shift+Tab previous field".into();
                return Ok(false);
            }
            let selected = s
                .focused_registered_pane()
                .is_some_and(|pane| pane.outline_detail_focused);
            let initial_field = s
                .focused_registered_pane()
                .map(|pane| outline_detail_initial_field(s, pane))
                .unwrap_or_default();
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.outline_detail_focused = !selected;
                if !selected {
                    pane.outline_detail_field = initial_field;
                }
            }
            s.message = if selected {
                "Outline tree focused · Enter opens the selected item".into()
            } else {
                "Selected Outline Item focused · ↑/↓ choose a field · Enter edits · Tab returns to the outline".into()
            };
        }
        KeyCode::BackTab if s.workspace == Workspace::Outline => {
            let metadata_only = s
                .focused_registered_pane()
                .is_some_and(is_scene_metadata_pane);
            if metadata_only {
                let count = s
                    .focused_registered_pane()
                    .map(|pane| outline_detail_field_count(s, pane))
                    .unwrap_or_default();
                if let Some(pane) = s.focused_registered_pane_mut()
                    && count > 0
                {
                    if pane.outline_detail_focused {
                        pane.outline_detail_field = (pane.outline_detail_field + count - 1) % count;
                    } else {
                        pane.outline_detail_focused = true;
                        pane.outline_detail_field = count - 1;
                    }
                }
                s.message = "Scene Metadata · ↑/↓ choose a field · Enter edits · Tab next field · Shift+Tab previous field".into();
                return Ok(false);
            }
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.outline_detail_focused = false;
            }
            s.message = "Outline tree focused · Enter opens the selected item".into();
        }
        KeyCode::Tab if s.workspace == Workspace::Analytics => {
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.analytics_results_focused = !pane.analytics_results_focused;
            }
            s.message = if s
                .focused_registered_pane()
                .is_some_and(|pane| pane.analytics_results_focused)
            {
                "Analysis results focused · ↑/↓ select a result · Enter opens its source · Tab returns to reports".into()
            } else {
                "Analysis report tree focused · ↑/↓ categories · → expand · Tab focuses results"
                    .into()
            };
        }
        KeyCode::BackTab if s.workspace == Workspace::Analytics => {
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.analytics_results_focused = false;
            }
            s.message =
                "Analysis report tree focused · ↑/↓ categories · → expand · Tab focuses results"
                    .into();
        }
        // Tab remains local to editors, controls, and dialogue field navigation.
        // Global pane focus uses the approved Ctrl+Backslash prefix instead.
        KeyCode::Tab | KeyCode::BackTab => {}
        KeyCode::Up | KeyCode::Char('k')
            if s.workspace == Workspace::Research && s.proposal_review_active =>
        {
            s.proposal_review_index = s.proposal_review_index.saturating_sub(1);
        }
        KeyCode::Down | KeyCode::Char('j')
            if s.workspace == Workspace::Research && s.proposal_review_active =>
        {
            s.proposal_review_index =
                next_list_selection(s.proposal_review_index, workspace_items(s).len());
        }
        KeyCode::Right if s.workspace == Workspace::Analytics => {
            change_analytics_expansion(s, true);
        }
        KeyCode::Left if s.workspace == Workspace::Analytics => {
            change_analytics_expansion(s, false);
        }
        KeyCode::Up | KeyCode::Char('k') if s.workspace == Workspace::Analytics => {
            if s.focused_registered_pane()
                .is_some_and(|pane| pane.analytics_results_focused)
            {
                s.scroll = s.scroll.saturating_sub(1);
                refresh_analytics_result_selection(s);
            } else {
                s.selected = s.selected.saturating_sub(1);
                s.scroll = 0;
                refresh_analytics_result_selection(s);
            }
        }
        KeyCode::Down | KeyCode::Char('j') if s.workspace == Workspace::Analytics => {
            if s.focused_registered_pane()
                .is_some_and(|pane| pane.analytics_results_focused)
            {
                let sections = analytics_sections(&workspace_items(s));
                let expanded = s
                    .focused_registered_pane()
                    .map(|pane| pane.analytics_expanded_categories.clone())
                    .unwrap_or_default();
                let navigation = analytics_navigation_entries(&sections, &expanded);
                let (_, rows) = analytics_selected_rows(&sections, navigation.get(s.selected));
                s.scroll = (s.scroll + 1).min(rows.len().saturating_sub(1));
                refresh_analytics_result_selection(s);
            } else {
                let sections = analytics_sections(&workspace_items(s));
                let expanded = s
                    .focused_registered_pane()
                    .map(|pane| pane.analytics_expanded_categories.clone())
                    .unwrap_or_default();
                let count = analytics_navigation_entries(&sections, &expanded).len();
                s.selected = next_list_selection(s.selected, count);
                s.scroll = 0;
                refresh_analytics_result_selection(s);
            }
        }
        KeyCode::PageUp if s.workspace == Workspace::Analytics => {
            s.scroll = s.scroll.saturating_sub(1);
            refresh_analytics_result_selection(s);
        }
        KeyCode::PageDown if s.workspace == Workspace::Analytics => {
            let sections = analytics_sections(&workspace_items(s));
            let expanded = s
                .focused_registered_pane()
                .map(|pane| pane.analytics_expanded_categories.clone())
                .unwrap_or_default();
            let navigation = analytics_navigation_entries(&sections, &expanded);
            let (_, rows) = analytics_selected_rows(&sections, navigation.get(s.selected));
            let count = rows.len();
            s.scroll = (s.scroll + 1).min(count.saturating_sub(1));
            refresh_analytics_result_selection(s);
        }
        KeyCode::Enter if s.workspace == Workspace::Dashboard && s.scenes.is_empty() => {
            match s.selected {
                0 => s.start_writing()?,
                1 => {
                    let top = MENU_CATEGORIES
                        .iter()
                        .position(|category| *category == "File")
                        .unwrap_or(0);
                    s.menu = Some(MenuState { top, selected: 0 });
                    let selected = s
                        .menu_commands()
                        .iter()
                        .position(|command| command.id == "file.open-project")
                        .unwrap_or(0);
                    s.menu.as_mut().unwrap().selected = selected;
                    s.message = "Open a project folder or choose an import action from File".into();
                }
                2 => {
                    s.resume_tutorial()?;
                }
                3 => {
                    s.mode = Some(':');
                    s.prompt.clear();
                    s.message =
                        "Search registered commands; type a command or press Esc to return".into();
                }
                _ => {
                    if let Some(command) = command_by_id("help.context") {
                        s.dispatch_registered(command.action)?;
                    }
                }
            }
        }
        KeyCode::Enter if s.workspace == Workspace::Dashboard && s.selected == 3 => {
            s.resume_tutorial()?;
        }
        KeyCode::Enter if s.workspace == Workspace::Research && s.proposal_review_active => {}
        KeyCode::Enter
            if s.workspace == Workspace::Analytics
                && !s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.analytics_results_focused) =>
        {
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.analytics_results_focused = true;
            }
            s.message = "Analysis results focused · ↑/↓ select · Enter opens source · Tab returns to reports".into();
        }
        KeyCode::Enter if s.workspace == Workspace::Analytics => {
            let sections = analytics_sections(&workspace_items(s));
            let expanded = s
                .focused_registered_pane()
                .map(|pane| pane.analytics_expanded_categories.clone())
                .unwrap_or_default();
            let navigation = analytics_navigation_entries(&sections, &expanded);
            let (_, rows) = analytics_selected_rows(&sections, navigation.get(s.selected));
            let Some(row) = s
                .analytics_selected_result
                .clone()
                .filter(|selected| rows.iter().any(|row| row == selected))
                .or_else(|| rows.get(s.scroll).cloned())
            else {
                s.message = "No analysis result is selected".into();
                return Ok(false);
            };
            if row.trim_start() == "Selection source · Return to captured manuscript passage" {
                if let Err(error) = s.return_to_analytics_selection_source() {
                    s.message = error.to_string();
                }
            } else {
                match analytics_result_custom_metadata_owner(&row) {
                    Ok(Some(owner)) => match open_analytics_custom_metadata_owner(s, owner) {
                        Ok(message) => s.message = message,
                        Err(error) => s.message = error.to_string(),
                    },
                    Err(error) => s.message = error.to_string(),
                    Ok(None) => match analytics_result_scene_id(&s.app, &row) {
                        Ok(Some(scene)) => {
                            let title = s.app.get_scene(scene)?.scene.title;
                            s.open_scene(scene)?;
                            s.message = format!("Opened {title} from its Analysis result");
                        }
                        Ok(None) => match analytics_result_content_unit_id(&s.app, &row) {
                            Ok(Some(unit)) => {
                                let title = s.app.get_content_unit(unit)?.title;
                                s.open_content_unit(unit)?;
                                s.message = format!("Opened {title} from its Analysis result");
                            }
                            Ok(None) => match analytics_result_event_id(&s.app, &row) {
                                Ok(Some(event)) => {
                                    let events = s.app.list_events()?;
                                    let Some(event_index) =
                                        events.iter().position(|item| item.id == event)
                                    else {
                                        s.message = "Continuity event no longer exists".into();
                                        return Ok(false);
                                    };
                                    let title = events[event_index].title.clone();
                                    s.selected = s.app.list_characters()?.len()
                                        + s.app.list_locations()?.len()
                                        + s.app.list_plotlines()?.len()
                                        + event_index;
                                    s.switch(Workspace::StoryBible);
                                    s.message =
                                        format!("Opened event {title} from its continuity result");
                                }
                                Ok(None) => {
                                    s.message = "This summary has no direct manuscript target · select a contributing document row".into();
                                }
                                Err(error) => s.message = error.to_string(),
                            },
                            Err(error) => s.message = error.to_string(),
                        },
                        Err(error) => s.message = error.to_string(),
                    },
                }
            }
        }
        KeyCode::Left if s.workspace == Workspace::Cards && k.modifiers.is_empty() => {
            if let Err(error) = s.move_scene_card(-1) {
                s.message = error.to_string();
            }
        }
        KeyCode::Right if s.workspace == Workspace::Cards && k.modifiers.is_empty() => {
            if let Err(error) = s.move_scene_card(1) {
                s.message = error.to_string();
            }
        }
        KeyCode::Char('m') if s.workspace == Workspace::Cards && k.modifiers.is_empty() => {
            if let Err(error) = s.start_scene_move() {
                s.message = error.to_string();
            }
        }
        KeyCode::Insert
            if s.workspace == Workspace::Cards && k.modifiers == KeyModifiers::SHIFT =>
        {
            s.start_chapter_at_selected_card();
        }
        KeyCode::Insert if s.workspace == Workspace::Cards && k.modifiers.is_empty() => {
            if let Err(error) = s.dispatch_registered_command_id("scene.create") {
                s.message = error.to_string();
            }
        }
        KeyCode::Up
            if s.workspace == Workspace::Cards && k.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            if let Err(error) = s.move_scene_card(-1) {
                s.message = error.to_string();
            }
        }
        KeyCode::Down
            if s.workspace == Workspace::Cards && k.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            if let Err(error) = s.move_scene_card(1) {
                s.message = error.to_string();
            }
        }
        KeyCode::Up if s.workspace == Workspace::Cards && k.modifiers.is_empty() => {
            if let Some((chapter, included)) = s.selected_card_chapter {
                let scene = scene_card_ids_for_inclusion(s, included)
                    .into_iter()
                    .find(|scene| {
                        s.app
                            .get_scene(*scene)
                            .is_ok_and(|r| r.chapter_id == Some(chapter))
                    });
                if let Some(scene) = scene {
                    s.selected_card_chapter = None;
                    s.selected = scene_card_ids(s)
                        .iter()
                        .position(|candidate| *candidate == scene)
                        .unwrap_or(s.selected);
                } else {
                    s.message =
                        "This chapter has no scenes · Outline > New Scene adds one here".into();
                }
                return Ok(false);
            }
            let collection =
                scene_card_ids_for_inclusion(s, selected_card_collection_is_included(s));
            let current = selected_scene_for_workspace(s)
                .and_then(|scene| collection.iter().position(|candidate| *candidate == scene))
                .unwrap_or(0);
            if let Some(scene) = collection.get(current.saturating_sub(1)) {
                s.selected = scene_card_ids(s)
                    .iter()
                    .position(|candidate| candidate == scene)
                    .unwrap_or(s.selected);
            }
        }
        KeyCode::Down if s.workspace == Workspace::Cards && k.modifiers.is_empty() => {
            if let Some((chapter, included)) = s.selected_card_chapter {
                let scene = scene_card_ids_for_inclusion(s, included)
                    .into_iter()
                    .rev()
                    .find(|scene| {
                        s.app
                            .get_scene(*scene)
                            .is_ok_and(|r| r.chapter_id == Some(chapter))
                    });
                if let Some(scene) = scene {
                    s.selected_card_chapter = None;
                    s.selected = scene_card_ids(s)
                        .iter()
                        .position(|candidate| *candidate == scene)
                        .unwrap_or(s.selected);
                } else {
                    s.message =
                        "This chapter has no scenes · Outline > New Scene adds one here".into();
                }
                return Ok(false);
            }
            let collection =
                scene_card_ids_for_inclusion(s, selected_card_collection_is_included(s));
            let current = selected_scene_for_workspace(s)
                .and_then(|scene| collection.iter().position(|candidate| *candidate == scene))
                .unwrap_or(0);
            if let Some(scene) =
                collection.get((current + 1).min(collection.len().saturating_sub(1)))
            {
                s.selected = scene_card_ids(s)
                    .iter()
                    .position(|candidate| candidate == scene)
                    .unwrap_or(s.selected);
            }
        }
        KeyCode::Char(' ')
            if s.workspace == Workspace::Cards
                && k.modifiers.is_empty()
                && !s
                    .command_bindings
                    .iter()
                    .any(|(_, command_id)| command_id == "scene.toggle-inclusion") =>
        {
            if let Err(error) = s.toggle_scene_card_inclusion() {
                s.message = error.to_string();
            }
        }
        KeyCode::Char(' ')
            if s.workspace == Workspace::Cards && k.modifiers == KeyModifiers::SHIFT =>
        {
            if let Some(scene) = selected_scene_for_workspace(s) {
                toggle_scene_selection(s, scene);
            }
        }
        KeyCode::Esc if s.workspace == Workspace::Characters => {
            let current_source = s
                .focused_registered_pane()
                .map(|pane| pane.source_key.clone())
                .unwrap_or_default();
            let matrix = current_source == "workspace:character-matrix";
            let scenes = current_source.starts_with("workspace:character-scenes:");
            let inspector = s
                .focused_registered_pane()
                .is_some_and(|pane| pane.outline_detail_focused);
            if matrix && inspector {
                if let Some(pane) = s.focused_registered_pane_mut() {
                    pane.outline_detail_focused = false;
                }
                s.message =
                    "Relationship matrix focused · Esc returns to character profiles".into();
            } else if matrix {
                let characters = s.app.list_characters()?;
                let character = characters
                    .get(s.selected / characters.len().max(1))
                    .map(|character| character.id);
                let selected = character
                    .and_then(|id| {
                        s.focused_registered_pane()
                            .and_then(|pane| character_workspace_row_for_id(s, pane, id))
                    })
                    .or_else(|| {
                        s.focused_registered_pane().and_then(|pane| {
                            character_workspace_rows_for_pane(s, pane)
                                .iter()
                                .position(|row| row.character.is_some())
                        })
                    })
                    .unwrap_or(0);
                if let Some(pane) = s.focused_registered_pane_mut() {
                    pane.source_key = "workspace:characters".into();
                    pane.outline_detail_focused = false;
                    pane.selected = selected;
                }
                s.selected = selected;
                s.message =
                    "Character profiles · select a cast member · Tab focuses profile fields".into();
            } else if scenes {
                let character = current_source
                    .strip_prefix("workspace:character-scenes:")
                    .and_then(|value| value.parse::<uuid::Uuid>().ok())
                    .map(story_core::CharacterId);
                let selected = character
                    .and_then(|id| {
                        s.focused_registered_pane()
                            .and_then(|pane| character_workspace_row_for_id(s, pane, id))
                    })
                    .unwrap_or(0);
                if let Some(pane) = s.focused_registered_pane_mut() {
                    pane.source_key = "workspace:characters".into();
                    pane.selected = selected;
                }
                s.selected = selected;
                s.message = "Character profiles · ↑/↓ choose · Tab opens profile fields".into();
            } else if inspector {
                if let Some(pane) = s.focused_registered_pane_mut() {
                    pane.outline_detail_focused = false;
                }
                s.message =
                    "Cast list focused · ↑/↓ choose a character · Tab opens profile fields".into();
            }
        }
        KeyCode::Esc if s.workspace == Workspace::Revisions && s.revision_diff.is_some() => {
            s.revision_diff = None;
            s.revision_scene = None;
            s.revision_hunk = 0;
            s.message.clear();
        }
        KeyCode::Char('[') if s.workspace == Workspace::Revisions => {
            s.revision_hunk = s.revision_hunk.saturating_sub(1);
        }
        KeyCode::Char(']') if s.workspace == Workspace::Revisions => {
            if let (Some(scene), Some(snapshot)) = (s.revision_scene, s.revision_diff) {
                let count = s
                    .app
                    .diff_snapshot(scene, snapshot)
                    .map(|diff| revision_hunks(&diff).len())
                    .unwrap_or_default();
                if count > 0 {
                    s.revision_hunk = (s.revision_hunk + 1).min(count - 1);
                }
            }
        }
        KeyCode::Char('r') if s.workspace == Workspace::Revisions && s.revision_diff.is_some() => {
            if let Some(command) = command_by_id("revision.restore-hunk")
                && let Err(error) = s.dispatch_registered(command.action)
            {
                s.message = error.to_string();
            }
        }
        KeyCode::Char('R') if s.workspace == Workspace::Revisions && s.revision_diff.is_some() => {
            if let Some(command) = command_by_id("revision.restore-document")
                && let Err(error) = s.dispatch_registered(command.action)
            {
                s.message = error.to_string();
            }
        }
        KeyCode::Up | KeyCode::Char('k') if s.workspace == Workspace::Revisions => {
            s.revision_index = s.revision_index.saturating_sub(1);
            s.revision_diff = None;
            s.revision_scene = None;
            s.revision_hunk = 0;
        }
        KeyCode::Down | KeyCode::Char('j') if s.workspace == Workspace::Revisions => {
            s.revision_index = next_list_selection(s.revision_index, workspace_items(s).len());
            s.revision_diff = None;
            s.revision_scene = None;
            s.revision_hunk = 0;
        }
        KeyCode::Up
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            if let Some(pane) = s.focused_registered_pane_mut() {
                let count = if pane.source_key == "workspace:character-matrix" {
                    6
                } else {
                    CHARACTER_PROFILE_FIELD_COUNT
                };
                pane.outline_detail_field =
                    pane.outline_detail_field.saturating_sub(1).min(count - 1);
            }
        }
        KeyCode::Down
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            if let Some(pane) = s.focused_registered_pane_mut() {
                let count = if pane.source_key == "workspace:character-matrix" {
                    6
                } else {
                    CHARACTER_PROFILE_FIELD_COUNT
                };
                pane.outline_detail_field = (pane.outline_detail_field + 1).min(count - 1);
            }
        }
        KeyCode::Enter
            if s.workspace == Workspace::Characters
                && !s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused)
                && !s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix")
                && !s.focused_registered_pane().is_some_and(|pane| {
                    pane.source_key.starts_with("workspace:character-scenes:")
                }) =>
        {
            let selected = s
                .focused_registered_pane()
                .map(|pane| pane.selected)
                .unwrap_or(0);
            let row = s.focused_registered_pane().and_then(|pane| {
                character_workspace_rows_for_pane(s, pane)
                    .get(selected)
                    .cloned()
            });
            match row {
                Some(CharacterWorkspaceRow {
                    group_key: Some(key),
                    ..
                }) => {
                    if let Some(pane) = s.focused_registered_pane_mut()
                        && !pane.character_collapsed_groups.remove(&key)
                    {
                        pane.character_collapsed_groups.insert(key.clone());
                    }
                    s.message =
                        format!("Toggled the {key} cast group · Enter expands or collapses");
                }
                Some(CharacterWorkspaceRow {
                    character: Some(_), ..
                }) => {
                    if let Some(pane) = s.focused_registered_pane_mut() {
                        pane.outline_detail_focused = true;
                        pane.outline_detail_field = 0;
                    }
                    s.message = "Character profile focused · ↑/↓ choose a field · Enter edits · Tab returns to cast".into();
                }
                _ => {}
            }
        }
        KeyCode::Enter
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            s.edit_focused_character_detail_field()?;
        }
        KeyCode::Enter
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix") =>
        {
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.outline_detail_focused = true;
                pane.outline_detail_field = 0;
            }
            s.message = "Relationship details focused · ↑/↓ choose a field · Enter edits · Tab returns to matrix".into();
        }
        KeyCode::Up
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix") =>
        {
            let n = s.app.list_characters()?.len();
            if let Some(source) = s.selected.checked_div(n) {
                let target = s.selected % n;
                let source = source.saturating_sub(1);
                s.selected = source * n + target;
            }
        }
        KeyCode::Down
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix") =>
        {
            let n = s.app.list_characters()?.len();
            if let Some(source) = s.selected.checked_div(n) {
                let target = s.selected % n;
                let source = (source + 1).min(n - 1);
                s.selected = source * n + target;
            }
        }
        KeyCode::Left
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix") =>
        {
            let n = s.app.list_characters()?.len();
            if let Some(source) = s.selected.checked_div(n) {
                let target = (s.selected % n).saturating_sub(1);
                s.selected = source * n + target;
            }
        }
        KeyCode::Right
            if s.workspace == Workspace::Characters
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.source_key == "workspace:character-matrix") =>
        {
            let n = s.app.list_characters()?.len();
            if let Some(source) = s.selected.checked_div(n) {
                let target = ((s.selected % n) + 1).min(n - 1);
                s.selected = source * n + target;
            }
        }
        KeyCode::Up | KeyCode::Char('k')
            if s.workspace != Workspace::Outline
                || !s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            let current = s
                .focused_registered_pane()
                .filter(|pane| pane.workspace == Workspace::Timeline)
                .map_or(s.selected, |pane| pane.selected);
            s.selected = if s.workspace == Workspace::Timeline {
                current.saturating_sub(1)
            } else {
                s.selected.saturating_sub(1)
            };
            sync_focused_timeline_selection(s);
        }
        KeyCode::Down | KeyCode::Char('j')
            if s.workspace != Workspace::Outline
                || !s
                    .focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            let current = s
                .focused_registered_pane()
                .filter(|pane| pane.workspace == Workspace::Timeline)
                .map_or(s.selected, |pane| pane.selected);
            s.selected = if s.workspace == Workspace::Timeline {
                next_list_selection(current, workspace_selectable_count(s))
            } else {
                next_list_selection(s.selected, workspace_selectable_count(s))
            };
            sync_focused_timeline_selection(s);
        }
        KeyCode::Enter if s.workspace == Workspace::Revisions => {
            if let Some((scene, snapshot)) = revision_items(s).get(s.revision_index) {
                s.revision_scene = Some(*scene);
                s.revision_diff = Some(snapshot.id);
                s.revision_hunk = 0;
                s.scroll = 0;
                s.message = if s.revision_scene_buffer_is_dirty() {
                    format!(
                        "Comparison for {} uses the saved version, not unsaved edits; save the draft before restoring",
                        snapshot.label
                    )
                } else {
                    format!("Diff for {}", snapshot.label)
                };
            }
        }
        KeyCode::Left if s.workspace == Workspace::Outline && k.modifiers.is_empty() => {
            s.move_outline_horizontal(false)?;
        }
        KeyCode::Right if s.workspace == Workspace::Outline && k.modifiers.is_empty() => {
            s.move_outline_horizontal(true)?;
        }
        KeyCode::Up
            if s.workspace == Workspace::Outline
                && s.focused_registered_pane().is_some_and(|pane| {
                    pane.outline_detail_focused || is_scene_metadata_pane(pane)
                }) =>
        {
            let count = s
                .focused_registered_pane()
                .map(|pane| outline_detail_field_count(s, pane))
                .unwrap_or_default();
            if let Some(pane) = s.focused_registered_pane_mut()
                && count > 0
            {
                pane.outline_detail_focused = true;
                pane.outline_detail_field =
                    pane.outline_detail_field.saturating_sub(1).min(count - 1);
            }
        }
        KeyCode::Down
            if s.workspace == Workspace::Outline
                && s.focused_registered_pane().is_some_and(|pane| {
                    pane.outline_detail_focused || is_scene_metadata_pane(pane)
                }) =>
        {
            let count = s
                .focused_registered_pane()
                .map(|pane| outline_detail_field_count(s, pane))
                .unwrap_or_default();
            if let Some(pane) = s.focused_registered_pane_mut()
                && count > 0
            {
                pane.outline_detail_focused = true;
                pane.outline_detail_field = (pane.outline_detail_field + 1).min(count - 1);
            }
        }
        KeyCode::Enter
            if s.workspace == Workspace::Outline
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            s.edit_focused_outline_detail_field()?;
        }
        KeyCode::Esc
            if s.workspace == Workspace::Outline
                && s.focused_registered_pane()
                    .is_some_and(|pane| pane.outline_detail_focused) =>
        {
            if let Some(pane) = s.focused_registered_pane_mut() {
                pane.outline_detail_focused = false;
            }
            s.message = "Outline tree focused · no metadata changed".into();
        }
        KeyCode::Char(' ') if s.workspace == Workspace::Outline && k.modifiers.is_empty() => {
            if effective_shortcut_label(s, "scene.toggle-inclusion", "Space") != "Space" {
                s.message = format!(
                    "Use {} to change manuscript inclusion",
                    effective_shortcut_label(s, "scene.toggle-inclusion", "Space")
                );
                return Ok(false);
            }
            s.toggle_outline_inclusion()?;
        }
        KeyCode::Char(' ')
            if s.workspace == Workspace::Outline && k.modifiers == KeyModifiers::CONTROL =>
        {
            match focused_outline_row(s) {
                Some(OutlineRow::Scene(scene)) => toggle_scene_selection(s, scene),
                Some(OutlineRow::Section { id, .. } | OutlineRow::Chapter { id, .. }) => {
                    let selected_count = if let Some(pane) = s.focused_registered_pane_mut() {
                        if !pane.selected_structural_nodes.remove(&id) {
                            pane.selected_structural_nodes.insert(id);
                        }
                        Some(pane.selected_structural_nodes.len())
                    } else {
                        None
                    };
                    if let Some(selected_count) = selected_count {
                        s.message = format!(
                            "{selected_count} selected structural item(s) in this Outliner pane"
                        );
                    }
                }
                _ => {
                    s.message =
                        "Select a Section, Chapter, or Scene to add it to the Outline selection"
                            .into()
                }
            }
        }
        KeyCode::Char(' ') if s.workspace == Workspace::Search && k.modifiers.is_empty() => {
            if let Some(scene) = selected_scene_for_workspace(s) {
                toggle_scene_selection(s, scene);
            }
        }
        KeyCode::Enter if s.workspace == Workspace::Assemblies => {
            if let Some(assembly) = s.app.list_assemblies()?.get(s.selected).cloned() {
                let draft = s.app.create_assembly_draft(assembly.id)?;
                s.open_assembly_draft(draft.id)?;
                s.message = format!(
                    "Opened assembly {} · edit scene text and save with Ctrl-S",
                    assembly.title
                );
            } else {
                s.message = "No manuscript assembly selected".into();
            }
        }
        KeyCode::Enter if s.workspace == Workspace::Series && s.scrivener_import.is_some() => {}
        KeyCode::Enter if s.workspace == Workspace::Series && s.series_removed_books_view => {
            match s.execute_legacy_palette_command("series-restore-selected-book") {
                Ok(()) => {}
                Err(error) => s.message = error.to_string(),
            }
        }
        KeyCode::Enter if s.workspace == Workspace::Series && s.series_reference_view => {
            if let Some(reference) = s.series_references.get(s.selected).cloned() {
                s.open_reference_buffer(
                    reference.source_key,
                    None,
                    format!(
                        "{} · {} (read-only series reference)",
                        reference.book_title, reference.document_title
                    ),
                    reference.content,
                );
                s.focus_other_pane();
            } else {
                s.message = "No series reference selected".into();
            }
        }
        KeyCode::Enter if s.workspace == Workspace::Series => match s.open_series_book() {
            Ok(()) => {}
            Err(error) => s.message = error.to_string(),
        },
        KeyCode::Enter if s.workspace == Workspace::Timeline => {
            let timeline = timeline_items(&s.app);
            let selected = s
                .focused_registered_pane()
                .map_or(s.selected, |pane| pane.selected);
            let item = timeline.get(selected).cloned().ok_or_else(|| {
                format!(
                    "timeline selection is out of range ({selected} of {})",
                    timeline.len()
                )
            })?;
            match item {
                TimelineItem::Scene(scene) => {
                    s.selected = s
                        .scenes
                        .iter()
                        .position(|row| row.0 == scene.scene.id)
                        .ok_or("timeline scene no longer exists")?;
                    s.open_scene_from_timeline(scene.scene.id)?;
                }
                TimelineItem::Event(event) => {
                    let event_index = s
                        .app
                        .list_events()?
                        .iter()
                        .position(|row| row.id == event.id)
                        .ok_or("timeline event no longer exists")?;
                    s.selected = s.app.list_characters()?.len()
                        + s.app.list_plotlines()?.len()
                        + event_index;
                    s.switch(Workspace::StoryBible);
                    s.message = format!("Selected story event {}", event.title);
                }
            }
        }
        KeyCode::Enter if s.workspace == Workspace::Outline => s.open_selected_from_outline()?,
        KeyCode::Enter => s.open_selected()?,
        KeyCode::Esc => {}
        _ => {}
    }
    Ok(false)
}

#[cfg(test)]
mod tests;
