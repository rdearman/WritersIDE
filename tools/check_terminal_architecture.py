#!/usr/bin/env python3
"""Ratchet checks for terminal composition-root growth and hidden coupling."""

from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
SOURCE_ROOTS = (
    ROOT / "apps/terminal/src",
    ROOT / "crates/story-app/src",
)
ROOT_LINE_LIMITS = {
    ROOT / "apps/terminal/src/main.rs": 16_502,
    # Ratcheted down after custom metadata and Scrivener compile services
    # moved to cohesive modules. Future growth needs an extraction or a
    # documented baseline decision, not an automatic return to the old cap.
    ROOT / "crates/story-app/src/lib.rs": 6_200,
    # Includes the locally present, uncommitted P0 storage changes. Reduce to
    # the committed baseline (34,599) after that author work lands separately.
    ROOT / "crates/story-storage/src/lib.rs": 34_700,
}
MAX_MODULE_LINES = 6_000
MAX_TEST_MODULE_LINES = 8_000
LEGACY_WILDCARD_IMPORTS = {
    "apps/terminal/src/editor_ops/clipboard.rs",
    "apps/terminal/src/editor_ops/formatting.rs",
    "apps/terminal/src/editor_ops/history.rs",
    "apps/terminal/src/editor_ops/navigation.rs",
    "apps/terminal/src/editor_ops/objects.rs",
    "apps/terminal/src/editor_ops/text.rs",
}


def main() -> int:
    errors: list[str] = []

    story_app_root = (ROOT / "crates/story-app/src/lib.rs").read_text(
        encoding="utf-8"
    )
    app_test_module = story_app_root.partition("#[cfg(test)]\nmod tests {")[2]
    if not app_test_module or re.search(r"^\s+#\[test\]", app_test_module, re.MULTILINE):
        errors.append(
            "story-app integration tests belong in the domain-oriented src/tests modules, not lib.rs"
        )
    rust_files = sorted(path for source_root in SOURCE_ROOTS for path in source_root.rglob("*.rs"))
    root_lines: dict[Path, int] = {}
    for path, limit in ROOT_LINE_LIMITS.items():
        line_count = len(path.read_text(encoding="utf-8").splitlines())
        root_lines[path] = line_count
        if line_count > limit:
            errors.append(
                f"{path.relative_to(ROOT)} has {line_count} lines (ratchet: {limit}); "
                "extract a cohesive responsibility or document an approved baseline change"
            )

    story_app_root = (ROOT / "crates/story-app/src/lib.rs").read_text(encoding="utf-8")
    story_app_modules = {
        "generated_text_validation": (
            "generated_text_payloads_with_extractors",
            "validate_generated_unicode_with_extractors",
        ),
        "project_preferences": (
            "pub struct UserPreferences",
            "fn read_user_preferences_at(",
            "fn write_user_preferences_at(",
        ),
        "scrivener_source": (
            "fn scrivener_scene_status(",
            "fn copy_scrivener_source_tree(",
        ),
    }
    for module, responsibilities in story_app_modules.items():
        module_path = ROOT / f"crates/story-app/src/{module}.rs"
        if not module_path.is_file():
            errors.append(f"story-app responsibility module is missing: {module_path.name}")
            continue
        module_source = module_path.read_text(encoding="utf-8")
        missing = [responsibility for responsibility in responsibilities if responsibility not in module_source]
        if missing:
            errors.append(
                f"story-app/{module}.rs is missing its ownership boundary for: "
                + ", ".join(missing)
            )
        for responsibility in responsibilities:
            symbol = responsibility.replace("pub struct ", "").replace("fn ", "").split("(", 1)[0]
            if re.search(
                r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:fn|struct)\s+"
                + re.escape(symbol)
                + r"\b",
                story_app_root,
                re.MULTILINE,
            ):
                errors.append(
                    f"story-app/src/lib.rs regained {responsibility}; keep it in {module}.rs"
                )

    storage_root = (ROOT / "crates/story-storage/src/lib.rs").read_text(
        encoding="utf-8"
    )
    custom_metadata = (ROOT / "crates/story-storage/src/custom_metadata.rs").read_text(
        encoding="utf-8"
    )
    custom_metadata_methods = (
        "define_custom_field(",
        "define_custom_field_for_owners(",
        "set_custom_field_for_owner(",
        "set_custom_field_for_scenes(",
        "filter_scenes_by_custom_field(",
    )
    if (
        "mod custom_metadata;" not in storage_root
        or any(
            re.search(r"^\s+pub fn " + re.escape(method), storage_root, re.MULTILINE)
            for method in custom_metadata_methods
        )
        or any(method not in custom_metadata for method in custom_metadata_methods)
    ):
        errors.append(
            "custom-field definitions, typed owner values and filtering must remain in story-storage/custom_metadata.rs"
        )

    structural_conversion = (
        ROOT / "crates/story-storage/src/structural_conversion.rs"
    ).read_text(encoding="utf-8")
    structural_conversion_helpers = (
        "transfer_structural_metadata_to_scene(",
        "transfer_scene_metadata_to_structural(",
        "convert_leaf_structural_items_to_scenes(",
        "structural_conversion_scope_items(",
        "record_direct_conversion(",
        "validate_structural_conversion_outline_state(",
        "validate_direct_conversion_outline_state(",
        "direct_conversion_saved_position(",
        "convert_direct_scenes_to_structural_children(",
    )
    if (
        any(
            re.search(r"^fn " + re.escape(name[:-1]) + r"\s*\(", storage_root, re.MULTILINE)
            or re.search(r"^struct " + re.escape(name[:-1]) + r"\b", storage_root, re.MULTILINE)
            for name in structural_conversion_helpers
        )
        or any(name not in structural_conversion for name in structural_conversion_helpers)
    ):
        errors.append(
            "structural conversion transaction helpers must remain with ProjectStore conversion operations"
        )

    analytics_dialog_state = (
        ROOT / "apps/terminal/src/analytics_dialog_state.rs"
    ).read_text(encoding="utf-8")
    analytics_main_root = (ROOT / "apps/terminal/src/main.rs").read_text(
        encoding="utf-8"
    )
    analytics_app_state = re.search(
        r"struct AppState\s*\{(?P<body>.*?)\n\}",
        analytics_main_root,
        re.DOTALL,
    )
    if (
        analytics_app_state is None
        or "analytics_dialog_state: AnalyticsDialogState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:analytics_export_picker|analytics_report_dialog)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or not all(
            operation in analytics_dialog_state
            for operation in (
                "struct AnalyticsDialogState",
                "fn export_picker(",
                "fn export_picker_mut(",
                "fn take_export_picker(",
                "fn report_dialog(",
                "fn report_dialog_mut(",
                "fn set_report_dialog(",
                "fn clear_report_dialog(",
            )
        )
        or re.search(
            r"pub\(super\)\s+(?:export_picker|report_dialog)\s*:",
            analytics_dialog_state,
        )
    ):
        errors.append(
            "analytics dialogue lifecycles must remain behind AnalyticsDialogState's typed accessors"
        )

    selection_picker_state = (
        ROOT / "apps/terminal/src/selection_picker_state.rs"
    ).read_text(encoding="utf-8")
    if (
        analytics_app_state is None
        or "selection_picker_state: SelectionPickerState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:character_choice_picker|scene_status_picker)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or not all(
            operation in selection_picker_state
            for operation in (
                "struct SelectionPickerState",
                "fn character_choice(",
                "fn character_choice_mut(",
                "fn take_character_choice(",
                "fn scene_status(",
                "fn scene_status_mut(",
                "fn set_scene_status(",
                "fn clear_scene_status(",
            )
        )
        or re.search(
            r"pub\(super\)\s+(?:character_choice|scene_status)\s*:",
            selection_picker_state,
        )
    ):
        errors.append(
            "character-choice and scene-status selection dialogues must remain behind SelectionPickerState accessors"
        )

    plugin_proposal_state = (
        ROOT / "apps/terminal/src/plugin_proposal_state.rs"
    ).read_text(encoding="utf-8")
    plugin_proposal_owner = re.search(
        r"struct PluginProposalState\s*\{(?P<body>.*?)\n\}",
        plugin_proposal_state,
        re.DOTALL,
    )
    if (
        analytics_app_state is None
        or "plugin_proposal_state: PluginProposalState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:plugin_proposal_preview|plugin_character_proposal_preview|"
            r"plugin_character_update_preview|plugin_custom_metadata_preview|"
            r"plugin_character_association_preview|plugin_outline_proposal_preview|"
            r"plugin_outline_move_preview|plugin_relationship_proposal_preview|"
            r"plugin_ai_request_preview|pending_plugin_ai_request)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or not all(
            operation in plugin_proposal_state
            for operation in (
                "struct PluginProposalState",
                "fn take_proposal(",
                "fn set_proposal(",
                "fn take_character_creation(",
                "fn set_character_creation(",
                "fn take_ai_request(",
                "fn set_pending_ai_request(",
            )
        )
        or plugin_proposal_owner is None
        or re.search(
            r"pub\(super\)\s+(?:proposal|character_creation|character_update|"
            r"custom_metadata|character_association|outline_creation|outline_movement|"
            r"relationships|ai_request|pending_ai_request)\s*:",
            plugin_proposal_owner.group("body"),
        )
    ):
        errors.append(
            "pending plugin proposals and author-review lifecycle must remain behind PluginProposalState accessors"
        )

    plugin_command_ui_state = (
        ROOT / "apps/terminal/src/plugin_command_ui_state.rs"
    ).read_text(encoding="utf-8")
    plugin_command_ui_owner = re.search(
        r"struct PluginCommandUiState\s*\{(?P<body>.*?)\n\}",
        plugin_command_ui_state,
        re.DOTALL,
    )
    if (
        analytics_app_state is None
        or "plugin_command_ui: PluginCommandUiState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}plugin_(?:host_error|permission_review|command_choices|"
            r"parameter_dialog|shortcut_dialog)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or plugin_command_ui_owner is None
        or re.search(
            r"pub\(super\)\s+(?:host_error|permission_review|command_choices|"
            r"parameter_dialog|shortcut_dialog)\s*:",
            plugin_command_ui_owner.group("body"),
        )
        or not all(
            operation in plugin_command_ui_state
            for operation in (
                "struct PluginCommandUiState",
                "fn host_error(",
                "fn permission_review(",
                "fn take_permission_review(",
                "fn set_permission_review(",
                "fn command_choices(",
                "fn set_command_choices(",
                "fn parameter_dialog(",
                "fn take_parameter_dialog(",
                "fn set_parameter_dialog(",
                "fn shortcut_dialog(",
                "fn take_shortcut_dialog(",
                "fn set_shortcut_dialog(",
            )
        )
    ):
        errors.append(
            "plugin command, configuration, and permission dialogue state must remain behind PluginCommandUiState"
        )

    editor_automation_state = (
        ROOT / "apps/terminal/src/editor_automation_state.rs"
    ).read_text(encoding="utf-8")
    editor_automation_owner = re.search(
        r"struct EditorAutomationState\s*\{(?P<body>.*?)\n\}",
        editor_automation_state,
        re.DOTALL,
    )
    if (
        analytics_app_state is None
        or "editor_automation: EditorAutomationState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:registers|macros|recording_macro|command_macros|"
            r"recording_command_macro|text_expansion|user_text_expansion)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or editor_automation_owner is None
        or re.search(
            r"pub\(super\)\s+(?:registers|macros|recording_macro|command_macros|"
            r"recording_command_macro|text_expansion|user_text_expansion)\s*:",
            editor_automation_owner.group("body"),
        )
        or not all(
            operation in editor_automation_state
            for operation in (
                "struct EditorAutomationState",
                "fn registers(",
                "fn macros(",
                "fn recording_macro_mut(",
                "fn command_macros(",
                "fn take_recording_command_macro(",
                "fn text_expansion(",
                "fn user_text_expansion(",
            )
        )
    ):
        errors.append(
            "editor registers, macro recording, and text-expansion state must remain behind EditorAutomationState"
        )

    plugin_invocation_state = (
        ROOT / "apps/terminal/src/plugin_invocation_state.rs"
    ).read_text(encoding="utf-8")
    if (
        analytics_app_state is None
        or "plugin_invocation_state: PluginInvocationState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}pending_plugin_run\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or "fn set_pending(" not in plugin_invocation_state
        or "fn take_pending(" not in plugin_invocation_state
        or "fn clear_pending(" not in plugin_invocation_state
    ):
        errors.append(
            "pending plugin invocation handoff must remain behind PluginInvocationState"
        )

    keybinding_interaction_state = (
        ROOT / "apps/terminal/src/keybinding_interaction_state.rs"
    ).read_text(encoding="utf-8")
    if (
        analytics_app_state is None
        or "keybinding_interaction: KeybindingInteractionState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:pending_command_sequence|keybinding_manager)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or "fn set_pending_sequence(" not in keybinding_interaction_state
        or "fn take_pending_sequence(" not in keybinding_interaction_state
        or "fn set_manager(" not in keybinding_interaction_state
        or "fn take_manager(" not in keybinding_interaction_state
    ):
        errors.append(
            "pending key sequences and shortcut-manager lifecycle must remain behind KeybindingInteractionState"
        )

    project_action_dialog_state = (
        ROOT / "apps/terminal/src/project_action_dialog_state.rs"
    ).read_text(encoding="utf-8")
    project_action_owner = re.search(
        r"struct ProjectActionDialogState\s*\{(?P<body>.*?)\n\}",
        project_action_dialog_state,
        re.DOTALL,
    )
    if (
        analytics_app_state is None
        or "project_action_dialogs: ProjectActionDialogState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:series_form|book_type_dialog)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or project_action_owner is None
        or re.search(
            r"pub\(super\)\s+(?:series_form|book_type)\s*:",
            project_action_owner.group("body"),
        )
        or not all(
            operation in project_action_dialog_state
            for operation in (
                "fn set_series_form(",
                "fn take_series_form(",
                "fn clear_series_form(",
                "fn set_book_type(",
                "fn take_book_type(",
            )
        )
    ):
        errors.append(
            "series/story and book-type dialogue lifecycles must remain behind ProjectActionDialogState"
        )

    settings_dialog_state = (
        ROOT / "apps/terminal/src/settings_dialog_state.rs"
    ).read_text(encoding="utf-8")
    if (
        analytics_app_state is None
        or "settings_dialogs: SettingsDialogState" not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:editor_preferences_dialog|grammar_provider_dialog|"
            r"manuscript_status_settings)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or not all(
            operation in settings_dialog_state
            for operation in (
                "fn set_editor_preferences(",
                "fn take_editor_preferences(",
                "fn set_grammar_provider(",
                "fn take_grammar_provider(",
                "fn set_manuscript_status(",
                "fn clear_manuscript_status(",
            )
        )
    ):
        errors.append(
            "editor, grammar-provider, and manuscript-status dialogue lifecycles must remain behind SettingsDialogState"
        )

    editor_automation_state = (
        ROOT / "apps/terminal/src/editor_automation_state.rs"
    ).read_text(encoding="utf-8")
    editor_automation_owner = re.search(
        r"struct EditorAutomationState\s*\{(?P<body>.*?)\n\}",
        editor_automation_state,
        re.DOTALL,
    )
    if (
        analytics_app_state is None
        or "editor_automation: EditorAutomationState"
        not in analytics_app_state.group("body")
        or re.search(
            r"^\s{4}(?:registers|macros|recording_macro|command_macros|"
            r"recording_command_macro|text_expansion|user_text_expansion)\s*:",
            analytics_app_state.group("body"),
            re.MULTILINE,
        )
        or editor_automation_owner is None
        or re.search(
            r"pub\(super\)\s+(?:registers|macros|recording_macro|command_macros|"
            r"recording_command_macro|text_expansion|user_text_expansion)\s*:",
            editor_automation_owner.group("body"),
        )
        or not all(
            operation in editor_automation_state
            for operation in (
                "struct EditorAutomationState",
                "fn registers(",
                "fn macros(",
                "fn recording_macro_mut(",
                "fn command_macros(",
                "fn take_recording_command_macro(",
                "fn text_expansion(",
                "fn user_text_expansion(",
            )
        )
    ):
        errors.append(
            "editor registers, macro recording, and text-expansion state must remain behind EditorAutomationState"
        )

    for path in rust_files:
        relative = path.relative_to(ROOT).as_posix()
        lines = path.read_text(encoding="utf-8").splitlines()
        module_limit = (
            MAX_TEST_MODULE_LINES if "/tests/" in relative else MAX_MODULE_LINES
        )
        if path not in ROOT_LINE_LIMITS and len(lines) > module_limit:
            errors.append(
                f"{relative} has {len(lines)} lines (module limit: {module_limit})"
            )
        source = "\n".join(lines)
        if re.search(r"\binclude\s*!\s*\(", source):
            errors.append(f"{relative} uses include!; source size must be real, not hidden")
        if re.search(r"^\s*use\s+crate::\*\s*;", source, re.MULTILINE):
            if relative not in LEGACY_WILDCARD_IMPORTS:
                errors.append(
                    f"{relative} adds unrestricted crate imports; use explicit, narrow imports"
                )

        if relative != "apps/terminal/src/pane_registry.rs" and re.search(
            r"\.pane_states\s*\.\s*panes\b(?!\s*\()", source
        ):
            errors.append(
                f"{relative} bypasses PaneStates' slice API; use panes()/panes_mut() "
                "and registry methods for membership changes"
            )
        if relative not in {
            "apps/terminal/src/pane_registry.rs",
            # SessionPaneSnapshot is a persisted DTO, not a live PaneState;
            # legacy layout migration normalizes that DTO before restoration.
            "apps/terminal/src/session_snapshot.rs",
        } and re.search(r"\.pane_id\s*=(?!=)", source):
            errors.append(
                f"{relative} mutates a pane identity outside its owner; "
                "use PaneStates::reassign_identity"
            )

    pane_registry = (ROOT / "apps/terminal/src/pane_registry.rs").read_text(
        encoding="utf-8"
    )
    pane_states = re.search(
        r"pub\(super\)\s+struct\s+PaneStates\s*\{(?P<body>.*?)\n\}",
        pane_registry,
        re.DOTALL,
    )
    if pane_states is None or re.search(
        r"^\s*pub(?:\([^)]*\))?\s+panes\s*:",
        pane_states.group("body"),
        re.MULTILINE,
    ):
        errors.append("PaneStates must keep its registered pane Vec private")

    terminal_root = (ROOT / "apps/terminal/src/main.rs").read_text(encoding="utf-8")
    app_state = re.search(
        r"struct\s+AppState\s*\{(?P<body>.*?)\n\}", terminal_root, re.DOTALL
    )
    if app_state is None or re.search(
        r"^\s{4}(?:quit_requested|abandon_unsaved_project_changes|"
        r"quit_after_project_save|close_after_project_save|pending_project_open|"
        r"pending_project_browser|pending_project_close_check|pending_close_start_screen|"
        r"temporary_project|project_persistence_failed|session_revision|scratch_guard|"
        r"scene_move_target|structural_move_target|last_file_browser_directory|"
        r"horizontal_split_ratio|vertical_split_ratio|recent_projects_path|"
        r"kill_ring|kill_ring_index|last_yank|outline_clipboard|find_panel|active_challenge|menu|prose_move_target|pending_custom_field_definition|command_palette|pending_scene_query_name|pending_scene_query_custom_field|pending_scene_query_filters|"
        r"pending_replace|multi_replace_preview|replace_preview_target|replace_preview_match|challenge_setup)\s*:",
        app_state.group("body"),
        re.MULTILINE,
    ):
        errors.append(
            "project transition/session flags, outline move targets, file-browser location, "
            "Recent Projects location, kill-ring/yank state, Outliner clipboard, Find/Replace activity state, Write-or-Die challenge state, menu interaction state, or raw split ratios must remain owned by their typed "
            "state objects, not return to AppState"
        )

    document_insertion_state = (
        ROOT / "apps/terminal/src/document_insertion_state.rs"
    ).read_text(encoding="utf-8")
    if (
        app_state is None
        or re.search(
            r"^\s{4}pending_(?:semantic_index_entry|publication_replacement|book_publication_field)\s*:",
            app_state.group("body"),
            re.MULTILINE,
        )
        or "document_insertion_state: DocumentInsertionState" not in app_state.group("body")
        or not all(
            operation in document_insertion_state
            for operation in (
                "struct DocumentInsertionState",
                "fn semantic_index_entry(",
                "fn take_semantic_index_entry(",
                "fn take_publication_replacement(",
                "fn take_book_publication_field(",
            )
        )
    ):
        errors.append(
            "pending semantic-index and publication manuscript-input lifecycles must stay behind DocumentInsertionState"
        )

    snippet_state = (ROOT / "apps/terminal/src/snippet_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or "snippet_state: SnippetState" not in app_state.group("body")
        or re.search(
            r"^\s{4}(?:snippets|user_snippets|user_snippets_path|snippet_preview|snippet_chooser)\s*:",
            app_state.group("body"),
            re.MULTILINE,
        )
        or not all(
            operation in snippet_state
            for operation in (
                "struct SnippetState",
                "fn project(",
                "fn personal(",
                "fn set_preview(",
                "fn clear_preview(",
                "fn take_chooser(",
            )
        )
    ):
        errors.append(
            "snippet definitions and temporary snippet UI lifecycle must remain behind SnippetState"
        )

    clipboard_state = (ROOT / "apps/terminal/src/clipboard_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or "clipboard_state: ClipboardState" not in app_state.group("body")
        or re.search(
            r"^\s{4}(?:clipboard|format_clipboard|pending_terminal_clipboard)\s*:",
            app_state.group("body"),
            re.MULTILINE,
        )
        or not all(
            operation in clipboard_state
            for operation in (
                "struct ClipboardState",
                "fn text_mut(",
                "fn formatting(",
                "fn set_formatting(",
                "fn take_pending_terminal_text(",
            )
        )
    ):
        errors.append(
            "local text, formatting and one-shot terminal delivery must remain behind ClipboardState"
        )

    scene_open_picker_state = (
        ROOT / "apps/terminal/src/scene_open_picker_state.rs"
    ).read_text(encoding="utf-8")
    if (
        app_state is None
        or "scene_open_picker_state: SceneOpenPickerState" not in app_state.group("body")
        or re.search(r"^\s{4}scene_open_picker\s*:", app_state.group("body"), re.MULTILINE)
        or not all(
            operation in scene_open_picker_state
            for operation in (
                "struct SceneOpenPickerState",
                "fn is_open(",
                "fn open(",
                "fn current_mut(",
                "fn close(",
            )
        )
    ):
        errors.append(
            "focused-pane scene-open chooser lifecycle must remain behind SceneOpenPickerState"
        )

    scrivener_import_state = (
        ROOT / "apps/terminal/src/scrivener_import_state.rs"
    ).read_text(encoding="utf-8")
    if (
        app_state is None
        or "scrivener_import_state: ScrivenerImportState" not in app_state.group("body")
        or re.search(r"^\s{4}scrivener_import\s*:", app_state.group("body"), re.MULTILINE)
        or not all(
            operation in scrivener_import_state
            for operation in (
                "struct ScrivenerImportState",
                "fn current(",
                "fn current_mut(",
                "fn start(",
                "fn clear(",
            )
        )
    ):
        errors.append(
            "interactive Scrivener import wizard lifecycle must remain behind ScrivenerImportState"
        )

    special_character_picker_state = (
        ROOT / "apps/terminal/src/special_character_picker_state.rs"
    ).read_text(encoding="utf-8")
    if (
        app_state is None
        or "special_character_picker_state: SpecialCharacterPickerState"
        not in app_state.group("body")
        or re.search(r"^\s{4}special_character_picker\s*:", app_state.group("body"), re.MULTILINE)
        or not all(
            operation in special_character_picker_state
            for operation in (
                "struct SpecialCharacterPickerState",
                "fn is_open(",
                "fn current(",
                "fn take(",
                "fn restore(",
            )
        )
    ):
        errors.append(
            "special-character picker lifecycle must remain behind SpecialCharacterPickerState"
        )

    macro_preview_state = (ROOT / "apps/terminal/src/macro_preview_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or "macro_preview_state: MacroPreviewState" not in app_state.group("body")
        or re.search(r"^\s{4}macro_preview\s*:", app_state.group("body"), re.MULTILINE)
        or not all(
            operation in macro_preview_state
            for operation in ("struct MacroPreviewState", "fn is_open(", "fn current(", "fn clear(")
        )
    ):
        errors.append(
            "document-bound destructive macro preview lifecycle must remain behind MacroPreviewState"
        )

    unicode_dialog_state = (ROOT / "apps/terminal/src/unicode_dialog_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or "unicode_dialog_state: UnicodeDialogState" not in app_state.group("body")
        or any(
            re.search(rf"^\s{{4}}{field}\s*:", app_state.group("body"), re.MULTILINE)
            for field in (
                "unicode_scope_picker",
                "unicode_policy_dialog",
                "unicode_paste_review",
            )
        )
        or not all(
            operation in unicode_dialog_state
            for operation in (
                "struct UnicodeDialogState",
                "fn scope_picker(",
                "fn take_policy_dialog(",
                "fn paste_review(",
                "fn take_paste_review(",
            )
        )
    ):
        errors.append(
            "Unicode inspection, policy and paste-review lifecycle must remain behind UnicodeDialogState"
        )

    story_app_root = (ROOT / "crates/story-app/src/lib.rs").read_text(encoding="utf-8")
    manuscript_documents = (
        ROOT / "crates/story-app/src/manuscript_documents.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod manuscript_documents;" not in story_app_root
        or "pub fn list_manuscript_documents(" in story_app_root
        or "pub fn list_manuscript_documents(" not in manuscript_documents
    ):
        errors.append(
            "continuous manuscript ordering belongs to story-app's manuscript_documents module"
        )

    publication_assemblies = (
        ROOT / "crates/story-app/src/publication_assemblies.rs"
    ).read_text(encoding="utf-8")
    if (
        "pub fn analytics_scene_ids_for_publication_profile(" not in publication_assemblies
        or "pub fn analytics_scene_ids_for_publication_profile(" in story_app_root
    ):
        errors.append(
            "publication-profile scene selection belongs with publication assembly services"
        )

    publication_files = (ROOT / "crates/story-app/src/publication_files.rs").read_text(
        encoding="utf-8"
    )
    story_app_root = (ROOT / "crates/story-app/src/lib.rs").read_text(encoding="utf-8")
    if (
        "mod publication_files;" not in story_app_root
        or "fn publish_compile_file_set_with_failpoint(" not in publication_files
        or "fn recover_compile_file_set(" not in publication_files
        or "fn write_project_file_atomically(" not in publication_files
        or "fn publish_compile_file_set_with_failpoint(" in story_app_root
        or "fn recover_compile_file_set(" in story_app_root
    ):
        errors.append(
            "durable publication file transaction and recovery belong in story-app publication_files.rs"
        )

    storage_root = (ROOT / "crates/story-storage/src/lib.rs").read_text(
        encoding="utf-8"
    )
    diagnostic_suppression = (
        ROOT / "crates/story-storage/src/diagnostic_suppression.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod diagnostic_suppression;" not in storage_root
        or "pub fn create_diagnostic_suppression(" in storage_root
        or "pub fn create_diagnostic_suppression(" not in diagnostic_suppression
    ):
        errors.append(
            "diagnostic suppression storage belongs to the proofreading-specific storage module"
        )
    character_storage = (ROOT / "crates/story-storage/src/characters.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod characters;" not in storage_root
        or "pub fn add_character_records(" not in character_storage
        or "pub fn character_relationships(" not in character_storage
        or "pub fn add_character_records(" in storage_root
        or "pub fn character_relationships(" in storage_root
    ):
        errors.append(
            "character records and directional relationship persistence belong in the character storage module"
        )
    story_events_storage = (ROOT / "crates/story-storage/src/story_events.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod story_events;" not in storage_root
        or "pub fn add_story_event(" not in story_events_storage
        or "pub fn set_event_relationships(" not in story_events_storage
        or "pub fn add_location_incompatibility_rule(" not in story_events_storage
        or "pub fn add_story_event(" in storage_root
        or "pub fn set_event_relationships(" in storage_root
    ):
        errors.append(
            "story chronology, relationships, and continuity rules belong in story_events.rs"
        )
    story_links_storage = (ROOT / "crates/story-storage/src/story_links.rs").read_text(
        encoding="utf-8"
    )
    personal_comments_storage = (ROOT / "crates/story-storage/src/personal_comments.rs").read_text(
        encoding="utf-8"
    )
    story_bible_storage = (ROOT / "crates/story-storage/src/story_bible.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod story_links;" not in storage_root
        or "pub fn create_story_link(" not in story_links_storage
        or "pub fn expand_document_inclusions(" not in story_links_storage
        or "fn read_story_link(" not in story_links_storage
        or "pub fn create_story_link(" in storage_root
    ):
        errors.append("story link persistence and transclusion belong in story_links.rs")
    if (
        "mod personal_comments;" not in storage_root
        or "pub fn create_personal_comment(" not in personal_comments_storage
        or "pub fn list_scene_comments(" not in personal_comments_storage
        or "pub fn create_personal_comment(" in storage_root
    ):
        errors.append("anchored personal comment persistence belongs in personal_comments.rs")
    if (
        "mod story_bible;" not in storage_root
        or "pub fn save_story_bible_template(" not in story_bible_storage
        or "pub fn save_story_bible_profile(" not in story_bible_storage
        or "fn validate_story_bible_values(" not in story_bible_storage
        or "pub fn save_story_bible_template(" in storage_root
    ):
        errors.append("Story Bible templates and profiles belong in story_bible.rs")

    assembly_storage = (ROOT / "crates/story-storage/src/manuscript_assemblies.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod manuscript_assemblies;" not in storage_root
        or "pub fn create_assembly_draft(" not in assembly_storage
        or "pub fn commit_assembly_draft(" not in assembly_storage
        or "pub fn list_assembly_items(" not in assembly_storage
        or "pub fn create_assembly_draft(" in storage_root
        or "pub fn commit_assembly_draft(" in storage_root
    ):
        errors.append(
            "assembly definitions and durable review drafts belong in manuscript_assemblies.rs"
        )

    planning_board_storage = (ROOT / "crates/story-storage/src/planning_boards.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod planning_boards;" not in storage_root
        or "pub fn create_planning_board(" not in planning_board_storage
        or "pub fn add_planning_board_item(" not in planning_board_storage
        or "pub fn connect_planning_board_items(" not in planning_board_storage
        or "pub fn create_planning_board(" in storage_root
    ):
        errors.append("spatial planning-board persistence belongs in planning_boards.rs")

    reading_storage = (ROOT / "crates/story-storage/src/reading_library.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod reading_library;" not in storage_root
        or "pub fn import_reading_document(" not in reading_storage
        or "pub fn create_reading_annotation(" not in reading_storage
        or "pub fn import_reading_document(" in storage_root
        or "pub fn create_reading_annotation(" in storage_root
    ):
        errors.append(
            "reference-library persistence belongs in story-storage's reading_library module"
        )
    scene_history = (ROOT / "crates/story-storage/src/scene_history.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod scene_history;" not in storage_root
        or "pub fn create_snapshot(" not in scene_history
        or "pub fn restore_snapshot_lines(" not in scene_history
        or "pub fn create_snapshot(" in storage_root
        or "pub fn restore_snapshot_lines(" in storage_root
    ):
        errors.append(
            "scene snapshot and restore persistence belongs in story-storage's scene_history module"
        )
    outline_creation = (ROOT / "crates/story-storage/src/outline_creation.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod outline_creation;" not in storage_root
        or "pub fn create_node(" in storage_root
        or "pub fn create_chapters_with_scenes_batch_under_outline(" in storage_root
        or "pub fn create_chapters_with_scenes_batch_under_outline(" not in outline_creation
    ):
        errors.append(
            "atomic outline and chapter/scene creation belongs to story-storage's outline_creation module"
        )
    outline_projection = (
        ROOT / "crates/story-storage/src/outline_projection.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod outline_projection;" not in storage_root
        or "pub fn list_structural_nodes(" in storage_root
        or "pub fn list_manuscript_text_document_summaries(" in storage_root
        or "pub fn list_manuscript_text_document_summaries(" not in outline_projection
    ):
        errors.append(
            "structural and manuscript document summaries belong to story-storage's outline_projection module"
        )
    outline_budgets = (ROOT / "crates/story-storage/src/outline_budgets.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod outline_budgets;" not in storage_root
        or "pub fn set_word_budget_target(" in storage_root
        or "pub fn set_word_budget_target(" not in outline_budgets
        or "pub fn recalculate_word_budgets(" not in outline_budgets
        or "fn recalculate_word_budget_tree(" not in outline_budgets
        or "fn recalculate_word_budget_tree(" in storage_root
        or "fn list_word_budget_children(" not in outline_budgets
        or "fn word_budget_owner_for_parent_id(" in storage_root
    ):
        errors.append(
            "hierarchical word-budget persistence belongs to story-storage's outline_budgets module"
        )

    outline_order = (ROOT / "crates/story-storage/src/outline_order.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod outline_order;" not in storage_root
        or "enum MixedOutlineItem" in storage_root
        or "fn write_mixed_outline_order(" in storage_root
        or "fn write_mixed_outline_order(" not in outline_order
        or "fn query_mixed_outline_siblings(" not in outline_order
        or "fn query_mixed_structural_subtree(" not in outline_order
        or "fn stage_mixed_outline_siblings(" not in outline_order
    ):
        errors.append(
            "shared mixed outline ordering and subtree queries belong to story-storage's outline_order module"
        )

    outline_movement = (
        ROOT / "crates/story-storage/src/outline_movement.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod outline_movement;" not in storage_root
        or "pub fn move_node(" in storage_root
        or "pub fn move_outline_selection_one_position(" in storage_root
        or "pub fn move_node(" not in outline_movement
        or "pub fn move_outline_selection_one_position(" not in outline_movement
    ):
        errors.append(
            "transactional mixed-outline movement belongs to story-storage's outline_movement module"
        )

    outline_grouping = (
        ROOT / "crates/story-storage/src/outline_grouping.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod outline_grouping;" not in storage_root
        or "pub fn group_outline_items(" in storage_root
        or "pub fn undo_outline_group(" in storage_root
        or "pub fn group_outline_items(" not in outline_grouping
        or "pub fn undo_outline_group(" not in outline_grouping
    ):
        errors.append(
            "atomic outline group lifecycle belongs to story-storage's outline_grouping module"
        )

    outline_duplication = (
        ROOT / "crates/story-storage/src/outline_duplication.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod outline_duplication;" not in storage_root
        or "pub fn duplicate_structural_node(" in storage_root
        or "pub fn duplicate_structural_node(" not in outline_duplication
    ):
        errors.append(
            "transactional structural subtree duplication belongs to story-storage's outline_duplication module"
        )

    scene_duplication = (
        ROOT / "crates/story-storage/src/scene_duplication.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod scene_duplication;" not in storage_root
        or "pub fn duplicate_scene(" in storage_root
        or "pub fn duplicate_scene(" not in scene_duplication
    ):
        errors.append(
            "transactional Scene duplication belongs to story-storage's scene_duplication module"
        )

    scene_batch_creation = (
        ROOT / "crates/story-storage/src/scene_batch_creation.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod scene_batch_creation;" not in storage_root
        or "pub fn create_scenes_batch_at_outline_parent(" in storage_root
        or "pub fn create_scenes_batch_at_outline_parent(" not in scene_batch_creation
    ):
        errors.append(
            "transactional scene batch creation belongs to story-storage's scene_batch_creation module"
        )

    scene_creation = (
        ROOT / "crates/story-storage/src/scene_creation.rs"
    ).read_text(encoding="utf-8")
    outline_creation = (
        ROOT / "crates/story-storage/src/outline_creation.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod scene_creation;" not in storage_root
        or "pub fn create_scene(" in storage_root
        or "fn create_scene_record(" not in scene_creation
        or "pub fn create_book_scene(" not in scene_creation
        or "pub fn create_unplaced_scene(" not in scene_creation
        or "pub fn create_node_under_scene(" not in outline_creation
    ):
        errors.append(
            "scene document creation and structural-under-Scene insertion must remain in their storage operation modules"
        )

    command_input_state = (
        ROOT / "apps/terminal/src/command_input_state.rs"
    ).read_text(encoding="utf-8")
    app_state_definition = re.search(
        r"struct AppState\s*\{(?P<body>.*?)\n\}",
        (ROOT / "apps/terminal/src/main.rs").read_text(encoding="utf-8"),
        re.DOTALL,
    )
    if (
        app_state_definition is None
        or "command_input: CommandInputState" not in app_state_definition.group("body")
        or re.search(
            r"^\s{4}(?:prompt_history|hidden_command_prefix_len)\s*:",
            app_state_definition.group("body"),
            re.MULTILINE,
        )
        or not all(
            method in command_input_state
            for method in (
                "fn begin_edit(",
                "fn record_edit(",
                "fn undo_edit(",
                "fn redo_edit(",
                "visible_prompt(",
                "fn can_backspace(",
            )
        )
    ):
        errors.append(
            "prompt edit history and hidden command-prefix lifecycle must remain behind CommandInputState"
        )

    find_replace_state = (ROOT / "apps/terminal/src/find_replace_state.rs").read_text(
        encoding="utf-8"
    )
    if not all(
        item in find_replace_state
        for item in (
            "struct FindReplaceState",
            "fn pending_targets_mut(",
            "fn set_preview_position(",
            "fn take_pending_targets(",
        )
    ):
        errors.append(
            "FindReplaceState must own staged targets and preview position behind typed state operations"
        )

    menu_state = (ROOT / "apps/terminal/src/menu_state.rs").read_text(encoding="utf-8")
    if not all(
        item in menu_state
        for item in (
            "struct MenuInteractionState",
            "fn current(",
            "fn set_selected(",
            "fn set_top(",
            "fn is_open(",
            "fn open(",
            "fn close(",
        )
    ):
        errors.append(
            "MenuInteractionState must own menu lifecycle and selection behind typed operations"
        )

    custom_metadata_state = (
        ROOT / "apps/terminal/src/custom_metadata_state.rs"
    ).read_text(encoding="utf-8")
    if not all(
        item in custom_metadata_state
        for item in (
            "struct CustomMetadataState",
            "fn pending(",
            "fn pending_mut(",
            "fn set_pending(",
            "fn clear_pending(",
            "fn pending_scene_value(",
            "fn set_scene_value(",
            "fn take_scene_value(",
            "fn scene_value_targets(",
            "fn pending_owner_value(",
            "fn pending_owner_management(",
        )
    ):
        errors.append(
            "CustomMetadataState must own the pending custom-field definition lifecycle"
        )
    app_state = re.search(
        r"struct AppState\s*\{(?P<body>.*?)\n\}", terminal_root, re.DOTALL
    )
    if app_state is None or re.search(
        r"^\s{4}pending_(?:scene_custom_field|scene_custom_field_targets|"
        r"owner_custom_field|owner_custom_field_management)\s*:",
        app_state.group("body"),
        re.MULTILINE,
    ):
        errors.append(
            "pending custom-field value editing and owner-management state must remain behind CustomMetadataState"
        )
    scene_association_state = (
        ROOT / "apps/terminal/src/scene_association_state.rs"
    ).read_text(encoding="utf-8")
    if app_state is None or re.search(
        r"^\s{4}pending_(?:scene_plotline_edit|scene_character_edit|"
        r"scene_association_creation|bulk_scene_association)\s*:",
        app_state.group("body"),
        re.MULTILINE,
    ) or not all(
        item in scene_association_state
        for item in (
            "struct SceneAssociationState",
            "fn plotline_edit(",
            "fn set_plotline_edit(",
            "fn character_edit(",
            "fn set_character_edit(",
            "fn take_creation(",
            "fn bulk_edit(",
        )
    ):
        errors.append(
            "pending scene association dialogs must remain behind SceneAssociationState typed lifecycle operations"
        )

    command_palette = (ROOT / "apps/terminal/src/command_palette.rs").read_text(
        encoding="utf-8"
    )
    if not all(
        item in command_palette
        for item in (
            "struct CommandPaletteSession",
            "fn current(",
            "fn current_mut(",
            "fn set(",
            "fn close(",
            "fn is_open(",
        )
    ):
        errors.append(
            "CommandPaletteSession must own palette lifecycle behind typed operations"
        )

    scene_query_state = (ROOT / "apps/terminal/src/scene_query_state.rs").read_text(
        encoding="utf-8"
    )
    if not all(
        item in scene_query_state
        for item in (
            "struct SceneQueryBuilderState",
            "fn name(",
            "fn custom_field(",
            "fn filters(",
            "fn add_filter(",
            "fn clear_filters(",
        )
    ):
        errors.append(
            "SceneQueryBuilderState must own saved-query construction state behind typed operations"
        )

    editor_focus_state = (ROOT / "apps/terminal/src/editor_focus_state.rs").read_text(
        encoding="utf-8"
    )
    app_state_source = (ROOT / "apps/terminal/src/main.rs").read_text(encoding="utf-8")
    app_state_body = re.search(
        r"struct AppState\s*\{(?P<body>.*?)\n\}", app_state_source, re.DOTALL
    )
    if (
        app_state_body is None
        or "editor_focus: EditorFocusState" not in app_state_body.group("body")
        or re.search(r"^\s*editor_focus_mode\s*:", app_state_body.group("body"), re.MULTILINE)
        or not all(
            item in editor_focus_state
            for item in ("struct EditorFocusState", "fn is_enabled(", "fn set_enabled(", "fn toggle(")
        )
    ):
        errors.append(
            "focused-editor mode must remain behind its typed EditorFocusState owner"
        )

    challenge_state = (
        ROOT / "apps/terminal/src/writing_challenge_state.rs"
    ).read_text(encoding="utf-8")
    if not all(
        item in challenge_state
        for item in (
            "struct WritingChallengeState",
            "fn active_mut(",
            "fn setup_mut(",
            "fn open_setup(",
            "fn take_setup(",
            "fn is_active(",
            "fn start(",
            "fn finish(",
        )
    ):
        errors.append(
            "WritingChallengeState must own the isolated challenge lifecycle behind typed operations"
        )

    print_workflow = (ROOT / "apps/terminal/src/print_workflow.rs").read_text(
        encoding="utf-8"
    )
    if app_state is None or re.search(
        r"^\s{4}pending_system_print\s*:", app_state.group("body"), re.MULTILINE
    ) or not all(
        item in print_workflow
        for item in (
            "struct PrintExecutionState",
            "fn is_pending(",
            "fn start(",
            "fn poll(",
            "struct PendingSystemPrint",
        )
    ):
        errors.append(
            "system-print worker ownership and completion polling must remain behind PrintExecutionState"
        )
    manuscript_open = (
        ROOT / "apps/terminal/src/manuscript_open_workflow.rs"
    ).read_text(encoding="utf-8")
    if app_state is None or re.search(
        r"^\s{4}escape_return_context\s*:", app_state.group("body"), re.MULTILINE
    ) or not all(
        item in manuscript_open
        for item in (
            "struct OutlineReturnState",
            "fn remember(",
            "fn clear(",
            "fn take(",
            "struct OutlineReturnContext",
        )
    ):
        errors.append(
            "one-shot return context from an outline-opened manuscript must remain behind OutlineReturnState"
        )
    destructive_actions = (
        ROOT / "apps/terminal/src/destructive_action_dialogs.rs"
    ).read_text(encoding="utf-8")
    if app_state is None or re.search(
        r"^\s{4}pending_(?:reading|scene|content_unit|structural_node|series_book)_removal\s*:",
        app_state.group("body"),
        re.MULTILINE,
    ) or not all(
        item in destructive_actions
        for item in (
            "struct DestructiveActionState",
            "fn reading(",
            "fn set_reading(",
            "fn clear_reading(",
            "fn scene(",
            "fn set_scene(",
            "fn clear_scene(",
            "fn content_unit(",
            "fn set_content_unit(",
            "fn clear_content_unit(",
            "fn structural_node(",
            "fn set_structural_node(",
            "fn clear_structural_node(",
            "fn series_book(",
            "fn set_series_book(",
            "fn clear_series_book(",
        )
    ):
        errors.append(
            "pending Scene, prose, structural and Reference removal confirmations must remain behind DestructiveActionState"
        )
    manuscript_structure = (
        ROOT / "apps/terminal/src/manuscript_structure_edit_workflow.rs"
    ).read_text(encoding="utf-8")
    if app_state is None or re.search(
        r"^\s{4}pending_scene_split\s*:", app_state.group("body"), re.MULTILINE
    ) or not all(
        item in manuscript_structure
        for item in (
            "struct SceneSplitState",
            "struct PendingSceneSplit",
            "fn start(",
            "fn take(",
            "fn clear(",
        )
    ):
        errors.append(
            "pending scene-split source snapshot must remain behind SceneSplitState in manuscript_structure_edit_workflow"
        )

    story_app_root = (ROOT / "crates/story-app/src/lib.rs").read_text(encoding="utf-8")
    outline_operations = (
        ROOT / "crates/story-app/src/outline_operations.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod outline_operations;" not in story_app_root
        or "pub fn create_structural_nodes_batch(" not in outline_operations
        or "pub fn move_structural_node_with_history(" not in outline_operations
        or "pub fn duplicate_outline_items(" not in outline_operations
        or "pub fn create_structural_nodes_batch(" in story_app_root
        or "pub fn duplicate_outline_items(" in story_app_root
    ):
        errors.append(
            "structural outline use cases must remain in story-app outline_operations, not the façade root"
        )
    project_lifecycle = (
        ROOT / "crates/story-app/src/project_lifecycle.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod project_lifecycle;" not in story_app_root
        or "pub fn create_project_with_preferences(" not in project_lifecycle
        or "pub fn open_project(" not in project_lifecycle
        or "pub fn save_project_state(" not in project_lifecycle
        or "pub fn create_project_with_preferences(" in story_app_root
        or "pub fn open_project(" in story_app_root
    ):
        errors.append(
            "project lifecycle and save-state use cases must remain in story-app project_lifecycle"
        )
    scene_queries = (ROOT / "crates/story-app/src/scene_queries.rs").read_text(
        encoding="utf-8"
    )
    saved_reports = (
        ROOT / "crates/story-app/src/saved_analysis_reports.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod scene_queries;" not in story_app_root
        or "mod saved_analysis_reports;" not in story_app_root
        or "pub fn run_scene_query(" not in scene_queries
        or "pub fn rebuild_project_search_index(" not in scene_queries
        or "pub fn save_analysis_report_definition(" not in saved_reports
        or "fn analysis_report_path(" not in saved_reports
        or "pub fn save_analysis_report_definition(" in story_app_root
    ):
        errors.append(
            "saved query/search and saved-report use cases must remain in their story-app subsystem modules"
        )
    compilation = (ROOT / "crates/story-app/src/compilation.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod compilation;" not in story_app_root
        or "pub fn processing_input(" not in compilation
        or "pub fn compile_artifact(" not in compilation
        or "pub fn publish_compile_artifact(" not in compilation
        or "pub fn processing_input(" in story_app_root
        or "pub fn compile_artifact(" in story_app_root
        or "pub fn publish_compile_artifact(" in story_app_root
    ):
        errors.append(
            "compile input, artifact and publication use cases must remain in story-app compilation"
        )
    compilation_profiles = (
        ROOT / "crates/story-app/src/compilation_profiles.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod compilation_profiles;" not in story_app_root
        or "pub fn create_compile_configuration(" not in compilation_profiles
        or "pub fn compile_configuration(" not in compilation_profiles
        or "pub fn list_compile_results(" not in compilation_profiles
        or "pub fn create_compile_configuration(" in story_app_root
        or "pub fn compile_configuration(" in story_app_root
        or "pub fn list_compile_results(" in story_app_root
    ):
        errors.append(
            "managed compile-profile and compile-run use cases must remain in story-app compilation_profiles"
        )
    compile_diagnostics = (
        ROOT / "crates/story-app/src/compile_diagnostics.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod compile_diagnostics;" not in story_app_root
        or "pub fn compile_diagnostics(" not in compile_diagnostics
        or "pub(super) fn compile_diagnostics_for_ir(" not in compile_diagnostics
        or "pub(super) fn compile_source_fingerprint(" not in compile_diagnostics
        or "pub fn compile_diagnostics(" in story_app_root
    ):
        errors.append(
            "compile preflight diagnostics and revision fingerprints must remain in story-app compile_diagnostics"
        )
    processing = (ROOT / "crates/story-app/src/processing.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod processing;" not in story_app_root
        or "pub(super) fn processing_input_mode(" not in processing
        or "pub fn run_processing_recipe(" not in processing
        or "pub fn save_extraction_proposal(" not in processing
        or "pub fn extract_with_ollama(" not in processing
        or "pub(super) fn processing_input_mode(" in story_app_root
        or "pub fn run_processing_recipe(" in story_app_root
        or "pub fn save_extraction_proposal(" in story_app_root
    ):
        errors.append(
            "processing input, extraction proposals and knowledge extraction must remain in story-app processing"
        )
    writer_app = re.search(
        r"pub\s+struct\s+WriterApp\s*\{(?P<body>.*?)\n\}",
        story_app_root,
        re.DOTALL,
    )
    if writer_app is None or not re.search(
        r"^\s{4}plugin_transactions\s*:", writer_app.group("body"), re.MULTILINE
    ) or re.search(
        r"^\s{4}last_plugin_(?:character_creation|character_association|"
        r"character_relationship|character_update|custom_metadata)\s*:|"
        r"^\s{4}last_scene_merge_undo\s*:",
        writer_app.group("body"),
        re.MULTILINE,
    ):
        errors.append(
            "WriterApp plugin transaction and scene-merge history must remain behind subsystem owners"
        )

    project_history = (ROOT / "crates/story-app/src/project_history.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn git_snapshot(" not in project_history
        or "pub fn restore_git_snapshot_in_place(" not in project_history
        or re.search(r"^\s+pub fn git_snapshot\(", story_app_root, re.MULTILINE)
        or re.search(r"^\s+pub fn restore_git_snapshot_in_place\(", story_app_root, re.MULTILINE)
    ):
        errors.append(
            "WriterApp Git history/snapshot/restore use cases must remain in project_history.rs"
        )

    project_recovery = (ROOT / "crates/story-app/src/project_recovery.rs").read_text(
        encoding="utf-8"
    )
    recovery_api = (
        "pub fn validate_project(",
        "pub fn recover_pending_writes(",
        "pub fn backup_project_archive(",
        "pub fn resolve_conflict(",
    )
    if any(method not in project_recovery for method in recovery_api) or any(
        re.search(r"^\s+" + re.escape(method), story_app_root, re.MULTILINE)
        for method in recovery_api
    ):
        errors.append(
            "WriterApp project validation, recovery, backup and conflict use cases must remain in project_recovery.rs"
        )

    reading_library = (ROOT / "crates/story-app/src/reading_library.rs").read_text(
        encoding="utf-8"
    )
    story_links = (ROOT / "crates/story-app/src/story_links.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn create_reading_annotation(" not in reading_library
        or "pub fn reading_entity_links(" not in reading_library
        or "pub fn create_reading_annotation(" in story_app_root
        or "pub fn reading_entity_links(" in story_app_root
        or "pub fn expand_document_inclusions(" not in story_links
        or "pub fn broken_links(" not in story_links
        or "pub fn expand_document_inclusions(" in story_app_root
        or "pub fn broken_links(" in story_app_root
    ):
        errors.append(
            "WriterApp reference-library services and story-link traversal must remain in their domain modules"
        )

    planning_boards = (ROOT / "crates/story-app/src/planning_boards.rs").read_text(
        encoding="utf-8"
    )
    story_bible = (ROOT / "crates/story-app/src/story_bible.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn planning_board_svg(" not in planning_boards
        or "pub fn connect_planning_board_items(" not in planning_boards
        or "pub fn planning_board_svg(" in story_app_root
        or "pub fn connect_planning_board_items(" in story_app_root
        or "pub fn save_story_bible_template(" not in story_bible
        or "pub fn load_story_bible_profile(" not in story_bible
        or "pub fn save_story_bible_template(" in story_app_root
        or "pub fn load_story_bible_profile(" in story_app_root
    ):
        errors.append(
            "WriterApp planning-board and Story Bible persistence services must remain in their domain modules"
        )

    publication_assemblies = (
        ROOT / "crates/story-app/src/publication_assemblies.rs"
    ).read_text(encoding="utf-8")
    if (
        "pub fn compile_assembly_ir(" not in publication_assemblies
        or "pub fn commit_assembly_draft(" not in publication_assemblies
        or "pub fn compile_assembly_ir(" in story_app_root
        or "pub fn commit_assembly_draft(" in story_app_root
    ):
        errors.append(
            "WriterApp publication assembly and compile-projection services must remain in publication_assemblies.rs"
        )

    custom_metadata = (ROOT / "crates/story-app/src/custom_metadata.rs").read_text(
        encoding="utf-8"
    )
    custom_metadata_api = (
        "pub fn define_custom_field(",
        "pub fn ensure_standard_book_publication_fields(",
        "pub fn ensure_standard_character_gender_field(",
        "pub fn custom_field_values_for_owner(",
        "pub fn set_custom_field_for_owner(",
        "pub fn filter_scenes_by_custom_field(",
    )
    if any(method not in custom_metadata for method in custom_metadata_api) or any(
        re.search(r"^\s+" + re.escape(method), story_app_root, re.MULTILINE)
        for method in custom_metadata_api
    ):
        errors.append(
            "WriterApp custom metadata definitions, owner values and standard-field workflows must remain in custom_metadata.rs"
        )

    project_lifecycle = (ROOT / "crates/story-app/src/project_lifecycle.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn project_template_from_current(" not in project_lifecycle
        or "pub fn project_template_from_current(" in story_app_root
    ):
        errors.append(
            "Project template capture must remain with project lifecycle use cases"
        )

    manuscript_import = (ROOT / "crates/story-app/src/manuscript_import.rs").read_text(
        encoding="utf-8"
    )
    if (
        "fn import_staged_manuscript_impl(" not in manuscript_import
        or "fn import_staged_manuscript_impl(" in story_app_root
        or "pub fn import_staged_manuscript(" not in story_app_root
    ):
        errors.append(
            "Staged manuscript import application logic must remain in manuscript_import.rs behind WriterApp"
        )

    scrivener_compile = (ROOT / "crates/story-app/src/scrivener_compile.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn scrivener_compile_presentation(" not in scrivener_compile
        or "pub struct ScrivenerEditionProfile" not in scrivener_compile
        or "fn create_scrivener_edition_profiles(" not in scrivener_compile
        or "fn list_scrivener_edition_profiles(" not in scrivener_compile
        or "fn compile_scrivener_edition_profile(" not in scrivener_compile
        or "fn materialize_scrivener_assets(" not in scrivener_compile
        or "pub fn scrivener_compile_presentation(" in story_app_root
        or "pub struct ScrivenerEditionProfile" in story_app_root
        or "fn create_scrivener_edition_profiles(" in story_app_root
        or "fn list_scrivener_edition_profiles(" in story_app_root
        or "fn compile_scrivener_edition_profile(" in story_app_root
        or "fn materialize_scrivener_assets(" in story_app_root
    ):
        errors.append(
            "Scrivener layout interpretation, edition profiles and import/publication projection must remain in scrivener_compile.rs"
        )

    scene_merge_module = (ROOT / "crates/story-app/src/scene_merge.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn split_scene_document(" not in scene_merge_module
        or "pub fn split_scene_document(" in story_app_root
    ):
        errors.append(
            "Scene split, merge and guarded recovery operations must remain in scene_merge.rs"
        )

    analytics_dataset = (
        ROOT / "crates/story-app/src/analytics_dataset.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod analytics_dataset;" not in story_app_root
        or "pub fn analytics_dataset(" not in analytics_dataset
        or "pub fn analytics_dataset(" in story_app_root
    ):
        errors.append(
            "scene-to-analysis dataset projection must remain in analytics_dataset.rs behind WriterApp"
        )

    symbol_export = (ROOT / "crates/story-app/src/symbol_export.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod symbol_export;" not in story_app_root
        or "pub fn list_project_symbols(" not in symbol_export
        or "pub fn build_emacs_tags_export(" not in symbol_export
        or "pub fn export_emacs_tags(" not in symbol_export
        or "pub fn list_project_symbols(" in story_app_root
        or "pub fn build_emacs_tags_export(" in story_app_root
        or "pub fn export_emacs_tags(" in story_app_root
    ):
        errors.append(
            "project symbol inventory and TAGS export must remain in symbol_export.rs behind WriterApp"
        )

    storage_root = (ROOT / "crates/story-storage/src/lib.rs").read_text(
        encoding="utf-8"
    )
    structural_conversion = (
        ROOT / "crates/story-storage/src/structural_conversion.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod structural_conversion;" not in storage_root
        or "pub fn convert_structural_node(" not in structural_conversion
        or "pub fn undo_structural_conversion(" not in structural_conversion
        or "pub fn redo_structural_conversion(" not in structural_conversion
        or "pub fn convert_structural_node(" in storage_root
        or "pub fn undo_structural_conversion(" in storage_root
        or "pub fn redo_structural_conversion(" in storage_root
    ):
        errors.append(
            "structural conversion and history must remain in storage structural_conversion.rs"
        )

    passage_index = (ROOT / "crates/story-storage/src/passage_index.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod passage_index;" not in storage_root
        or "pub fn create_anchor(" not in passage_index
        or "pub fn create_semantic_index_entry(" not in passage_index
        or "pub fn reanchor_passage(" not in passage_index
        or "pub fn create_anchor(" in storage_root
        or "pub fn create_semantic_index_entry(" in storage_root
        or "pub fn reanchor_passage(" in storage_root
    ):
        errors.append(
            "stable passage anchors, index entries and guarded reanchoring must remain in passage_index.rs"
        )

    backup_archive = (ROOT / "crates/story-storage/src/backup_archive.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod backup_archive;" not in storage_root
        or "pub fn backup_to(" not in backup_archive
        or "pub fn backup_archive_to(" not in backup_archive
        or "pub fn restore_archive_to(" not in backup_archive
        or "pub fn backup_to(" in storage_root
        or "pub fn backup_archive_to(" in storage_root
        or "pub fn restore_archive_to(" in storage_root
    ):
        errors.append(
            "backup creation, archive validation and restoration must remain in backup_archive.rs"
        )

    scrivener_import = (ROOT / "crates/story-app/src/scrivener_import.rs").read_text(
        encoding="utf-8"
    )
    if (
        "fn import_scrivener_inventory_impl(" not in scrivener_import
        or "fn import_scrivener_inventory_impl(" in story_app_root
        or "pub fn import_scrivener_inventory(" not in story_app_root
    ):
        errors.append(
            "Scrivener inventory mapping must remain in scrivener_import.rs behind the stable WriterApp API"
        )

    ranperen_import = (ROOT / "crates/story-app/src/ranperen_import.rs").read_text(
        encoding="utf-8"
    )
    if (
        "pub fn import_ranperen_workbook(" not in ranperen_import
        or "fn import_ranperen_workbook(" in story_app_root
        or "fn ranperen_story_time(" in story_app_root
    ):
        errors.append(
            "Ranperen workbook mapping and import must remain in ranperen_import.rs"
        )

    story_app_test_module = story_app_root.split("mod tests {", 1)[-1]
    story_app_tests = (ROOT / "crates/story-app/src/tests/scrivener.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod scrivener;" not in story_app_root
        or "fn scrivener_preview_import_preserves_hierarchy_prose_research_and_provenance()"
        not in story_app_tests
        or "fn scrivener_preview_import_preserves_hierarchy_prose_research_and_provenance()"
        in story_app_root
    ):
        errors.append(
            "Scrivener application regression tests must remain in their logical story-app test module"
        )
    if any(
        test_name not in (ROOT / "crates/story-app/src/tests/scrivener.rs").read_text(
            encoding="utf-8"
        )
        or test_name in story_app_test_module
        for test_name in (
            "fn scrivener_scene_status_respects_source_and_does_not_call_written_prose_an_idea()",
            "fn scrivener_project_metadata_populates_only_available_book_fields()",
        )
    ):
        errors.append(
            "Scrivener status and source-metadata regressions must stay grouped in tests/scrivener.rs"
        )
    project_history_tests = (
        ROOT / "crates/story-app/src/tests/project_history.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod project_history;" not in story_app_root
        or "fn git_snapshots_pair_manuscript_and_metadata_and_skip_unchanged_projects()"
        not in project_history_tests
        or "fn git_snapshots_pair_manuscript_and_metadata_and_skip_unchanged_projects()"
        in story_app_root
        or "fn git_restore_preview_is_read_only_and_in_place_restore_recovers_project_state()"
        not in project_history_tests
        or "fn git_restore_preview_is_read_only_and_in_place_restore_recovers_project_state()"
        in story_app_root
    ):
        errors.append(
            "project snapshot and recovery regression tests must remain in their logical story-app test module"
        )

    ranperen_tests = (ROOT / "crates/story-app/src/tests/ranperen.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod ranperen;" not in story_app_root
        or "fn ranperen_import_maps_synthetic_planning_rows_and_keeps_source_read_only()"
        not in ranperen_tests
        or "fn ranperen_import_maps_synthetic_planning_rows_and_keeps_source_read_only()"
        in story_app_root
    ):
        errors.append(
            "Ranperen import regression tests must remain grouped in tests/ranperen.rs"
        )

    document_import_tests = (
        ROOT / "crates/story-app/src/tests/document_import.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod document_import;" not in story_app_root
        or "fn staged_manuscript_import_creates_scenes_and_provenance()"
        not in document_import_tests
        or "fn org_heading_import_maps_level_one_to_chapters_and_level_two_to_scenes()"
        not in document_import_tests
        or "fn staged_manuscript_import_creates_scenes_and_provenance()"
        in story_app_root
    ):
        errors.append(
            "staged and Org document import regression tests must remain in tests/document_import.rs"
        )
    compilation_tests = (
        ROOT / "crates/story-app/src/tests/compilation.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod compilation;" not in story_app_test_module
        or "fn compile_artifact_exposes_portable_markdown_and_source_map()"
        not in compilation_tests
        or "fn compile_artifact_exposes_portable_markdown_and_source_map()"
        in story_app_test_module
    ):
        errors.append(
            "compile and publication regression tests must remain grouped in story-app tests/compilation.rs"
        )
    processing_tests = (
        ROOT / "crates/story-app/src/tests/processing.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod processing;" not in story_app_root
        or "fn optional_processing_transclusion_expands_a_derived_compile_view()"
        not in processing_tests
        or "fn extracted_claims_require_current_exact_evidence_before_authoritative_promotion()"
        not in processing_tests
        or "fn optional_processing_transclusion_expands_a_derived_compile_view()"
        in story_app_root
        or "fn extracted_claims_require_current_exact_evidence_before_authoritative_promotion()"
        in story_app_root
    ):
        errors.append(
            "processing, proposal and knowledge-extraction regressions must remain grouped in story-app tests/processing.rs"
        )
    analysis_tests = (ROOT / "crates/story-app/src/tests/analysis.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod analysis;" not in story_app_root
        or "fn analytics_reads_relationships_without_mutating_story_data()"
        not in analysis_tests
        or "fn saved_analysis_report_can_be_edited_renamed_and_deleted_safely()"
        not in analysis_tests
        or "fn analytics_reads_relationships_without_mutating_story_data()"
        in story_app_root
        or "fn saved_analysis_report_can_be_edited_renamed_and_deleted_safely()"
        in story_app_root
    ):
        errors.append(
            "analytics and saved-report regression tests must remain grouped in story-app tests/analysis.rs"
        )
    narrative_entity_tests = (
        ROOT / "crates/story-app/src/tests/narrative_entities.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod narrative_entities;" not in story_app_root
        or "fn scene_participation_updates_are_atomic_and_validate_unique_pov()"
        not in narrative_entity_tests
        or "fn external_character_relationship_updates_one_direction_with_conflict_checked_undo_redo()"
        not in narrative_entity_tests
        or "fn scene_participation_updates_are_atomic_and_validate_unique_pov()"
        in story_app_root
        or "fn external_character_relationship_updates_one_direction_with_conflict_checked_undo_redo()"
        in story_app_root
    ):
        errors.append(
            "character, metadata and relationship regressions must remain grouped in story-app tests/narrative_entities.rs"
        )
    publication_tests = (ROOT / "crates/story-app/src/tests/publication.rs").read_text(
        encoding="utf-8"
    )
    if (
        "mod publication;" not in story_app_root
        or "fn compile_publication_journal_rolls_back_after_crash_and_project_relocation()"
        not in publication_tests
        or "fn one_off_compile_publication_protects_sources_and_requires_explicit_overwrite()"
        not in publication_tests
        or "fn compile_publication_journal_rolls_back_after_crash_and_project_relocation()"
        in story_app_root
        or "fn one_off_compile_publication_protects_sources_and_requires_explicit_overwrite()"
        in story_app_root
    ):
        errors.append(
            "compile publication safety, journaling and imported-layout regressions must remain in story-app tests/publication.rs"
        )
    scene_merge_tests = (
        ROOT / "crates/story-app/src/tests/scene_merge.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod scene_merge;" not in story_app_test_module
        or "fn scene_merge_undo_and_redo_restore_source_identity_content_and_metadata()"
        not in scene_merge_tests
        or "fn scene_merge_undo_and_redo_restore_source_identity_content_and_metadata()"
        in story_app_test_module
    ):
        errors.append(
            "scene split/merge persistence regressions must remain grouped in tests/scene_merge.rs"
        )
    project_model_tests = (
        ROOT / "crates/story-app/src/tests/project_model.rs"
    ).read_text(encoding="utf-8")
    if (
        "mod project_model;" not in story_app_test_module
        or "fn chronology_is_disabled_by_default_and_preferences_survive_reopen_and_relocation()"
        not in project_model_tests
        or "fn chronology_is_disabled_by_default_and_preferences_survive_reopen_and_relocation()"
        in story_app_test_module
    ):
        errors.append(
            "project chronology, configuration and continuous-manuscript regressions must remain in tests/project_model.rs"
        )

    pane_layout_state = (ROOT / "apps/terminal/src/pane_layout_state.rs").read_text(
        encoding="utf-8"
    )
    app_state = re.search(
        r"struct\s+AppState\s*\{(?P<body>.*?)\n\}",
        terminal_root,
        re.DOTALL,
    )
    layout_owner = re.search(
        r"struct\s+PaneLayoutState\s*\{(?P<body>.*?)\n\}",
        pane_layout_state,
        re.DOTALL,
    )
    if (
        app_state is None
        or re.search(
            r"^\s+(?:pane_bounds|pane_layout_ratios)\s*:",
            app_state.group("body"),
            re.MULTILINE,
        )
        or not re.search(r"^\s+pane_layout_state\s*:\s*PaneLayoutState", app_state.group("body"), re.MULTILINE)
        or layout_owner is None
        or not re.search(r"^\s+bounds\s*:", layout_owner.group("body"), re.MULTILINE)
        or not re.search(r"^\s+ratios\s*:", layout_owner.group("body"), re.MULTILINE)
    ):
        errors.append(
            "AppState pane geometry and split preferences must remain behind PaneLayoutState"
        )

    scene_projection_state = (ROOT / "apps/terminal/src/scene_projection_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or re.search(r"^\s+removed_scene_rows\s*:", app_state.group("body"), re.MULTILINE)
        or re.search(r"^\s+scenes\s*:", app_state.group("body"), re.MULTILINE)
        or not re.search(r"^\s+scene_projection\s*:\s*SceneProjectionState", app_state.group("body"), re.MULTILINE)
        or not all(
            item in scene_projection_state
            for item in ("struct SceneProjectionState", "fn scenes(", "fn removed(", "fn replace_scenes(", "fn replace_removed(", "fn update_word_count(")
        )
    ):
        errors.append(
            "AppState scene rows must stay behind SceneProjectionState with read-only projections and semantic updates"
        )

    tutorial_session_state = (ROOT / "apps/terminal/src/tutorial_session_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or re.search(r"^\s+tutorial_(?:preferences_path|progress_label)\s*:", app_state.group("body"), re.MULTILINE)
        or not re.search(r"^\s+tutorial_session\s*:\s*TutorialSessionState", app_state.group("body"), re.MULTILINE)
        or not all(
            item in tutorial_session_state
            for item in ("struct TutorialSessionState", "fn preferences_path(", "fn set_preferences_path(", "fn progress_label(", "fn set_progress_label(", "fn clear_progress_label(")
        )
    ):
        errors.append(
            "AppState tutorial preferences and progress label must stay behind TutorialSessionState"
        )

    passage_mark_state = (ROOT / "apps/terminal/src/passage_mark_state.rs").read_text(
        encoding="utf-8"
    )
    if (
        app_state is None
        or re.search(r"^\s+(?:bookmarks|ephemeral_marks)\s*:", app_state.group("body"), re.MULTILINE)
        or not re.search(r"^\s+passage_marks\s*:\s*PassageMarkState", app_state.group("body"), re.MULTILINE)
        or not all(
            item in passage_mark_state
            for item in ("struct PassageMarkState", "fn saved(", "fn saved_mark(", "fn insert_saved(", "fn temporary(", "fn temporary_mark(", "fn insert_temporary(", "fn remove_temporary(")
        )
    ):
        errors.append(
            "AppState passage bookmarks and temporary marks must remain behind PassageMarkState"
        )

    ratios = re.search(
        r"struct\s+PaneLayoutRatios\s*\{(?P<body>.*?)\n\}",
        pane_layout_state,
        re.DOTALL,
    )
    if ratios is None or re.search(
        r"^\s*pub(?:\([^)]*\))?\s+(?:horizontal|vertical)\s*:",
        ratios.group("body"),
        re.MULTILINE,
    ):
        errors.append("PaneLayoutRatios must keep its individual values private")

    if errors:
        print("Terminal architecture guard failed:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1
    roots = ", ".join(
        f"{path.relative_to(ROOT)}={line_count}/{ROOT_LINE_LIMITS[path]} lines"
        for path, line_count in root_lines.items()
    )
    print(
        f"Terminal architecture guard passed: {roots}; checked {len(rust_files)} "
        "Rust files; no hidden include! or new wildcard imports"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
